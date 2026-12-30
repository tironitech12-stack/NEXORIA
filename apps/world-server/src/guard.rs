//! Blindagem da rede: limites de ritmo, tetos de conexão, bloqueio temporário e origem.
//! Só limita quantidade e tamanho de pedidos; o que se pode criar no jogo não passa por aqui.
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    io::{self, Read, Write},
    net::{IpAddr, Ipv6Addr, Shutdown, TcpStream},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// Endereço do cliente para contagem. Em IPv6 vale o /64, que é o bloco de um assinante.
pub fn ip_key(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => {
            let s = v6.segments();
            IpAddr::V6(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

#[derive(Clone, Copy)]
pub struct Bucket {
    tokens: f64,
    at: Instant,
}
impl Bucket {
    pub fn new(rate: Rate, now: Instant) -> Self {
        Self {
            tokens: rate.burst,
            at: now,
        }
    }
    fn refill(&mut self, rate: Rate, now: Instant) {
        let gained = now.saturating_duration_since(self.at).as_secs_f64() * rate.per_second;
        self.tokens = (self.tokens + gained).min(rate.burst);
        self.at = now;
    }
    pub fn take(&mut self, rate: Rate, now: Instant) -> bool {
        self.refill(rate, now);
        if self.tokens < 1.0 {
            return false;
        }
        self.tokens -= 1.0;
        true
    }
    /// Gasta mesmo sem saldo e devolve quanto esperar até a conta fechar.
    pub fn spend(&mut self, rate: Rate, now: Instant) -> Duration {
        self.refill(rate, now);
        self.tokens -= 1.0;
        Duration::from_secs_f64((-self.tokens).max(0.0) / rate.per_second)
    }
}

#[derive(Clone, Copy)]
pub struct Rate {
    pub burst: f64,
    pub per_second: f64,
}
const fn rate(burst: f64, per_second: f64) -> Rate {
    Rate { burst, per_second }
}
/// Mensagens de uma conexão. O cliente consulta no máximo umas 10 vezes por segundo.
pub const CONNECTION: Rate = rate(60.0, 30.0);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Limit {
    Http,
    /// Aberturas de partida, contadas antes de ocupar ou pedir uma vaga.
    Upgrade,
    Messages,
    Actions,
    Chat,
    Auth,
    Create,
    /// Estados completos (centenas de KB); passar disso não bloqueia, só atrasa o envio.
    Heavy,
}
impl Limit {
    pub fn rate(self) -> Rate {
        match self {
            Limit::Http => rate(150.0, 5.0),
            // Folga para uma escola inteira reconectar; sem teto, um endereço gira as vagas.
            Limit::Upgrade => rate(60.0, 2.0),
            Limit::Messages => rate(300.0, 100.0),
            Limit::Actions => rate(30.0, 5.0),
            Limit::Chat => rate(10.0, 1.0 / 3.0),
            Limit::Auth => rate(10.0, 1.0 / 30.0),
            // Sem isto, um endereço enche o vale de personagens e ninguém mais entra.
            Limit::Create => rate(5.0, 1.0 / 300.0),
            Limit::Heavy => rate(24.0, 6.0),
        }
    }
}

const STRIKES: u32 = 10;
const STRIKE_WINDOW: Duration = Duration::from_secs(60);
const BAN: Duration = Duration::from_secs(300);
const MAX_BAN: Duration = Duration::from_secs(3600);
const FORGET: Duration = Duration::from_secs(3600);
const MAX_TRACKED: usize = 20_000;

#[derive(Default)]
struct Client {
    open: usize,
    buckets: HashMap<Limit, Bucket>,
    strikes: u32,
    first_strike: Option<Instant>,
    bans: u32,
    /// Partidas abertas (WebSocket), que ocupam vaga no vale.
    playing: usize,
    until: Option<Instant>,
    seen: Option<Instant>,
}
/// Silêncio a partir do qual quem já cumprimentou, mas não tem personagem, pode perder a vaga.
/// O cliente consulta ao menos uma vez por segundo, também na tela de criação.
pub const QUIET: Duration = Duration::from_secs(5);
/// Carência de quem acabou de entrar e ainda não disse nada.
pub const GRACE: Duration = Duration::from_secs(3);
/// Conexões despejadas que ainda podem estar encerrando; continuam contadas até saírem.
pub const LEAVING: usize = 64;

/// Vaga de uma partida aberta.
struct Seat {
    ip: IpAddr,
    /// Para derrubar a conexão que cede a vaga; sem ele a vaga não é cedida.
    stream: Option<TcpStream>,
    said: bool,
    /// Tem personagem: a vaga é dele até a conexão cair.
    settled: bool,
    /// Desde quando se espera o próximo pedido; `None` enquanto é atendido.
    waiting: Option<Instant>,
}

#[derive(Default)]
struct State {
    clients: HashMap<IpAddr, Client>,
    connections: BTreeSet<u64>,
    /// Conexões que ainda não mandaram o pedido; a mais antiga sai se faltar lugar.
    pending: BTreeMap<u64, TcpStream>,
    /// Despejadas cuja thread ainda não terminou.
    evicted: BTreeSet<u64>,
    seats: BTreeMap<u64, Seat>,
    last: u64,
    /// Bloqueios do dono.
    blocked: std::collections::HashSet<IpAddr>,
    /// Bloqueios automáticos ainda não anotados.
    events: Vec<IpAddr>,
}

pub struct Config {
    pub max_connections: usize,
    pub max_players: usize,
    pub max_per_ip: usize,
    pub max_players_per_ip: usize,
    /// Cabeçalho do proxy com o IP real. Vazio: vale o endereço da própria conexão.
    pub ip_header: Option<String>,
    /// Origens extras aceitas além do próprio endereço do servidor.
    pub origins: Vec<String>,
    /// Servidor exposto: aplica limites também ao loopback e exige mais do navegador.
    pub public: bool,
    /// Nomes pelos quais o servidor público atende. Vazio: aceita o Host que vier.
    pub hosts: Vec<String>,
}
impl Config {
    pub fn from_env(public: bool) -> Self {
        let number = |name: &str, default: usize| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .filter(|&v| v > 0)
                .unwrap_or(default)
        };
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        let app = var("FLY_APP_NAME");
        let fly = app.is_some();
        Self {
            max_connections: number("NEXORIA_MAX_CONNECTIONS", 256),
            max_players: number("NEXORIA_MAX_PLAYERS", 64),
            max_per_ip: number("NEXORIA_MAX_PER_IP", 24),
            // Casa, escola ou operadora dividem o endereço; um só não lota o vale.
            max_players_per_ip: number("NEXORIA_MAX_PLAYERS_PER_IP", 6),
            ip_header: var("NEXORIA_CLIENT_IP_HEADER")
                .or_else(|| fly.then(|| "Fly-Client-IP".into())),
            origins: var("NEXORIA_ORIGINS")
                .map(|v| v.split(',').map(|o| normal_origin(o.trim())).collect())
                .unwrap_or_default(),
            public: public || fly,
            hosts: app
                .map(|name| format!("{name}.fly.dev").to_ascii_lowercase())
                .into_iter()
                .chain(var("NEXORIA_ORIGINS").iter().flat_map(|v| {
                    v.split(',')
                        .filter_map(|o| {
                            Some(normal_origin(o.trim()).split_once("://")?.1.to_string())
                        })
                        .collect::<Vec<_>>()
                }))
                .collect(),
        }
    }
    /// O IP que responde pelo pedido. Cabeçalho repassado só vale atrás do proxy configurado.
    pub fn client_ip(&self, peer: IpAddr, head: &str) -> IpAddr {
        let forwarded = self.ip_header.as_deref().and_then(|name| {
            crate::http_header(head, name)
                .rsplit(',')
                .next()
                .and_then(|v| v.trim().parse().ok())
        });
        ip_key(forwarded.unwrap_or(peer))
    }
    /// Navegador sempre manda Origin; o cliente de computador e os testes não mandam.
    pub fn origin_allowed(&self, head: &str) -> bool {
        let origin = crate::http_header(head, "origin");
        if origin.is_empty() {
            return true;
        }
        let origin = normal_origin(origin);
        if self.origins.contains(&origin) {
            return true;
        }
        let Some((_, authority)) = origin.split_once("://") else {
            return false;
        };
        let host = normal_origin(crate::http_header(head, "host"));
        // Um domínio de fora apontado para este servidor manda Origin e Host iguais:
        // só passam os nomes conhecidos (FLY_APP_NAME, NEXORIA_ORIGINS) e a rede local.
        if self.public && self.hosts.contains(&host) {
            return authority == host;
        }
        // Servidor local: o Host também precisa ser local, contra páginas que religam o DNS.
        let local = |v: &str| {
            let name = match v.rsplit_once(':') {
                Some((name, port)) if port.bytes().all(|b| b.is_ascii_digit()) => name,
                _ => v,
            };
            matches!(name, "localhost" | "127.0.0.1" | "[::1]")
                || name.parse::<IpAddr>().is_ok_and(|ip| match ip {
                    IpAddr::V4(ip) => ip.is_private(),
                    IpAddr::V6(_) => false,
                })
        };
        local(authority) && local(&host)
    }
}
fn normal_origin(v: &str) -> String {
    let v = v.trim_end_matches('/').to_ascii_lowercase();
    if let Some(rest) = v.strip_prefix("https://") {
        format!("https://{}", rest.strip_suffix(":443").unwrap_or(rest))
    } else if let Some(rest) = v.strip_prefix("http://") {
        format!("http://{}", rest.strip_suffix(":80").unwrap_or(rest))
    } else {
        // Cabeçalho Host: sem esquema, tira a porta padrão para comparar com a origem.
        v.strip_suffix(":443")
            .or_else(|| v.strip_suffix(":80"))
            .unwrap_or(&v)
            .to_string()
    }
}

pub struct Guard {
    pub config: Config,
    state: Mutex<State>,
}
impl State {
    fn unseat(&mut self, id: u64) -> Option<Seat> {
        let seat = self.seats.remove(&id)?;
        if let Some(c) = self.clients.get_mut(&seat.ip) {
            c.playing = c.playing.saturating_sub(1);
        }
        Some(seat)
    }
    /// Quem cede a vaga: do endereço com mais vagas sem personagem, primeiro quem nunca
    /// disse nada, depois o calado há mais tempo. Todos têm antes uma carência.
    fn spare(&self, only: Option<IpAddr>, now: Instant) -> Option<u64> {
        let mut unsettled = HashMap::<IpAddr, usize>::new();
        for s in self.seats.values().filter(|s| !s.settled) {
            *unsettled.entry(s.ip).or_default() += 1;
        }
        self.seats
            .iter()
            .filter(|(_, s)| !s.settled && s.stream.is_some())
            .filter(|(_, s)| only.is_none_or(|ip| ip == s.ip))
            .filter_map(|(&id, s)| {
                let since = s.waiting?;
                let patience = if s.said { QUIET } else { GRACE };
                (now.saturating_duration_since(since) >= patience).then(|| {
                    (std::cmp::Reverse(unsettled[&s.ip]), s.said, since, id)
                })
            })
            .min()
            .map(|(.., id)| id)
    }
}
#[derive(Clone, Copy)]
enum Kind {
    Connection,
    Address,
    Player,
}
/// Vaga ocupada; é devolvida quando sai de escopo, mesmo se a conexão cair com erro.
pub struct Permit {
    guard: Arc<Guard>,
    ip: IpAddr,
    kind: Kind,
    id: u64,
}
impl Permit {
    /// A conexão ainda não mandou o pedido: cede o lugar se o servidor lotar.
    pub fn pending(&self, stream: &TcpStream) {
        if let Ok(stream) = stream.try_clone() {
            self.guard.lock().pending.insert(self.id, stream);
        }
    }
    /// O pedido chegou; `false` se a conexão já tinha sido despejada.
    pub fn arrived(&self) -> bool {
        let mut state = self.guard.lock();
        state.pending.remove(&self.id);
        !state.evicted.contains(&self.id)
    }
    /// Perdeu o lugar: quem atende deve encerrar logo.
    pub fn evicted(&self) -> bool {
        self.guard.lock().evicted.contains(&self.id)
    }
    fn seat(&self, change: impl FnOnce(&mut Seat)) {
        if let Some(seat) = self.guard.lock().seats.get_mut(&self.id) {
            change(seat);
        }
    }
    /// Partida aberta e ainda sem personagem: a vaga passa a poder ser cedida.
    pub fn watch(&self, stream: &TcpStream) {
        let stream = stream.try_clone().ok();
        self.seat(|s| {
            s.stream = stream;
            s.waiting = Some(Instant::now());
        });
    }
    /// Chegou um pedido; enquanto ele é atendido a vaga não é cedida.
    pub fn heard(&self) {
        self.seat(|s| {
            s.said = true;
            s.waiting = None;
        });
    }
    /// Resposta entregue: a espera pelo próximo pedido começa.
    pub fn waiting(&self) {
        self.seat(|s| s.waiting = Some(Instant::now()));
    }
    pub fn settle(&self) {
        self.seat(|s| s.settled = true);
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        let mut state = self.guard.lock();
        match self.kind {
            Kind::Connection => {
                state.connections.remove(&self.id);
                state.pending.remove(&self.id);
                state.evicted.remove(&self.id);
            }
            Kind::Player => {
                state.unseat(self.id);
            }
            Kind::Address => {
                if let Some(c) = state.clients.get_mut(&self.ip) {
                    c.open = c.open.saturating_sub(1);
                }
            }
        }
    }
}
impl Guard {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            config,
            state: Mutex::default(),
        })
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Na própria máquina, sem proxy e sem exposição pública, os limites não se aplicam.
    pub fn trusted(&self, ip: IpAddr) -> bool {
        !self.config.public && self.config.ip_header.is_none() && ip.is_loopback()
    }
    /// Teto firme da tabela. Saem primeiro os parados há mais tempo; banidos só se faltar
    /// lugar, começando por quem está mais perto de cumprir. Desce a três quartos para não
    /// repetir a varredura a cada endereço novo.
    fn trim(state: &mut State, now: Instant) {
        let mut idle: Vec<_> = state
            .clients
            .iter()
            .filter(|(_, c)| c.open == 0)
            .map(|(ip, c)| {
                let until = c.until.filter(|&t| t > now);
                ((until.is_some(), until.or(c.seen)), *ip)
            })
            .collect();
        idle.sort_unstable_by_key(|e| e.0);
        let extra = state.clients.len().saturating_sub(MAX_TRACKED / 4 * 3);
        for (_, ip) in idle.into_iter().take(extra) {
            state.clients.remove(&ip);
        }
    }
    fn client(state: &mut State, ip: IpAddr, now: Instant) -> &mut Client {
        if state.clients.len() >= MAX_TRACKED && !state.clients.contains_key(&ip) {
            Self::trim(state, now);
        }
        let c = state.clients.entry(ip).or_default();
        if c.seen.is_some_and(|t| now.duration_since(t) > FORGET) {
            c.bans = 0;
        }
        c.seen = Some(now);
        c
    }
    /// Teto geral de sockets; a folga deixa a checagem de saúde passar com o servidor cheio.
    pub fn connection(self: &Arc<Self>) -> Option<Permit> {
        let mut state = self.lock();
        if state.connections.len() - state.evicted.len() >= self.config.max_connections + 32 {
            // A despejada só deixa a conta quando a thread dela termina.
            if state.evicted.len() >= LEAVING {
                return None;
            }
            // Quem abriu e não pediu nada há mais tempo sai; a checagem de saúde entra.
            let (id, stream) = state.pending.pop_first()?;
            let _ = stream.shutdown(Shutdown::Both);
            state.evicted.insert(id);
        }
        state.last += 1;
        let id = state.last;
        state.connections.insert(id);
        Some(self.permit(IpAddr::from([0, 0, 0, 0]), Kind::Connection, id))
    }
    /// Cheio de pedidos de verdade; quem ainda não pediu nada não conta.
    pub fn crowded(&self) -> bool {
        let state = self.lock();
        // Despejadas e ainda sem pedido não se sobrepõem: despejar tira da fila de espera.
        state.connections.len() - state.pending.len() - state.evicted.len()
            > self.config.max_connections
    }
    fn permit(self: &Arc<Self>, ip: IpAddr, kind: Kind, id: u64) -> Permit {
        Permit {
            guard: self.clone(),
            ip,
            kind,
            id,
        }
    }
    pub fn address(self: &Arc<Self>, ip: IpAddr) -> Option<Permit> {
        let trusted = self.trusted(ip);
        let mut state = self.lock();
        let c = Self::client(&mut state, ip, Instant::now());
        if !trusted && c.open >= self.config.max_per_ip {
            return None;
        }
        c.open += 1;
        Some(self.permit(ip, Kind::Address, 0))
    }
    pub fn player(self: &Arc<Self>, ip: IpAddr) -> Option<Permit> {
        self.player_at(ip, Instant::now())
    }
    /// Com o vale ou o endereço no teto, quem está sem personagem e calado cede a vaga.
    pub fn player_at(self: &Arc<Self>, ip: IpAddr, now: Instant) -> Option<Permit> {
        let trusted = self.trusted(ip);
        let mut state = self.lock();
        let playing = Self::client(&mut state, ip, now).playing;
        let own = !trusted && playing >= self.config.max_players_per_ip;
        if own || state.seats.len() >= self.config.max_players {
            let id = state.spare(own.then_some(ip), now)?;
            if let Some(stream) = state.unseat(id).and_then(|s| s.stream) {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
        Self::client(&mut state, ip, now).playing += 1;
        state.last += 1;
        let id = state.last;
        state.seats.insert(
            id,
            Seat {
                ip,
                stream: None,
                said: false,
                settled: false,
                waiting: None,
            },
        );
        Some(self.permit(ip, Kind::Player, id))
    }
    /// Lista de endereços bloqueados pelo dono, relida do banco.
    pub fn set_blocked(&self, ips: impl IntoIterator<Item = IpAddr>) {
        self.lock().blocked = ips.into_iter().map(ip_key).collect();
    }
    pub fn take_events(&self) -> Vec<IpAddr> {
        std::mem::take(&mut self.lock().events)
    }
    pub fn banned_at(&self, ip: IpAddr, now: Instant) -> bool {
        let state = self.lock();
        state.blocked.contains(&ip)
            || state
                .clients
                .get(&ip)
                .is_some_and(|c| c.until.is_some_and(|t| t > now))
    }
    pub fn banned(&self, ip: IpAddr) -> bool {
        self.banned_at(ip, Instant::now())
    }
    /// Anota um abuso. Muitos em pouco tempo bloqueiam o endereço, cada vez por mais tempo.
    pub fn strike_at(&self, ip: IpAddr, now: Instant) {
        if self.trusted(ip) {
            return;
        }
        let mut state = self.lock();
        let c = Self::client(&mut state, ip, now);
        if c.first_strike
            .is_none_or(|t| now.duration_since(t) > STRIKE_WINDOW)
        {
            c.first_strike = Some(now);
            c.strikes = 0;
        }
        c.strikes += 1;
        if c.strikes >= STRIKES {
            let time = (BAN * 2u32.saturating_pow(c.bans)).min(MAX_BAN);
            c.until = Some(now + time);
            c.bans += 1;
            c.strikes = 0;
            eprintln!("Blindagem: endereço bloqueado por {}s", time.as_secs());
            if state.events.len() < 100 {
                state.events.push(ip);
            }
        }
    }
    pub fn strike(&self, ip: IpAddr) {
        self.strike_at(ip, Instant::now())
    }
    pub fn allow_at(&self, ip: IpAddr, limit: Limit, now: Instant) -> bool {
        if self.trusted(ip) {
            return true;
        }
        let mut state = self.lock();
        Self::client(&mut state, ip, now)
            .buckets
            .entry(limit)
            .or_insert_with(|| Bucket::new(limit.rate(), now))
            .take(limit.rate(), now)
    }
    pub fn allow(&self, ip: IpAddr, limit: Limit) -> bool {
        self.allow_at(ip, limit, Instant::now())
    }
    /// Gasta sempre e devolve quanto o pedido deve esperar.
    pub fn delay(&self, ip: IpAddr, limit: Limit) -> Duration {
        if self.trusted(ip) {
            return Duration::ZERO;
        }
        let now = Instant::now();
        let mut state = self.lock();
        Self::client(&mut state, ip, now)
            .buckets
            .entry(limit)
            .or_insert_with(|| Bucket::new(limit.rate(), now))
            .spend(limit.rate(), now)
    }
    /// Devolve a ficha de um pedido recusado pelo jogo (nome repetido ao criar, por exemplo).
    pub fn refund(&self, ip: IpAddr, limit: Limit) {
        if let Some(b) = self
            .lock()
            .clients
            .get_mut(&ip)
            .and_then(|c| c.buckets.get_mut(&limit))
        {
            b.tokens = (b.tokens + 1.0).min(limit.rate().burst);
        }
    }
}

/// Socket com prazo total: mandar ou ler um byte de cada vez não segura a conexão para sempre.
pub struct Timed {
    stream: TcpStream,
    pub deadline: Instant,
}
impl Timed {
    pub fn new(stream: TcpStream, allowed: Duration) -> Self {
        Self {
            stream,
            deadline: Instant::now() + allowed,
        }
    }
    fn left(&self) -> io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left < Duration::from_millis(1) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }
}
impl Read for Timed {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(self.left()?))?;
        self.stream.read(buf)
    }
}
impl Write for Timed {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream
            .set_write_timeout(Some(self.left()?.min(Duration::from_secs(10))))?;
        self.stream.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Compara segredos sem revelar pelo tempo onde eles diferem.
pub fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && std::hint::black_box(a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y))) == 0
}

#[cfg(test)]
mod tests;
