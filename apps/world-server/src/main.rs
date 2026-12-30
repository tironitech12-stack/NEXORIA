#![recursion_limit = "256"]
mod advisor;
mod delta;
mod guard;
#[cfg(test)]
mod heap;
mod moderation;
mod sim;
mod skin;
mod store;
use bevy_ecs::prelude::*;
use guard::{Guard, Limit};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sim::*;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    io::{Read, Write},
    net::{IpAddr, TcpListener, TcpStream},
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
const LOCAL_ROOM: &str = "LOCAL";
const MAX_PEOPLE: usize = 96;
/// Vidas vivas que um mesmo endereço pode ter criado; casas e escolas dividem o endereço.
const MAX_LIVES_PER_IP: usize = 6;
/// Sem pedidos por esse tempo, o vale conta como sem visitantes.
const VISITED: Duration = Duration::from_secs(300);
const TOO_MANY_LIVING: &str = "Este endereço já tem muitas vidas no vale.";
#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Request {
    Hello {
        key: String,
        demo: bool,
        #[serde(default)]
        room: String,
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
        #[serde(default)]
        sex: u8,
        #[serde(default)]
        style: skin::Style,
    },
    Appearance {
        traits: [u8; 3],
        style: skin::Style,
    },
    Sprites {
        ids: Vec<usize>,
    },
    CreateRoom {},
    Unlock {
        token: String,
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
    SelfTalk {
        text: String,
    },
    Talk {
        text: String,
        #[serde(default)]
        who: Option<usize>,
    },
    Work {
        action: String,
        #[serde(default)]
        project: String,
    },
    Walk {
        pos: usize,
    },
    Hail {
        who: usize,
    },
    Poll {
        #[serde(default)]
        have: Option<u64>,
    },
}
#[derive(Clone)]
struct Session {
    key: String,
    demo: bool,
    room: String,
}
/// Estado sem o mapa, e o mapa à parte: convertido em JSON ele pesaria megabytes por pedido.
type Answer = (serde_json::Value, delta::Tiles, delta::Common);
type Job = (Session, IpAddr, Request, mpsc::SyncSender<Answer>);
#[derive(Serialize, Deserialize)]
struct Room {
    land: Land,
    accounts: BTreeMap<String, usize>,
    #[serde(default)]
    seen: BTreeMap<String, sim::roster::Presence>,
}
struct LiveRoom {
    world: World,
    schedule: Schedule,
    accounts: BTreeMap<String, usize>,
    seen: BTreeMap<String, sim::roster::Presence>,
}
/// Um erro na simulação não derruba o servidor: a rodada se perde e o relógio segue.
fn guarded(what: &str, run: impl FnOnce()) -> bool {
    let ok = panic::catch_unwind(AssertUnwindSafe(run)).is_ok();
    if !ok {
        eprintln!("Erro em {what}: rodada descartada, o vale continua");
    }
    ok
}
fn schedule() -> Schedule {
    let mut schedule = Schedule::default();
    schedule.add_systems(advance);
    schedule
}
impl LiveRoom {
    fn tick(&mut self) -> bool {
        // Só jogador veterano e presente entra em guerra; o resto do vale não sabe quem está aqui.
        let present = sim::roster::at_play(&self.accounts, &self.seen, unix_now());
        self.world.resource_mut::<Land>().present = present;
        let ok = guarded("tick", || self.schedule.run(&mut self.world));
        if !ok {
            // O agendador pode ter parado no meio; um novo começa limpo.
            self.schedule = schedule();
        }
        ok
    }
}
/// Identifica a conta nos registros sem guardar a chave inteira, que é o segredo dela.
fn account_id(key: &str) -> &str {
    key.get(..16).unwrap_or(key)
}
/// Peneira o que outras pessoas vão ler. Devolve o campo recusado.
fn screen(req: &mut Request) -> Option<String> {
    let line = |text: &mut String| {
        *text = moderation::clean(text);
        (!moderation::acceptable(text)).then(|| text.clone())
    };
    match req {
        Request::Create { name, .. } => line(name),
        Request::Talk { text, .. } | Request::SelfTalk { text } => line(text),
        Request::Work { project, .. } => line(project),
        _ => None,
    }
}
/// Silêncio máximo de quem já entrou; o cliente consulta ao menos uma vez por segundo.
const IDLE: Duration = Duration::from_secs(45);
const TOO_FAST: &str = "Muitos pedidos seguidos. Espere um instante e tente de novo.";
const TOO_MANY_LIVES: &str = "Muitas vidas criadas deste endereço. Tente de novo mais tarde.";
/// Silêncio máximo de quem ainda não tem personagem.
const LOBBY: Duration = Duration::from_secs(15);
fn serve(stream: TcpStream, tx: mpsc::SyncSender<Job>, guard: &Guard, ip: IpAddr, seat: &guard::Permit) {
    // Aperto de mão e Hello têm prazo curto: conexão muda não ocupa vaga.
    let stream = guard::Timed::new(stream, Duration::from_secs(10));
    let mut cfg = tungstenite::protocol::WebSocketConfig::default();
    cfg.max_message_size = Some(16384);
    cfg.max_frame_size = Some(16384);
    // Cada conexão guarda os seus depósitos de leitura e escrita enquanto viver.
    cfg.read_buffer_size = 16384;
    cfg.write_buffer_size = 0;
    let Ok(mut ws) = tungstenite::accept_with_config(stream, Some(cfg)) else {
        return;
    };
    // A carência para falar conta do aperto de mão feito, não da chegada.
    seat.waiting();
    let mut session: Option<Session> = None;
    let mut settled = false;
    let mut link = delta::Link::new();
    let mut pace = guard::Bucket::new(guard::CONNECTION, Instant::now());
    loop {
        let msg = match ws.read() {
            Ok(msg) => msg,
            Err(tungstenite::Error::Capacity(_)) => {
                guard.strike(ip);
                break;
            }
            Err(_) => break,
        };
        if msg.is_close() {
            continue;
        }
        if !guard.trusted(ip)
            && (!pace.take(guard::CONNECTION, Instant::now()) || !guard.allow(ip, Limit::Messages))
        {
            guard.strike(ip);
            break;
        }
        if msg.is_ping() || msg.is_pong() {
            continue;
        }
        let Some(mut req) = msg
            .to_text()
            .ok()
            .and_then(|raw| serde_json::from_str::<Request>(raw).ok())
        else {
            guard.strike(ip);
            break;
        };
        if let Request::Hello { key, demo, room } = &req {
            // Uma conexão é de uma pessoa só: trocar de chave nela é abuso.
            if key.len() != 64
                || !key.bytes().all(|b| b.is_ascii_hexdigit())
                || session.as_ref().is_some_and(|s| s.key != *key)
            {
                guard.strike(ip);
                break;
            }
            let _ = room;
            session = Some(Session {
                key: key.clone(),
                demo: *demo,
                room: LOCAL_ROOM.into(),
            });
        }
        let Some(id) = session.clone() else {
            guard.strike(ip);
            break;
        };
        seat.heard();
        let demo = id.demo;
        let limit = match &req {
            Request::Hello { .. } | Request::Poll { .. } | Request::Sprites { .. } => None,
            Request::Connect { .. } | Request::Unlock { .. } => Some(Limit::Auth),
            Request::Talk { .. } | Request::SelfTalk { .. } => Some(Limit::Chat),
            Request::Create { .. } => Some(Limit::Create),
            _ => Some(Limit::Actions),
        };
        let mut refused = None;
        if let Some(limit) = limit
            && (!guard.allow(ip, Limit::Actions) || !guard.allow(ip, limit))
        {
            if limit == Limit::Auth {
                guard.strike(ip);
            }
            refused = Some(if limit == Limit::Create {
                TOO_MANY_LIVES
            } else {
                TOO_FAST
            });
            req = Request::Poll { have: None };
        }
        let creating = matches!(req, Request::Create { .. });
        let have = match &req {
            Request::Poll { have } => *have,
            _ => None,
        };
        // Um Poll sem revisão é de cliente antigo: não vale guardar o estado para ele.
        let keep = have.is_some() || !matches!(req, Request::Poll { .. });
        let (out, rx) = mpsc::sync_channel(1);
        if tx.send((id, ip, req, out)).is_err() {
            break;
        }
        let Ok((mut answer, tiles, common)) = rx.recv() else {
            break;
        };
        if creating && answer["error"] != "" {
            guard.refund(ip, Limit::Create);
        }
        if let Some(why) = refused {
            answer["error"] = json!(why);
        }
        if !settled && !demo && !answer["id"].is_null() {
            settled = true;
            seat.settle();
        }
        let text = link.pack(have, keep, answer, Some(tiles), Some(common));
        // Estado completo custa banda: quem pede sem parar passa a receber mais devagar.
        if text.len() > 200_000 {
            thread::sleep(guard.delay(ip, Limit::Heavy));
        }
        ws.get_mut().deadline = Instant::now() + IDLE;
        if send_in_parts(&mut ws, text).is_err() {
            break;
        }
        if !settled {
            ws.get_mut().deadline = Instant::now() + LOBBY;
        }
        seat.waiting();
    }
}
/// Manda o texto em fatias. Inteiro, o mapa deixava quase um megabyte reservado em
/// cada conexão; quem recebe junta as fatias na mesma mensagem.
fn send_in_parts<S: Read + Write>(
    ws: &mut tungstenite::WebSocket<S>,
    text: String,
) -> tungstenite::Result<()> {
    use tungstenite::protocol::frame::{
        Frame,
        coding::{Data, OpCode},
    };
    const PART: usize = 32 * 1024;
    let data = tungstenite::Bytes::from(text);
    let mut at = 0;
    loop {
        let end = data.len().min(at + PART);
        let kind = if at == 0 { Data::Text } else { Data::Continue };
        let part = Frame::message(data.slice(at..end), OpCode::Data(kind), end == data.len());
        ws.write(tungstenite::Message::Frame(part))?;
        at = end;
        if at == data.len() {
            return ws.flush();
        }
    }
}
#[derive(Serialize, Deserialize, Default)]
struct Save {
    #[serde(default)]
    worlds: Vec<Land>,
    #[serde(default)]
    accounts: BTreeMap<String, usize>,
    #[serde(default)]
    rooms: BTreeMap<String, Room>,
    #[serde(default)]
    demo: Option<Land>,
}
fn open_db() -> Connection {
    match std::env::var("NEXORIA_DB") {
        Ok(path) => Connection::open(path),
        Err(_) if Path::new("save-path.local").exists() => {
            let path = fs::read_to_string("save-path.local")
                .expect("Configuração de salvamento indisponível");
            Connection::open_with_flags(path.trim(), rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        }
        _ => Connection::open("terra.sqlite"),
    }
    .expect("Não foi possível abrir a partida configurada")
}
type Saved = mpsc::Receiver<(rusqlite::Result<()>, String)>;
/// Grava em outra thread: escrever o mundo no disco leva de dezenas a centenas de
/// milissegundos, e nesse tempo o laço do jogo não respondia ninguém.
fn save_writer(db: Connection) -> (mpsc::Sender<String>, Saved) {
    let (send, bodies) = mpsc::channel::<String>();
    let (done, results) = mpsc::channel();
    thread::spawn(move || {
        let mut copied = None;
        while let Ok(body) = bodies.recv() {
            let saved = store::write(&db, &body, &mut copied);
            if done.send((saved, body)).is_err() {
                break;
            }
        }
    });
    (send, results)
}
/// Só existe um texto da partida, que vai à gravação e volta. Com o disco ou o
/// processador lentos, uma fila de cópias de megabytes estourava a memória.
struct Saver {
    send: mpsc::Sender<String>,
    results: Saved,
    /// `None` enquanto a gravação está em andamento.
    spare: Option<String>,
}
impl Saver {
    fn new((send, results): (mpsc::Sender<String>, Saved)) -> Self {
        Self {
            send,
            results,
            spare: Some(String::new()),
        }
    }
    /// A resposta da gravação que terminou desde a última olhada.
    fn finished(&mut self) -> Option<rusqlite::Result<()>> {
        let (saved, body) = self.results.try_recv().ok()?;
        self.spare = Some(body);
        Some(saved)
    }
    /// Espera a gravação em andamento; usado só na hora de encerrar.
    fn wait(&mut self) -> Option<rusqlite::Result<()>> {
        let (saved, body) = self.results.recv().ok()?;
        self.spare = Some(body);
        Some(saved)
    }
    fn free(&self) -> bool {
        self.spare.is_some()
    }
    /// Chamar só com `free()`. `false` quando a thread de gravação morreu.
    fn save(&mut self, data: &impl Serialize) -> bool {
        let mut body = self.spare.take().unwrap_or_default().into_bytes();
        body.clear();
        serde_json::to_writer(&mut body, data).expect("serialize world");
        let body = String::from_utf8(body).expect("JSON é UTF-8");
        self.send.send(body).is_ok()
    }
}
/// O mundo inteiro é regravado de cada vez, e a cada ciclo de 400 ms isso gastava o
/// processador da máquina compartilhada (6% de um núcleo). O que o jogador fez é gravado
/// em seguida; o que o vale fez sozinho espera, e no pior caso se perde numa queda.
const SAVE_ACTION: Duration = Duration::from_secs(2);
const SAVE_WORLD: Duration = Duration::from_secs(15);
/// `since`: tempo desde a última gravação; `None` se ainda não houve nenhuma.
fn save_due(since: Option<Duration>, unsaved: bool, changed: bool) -> bool {
    let waited = since.unwrap_or(Duration::MAX);
    changed && waited >= SAVE_ACTION || (unsaved || changed) && waited >= SAVE_WORLD
}
/// A hospedagem avisa antes de desligar: dá tempo de gravar o que falta.
static STOP: AtomicBool = AtomicBool::new(false);
fn listen_stop() {
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn signal(number: i32, handler: extern "C" fn(i32)) -> usize;
        }
        extern "C" fn stop(_: i32) {
            STOP.store(true, Ordering::SeqCst);
        }
        // SIGINT (o padrão do Fly) e SIGTERM.
        unsafe {
            signal(2, stop);
            signal(15, stop);
        }
    }
}
/// Quanto o laço demorou no último minuto, para enxergar pelos registros da hospedagem.
#[derive(Default)]
struct Meter([(u32, Duration, Duration); 5]);
const TICK: usize = 0;
const BUILD: usize = 1;
const WRITE: usize = 2;
const REQUEST: usize = 3;
const LAP: usize = 4;
impl Meter {
    fn add(&mut self, what: usize, took: Duration) {
        let (count, total, worst) = &mut self.0[what];
        *count += 1;
        *total += took;
        *worst = (*worst).max(took);
    }
    /// Vezes, média e pior de cada parte; zera para o minuto seguinte.
    fn report(&mut self) -> String {
        let parts: Vec<_> = ["tick", "montar gravação", "gravar", "pedido", "volta"]
            .iter()
            .zip(std::mem::take(&mut self.0))
            .map(|(name, (count, total, worst))| {
                let mean = total.as_secs_f64() * 1000. / f64::from(count.max(1));
                format!("{name} {count}x {mean:.1}/{:.0} ms", worst.as_secs_f64() * 1000.)
            })
            .collect();
        format!("laço (vezes, média/pior): {}", parts.join(" · "))
    }
}
/// A glibc guarda para si o que as threads liberam, e cada conexão é uma thread:
/// na máquina de 256 MB o servidor crescia até ser morto.
fn lean_heap() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn mallopt(param: i32, value: i32) -> i32;
        }
        // M_ARENA_MAX, M_MMAP_THRESHOLD e M_TRIM_THRESHOLD: poucos depósitos, e bloco
        // grande volta ao sistema assim que é liberado.
        unsafe {
            mallopt(-8, 2);
            mallopt(-3, 128 * 1024);
            mallopt(-1, 128 * 1024);
        }
    }
}
impl Save {
    fn load(db: &Connection) -> Self {
        // Um JSON que abre mas quebra a reconstrução do mundo também conta como inválido.
        let parse = |body: &str| {
            panic::catch_unwind(|| {
                let mut save: Save = serde_json::from_str(body).ok()?;
                save.migrate();
                Some(save)
            })
            .ok()
            .flatten()
        };
        store::read(db, parse).unwrap_or_else(|| {
            let mut save = Save::default();
            save.migrate();
            save
        })
    }
    fn migrate(&mut self) {
        if self.rooms.is_empty() {
            let mut worlds = std::mem::take(&mut self.worlds);
            let land = if worlds.is_empty() {
                Land::new(518, false)
            } else {
                worlds.remove(0)
            };
            if self.demo.is_none() {
                self.demo = Some(if worlds.is_empty() {
                    Land::new(519, true)
                } else {
                    worlds.remove(0)
                });
            }
            self.rooms.insert(
                LOCAL_ROOM.into(),
                Room {
                    land,
                    accounts: std::mem::take(&mut self.accounts),
                    seen: BTreeMap::new(),
                },
            );
        }
        if self.demo.is_none() {
            self.demo = Some(Land::new(519, true));
        }
        self.rooms.entry(LOCAL_ROOM.into()).or_insert_with(|| Room {
            land: Land::new(518, false),
            accounts: BTreeMap::new(),
            seen: BTreeMap::new(),
        });
        self.merge_rooms();
        self.worlds.clear();
        self.accounts.clear();
        for room in self.rooms.values_mut() {
            room.land.restore();
        }
        if let Some(demo) = &mut self.demo {
            demo.restore();
        }
    }
    fn merge_rooms(&mut self) {
        let extras: Vec<_> = self
            .rooms
            .keys()
            .filter(|code| code.as_str() != LOCAL_ROOM)
            .cloned()
            .collect();
        for code in extras {
            let Some(room) = self.rooms.remove(&code) else {
                continue;
            };
            let local = self.rooms.get_mut(LOCAL_ROOM).unwrap();
            for (key, idx) in room.accounts {
                if local.accounts.contains_key(&key) || idx >= room.land.people.len() {
                    continue;
                }
                if local.land.full() {
                    break;
                }
                let person = room.land.people[idx].clone();
                if local
                    .land
                    .people
                    .iter()
                    .any(|a| a.name.eq_ignore_ascii_case(&person.name))
                {
                    continue;
                }
                local.accounts.insert(key, local.land.people.len());
                local.land.people.push(person);
            }
        }
    }
}
fn unix_now() -> u64 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_secs())
}
fn live_room(room: Room) -> LiveRoom {
    let mut world = World::new();
    world.insert_resource(room.land);
    let mut seen = room.seen;
    sim::roster::adopt(&mut seen, &room.accounts, unix_now());
    LiveRoom {
        world,
        schedule: schedule(),
        accounts: room.accounts,
        seen,
    }
}
/// Como o cliente recebe, com o mapa dentro.
#[cfg(test)]
fn reply(
    w: &mut Land,
    accounts: &mut BTreeMap<String, usize>,
    session: Session,
    req: Request,
    room: &str,
) -> String {
    let mut view = reply_view(w, accounts, session, req, room);
    if let (Some(all), serde_json::Value::Object(common)) = (view.as_object_mut(), world_view(w)) {
        all.extend(common);
    }
    view["tiles"] = json!(w.tiles);
    view.to_string()
}
/// O que todos veem igual: obras, construções, muros e a civilização.
fn world_view(w: &mut Land) -> serde_json::Value {
    w.sync_buildings();
    let creations: Vec<_> = w
        .people
        .iter()
        .flat_map(|a| a.business.creations.iter())
        .collect();
    // Obras por peças, prontas ou em andamento.
    let structures: Vec<_> = w
        .people
        .iter()
        .flat_map(|a| {
            a.business
                .creations
                .iter()
                .map(|c| (c.pos, &c.design))
                .chain(a.business.idea.iter().filter_map(|d| Some((d.origin?, d))))
                .filter(|(_, d)| !d.pieces.is_empty() && d.built > 0)
                .map(|(pos, d)| json!({"pos":pos,"name":d.name,"material":d.material,"built":d.built,"pieces":d.pieces,"holes":d.holes}))
        })
        .collect();
    json!({"civilization":w.civilization(),"creations":creations,"structures":structures,"walled":w.walled_view(),"buildings":w.buildings})
}
/// `world_view` montado no máximo uma vez por ciclo ou ação.
#[derive(Default)]
struct Shared {
    at: Option<usize>,
    parts: delta::Common,
}
impl Shared {
    fn get(&mut self, w: &mut Land) -> delta::Common {
        if self.at != Some(w.tick) {
            let parts = world_view(w);
            // Igual ao anterior: fica o mesmo bloco, e as conexões nem comparam.
            if *self.parts != parts {
                self.parts = parts.into();
            }
            self.at = Some(w.tick);
        }
        self.parts.clone()
    }
    /// Alguém fez alguma coisa: o próximo pedido monta de novo.
    fn stale(&mut self) {
        self.at = None;
    }
}
/// Aplica o pedido e monta o estado visto por quem pediu, sem o mapa.
fn reply_view(
    w: &mut Land,
    accounts: &mut BTreeMap<String, usize>,
    session: Session,
    req: Request,
    room: &str,
) -> serde_json::Value {
    let Session { key, demo, .. } = session;
    if !demo {
        w.prepare_play(accounts);
    }
    let mut me = if demo {
        Some(0)
    } else {
        accounts.get(&key).copied()
    };
    let mut error = "";
    let mut sprites = None;
    match req {
        Request::Create {
            name,
            profile,
            identity,
            look,
            traits,
            model,
            prompt,
            sex,
            style,
        } => {
            let name = name.trim();
            if !identity.valid() {
                error = "Ajuste os atributos ao limite de 30 pontos."
            } else if prompt.chars().count() > 1500 {
                error = "Limite de 1500 caracteres."
            } else if let Err(e) = style.check() {
                error = e
            } else if demo || me.is_some_and(|i| w.people[i].hp > 0) {
                error = "Já existe uma vida ativa."
            } else if w.full() {
                error = "O vale já está cheio."
            } else if profile > 2
                || look > 3
                || sex > 1
                || traits.iter().any(|&v| v > 3)
                || !(2..=18).contains(&name.chars().count())
                || !name.chars().all(|c| c.is_alphabetic() || c == ' ')
            {
                error = "Use de 2 a 18 letras."
            } else if w.people.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
                error = "Escolha outro nome."
            } else {
                let born = w.add(name, profile, look);
                me = Some(born);
                accounts.insert(key, born);
                let a = &mut w.people[born];
                a.traits = traits;
                a.life.identity = identity;
                a.model = model;
                a.prompt = prompt;
                a.sex = sex.max(style.gender);
                a.player = true;
                a.style = style;
            }
        }
        Request::Appearance { traits, style } => {
            if let Some(i) = me
                && !demo
                && traits.iter().all(|&v| v <= 3)
            {
                // O sexo vem do nascimento e a família depende dele; aqui só muda o visual.
                match w.people[i].style.replace(style) {
                    Ok(()) => w.people[i].traits[..3].copy_from_slice(&traits),
                    Err(e) => error = e,
                }
            } else {
                error = "Aparência inválida."
            }
        }
        Request::Sprites { ids } => {
            let found: BTreeMap<_, _> = ids
                .iter()
                .take(MAX_PEOPLE)
                .filter_map(|&i| w.people.get(i).map(|a| (i, &a.style.sprite)))
                .collect();
            sprites = Some(json!(found));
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
        Request::SelfTalk { text } => {
            if let Some(i) = me.filter(|&i| !demo && w.people[i].hp > 0)
                && (1..=220).contains(&text.trim().chars().count())
            {
                w.player_advice(i, text.trim());
            } else {
                error = "Conversa indisponível.";
            }
        }
        Request::Talk { text, who } => {
            if let Some(i) = me
                && !demo
                && w.people[i].hp > 0
                && (1..=220).contains(&text.trim().chars().count())
            {
                let spoken = if let Some(who) = who {
                    w.speak_to(i, text.trim(), Some(who))
                } else {
                    w.speak(i, text.trim())
                };
                if let Err(msg) = spoken {
                    error = msg;
                }
            } else {
                error = "Conversa indisponível."
            }
        }
        Request::Work { action, project } => {
            if let Some(i) = me.filter(|_| !demo) {
                let t = w.tick;
                let result = if action == "ensaio" {
                    w.people[i].experiment(t, &w.tiles, &project)
                } else {
                    w.people[i].order(&action, &project, t)
                };
                if let Err(msg) = result {
                    error = msg;
                }
            } else {
                error = "Entre com seu personagem.";
            }
        }
        Request::Walk { pos } => {
            if let Some(i) = me
                && !demo
                && let Err(msg) = w.walk_to(i, pos)
            {
                error = msg;
            } else if me.is_none() || demo {
                error = "Caminhada indisponível.";
            }
        }
        Request::Hail { who } => {
            if let Some(i) = me
                && !demo
                && let Err(msg) = w.hail(i, who)
            {
                error = msg;
            } else if me.is_none() || demo {
                error = "Chamado indisponível.";
            }
        }
        Request::CreateRoom {} => {
            error = "Todos jogam no mesmo vale. Entre no setor onde seus amigos estão."
        }
        _ => {}
    }
    let public: Vec<_> = w
        .people
        .iter()
        .map(|a| {
            let (t, s) = (&a.traits, &a.style);
            let looks = json!([t[0], t[1], t[2], a.sex, s.wear[0], s.wear[1], s.revision(),]);
            json!([a.pos, a.look, a.hp > 0, &a.name, looks, a.sex, a.player])
        })
        .collect();
    // O que outro jogador escreveu sobre o próprio personagem não sai para os demais.
    let mut folk = w.folk();
    // Um acordo com outro jogador também é segredo dele, mesmo visto no parceiro.
    let hidden: Vec<&str> = w
        .people
        .iter()
        .enumerate()
        .filter(|(i, a)| a.player && Some(*i) != me)
        .map(|(_, a)| a.name.as_str())
        .collect();
    for (i, (entry, a)) in folk.iter_mut().zip(&w.people).enumerate() {
        let mine = me == Some(i);
        // Uma lista só: o que é privado no dono também é no parceiro dele.
        let shared = a
            .life
            .pact
            .as_ref()
            .is_some_and(|p| hidden.contains(&p.with.as_str()));
        if !mine && (a.player || shared) {
            for private in [
                "strategy",
                "short_plan",
                "ambition",
                "cause",
                "focus",
                "pact",
                "ally",
                "dialogue",
            ] {
                entry[private] = serde_json::json!("");
            }
            entry["role"] = serde_json::Value::Null;
        }
        // Só quem estava perto na hora sabe o que foi dito.
        if !mine && !me.is_some_and(|m| a.life.heard.contains(&m)) {
            entry["dialogue"] = serde_json::json!("");
        }
    }
    let audible = me
        .map(|i| {
            (0..w.people.len())
                .filter(|&j| w.can_hear(i, j))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    // O registro de visitas é enorme e não vai ao cliente: nem chega a ser convertido.
    let mine = me.map(|i| {
        let visits = std::mem::take(&mut w.people[i].visits);
        let mine = json!(&w.people[i]);
        w.people[i].visits = visits;
        mine
    });
    let mut view = json!({"audible":audible,"v":1,"weather":life::weather(w.tick),"subjects":demo.then_some(&w.people),"error":error,"tick":w.tick,"depth":me.and_then(|i|w.depth.get(&w.people[i].pos)).copied().unwrap_or(0),"animals":w.animals,"animal_kinds":w.animal_kinds,"people":public,"plots":w.plots_view(me),"folk":folk,"me":mine,"id":me,"demo":demo,"seed":w.seed,"room":room,"sector":me.map(|i| atlas::pos_name(w.people[i].pos))});
    if let Some(l) = view
        .get_mut("me")
        .and_then(|a| a.get_mut("life"))
        .and_then(|l| l.as_object_mut())
    {
        l.remove("observed");
        l.remove("archive");
        // Nem a própria vítima recebe um nome que o vale ainda não descobriu.
        if let Some(shade) = l.get_mut("shade").and_then(|s| s.as_object_mut())
            && shade.get("exposed") != Some(&json!(true))
        {
            shade.remove("slain_by");
        }
    }
    if let Some(me) = view.get_mut("me").and_then(|a| a.as_object_mut()) {
        me.remove("visits");
        me.remove("cell_at");
        me.remove("style");
    }
    if let Some(people) = view["subjects"].as_array_mut() {
        for a in people {
            if let Some(l) = a["life"].as_object_mut() {
                l.remove("observed");
            }
            if let Some(person) = a.as_object_mut() {
                person.remove("visits");
                person.remove("cell_at");
                person.remove("style");
            }
        }
    }
    if let Some(sprites) = sprites {
        view["sprites"] = sprites;
    }
    view
}
fn env_flag(name: &str) -> bool {
    std::env::var(name)
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"))
}
fn bind_addr() -> (String, u16) {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| {
            if std::env::var_os("NEXORIA_TEST").is_some() {
                17343
            } else {
                17342
            }
        });
    let host = std::env::var("NEXORIA_BIND").unwrap_or_else(|_| {
        if env_flag("NEXORIA_PUBLIC") || std::env::var_os("PORT").is_some() {
            "0.0.0.0".into()
        } else {
            "127.0.0.1".into()
        }
    });
    (host, port)
}
fn web_root() -> Option<PathBuf> {
    let path = std::env::var("NEXORIA_WEB")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let local = PathBuf::from("web");
            local.is_dir().then_some(local)
        })?;
    path.is_dir().then_some(path)
}
fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|v| v.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "pck" => "application/octet-stream",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        "css" => "text/css; charset=utf-8",
        "ico" => "image/x-icon",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}
fn safe_file(root: &Path, url_path: &str) -> Option<PathBuf> {
    let trimmed = url_path.split('?').next().unwrap_or("/");
    let relative = if trimmed == "/" {
        "index.html"
    } else {
        trimmed.trim_start_matches('/')
    };
    if !(relative == "config.js" || relative.starts_with("index."))
        || relative.contains("..")
        || !relative
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
    {
        return None;
    }
    let path = root.join(relative);
    path.is_file().then_some(path)
}
const SECURITY: &str = "X-Content-Type-Options: nosniff\r\nX-Frame-Options: SAMEORIGIN\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: frame-ancestors 'self'; object-src 'none'; base-uri 'self'\r\nPermissions-Policy: camera=(), microphone=(), geolocation=()\r\n";
fn write_http(stream: &mut impl Write, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n{SECURITY}Cache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}
fn http_header<'a>(request: &'a str, name: &str) -> &'a str {
    request
        .lines()
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map_or("", |(_, value)| value.trim())
}
// Marca do conteúdo: quem já baixou recebe só um 304. Fica guardada até o arquivo mudar.
fn file_tag(path: &Path, meta: &fs::Metadata) -> String {
    type Tags = HashMap<PathBuf, (u64, Option<std::time::SystemTime>, String)>;
    static TAGS: std::sync::LazyLock<Mutex<Tags>> = std::sync::LazyLock::new(Default::default);
    let stamp = (meta.len(), meta.modified().ok());
    if let Some((len, at, tag)) = TAGS.lock().unwrap().get(path)
        && (*len, *at) == stamp
    {
        return tag.clone();
    }
    let mut hash = std::hash::DefaultHasher::new();
    // Em pedaços: o wasm tem dezenas de megabytes e vários visitantes pedem juntos.
    if let Ok(mut file) = fs::File::open(path) {
        let mut part = [0; 16384];
        while let Ok(n @ 1..) = file.read(&mut part) {
            std::hash::Hasher::write(&mut hash, &part[..n]);
        }
    }
    let tag = format!("{:016x}", std::hash::Hasher::finish(&hash));
    TAGS.lock()
        .unwrap()
        .insert(path.to_path_buf(), (stamp.0, stamp.1, tag.clone()));
    tag
}
fn serve_http(stream: TcpStream, web: Option<&Path>, public: bool) {
    let mut stream = guard::Timed::new(stream, Duration::from_secs(5));
    let mut buf = vec![0; 16384];
    let Ok(n) = stream.read(&mut buf) else { return };
    let request = String::from_utf8_lossy(&buf[..n]);
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        write_http(&mut stream, "405 Method Not Allowed", "text/plain", b"GET");
        return;
    }
    // Um download lento tem prazo; depois disso a vaga volta.
    stream.deadline = Instant::now() + Duration::from_secs(600);
    if path == "/regras" {
        let text = include_str!("../../../docs/REGRAS.md");
        write_http(
            &mut stream,
            "200 OK",
            "text/plain; charset=utf-8",
            text.as_bytes(),
        );
        return;
    }
    if path == "/health" {
        write_http(&mut stream, "200 OK", "text/plain", b"ok");
        return;
    }
    let Some(root) = web else {
        write_http(
            &mut stream,
            "200 OK",
            "text/plain; charset=utf-8",
            "NEXORIA · servidor do mundo ativo. Exporte o cliente web para jogar no navegador."
                .as_bytes(),
        );
        return;
    };
    let Some(file) = safe_file(root, path) else {
        write_http(&mut stream, "404 Not Found", "text/plain", b"missing");
        return;
    };
    let Ok(mut input) = fs::File::open(&file) else {
        write_http(&mut stream, "404 Not Found", "text/plain", b"missing");
        return;
    };
    let Ok(meta) = input.metadata() else { return };
    // A imagem de produção traz `arquivo.br` e `arquivo.gz` ao lado do original.
    let accepted = http_header(&request, "accept-encoding").to_ascii_lowercase();
    let packed = [("br", "br"), ("gzip", "gz")]
        .into_iter()
        .filter(|(coding, _)| accepted.split(',').any(|v| v.trim() == *coding))
        .find_map(|(coding, ext)| {
            let mut name = file.clone().into_os_string();
            name.push(format!(".{ext}"));
            let packed = fs::File::open(name).ok()?;
            Some((coding, packed.metadata().ok()?, packed))
        });
    let mut tag = file_tag(&file, &meta);
    let (mut extra, meta) = match packed {
        Some((coding, size, packed)) => {
            input = packed;
            tag = format!("{tag}-{coding}");
            (format!("Content-Encoding: {coding}\r\n"), size)
        }
        None => (String::new(), meta),
    };
    if public {
        extra += "Strict-Transport-Security: max-age=31536000\r\n";
    }
    extra += &format!("Vary: Accept-Encoding\r\nETag: \"{tag}\"\r\n");
    if http_header(&request, "if-none-match").contains(&format!("\"{tag}\"")) {
        let header = format!(
            "HTTP/1.1 304 Not Modified\r\nCache-Control: no-cache\r\n{SECURITY}{extra}Connection: close\r\n\r\n"
        );
        let _ = stream.write_all(header.as_bytes());
        return;
    }
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n{extra}{SECURITY}Cache-Control: no-cache\r\nConnection: close\r\n\r\n",
        mime(&file),
        meta.len()
    );
    if stream.write_all(header.as_bytes()).is_ok() && method == "GET" {
        let _ = std::io::copy(&mut input, &mut stream);
    }
}
/// Espia o cabeçalho sem consumir: quem atende depois lê o pedido inteiro.
fn read_head(stream: &TcpStream, evicted: impl Fn() -> bool) -> Option<String> {
    // Espera curta por vez, para quem foi despejado sair logo.
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let start = Instant::now();
    let mut buf = [0; 16384];
    while start.elapsed() < Duration::from_secs(5) {
        if evicted() {
            return None;
        }
        let n = match stream.peek(&mut buf) {
            Ok(n) => n,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                continue;
            }
            Err(_) => return None,
        };
        if n == 0 {
            return None;
        }
        if let Some(end) = buf[..n].windows(4).position(|v| v == b"\r\n\r\n") {
            return Some(String::from_utf8_lossy(&buf[..end]).into_owned());
        }
        if n == buf.len() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    None
}
fn refuse(mut stream: TcpStream, status: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));
    // Fechar com o pedido por ler derruba a resposta junto.
    let _ = stream.read(&mut [0; 16384]);
    write_http(&mut stream, status, "text/plain", b"blocked");
}
/// Porta de entrada: decide quem passa antes de gastar memória ou tempo do mundo.
fn handle(
    stream: TcpStream,
    peer: IpAddr,
    guard: &Arc<Guard>,
    slot: Option<guard::Permit>,
    total: &guard::Permit,
    tx: mpsc::SyncSender<Job>,
    web: Option<&Path>,
) {
    let Some(head) = read_head(&stream, || total.evicted()) else {
        return;
    };
    if !total.arrived() {
        return;
    }
    let public = guard.config.public;
    let target = head.split_whitespace().nth(1).unwrap_or("");
    let upgrade = http_header(&head, "upgrade").eq_ignore_ascii_case("websocket");
    // A checagem de saúde da hospedagem nunca é limitada.
    if target == "/health" && !upgrade {
        serve_http(stream, web, public);
        return;
    }
    let ip = guard.config.client_ip(peer, &head);
    if guard.banned(ip) {
        return refuse(stream, "429 Too Many Requests");
    }
    let Some(_slot) = slot.or_else(|| guard.address(ip)) else {
        return refuse(stream, "429 Too Many Requests");
    };
    if guard.crowded() {
        return refuse(stream, "503 Service Unavailable");
    }
    if upgrade {
        if !guard.config.origin_allowed(&head) {
            guard.strike(ip);
            return refuse(stream, "403 Forbidden");
        }
        if !guard.allow(ip, Limit::Upgrade) {
            return refuse(stream, "429 Too Many Requests");
        }
        let Some(seat) = guard.player(ip) else {
            return refuse(stream, "503 Service Unavailable");
        };
        seat.watch(&stream);
        serve(stream, tx, guard, ip, &seat);
    } else {
        if !guard.allow(ip, Limit::Http) {
            guard.strike(ip);
            return refuse(stream, "429 Too Many Requests");
        }
        serve_http(stream, web, public);
    }
}
fn main() {
    lean_heap();
    listen_stop();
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a.starts_with("--")) && store::owner_command(&open_db(), &args)
    {
        return;
    }
    let (host, port) = bind_addr();
    let listener = TcpListener::bind((host.as_str(), port)).expect("Porta ocupada");
    let db = open_db();
    let mut save = Save::load(&db);
    // Cenário pronto só para teste e gravação: NEXORIA_TEST=1 NEXORIA_VALE=torre (ou torre+obra).
    if std::env::var_os("NEXORIA_TEST").is_some()
        && let Ok(phase) = std::env::var("NEXORIA_VALE")
    {
        let stage = || sim::staged(&phase).expect("Fase desconhecida em NEXORIA_VALE");
        save.demo = Some(stage());
        let room = save.rooms.get_mut(LOCAL_ROOM).unwrap();
        room.land = stage();
        room.accounts.clear();
        room.seen.clear();
    }
    let Save { rooms, demo, .. } = save;
    let mut rooms: BTreeMap<String, LiveRoom> = rooms
        .into_iter()
        .map(|(code, room)| (code, live_room(room)))
        .collect();
    let mut collective = advisor::Collective::new(&db);
    if env_flag("NEXORIA_SETTLERS") {
        let local = rooms.get_mut(LOCAL_ROOM).unwrap();
        let mut land = local.world.resource_mut::<Land>();
        land.prepare_play(&local.accounts);
        land.settle_fifty();
    }
    let mut demo_world = {
        let mut world = World::new();
        world.insert_resource(demo.unwrap_or_else(|| Land::new(519, true)));
        (world, schedule())
    };
    let web = web_root();
    let web_accept = web.clone();
    let (tx, rx) = mpsc::sync_channel::<Job>(64);
    let guard = Guard::new(guard::Config::from_env(env_flag("NEXORIA_PUBLIC")));
    let door = guard.clone();
    if guard.config.public && guard.config.hosts.is_empty() {
        eprintln!(
            "Servidor público sem nome: o navegador só entra pela rede local. Defina NEXORIA_ORIGINS=https://seu-dominio"
        );
    }
    thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let Ok(peer) = conn.peer_addr() else {
                continue;
            };
            let peer = peer.ip();
            let Some(total) = guard.connection() else {
                continue;
            };
            // Sem proxy o endereço já é conhecido: recusa antes de abrir uma thread.
            let slot = if guard.config.ip_header.is_none() {
                let Some(slot) = guard.address(guard::ip_key(peer)) else {
                    continue;
                };
                Some(slot)
            } else {
                None
            };
            total.pending(&conn);
            let sender = tx.clone();
            let web = web_accept.clone();
            let guard = guard.clone();
            let _ = thread::Builder::new().spawn(move || {
                handle(conn, peer, &guard, slot, &total, sender, web.as_deref());
            });
        }
    });
    println!("Terra Viva • ws://{host}:{port}");
    if web.is_some() {
        println!("Cliente web • http://{host}:{port}");
    }
    let mut next = Instant::now();
    let mut demo_on = false;
    let mut visited: Option<Instant> = None;
    // Quem criou cada vida viva: (número, nascimento). Fica só na memória.
    let mut lives = HashMap::<IpAddr, Vec<(usize, usize)>>::new();
    let mut greeted = HashSet::<String>::new();
    let mut banned_accounts = HashSet::<String>::new();
    let mut moderated = Instant::now() - Duration::from_secs(10);
    let mut map = delta::Tiles::default();
    let mut demo_map = delta::Tiles::default();
    let mut common = Shared::default();
    let mut demo_common = Shared::default();
    // Desktop and browser have separate identities and independent billing sessions.
    let public_ai = env_flag("NEXORIA_PUBLIC")
        && (advisor::has_key("OPENAI_API_KEY") || advisor::has_key("TYPESAFE_API_KEY"));
    // A public server never spends its owner's key on strangers unless told to:
    // NEXORIA_AI_CODE asks for a private code, NEXORIA_AI_OPEN=1 opens it to anyone.
    let ai_open = public_ai && env_flag("NEXORIA_AI_OPEN");
    let access = std::env::var("NEXORIA_AI_CODE").ok().filter(|code| {
        public_ai
            && !ai_open
            && (24..=128).contains(&code.len())
            && code.bytes().all(|b| b.is_ascii_graphic())
    });
    let mut advisors = vec![(advisor::Advisor::new(), None::<Instant>)];
    // Com GPT aberto, cada chave nova custaria processos e chamadas pagas sem teto.
    let ai_sessions: usize = std::env::var("NEXORIA_AI_SESSIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let mut hosted_by = HashMap::<String, IpAddr>::new();
    // Keep speech on the server until the exact tick when both people can hear each other.
    let mut approaching = BTreeMap::<usize, (usize, String)>::new();
    let mut blocked = false;
    let mut retry = Instant::now();
    let mut changed = false;
    let mut saved_at = None::<Instant>;
    let mut written_at = Instant::now();
    let mut meter = Meter::default();
    let mut reported = Instant::now();
    let mut saver = Saver::new(save_writer(open_db()));
    let mut unsaved = false;
    loop {
        let lap = Instant::now();
        let stopping = STOP.load(Ordering::SeqCst);
        let mut dirty = false;
        if let Some(saved) = saver.finished() {
            meter.add(WRITE, written_at.elapsed());
            if let Err(e) = &saved {
                if !blocked {
                    eprintln!("Simulação pausada ao salvar: {e}");
                }
                retry = Instant::now() + Duration::from_secs(3);
            }
            blocked = saved.is_err();
        }
        if !blocked && Instant::now() >= next {
            next = Instant::now() + Duration::from_millis(400);
            let began = Instant::now();
            for room in rooms.values_mut() {
                room.tick();
            }
            if demo_on
                && !guarded("demonstração", || {
                    demo_world.1.run(&mut demo_world.0);
                    demo_world.1.run(&mut demo_world.0);
                })
            {
                demo_world.1 = schedule();
            }
            meter.add(TICK, began.elapsed());
            dirty = true;
        }
        if moderated.elapsed() >= Duration::from_secs(10) {
            moderated = Instant::now();
            let bans = store::bans(&db);
            banned_accounts = bans
                .iter()
                .filter_map(|t| t.strip_prefix("conta:").map(str::to_owned))
                .collect();
            door.set_blocked(
                bans.iter()
                    .filter_map(|t| t.strip_prefix("ip:")?.parse::<IpAddr>().ok()),
            );
        }
        for ip in door.take_events() {
            store::log(&db, "", &ip.to_string(), "", "bloqueio automático", "");
        }
        if !blocked && let Some(local) = rooms.get_mut(LOCAL_ROOM) {
            if !approaching.is_empty() {
                let mut land = local.world.resource_mut::<Land>();
                let ok = guarded("conversa em espera", || {
                    approaching.retain(|&i, (who, text)| {
                        if land.people[i].hail_who == Some(*who) && land.people[i].hp > 0 {
                            return true;
                        }
                        if land.can_hear(i, *who)
                            && land.people[i].hail == land.people[*who].name
                            && land.speak_to(i, text, Some(*who)).is_ok()
                        {
                            dirty = true;
                            if let Some((key, _)) = local.accounts.iter().find(|(_, id)| **id == i)
                                && let Some((advisor, _)) =
                                    advisors.iter_mut().find(|(a, _)| a.allowed(key))
                            {
                                advisor.chat_to(&land, i, text, false);
                            }
                        }
                        false
                    })
                });
                if !ok {
                    approaching.clear();
                }
            }
            let watched = !door.config.public || visited.is_some_and(|t| t.elapsed() < VISITED);
            guarded("IA do vale", || {
                dirty |= collective.update(&mut local.world.resource_mut::<Land>(), &db, watched);
            });
            for (advisor, seen) in advisors.iter_mut() {
                if advisor.discovering_local()
                    || seen.is_some_and(|time| time.elapsed() < Duration::from_secs(2))
                {
                    guarded("IA do morador", || {
                        advisor.update(&mut local.world.resource_mut::<Land>(), &local.accounts);
                    });
                }
            }
        }
        let mut pending = vec![];
        for (session, ip, mut req, out) in rx.try_iter().take(32) {
            let began = Instant::now();
            let id = account_id(&session.key).to_owned();
            // Sem resposta a conexão cai.
            if banned_accounts.contains(&id) || door.banned(ip) {
                continue;
            }
            visited = Some(Instant::now());
            demo_on |= session.demo;
            let mut refusal = None;
            if let Some(text) = screen(&mut req) {
                store::log(&db, &id, &ip.to_string(), "", "texto recusado", &text);
                req = Request::Poll { have: None };
                refusal = Some(moderation::REFUSED);
            }
            changed |= matches!(
                req,
                Request::SelfTalk { .. }
                    | Request::Talk { .. }
                    | Request::Create { .. }
                    | Request::Personality { .. }
                    | Request::Work { .. }
                    | Request::Walk { .. }
                    | Request::Hail { .. }
                    | Request::Appearance { .. }
            );
            if !matches!(req, Request::Poll { .. } | Request::Hello { .. } | Request::Sprites { .. }) {
                common.stale();
                demo_common.stale();
            }
            let mut session = session;
            session.room = LOCAL_ROOM.into();
            if session.demo {
                let mut land = demo_world.0.resource_mut::<Land>();
                let mut accounts = BTreeMap::new();
                let req = if blocked {
                    Request::Poll { have: None }
                } else {
                    req
                };
                // Sem resposta a conexão cai; o mundo segue para os outros.
                let Ok(mut packet) = panic::catch_unwind(AssertUnwindSafe(|| {
                    reply_view(&mut land, &mut accounts, session, req, "DEMO")
                })) else {
                    continue;
                };
                if let Some(why) = refusal {
                    packet["error"] = json!(why);
                }
                let tiles = delta::share(&mut demo_map, &land.tiles);
                let parts = demo_common.get(&mut land);
                pending.push((out, (packet, tiles, parts), blocked));
                meter.add(REQUEST, began.elapsed());
                continue;
            }
            let room_code = LOCAL_ROOM.to_string();
            let live = rooms.get_mut(&room_code).unwrap();
            if ai_open && advisors.len() > ai_sessions {
                // Vaga parada há dez minutos volta para a fila; a thread dela termina junto.
                let mut first = true;
                advisors.retain(|(_, seen)| {
                    std::mem::take(&mut first)
                        || seen.is_some_and(|t| t.elapsed() < Duration::from_secs(600))
                });
                hosted_by.retain(|key, _| advisors.iter().any(|(a, _)| a.allowed(key)));
            }
            let mut slot = advisors.iter().position(|(a, _)| a.allowed(&session.key));
            let connecting = matches!(&req, Request::Connect { .. } | Request::Unlock { .. });
            let unlocked = matches!(&req, Request::Unlock { token }
                if access.as_ref().is_some_and(|code| guard::same_secret(code, token)));
            // With a code, only two profiles per server run (slot 0 is the local one).
            let open_slot = ai_open
                && advisors.len() <= ai_sessions
                && hosted_by.values().filter(|&&v| v == ip).count() < 2;
            if slot.is_none() && (open_slot || unlocked && advisors.len() < 3) {
                slot = Some(advisors.len());
                hosted_by.insert(session.key.clone(), ip);
                advisors.push((advisor::Advisor::hosted(session.key.clone()), None));
            }
            if let Request::Connect { token } = &req
                && host == "127.0.0.1"
                && !env_flag("NEXORIA_PUBLIC")
                && room_code == LOCAL_ROOM
                && (12..=512).contains(&token.len())
                && token.is_ascii()
                && !token.chars().any(char::is_whitespace)
            {
                if slot.is_none() {
                    slot = advisors
                        .iter()
                        .position(|(a, _)| a.can_connect(&session.key));
                }
                if let Some(i) = slot {
                    advisors[i].0 = advisor::Advisor::session(session.key.clone(), token.clone());
                } else if advisors.len() < 2 {
                    slot = Some(advisors.len());
                    advisors.push((
                        advisor::Advisor::session(session.key.clone(), token.clone()),
                        None,
                    ));
                }
            }
            if slot.is_none()
                && host == "127.0.0.1"
                && !env_flag("NEXORIA_PUBLIC")
                && room_code == LOCAL_ROOM
                && advisors[0].0.local_ready()
                && advisors[0].0.can_connect(&session.key)
            {
                advisors[0].0.adopt(session.key.clone());
                slot = Some(0);
            }
            let (advisor, last_client) = &mut advisors[slot.unwrap_or(0)];
            let allowed = slot.is_some() && advisor.allowed(&session.key);
            if allowed {
                *last_client = Some(Instant::now());
            }
            let mut req = if blocked {
                Request::Poll { have: None }
            } else {
                req
            };
            let owner_index = live.accounts.get(&session.key).copied();
            if let Some(i) = owner_index {
                let land = live.world.resource::<Land>();
                if matches!(
                    req,
                    Request::Walk { .. } | Request::Work { .. } | Request::Hail { .. }
                ) {
                    approaching.remove(&i);
                }
                if let Request::Talk {
                    text,
                    who: Some(who),
                } = &req
                    && *who != i
                    && land.people[i].hp > 0
                    && land.people.get(*who).is_some_and(|p| p.hp > 0)
                    && (1..=220).contains(&text.trim().chars().count())
                    && !land.can_hear(i, *who)
                {
                    approaching
                        .entry(i)
                        .or_insert_with(|| (*who, text.trim().to_owned()));
                    req = Request::Hail {
                        who: approaching[&i].0,
                    };
                }
            }
            let direct = matches!(&req, Request::SelfTalk { .. });
            let chat =
                if allowed && let Request::Talk { text, .. } | Request::SelfTalk { text } = &req {
                    Some(text.trim().to_owned())
                } else {
                    None
                };
            if let Request::Model { model } | Request::Create { model, .. } = &mut req {
                if !allowed || !advisor.models.contains(model) {
                    model.clear()
                }
                dirty = true;
            }
            let mut land = live.world.resource_mut::<Land>();
            let accounts = &mut live.accounts;
            let key = session.key.clone();
            let mut newborn = None;
            if let Request::Create { name, .. } = &req {
                newborn = Some(name.trim().to_owned());
                let mine = lives.entry(ip).or_default();
                mine.retain(|&(i, born)| {
                    land.people
                        .get(i)
                        .is_some_and(|p| p.born == born && p.hp > 0)
                });
                if mine.len() >= MAX_LIVES_PER_IP && !door.trusted(ip) {
                    store::log(&db, &id, &ip.to_string(), name, "limite de vidas", "");
                    req = Request::Poll { have: None };
                    newborn = None;
                    refusal = Some(TOO_MANY_LIVING);
                } else {
                    land.make_room(accounts, &mut live.seen, unix_now());
                }
            }
            let Ok(mut packet) = panic::catch_unwind(AssertUnwindSafe(|| {
                reply_view(&mut land, accounts, session, req, &room_code)
            })) else {
                continue;
            };
            if let Some(why) = refusal {
                packet["error"] = json!(why);
            }
            if let Some(&i) = accounts.get(&key) {
                sim::roster::touch(&mut live.seen, &key, unix_now());
                let person = &land.people[i];
                if newborn.is_some() && packet["error"] == "" {
                    lives.entry(ip).or_default().push((i, person.born));
                    store::log(&db, &id, &ip.to_string(), &person.name, "criou", "");
                    greeted.insert(id.clone());
                } else if greeted.insert(id.clone()) {
                    store::log(&db, &id, &ip.to_string(), &person.name, "entrou", "");
                }
            }
            if packet["error"] == ""
                && let Some(text) = chat
                && let Some(i) = owner_index
            {
                advisor.chat_to(&land, i, &text, direct);
            }
            packet["queued_for"] =
                json!(owner_index.and_then(|i| approaching.get(&i).map(|v| v.0)));
            packet["ai_public"] = json!(public_ai);
            packet["ai_unlock"] = json!(access.is_some());
            if connecting && !allowed && !ai_open {
                packet["ai_denied"] = json!(true);
                packet["error"] = json!(if access.is_some() {
                    "OpenAI indisponível. Confira o código e as sessões disponíveis."
                } else {
                    "OpenAI indisponível neste servidor."
                });
            }
            packet["world_ai"] = json!(collective.status);
            if public_ai && !allowed {
                packet["ai_status"] = json!(if access.is_some() {
                    "Digite o código privado para usar o GPT."
                } else {
                    "GPT fechado neste servidor · IA local"
                });
            } else if allowed || advisor.shared() {
                packet["chat_pending"] = json!(advisor.pending());
                packet["chat_notice"] = json!(advisor.notice);
                packet["models"] = json!(advisor.models);
                packet["ai_status"] = json!(advisor.status);
            }
            let tiles = delta::share(&mut map, &land.tiles);
            let parts = common.get(&mut land);
            pending.push((out, (packet, tiles, parts), blocked));
            meter.add(REQUEST, began.elapsed());
        }
        unsaved |= dirty;
        let due = if blocked {
            Instant::now() >= retry
        } else {
            save_due(saved_at.map(|t| t.elapsed()), unsaved, changed)
        };
        if saver.free() && (due || stopping) {
            unsaved = false;
            changed = false;
            saved_at = Some(Instant::now());
            // Serialize borrowed state directly, avoiding a JSON tree per tile.
            #[derive(Serialize)]
            struct RoomRef<'a> {
                land: &'a Land,
                accounts: &'a BTreeMap<String, usize>,
                seen: &'a BTreeMap<String, sim::roster::Presence>,
            }
            #[derive(Serialize)]
            struct SaveRef<'a> {
                rooms: BTreeMap<&'a str, RoomRef<'a>>,
                demo: &'a Land,
            }
            let data = SaveRef {
                rooms: rooms
                    .iter()
                    .map(|(code, room)| {
                        (
                            code.as_str(),
                            RoomRef {
                                land: room.world.resource::<Land>(),
                                accounts: &room.accounts,
                                seen: &room.seen,
                            },
                        )
                    })
                    .collect(),
                demo: demo_world.0.resource::<Land>(),
            };
            if blocked {
                retry = Instant::now() + Duration::from_secs(3);
            }
            // A thread só morre se algo muito errado aconteceu: parar é melhor que perder o mundo.
            let began = Instant::now();
            blocked |= !saver.save(&data);
            meter.add(BUILD, began.elapsed());
            written_at = Instant::now();
            if stopping {
                let saved = saver.wait().is_some_and(|r| r.is_ok());
                println!("Encerrando: partida {}", if saved { "gravada" } else { "NÃO gravada" });
                std::process::exit(if saved { 0 } else { 1 });
            }
        }
        for (out, (mut packet, tiles, parts), was_blocked) in pending {
            if blocked || was_blocked {
                packet["error"] = json!(
                    "Simulação pausada · verifique espaço e acesso ao disco. Tentando salvar novamente."
                );
            }
            packet["paused"] = json!(blocked || was_blocked);
            let _ = out.send((packet, tiles, parts));
        }
        meter.add(LAP, lap.elapsed());
        if reported.elapsed() >= Duration::from_secs(60) {
            reported = Instant::now();
            println!("{}", meter.report());
        }
        thread::sleep(Duration::from_millis(12))
    }
}

#[cfg(test)]
#[test]
fn the_writer_saves_and_reports_failures() {
    let file = std::env::temp_dir().join(format!("nexoria-writer-{}.sqlite", std::process::id()));
    let _ = fs::remove_file(&file);
    Save::load(&Connection::open(&file).unwrap());
    let (send, results) = save_writer(Connection::open(&file).unwrap());
    send.send("um".into()).unwrap();
    results.recv().unwrap().0.unwrap();
    let body: String = Connection::open(&file)
        .unwrap()
        .query_row("SELECT body FROM saves WHERE id=1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(body, "um");
    // No Windows o arquivo só sai depois que a thread fecha o banco.
    drop(send);
    assert!(results.recv().is_err());
    let (send, results) = save_writer(Connection::open_in_memory().unwrap());
    send.send("sem tabela".into()).unwrap();
    assert!(results.recv().unwrap().0.is_err());
    fs::remove_file(&file).unwrap();
}
#[cfg(test)]
#[test]
fn a_slow_disk_never_piles_up_copies_of_the_world() {
    let (send, bodies) = mpsc::channel();
    let (done, results) = mpsc::channel();
    let mut saver = Saver::new((send, results));
    assert!(saver.free() && saver.save(&"um"));
    // A gravação não voltou: nada de montar outra cópia.
    assert!(saver.finished().is_none() && !saver.free());
    let body: String = bodies.recv().unwrap();
    assert_eq!(body, "\"um\"");
    let memory = body.as_ptr();
    done.send((Ok(()), body)).unwrap();
    assert!(saver.finished().unwrap().is_ok() && saver.free());
    // A mesma memória serve para a gravação seguinte.
    assert!(saver.save(&"de"));
    assert_eq!(bodies.recv().unwrap().as_ptr(), memory);
}
#[cfg(test)]
#[test]
fn a_big_answer_arrives_whole_in_small_parts() {
    use tungstenite::protocol::Role;
    // Acentos caem no meio das fatias.
    let text = "ção".repeat(40_000);
    let pipe = std::io::Cursor::new(Vec::new());
    let mut server = tungstenite::WebSocket::from_raw_socket(pipe, Role::Server, None);
    send_in_parts(&mut server, text.clone()).unwrap();
    let mut wire = std::mem::take(server.get_mut());
    assert!(wire.get_ref().len() > text.len());
    wire.set_position(0);
    let mut client = tungstenite::WebSocket::from_raw_socket(wire, Role::Client, None);
    assert_eq!(client.read().unwrap().into_text().unwrap().as_str(), text);
}
#[cfg(test)]
#[test]
fn the_world_is_written_now_and_then_and_player_actions_soon() {
    let secs = |s| Some(Duration::from_secs(s));
    // Só o vale andando: nada de regravar a cada ciclo.
    assert!(!save_due(secs(1), true, false) && !save_due(secs(14), true, false));
    assert!(save_due(secs(15), true, false) && save_due(None, true, false));
    // Ação de jogador vai para o disco em dois segundos.
    assert!(!save_due(secs(1), false, true) && save_due(secs(2), false, true));
    assert!(!save_due(secs(60), false, false));
}
#[cfg(test)]
mod blindage_tests {
    use super::*;

    /// Máquina fraca: a resposta ao Hello passa dos prazos de vaga e do aperto de mão.
    #[test]
    fn a_slow_answer_never_costs_the_seat_of_who_is_waiting() {
        let mut config = guard::Config::from_env(true);
        (config.max_players, config.ip_header) = (1, None);
        let guard = Guard::new(config);
        let ip: IpAddr = "198.51.100.1".parse().unwrap();
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let out = TcpStream::connect(door.local_addr().unwrap()).unwrap();
        let inside = door.accept().unwrap().0;
        let (tx, rx) = mpsc::sync_channel::<Job>(1);
        let seat = guard.player(ip).unwrap();
        seat.watch(&inside);
        let server = guard.clone();
        let serving = thread::spawn(move || serve(inside, tx, &server, ip, &seat));
        let (mut client, _) = tungstenite::client("ws://127.0.0.1/", out).unwrap();
        let hello = json!({"op":"Hello","key":"a".repeat(64),"demo":false,"room":""});
        client.send(tungstenite::Message::text(hello.to_string())).unwrap();
        let (.., reply) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let other: IpAddr = "198.51.100.2".parse().unwrap();
        let later = Instant::now() + Duration::from_secs(60);
        assert!(guard.player_at(other, later).is_none(), "quem espera resposta não cede");
        thread::sleep(Duration::from_secs(11));
        reply
            .send((json!({"id":null,"error":""}), Default::default(), Arc::new(json!({"structures":[]}))))
            .unwrap();
        assert!(client.read().unwrap().is_text(), "a resposta chega");
        drop(client);
        serving.join().unwrap();
    }

    #[test]
    fn a_tick_that_panics_does_not_stop_the_next_ones() {
        fn broken(land: ResMut<Land>) {
            assert!(land.tick > 0, "falha de propósito");
        }
        let mut room = live_room(Room {
            land: Land::new(518, false),
            accounts: BTreeMap::new(),
            seen: BTreeMap::new(),
        });
        room.schedule = Schedule::default();
        room.schedule.add_systems(broken);
        assert!(!room.tick());
        assert!(room.tick());
        assert_eq!(room.world.resource::<Land>().tick, 1);
    }

    #[test]
    fn public_text_is_screened_and_building_is_not() {
        let mut bad = Request::Talk {
            text: "vai se foder".into(),
            who: None,
        };
        assert!(screen(&mut bad).is_some());
        let mut good = Request::Work {
            action: "obra".into(),
            project: "Castelo enorme\nde pedra com 4 torres".into(),
        };
        assert!(screen(&mut good).is_none());
        assert!(
            matches!(good, Request::Work { project, .. } if project == "Castelo enorme de pedra com 4 torres")
        );
    }

    #[test]
    fn a_save_that_opens_but_is_wrong_falls_back_to_the_copy() {
        let db = Connection::open_in_memory().unwrap();
        let mut save = Save::load(&db);
        let land = &mut save.rooms.get_mut(LOCAL_ROOM).unwrap().land;
        land.add("Ana", 0, 0);
        let body = json!({"rooms":{"LOCAL":{"land":land,"accounts":{}}}}).to_string();
        store::write(&db, &body, &mut None).unwrap();
        db.execute("UPDATE saves SET body='{\"rooms\":7}'", [])
            .unwrap();
        assert_eq!(Save::load(&db).rooms[LOCAL_ROOM].land.people[0].name, "Ana");
    }
}
#[cfg(test)]
mod skin_tests;
#[cfg(test)]
mod tests;
