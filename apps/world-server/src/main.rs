mod advisor;
mod sim;
use bevy_ecs::prelude::*;
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::json;
use sim::*;
use std::{
    collections::BTreeMap,
    net::{TcpListener, TcpStream},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Request {
    Hello {
        key: String,
        demo: bool,
    },
    Create {
        name: String,
        profile: usize,
        #[serde(default)]
        identity: life::Identity,
        look: usize,
        #[serde(default)]
        traits: [u8; 6],
        #[serde(default)]
        model: String,
        #[serde(default)]
        prompt: String,
    },
    Connect {
        token: String,
    },
    Personality {
        prompt: String,
    },
    Model {
        model: String,
    },
    Talk {
        text: String,
    },
    Poll {},
}
type Session = (String, bool);
type Job = (Session, Request, mpsc::SyncSender<String>);
fn serve(stream: TcpStream, tx: mpsc::SyncSender<Job>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let mut cfg = tungstenite::protocol::WebSocketConfig::default();
    cfg.max_message_size = Some(16384);
    cfg.max_frame_size = Some(16384);
    let Ok(mut ws) = tungstenite::accept_with_config(stream, Some(cfg)) else {
        return;
    };
    let mut session = None;
    while let Ok(msg) = ws.read() {
        let Ok(raw) = msg.to_text() else { break };
        let Ok(req) = serde_json::from_str::<Request>(raw) else {
            break;
        };
        if let Request::Hello { key, demo } = &req {
            if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
                break;
            }
            session = Some((key.clone(), *demo));
        }
        let Some(id) = session.clone() else { break };
        let (out, rx) = mpsc::sync_channel(1);
        if tx.send((id, req, out)).is_err() {
            break;
        }
        let Ok(answer) = rx.recv() else { break };
        if ws.send(tungstenite::Message::text(answer)).is_err() {
            break;
        }
    }
}
#[derive(serde::Serialize, Deserialize)]
struct Save {
    worlds: [Land; 2],
    accounts: BTreeMap<String, usize>,
}
impl Save {
    fn load(db: &Connection) -> Self {
        db.execute_batch("CREATE TABLE IF NOT EXISTS saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL); PRAGMA user_version=1;").unwrap();
        let row: Option<String> = db
            .query_row("SELECT body FROM saves WHERE id=1", [], |r| r.get(0))
            .optional()
            .unwrap();
        row.map(|s| serde_json::from_str(&s).expect("Save inválido"))
            .unwrap_or_else(|| Save {
                worlds: [Land::new(518, false), Land::new(519, true)],
                accounts: BTreeMap::new(),
            })
    }
}
fn reply(
    w: &mut Land,
    accounts: &mut BTreeMap<String, usize>,
    (key, demo): Session,
    req: Request,
) -> String {
    let mut me = if demo {
        Some(0)
    } else {
        accounts.get(&key).copied()
    };
    let mut error = "";
    match req {
        Request::Create {
            name,
            profile,
            identity,
            look,
            traits,
            model,
            prompt,
        } => {
            let name = name.trim();
            if !identity.valid() {
                error = "Ajuste os atributos ao limite de 30 pontos."
            } else if prompt.chars().count() > 1500 {
                error = "Limite de 1500 caracteres."
            } else if demo || me.is_some_and(|i| w.people[i].hp > 0) {
                error = "Já existe uma vida ativa."
            } else if profile > 2
                || look > 3
                || traits.iter().any(|&v| v > 3)
                || !(2..=18).contains(&name.chars().count())
                || !name.chars().all(|c| c.is_alphabetic() || c == ' ')
            {
                error = "Use de 2 a 18 letras."
            } else if w.people.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
                error = "Escolha outro nome."
            } else {
                me = Some(w.people.len());
                accounts.insert(key, w.people.len());
                w.add(name, profile, look);
                let a = w.people.last_mut().unwrap();
                a.traits = traits;
                a.life.identity = identity;
                a.model = model;
                a.prompt = prompt;
            }
        }
        Request::Personality { prompt } => {
            if let Some(i) = me
                && !demo
                && prompt.chars().count() <= 1500
            {
                w.people[i].prompt = prompt;
                w.people[i].until = 0;
            } else {
                error = "Personalidade inválida."
            }
        }
        Request::Model { model } => {
            if !demo && let Some(i) = me {
                w.people[i].model = model;
                w.people[i].until = 0;
            }
        }
        Request::Talk { text } => {
            if let Some(i) = me
                && !demo
                && w.people[i].hp > 0
                && (1..=220).contains(&text.trim().chars().count())
            {
                w.people[i].talk(text.trim(), w.tick)
            } else {
                error = "Conversa indisponível."
            }
        }
        _ => {}
    }
    let public: Vec<_> = w
        .people
        .iter()
        .map(|a| json!([a.pos, a.look, a.hp > 0, &a.name, &a.traits[..3]]))
        .collect();
    let mut view = json!({"v":1,"weather":life::weather(w.tick),"subjects":demo.then_some(&w.people),"error":error,"tick":w.tick,"tiles":w.tiles,"animals":w.animals,"people":public,"me":me.map(|i|&w.people[i]),"id":me,"demo":demo,"seed":w.seed});
    if let Some(l) = view
        .get_mut("me")
        .and_then(|a| a.get_mut("life"))
        .and_then(|l| l.as_object_mut())
    {
        l.remove("observed");
    }
    if let Some(me) = view.get_mut("me").and_then(|a| a.as_object_mut()) {
        me.remove("visits");
    }
    if let Some(people) = view["subjects"].as_array_mut() {
        for a in people {
            if let Some(l) = a["life"].as_object_mut() {
                l.remove("observed");
            }
            if let Some(person) = a.as_object_mut() {
                person.remove("visits");
            }
        }
    }
    view.to_string()
}
fn main() {
    if std::env::args().any(|a| a == "--bench") {
        let mut land = Land::new(519, true);
        let now = Instant::now();
        for _ in 0..2000 {
            land.step()
        }
        println!(
            "2000 ticks / 12 agentes: {:?}, abrigos: {}",
            now.elapsed(),
            land.people.iter().filter(|a| a.home.is_some()).count()
        );
        return;
    }
    let port = if std::env::var_os("NEXORIA_TEST").is_some() {
        17343
    } else {
        17342
    };
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("Porta ocupada");
    let db = match std::env::var("NEXORIA_DB") {
        Ok(path) => Connection::open(path),
        Err(_) if std::path::Path::new("save-path.local").exists() => {
            let path = std::fs::read_to_string("save-path.local")
                .expect("Configuração de salvamento indisponível");
            Connection::open_with_flags(path.trim(), rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        }
        _ => Connection::open("terra.sqlite"),
    }
    .expect("Não foi possível abrir a partida configurada");
    let Save {
        worlds,
        mut accounts,
    } = Save::load(&db);
    let mut sims = worlds.map(|land| {
        let mut world = World::new();
        world.insert_resource(land);
        let mut schedule = Schedule::default();
        schedule.add_systems(advance);
        (world, schedule)
    });
    let (tx, rx) = mpsc::sync_channel::<Job>(64);
    thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let sender = tx.clone();
            thread::spawn(move || serve(conn, sender));
        }
    });
    println!("Terra Viva • ws://127.0.0.1:{port}");
    let mut next = Instant::now();
    let mut demo_on = false;
    let mut advisor = advisor::Advisor::new();
    let mut last_client = None;
    let mut blocked = false;
    let mut retry = Instant::now();
    loop {
        let mut dirty = false;
        if !blocked && Instant::now() >= next {
            next = Instant::now() + Duration::from_millis(400);
            for (i, (world, schedule)) in sims.iter_mut().enumerate() {
                if i == 1 && !demo_on {
                    continue;
                }
                for _ in 0..if i == 1 { 2 } else { 1 } {
                    schedule.run(world)
                }
            }
            dirty = true;
        }
        if !blocked
            && last_client.is_some_and(|time: Instant| time.elapsed() < Duration::from_secs(2))
        {
            advisor.update(&mut sims[0].0.resource_mut::<Land>(), &accounts);
        }
        let mut pending = vec![];
        for (id, req, out) in rx.try_iter().take(32) {
            demo_on |= id.1;
            dirty |= matches!(
                req,
                Request::Talk { .. } | Request::Create { .. } | Request::Personality { .. }
            );
            let mut land = sims[id.1 as usize].0.resource_mut::<Land>();
            if let Request::Connect { token } = &req
                && !id.1
                && (12..=512).contains(&token.len())
                && token.is_ascii()
                && !token.chars().any(char::is_whitespace)
                && advisor.can_connect(&id.0)
            {
                advisor = advisor::Advisor::session(id.0.clone(), token.clone());
            }
            let allowed = !id.1 && advisor.allowed(&id.0);
            if allowed {
                last_client = Some(Instant::now());
            }
            let mut req = if blocked { Request::Poll {} } else { req };
            let chat = if allowed && let Request::Talk { text } = &req {
                Some(text.trim().to_owned())
            } else {
                None
            };
            let owner_index = accounts.get(&id.0).copied();
            if let Request::Model { model } | Request::Create { model, .. } = &mut req {
                if !allowed || !advisor.models.contains(model) {
                    model.clear()
                }
                dirty = true;
            }
            let mut packet: serde_json::Value =
                serde_json::from_str(&reply(&mut land, &mut accounts, id, req)).unwrap();
            if packet["error"] == ""
                && let Some(text) = chat
                && let Some(i) = owner_index
            {
                advisor.chat(&land.people[i], &text);
            }
            if allowed {
                packet["chat_pending"] = json!(advisor.pending());
                packet["models"] = json!(advisor.models);
                packet["ai_status"] = json!(advisor.status);
            }
            pending.push((out, packet, blocked));
        }
        if dirty || (blocked && Instant::now() >= retry) {
            let data = json!({"worlds":[sims[0].0.resource::<Land>(),sims[1].0.resource::<Land>()],"accounts":accounts});
            let saved = db.execute(
                "INSERT OR REPLACE INTO saves VALUES(1,?1)",
                [data.to_string()],
            );
            if let Err(e) = saved {
                if !blocked {
                    eprintln!("Simulação pausada ao salvar: {e}");
                }
                blocked = true;
                retry = Instant::now() + Duration::from_secs(3);
            } else {
                blocked = false;
            }
        }
        for (out, mut packet, was_blocked) in pending {
            if blocked || was_blocked {
                packet["error"] = json!(
                    "Simulação pausada · verifique espaço e acesso ao disco. Tentando salvar novamente."
                );
            }
            packet["paused"] = json!(blocked || was_blocked);
            let _ = out.send(packet.to_string());
        }
        thread::sleep(Duration::from_millis(12))
    }
}

#[cfg(test)]
mod tests;
