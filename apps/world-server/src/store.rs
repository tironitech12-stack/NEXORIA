//! Banco: partida, cópias periódicas, registro de abusos, bloqueios e teto de chamadas pagas.
use rusqlite::{Connection, OptionalExtension, Result, params};
use std::time::{Duration, Instant};

/// Intervalo entre cópias da partida e quantas ficam guardadas.
pub const EVERY: Duration = Duration::from_secs(600);
const KEEP: i64 = 6;
const LOG_DAYS: i64 = 30;

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS backups(id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER, body TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS corrupted(id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER, body TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS abuse(id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER, account TEXT, ip TEXT, name TEXT, kind TEXT, detail TEXT);
         CREATE TABLE IF NOT EXISTS bans(target TEXT PRIMARY KEY, at INTEGER);
         CREATE TABLE IF NOT EXISTS ai_budget(day INTEGER PRIMARY KEY, calls INTEGER);
         PRAGMA user_version=1;
         -- Registros de segurança vencem mesmo num servidor parado.
         DELETE FROM abuse WHERE at < unixepoch()-30*86400;",
    )
}

pub fn backup(db: &Connection, body: &str) -> Result<()> {
    let last: Option<String> = db
        .query_row(
            "SELECT body FROM backups ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    // Reinícios seguidos não podem empurrar as cópias antigas para fora com a mesma partida.
    if last.as_deref() == Some(body) {
        return Ok(());
    }
    db.execute(
        "INSERT INTO backups(at,body) VALUES(unixepoch(),?1)",
        [body],
    )?;
    db.execute(
        "DELETE FROM backups WHERE id NOT IN (SELECT id FROM backups ORDER BY id DESC LIMIT ?1)",
        [KEEP],
    )?;
    Ok(())
}

/// Grava a partida; de tempos em tempos guarda também uma cópia.
pub fn write(db: &Connection, body: &str, copied: &mut Option<Instant>) -> Result<()> {
    db.execute("INSERT OR REPLACE INTO saves VALUES(1,?1)", [body])?;
    if copied.is_none_or(|t| t.elapsed() >= EVERY) {
        backup(db, body)?;
        *copied = Some(Instant::now());
    }
    Ok(())
}

/// A partida atual ou, se ela não abrir, a última cópia boa. `None` só em banco novo.
/// Se há partida e nada abre, encerra em vez de começar do zero por cima dela.
pub fn read<T>(db: &Connection, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
    init(db).expect("Banco indisponível");
    let row: Option<String> = db
        .query_row("SELECT body FROM saves WHERE id=1", [], |r| r.get(0))
        .optional()
        .expect("Não foi possível ler a partida");
    if let Some(body) = &row {
        if let Some(save) = parse(body) {
            backup(db, body).expect("Não foi possível copiar a partida");
            return Some(save);
        }
        eprintln!("Partida salva inválida: procurando a última cópia boa");
        db.execute(
            "INSERT INTO corrupted(at,body) VALUES(unixepoch(),?1)",
            [body],
        )
        .expect("Não foi possível guardar a partida inválida");
    }
    let mut copies = db
        .prepare("SELECT body,datetime(at,'unixepoch') FROM backups ORDER BY id DESC")
        .unwrap();
    let mut rows = copies.query([]).unwrap();
    while let Ok(Some(copy)) = rows.next() {
        let (body, at): (String, String) = (copy.get(0).unwrap(), copy.get(1).unwrap());
        if let Some(save) = parse(&body) {
            eprintln!("Partida recuperada da cópia de {at} UTC");
            return Some(save);
        }
    }
    assert!(
        row.is_none(),
        "Save inválido e sem cópia boa; o banco foi preservado"
    );
    None
}

pub fn log(db: &Connection, account: &str, ip: &str, name: &str, kind: &str, detail: &str) {
    let detail: String = detail.chars().take(240).collect();
    let _ = db.execute(
        "INSERT INTO abuse(at,account,ip,name,kind,detail) VALUES(unixepoch(),?1,?2,?3,?4,?5)",
        params![account, ip, name, kind, detail],
    );
    let _ = db.execute(
        "DELETE FROM abuse WHERE at < unixepoch()-?1 OR id <= (SELECT MAX(id) FROM abuse)-5000",
        [LOG_DAYS * 86_400],
    );
}

pub fn bans(db: &Connection) -> Vec<String> {
    let Ok(mut q) = db.prepare("SELECT target FROM bans") else {
        return vec![];
    };
    q.query_map([], |r| r.get(0))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}

/// `conta:…` e `ip:…` valem como estão; um nome bloqueia as contas registradas com ele.
pub fn ban(db: &Connection, target: &str) -> Result<Vec<String>> {
    let targets = if target.starts_with("ip:") || target.starts_with("conta:") {
        vec![target.to_owned()]
    } else {
        let mut q = db.prepare(
            "SELECT DISTINCT account FROM abuse WHERE name=?1 COLLATE NOCASE AND account<>''",
        )?;
        q.query_map([target], |r| r.get::<_, String>(0))?
            .flatten()
            .map(|a| format!("conta:{a}"))
            .collect()
    };
    for t in &targets {
        db.execute("INSERT OR REPLACE INTO bans VALUES(?1,unixepoch())", [t])?;
    }
    Ok(targets)
}

pub fn unban(db: &Connection, target: &str) -> Result<usize> {
    db.execute("DELETE FROM bans WHERE target=?1", [target])
}

/// Comandos do dono, rodados na própria máquina do servidor; não passam pela rede.
pub fn owner_command(db: &Connection, args: &[String]) -> bool {
    let target = args.get(1).map(String::as_str).unwrap_or("");
    match args.first().map(String::as_str) {
        Some("--abusos") => {
            init(db).expect("Banco indisponível");
            let mut q = db
                .prepare("SELECT datetime(at,'unixepoch'),kind,name,account,ip,detail FROM abuse ORDER BY id DESC LIMIT 200")
                .unwrap();
            let mut rows = q.query([]).unwrap();
            while let Ok(Some(r)) = rows.next() {
                let cell = |i| r.get::<_, String>(i).unwrap_or_default();
                println!(
                    "{}  {}  nome={}  conta:{}  ip:{}  {}",
                    cell(0),
                    cell(1),
                    cell(2),
                    cell(3),
                    cell(4),
                    cell(5)
                );
            }
            println!("Bloqueados: {:?}", bans(db));
        }
        Some("--banir") if !target.is_empty() => {
            init(db).expect("Banco indisponível");
            let done = ban(db, target).expect("Não foi possível bloquear");
            println!("Bloqueados agora: {done:?} (vale em até 10 segundos)");
        }
        Some("--desbanir") if !target.is_empty() => {
            init(db).expect("Banco indisponível");
            println!(
                "Removidos: {}",
                unban(db, target).expect("Falha ao remover")
            );
        }
        _ => return false,
    }
    true
}

/// Conta uma chamada paga no dia; `false` quando o teto acabou.
pub fn spend_ai(db: &Connection, limit: u32) -> bool {
    matches!(
        db.execute(
            "INSERT INTO ai_budget VALUES(unixepoch()/86400,1)
             ON CONFLICT(day) DO UPDATE SET calls=calls+1 WHERE calls<?1",
            [limit],
        ),
        Ok(1)
    ) && limit > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        init(&db).unwrap();
        db
    }
    fn number(body: &str) -> Option<u32> {
        body.parse().ok()
    }

    #[test]
    fn a_broken_save_comes_back_from_the_last_good_copy() {
        let db = memory();
        assert_eq!(read(&db, number), None);
        let mut copied = None;
        write(&db, "1", &mut copied).unwrap();
        copied = None;
        write(&db, "2", &mut copied).unwrap();
        write(&db, "3", &mut copied).unwrap(); // dentro do intervalo: sem cópia
        db.execute("UPDATE saves SET body='{quebrado'", []).unwrap();
        assert_eq!(read(&db, number), Some(2));
        let kept: String = db
            .query_row("SELECT body FROM corrupted", [], |r| r.get(0))
            .unwrap();
        assert_eq!(kept, "{quebrado");
    }

    #[test]
    fn only_a_few_copies_are_kept() {
        let db = memory();
        for n in 0..20 {
            backup(&db, &n.to_string()).unwrap();
            backup(&db, &n.to_string()).unwrap();
        }
        let n: i64 = db
            .query_row("SELECT COUNT(*) FROM backups", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, KEEP);
    }

    #[test]
    #[should_panic(expected = "Save inválido")]
    fn a_broken_save_without_copies_is_never_overwritten() {
        let db = memory();
        db.execute("INSERT INTO saves VALUES(1,'x')", []).unwrap();
        read(&db, number);
    }

    #[test]
    fn the_owner_sees_and_bans_by_name_account_or_address() {
        let db = memory();
        log(&db, "abc123", "203.0.113.9", "Zeca", "criou", "");
        assert_eq!(ban(&db, "zeca").unwrap(), ["conta:abc123"]);
        ban(&db, "ip:203.0.113.9").unwrap();
        assert_eq!(bans(&db).len(), 2);
        assert_eq!(unban(&db, "conta:abc123").unwrap(), 1);
        assert_eq!(bans(&db), ["ip:203.0.113.9"]);
    }

    #[test]
    fn paid_calls_stop_at_the_daily_ceiling() {
        let db = memory();
        assert!(spend_ai(&db, 2) && spend_ai(&db, 2));
        assert!(!spend_ai(&db, 2));
        assert!(!spend_ai(&memory(), 0));
    }
}
