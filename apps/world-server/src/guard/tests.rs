use super::*;
use std::net::TcpListener;

fn config(public: bool, header: Option<&str>) -> Config {
    Config {
        max_connections: 4,
        max_players: 2,
        max_per_ip: 3,
        max_players_per_ip: 2,
        ip_header: header.map(Into::into),
        origins: vec![normal_origin("https://jogo.exemplo.com/")],
        public,
        hosts: vec!["nexoria.fly.dev".into()],
    }
}
fn ip(v: &str) -> IpAddr {
    v.parse().unwrap()
}
fn head(lines: &[&str]) -> String {
    format!("GET / HTTP/1.1\r\n{}", lines.join("\r\n"))
}

#[test]
fn bucket_empties_and_refills() {
    let start = Instant::now();
    let limit = rate(3.0, 1.0);
    let mut b = Bucket::new(limit, start);
    assert!((0..3).all(|_| b.take(limit, start)));
    assert!(!b.take(limit, start));
    assert!(b.take(limit, start + Duration::from_secs(1)));
    assert_eq!(b.spend(limit, start + Duration::from_secs(1)).as_secs(), 1);
}

#[test]
fn repeated_abuse_bans_for_longer_each_time() {
    let g = Guard::new(config(true, None));
    let (bad, good) = (ip("203.0.113.5"), ip("203.0.113.6"));
    let now = Instant::now();
    for _ in 0..STRIKES {
        g.strike_at(bad, now);
    }
    assert!(g.banned_at(bad, now));
    assert!(!g.banned_at(good, now));
    let later = now + BAN + Duration::from_secs(1);
    assert!(!g.banned_at(bad, later));
    for _ in 0..STRIKES {
        g.strike_at(bad, later);
    }
    assert!(g.banned_at(bad, later + BAN + Duration::from_secs(1)));
}

#[test]
fn creation_is_paced_per_address_and_refused_names_are_free() {
    let g = Guard::new(config(true, None));
    let a = ip("198.51.100.1");
    let now = Instant::now();
    assert!((0..5).all(|_| g.allow_at(a, Limit::Create, now)));
    assert!(!g.allow_at(a, Limit::Create, now));
    assert!(g.allow_at(ip("198.51.100.2"), Limit::Create, now));
    g.refund(a, Limit::Create);
    assert!(g.allow_at(a, Limit::Create, now));
}

#[test]
fn connection_caps_free_on_drop() {
    let g = Guard::new(config(true, None));
    let a = ip("198.51.100.1");
    let held: Vec<_> = (0..3).map(|_| g.address(a).unwrap()).collect();
    assert!(g.address(a).is_none());
    assert!(g.address(ip("198.51.100.2")).is_some());
    drop(held);
    assert!(g.address(a).is_some());
    let players = [g.player(ip("198.51.100.9")), g.player(ip("198.51.100.9"))];
    assert!(g.player(ip("198.51.100.9")).is_none());
    drop(players);
    assert!(g.player(ip("198.51.100.9")).is_some());
    let all: Vec<_> = std::iter::from_fn(|| g.connection()).collect();
    assert_eq!(all.len(), 4 + 32);
    assert!(g.crowded());
}

#[test]
fn only_a_local_private_server_trusts_loopback() {
    let local = Guard::new(config(false, None));
    assert!(local.trusted(ip("127.0.0.1")));
    assert!(!local.trusted(ip("192.168.0.9")));
    assert!(!Guard::new(config(true, None)).trusted(ip("127.0.0.1")));
    assert!(!Guard::new(config(false, Some("Fly-Client-IP"))).trusted(ip("127.0.0.1")));
}

#[test]
fn forwarded_address_only_counts_behind_the_proxy() {
    let h = head(&["Fly-Client-IP: 203.0.113.7", "X-Forwarded-For: 1.2.3.4"]);
    let peer = ip("172.16.0.1");
    assert_eq!(config(true, None).client_ip(peer, &h), peer);
    let fly = config(true, Some("Fly-Client-IP"));
    assert_eq!(fly.client_ip(peer, &h), ip("203.0.113.7"));
    assert_eq!(fly.client_ip(peer, &head(&["Fly-Client-IP: lixo"])), peer);
    assert_eq!(ip_key(ip("2001:db8:1:2:3:4:5:6")), ip("2001:db8:1:2::"));
    assert_eq!(ip_key(ip("::ffff:203.0.113.7")), ip("203.0.113.7"));
}

#[test]
fn foreign_pages_cannot_open_the_socket() {
    let public = config(true, None);
    let with =
        |origin: &str, host: &str| head(&[&format!("Origin: {origin}"), &format!("Host: {host}")]);
    // Cliente de computador e scripts não mandam Origin.
    assert!(public.origin_allowed(&head(&["Host: nexoria.fly.dev"])));
    assert!(public.origin_allowed(&with("https://nexoria.fly.dev", "nexoria.fly.dev")));
    assert!(public.origin_allowed(&with("https://nexoria.fly.dev", "nexoria.fly.dev:443")));
    assert!(public.origin_allowed(&with("https://jogo.exemplo.com", "nexoria.fly.dev")));
    assert!(!public.origin_allowed(&with("https://mau.exemplo", "nexoria.fly.dev")));
    assert!(!public.origin_allowed(&with("null", "nexoria.fly.dev")));
    let local = config(false, None);
    assert!(local.origin_allowed(&with("http://127.0.0.1:17342", "127.0.0.1:17342")));
    assert!(local.origin_allowed(&with("http://localhost:8060", "127.0.0.1:17342")));
    assert!(local.origin_allowed(&with("http://192.168.0.5:17342", "192.168.0.5:17342")));
    assert!(!local.origin_allowed(&with("https://mau.exemplo", "127.0.0.1:17342")));
    assert!(!local.origin_allowed(&with("http://mau.exemplo:17342", "mau.exemplo:17342")));
}

#[test]
fn slow_peer_hits_the_total_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    let mut timed = Timed::new(server, Duration::from_millis(300));
    let start = Instant::now();
    let drip = std::thread::spawn(move || {
        for _ in 0..40 {
            if client.write_all(b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
    let mut all = Vec::new();
    assert!(timed.read_to_end(&mut all).is_err());
    assert!(start.elapsed() < Duration::from_secs(1));
    drop(timed);
    drip.join().unwrap();
}

#[test]
fn secrets_compare_whole() {
    assert!(same_secret("abc", "abc"));
    assert!(!same_secret("abc", "abd") && !same_secret("abc", "abcd"));
}

#[test]
fn full_states_are_delayed_per_address_not_refused() {
    let g = Guard::new(config(true, None));
    let a = ip("198.51.100.1");
    assert!((0..24).all(|_| g.delay(a, Limit::Heavy).is_zero()));
    assert!(!g.delay(a, Limit::Heavy).is_zero());
    assert!(g.delay(ip("198.51.100.2"), Limit::Heavy).is_zero());
}

#[test]
fn a_public_server_with_known_names_refuses_a_rebound_domain() {
    let mut c = config(true, None);
    c.hosts = vec!["nexoria.fly.dev".into()];
    assert!(c.origin_allowed(&head(&[
        "Host: nexoria.fly.dev",
        "Origin: https://nexoria.fly.dev"
    ])));
    assert!(!c.origin_allowed(&head(&[
        "Host: mau.exemplo.com",
        "Origin: https://mau.exemplo.com"
    ])));
}

#[test]
fn a_full_table_stays_bounded_and_keeps_recent_bans() {
    let mut state = State::default();
    let now = Instant::now();
    for n in 0..MAX_TRACKED as u32 {
        let c = state.clients.entry(IpAddr::V4(n.into())).or_default();
        c.seen = Some(now);
        if n == 7 {
            c.until = Some(now + Duration::from_secs(60));
        }
    }
    Guard::trim(&mut state, now);
    assert_eq!(state.clients.len(), MAX_TRACKED / 4 * 3);
    assert!(state.clients.contains_key(&IpAddr::V4(7.into())));
}

#[test]
fn one_address_cannot_fill_the_valley() {
    let g = Guard::new(Config {
        max_players: 64,
        max_players_per_ip: Config::from_env(true).max_players_per_ip,
        ..config(true, None)
    });
    let each = g.config.max_players_per_ip;
    assert!((4..=8).contains(&each), "redes compartilhadas ainda entram");
    let held: Vec<_> = (0..20)
        .filter_map(|_| g.player(ip("203.0.113.7")))
        .collect();
    assert_eq!(held.len(), each);
    let others: Vec<_> = (1..=2)
        .flat_map(|n| {
            (0..20)
                .filter_map(|_| g.player(ip(&format!("203.0.114.{n}"))))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(
        others.len(),
        2 * each,
        "três endereços ocupam menos de um terço"
    );
    assert!(held.len() + others.len() < 64 / 3);
    drop(held);
    assert!(g.player(ip("203.0.113.7")).is_some(), "a vaga volta");
}

#[test]
fn owner_blocks_and_automatic_bans_are_reported() {
    let g = Guard::new(config(true, None));
    g.set_blocked([ip("203.0.113.1")]);
    assert!(g.banned(ip("203.0.113.1")) && !g.banned(ip("203.0.113.2")));
    for _ in 0..STRIKES {
        g.strike(ip("203.0.113.3"));
    }
    assert_eq!(g.take_events(), [ip("203.0.113.3")]);
    assert!(g.take_events().is_empty());
}

/// Par de pontas de uma conexão de verdade: (quem chama, quem atende).
fn pair(door: &std::net::TcpListener) -> (TcpStream, TcpStream) {
    let out = TcpStream::connect(door.local_addr().unwrap()).unwrap();
    out.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
    (out, door.accept().unwrap().0)
}
fn closed(mut end: &TcpStream) -> bool {
    matches!(std::io::Read::read(&mut end, &mut [0; 1]), Ok(0))
}

#[test]
fn a_silent_connection_without_character_gives_up_its_seat() {
    let g = Guard::new(config(true, None));
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let start = Instant::now();
    let seat = |n: u8, now| {
        let (out, inside) = pair(&door);
        let permit = g.player_at(ip(&format!("198.51.100.{n}")), now)?;
        permit.watch(&inside);
        Some((permit, out, inside))
    };
    // Mudas: passada a carência, a mais antiga sai para quem chega.
    let mute: Vec<_> = (1..=2).map(|n| seat(n, start).unwrap()).collect();
    assert!(seat(3, Instant::now()).is_none(), "quem acabou de entrar tem carência");
    let third = seat(3, Instant::now() + GRACE).expect("vaga cedida");
    assert!(closed(&mute[0].1));
    assert!(!closed(&mute[1].1));
    drop(mute);
    // Quem está criando consulta sempre e não perde a vaga; quem tem personagem, nunca.
    third.0.heard();
    third.0.waiting();
    let fourth = seat(4, start).unwrap();
    fourth.0.heard();
    fourth.0.settle();
    fourth.0.waiting();
    assert!(seat(5, Instant::now()).is_none());
    let late = seat(5, Instant::now() + QUIET).expect("calado há muito tempo cede");
    assert!(closed(&third.1));
    assert!(!closed(&fourth.1));
    // A saída de quem cedeu não devolve a vaga duas vezes.
    drop(third);
    late.0.heard();
    assert!(seat(6, Instant::now() + QUIET).is_none());
}

#[test]
fn connections_that_ask_nothing_never_shut_out_the_health_check() {
    let g = Guard::new(config(true, None));
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let held: Vec<_> = (0..4 + 32)
        .map(|_| {
            let (out, inside) = pair(&door);
            let permit = g.connection().unwrap();
            permit.pending(&inside);
            (permit, out, inside)
        })
        .collect();
    assert!(!g.crowded(), "quem não pediu nada não lota o servidor");
    let health = g.connection().expect("sempre há lugar para quem chega");
    assert!(health.arrived());
    assert!(closed(&held[0].1));
    assert!(!closed(&held[1].1));
    // A despejada sabe que saiu e não volta a valer.
    assert!(held[0].0.evicted() && !held[0].0.arrived());
    assert!(!held[1].0.evicted());
}

#[test]
fn evicted_connections_still_count_until_their_thread_ends() {
    let g = Guard::new(config(true, None));
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut held = vec![];
    while held.len() < 1000 {
        let (out, inside) = pair(&door);
        let Some(permit) = g.connection() else { break };
        permit.pending(&inside);
        held.push((permit, out, inside));
    }
    assert_eq!(held.len(), 4 + 32 + LEAVING, "nunca passa do teto");
    held.remove(0);
    assert!(g.connection().is_some());
}

#[test]
fn the_address_hoarding_seats_gives_one_up_first() {
    let mut c = config(true, None);
    (c.max_players, c.max_players_per_ip) = (3, 3);
    let g = Guard::new(c);
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let seat = |address: &str| {
        let (out, inside) = pair(&door);
        let permit = g.player_at(ip(address), Instant::now() + GRACE)?;
        permit.watch(&inside);
        Some((permit, out, inside))
    };
    // O mais antigo é de quem tem uma vaga só.
    let lone = seat("198.51.100.1").unwrap();
    let many: Vec<_> = (0..2).map(|_| seat("203.0.113.7").unwrap()).collect();
    let _new = seat("198.51.100.2").unwrap();
    assert!(!closed(&lone.1));
    assert!(closed(&many[0].1));
}
