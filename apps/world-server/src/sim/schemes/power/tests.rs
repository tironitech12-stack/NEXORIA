use super::goods::*;
use super::*;

/// Vale mínimo: cada um ao lado do outro, com o que comer.
fn scene(names: &[&str]) -> Land {
    let mut w = Land::new(518, false);
    for n in names {
        w.add(n, 0, 0);
    }
    let pos = w.people[0].pos;
    for p in &mut w.people {
        p.pos = pos;
        p.hunger = 10;
        p.thirst = 10;
        p.bag = [6, 6, 4];
        p.adult = true;
    }
    w.tick = 5000;
    w
}
fn dark(w: &mut Land, i: usize) {
    let a = &mut w.people[i];
    a.life.intrigue = true;
    a.life.identity.points[3] = 4;
    a.life.identity.points[5] = 4;
    a.life.identity.points[7] = 0;
}
/// Soma de cada bem no vale inteiro, com cofres.
fn wealth(w: &Land) -> BTreeMap<String, u32> {
    let mut all = BTreeMap::new();
    let mut add = |k: &str, n: u32| {
        if n > 0 {
            *all.entry(k.to_string()).or_default() += n;
        }
    };
    for p in &w.people {
        for k in [COINS, "Fruta", "Tora", "Fibra"] {
            add(k, count(p, k));
        }
        p.goods.iter().for_each(|(k, n)| add(k, *n));
    }
    for g in w.plots.gangs.values() {
        add(COINS, g.vault);
        g.stash.iter().for_each(|(k, n)| add(k, *n));
    }
    all
}
/// Repete a cena em ticks diferentes até sair o resultado pedido, sempre conferindo a conservação.
fn until(base: &Land, i: usize, j: usize, act: &str, ok: bool) -> Land {
    let bytes = serde_json::to_vec(base).unwrap();
    for k in 0..400 {
        let mut w: Land = serde_json::from_slice(&bytes).unwrap();
        w.tick += k;
        let before = wealth(&w);
        let s = Scheme { act: act.into(), ..Default::default() };
        assert!(super::act(&mut w, i, j, &s));
        assert_eq!(before, wealth(&w), "{act} criou ou sumiu com bens");
        for e in &w.plots.events {
            assert!(!e.text.contains(['{', '}']) && !e.text.is_empty(), "{}", e.text);
        }
        if w.plots.events.iter().any(|e| e.act == act && e.ok == ok) {
            return w;
        }
    }
    panic!("{act} nunca terminou com ok={ok}");
}
fn band(w: &mut Land, folk: &[usize]) -> String {
    let name = gang::ensure(w, folk[0]);
    for &k in &folk[1..] {
        gang::defect(w, k, &name);
    }
    name
}

#[test]
fn recruiting_founds_a_band_or_is_refused() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    dark(&mut w, 0);
    let yes = until(&w, 0, 1, "recrutar", true);
    let (name, g) = yes.plots.gangs.iter().next().unwrap();
    assert_eq!((g.boss.as_str(), g.members.len()), ("Ana", 2));
    assert_eq!(yes.people[1].life.shade.gang, *name);
    let no = until(&w, 0, 1, "recrutar", false);
    assert!(no.plots.gangs.is_empty() && no.people[1].life.shade.gang.is_empty());
}
#[test]
fn band_names_never_repeat() {
    let mut w = scene(&["Ana"]);
    for k in 0..60 {
        w.add(&format!("P{k}"), 0, 0);
    }
    for i in 0..61 {
        gang::ensure(&mut w, i);
    }
    assert_eq!(w.plots.gangs.len(), 61);
}
#[test]
fn tribute_fills_the_vault_and_is_shared() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    let name = band(&mut w, &[0, 1]);
    w.people[2].coins = 5;
    let mut paid = until(&w, 0, 2, "cobrar", true);
    assert!(paid.plots.gangs[&name].vault > 0);
    assert!(dread(&paid, 2, 0) > 0 && grudge(&paid, 2, 0) > 0);
    let before = wealth(&paid);
    paid.tick = 7200;
    gang::upkeep(&mut paid);
    assert_eq!(paid.plots.gangs[&name].vault, 0);
    assert_eq!(before, wealth(&paid));
    let no = until(&w, 0, 2, "cobrar", false);
    assert!(grudge(&no, 0, 2) >= 20 && grudge(&no, 1, 2) >= 10);
}
#[test]
fn tribute_never_takes_the_last_food() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    band(&mut w, &[0, 1]);
    w.people[2].bag = [3, 0, 0];
    let t = Temper::of(&w.people[0]);
    assert!(gang::chances(&w, 0, &t, &[2]).iter().all(|d| d.act != "cobrar"));
    assert!(bundle(&w.people[2], 1, &[]).is_none());
}
#[test]
fn coup_changes_the_boss_or_expels() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    let name = band(&mut w, &[0, 1, 2]);
    dark(&mut w, 1);
    let yes = until(&w, 1, 0, "golpe", true);
    assert_eq!(yes.plots.gangs[&name].boss, "Davi");
    assert!(grudge(&yes, 0, 1) >= 40);
    let no = until(&w, 1, 0, "golpe", false);
    assert_eq!(no.plots.gangs[&name].boss, "Ana");
    assert!(no.people[1].life.shade.gang.is_empty());
}
#[test]
fn leaving_and_death_of_the_boss() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    let name = band(&mut w, &[0, 1, 2]);
    let g = w.plots.gangs.get_mut(&name).unwrap();
    g.vault = 7;
    g.stash.insert("Peixe".into(), 3);
    let mut w = until(&w, 2, 0, "romper", true);
    assert!(w.people[2].life.shade.gang.is_empty());
    gang::defect(&mut w, 2, &name);
    let before = wealth(&w);
    w.people[0].hp = 0;
    w.tick = 5020;
    gang::upkeep(&mut w);
    let g = &w.plots.gangs[&name];
    assert!(g.boss != "Ana" && g.members.len() == 2);
    // Sobra um só: o bando acaba e o cofre volta para ele.
    w.people[1].hp = 0;
    gang::upkeep(&mut w);
    assert!(w.plots.gangs.is_empty());
    assert_eq!(before, wealth(&w));
    assert!(w.people[2].coins == 7 && w.people[2].life.shade.gang.is_empty());
}
#[test]
fn renamed_member_stays_and_unknown_names_go() {
    let mut w = scene(&["Ana", "Davi"]);
    let name = band(&mut w, &[0, 1]);
    w.people[0].name = "Ana Rosa".into();
    w.plots.gangs.get_mut(&name).unwrap().members.push("Fantasma".into());
    gang::upkeep(&mut w);
    let g = &w.plots.gangs[&name];
    assert_eq!((g.boss.as_str(), g.members.len()), ("Ana Rosa", 2));
}
#[test]
fn rumor_hurts_then_backfires() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    dark(&mut w, 0);
    w.people[0].life.shade.grudge.insert("Bia".into(), 60);
    w.people[1].trust.insert("Bia".into(), 3);
    let hit = until(&w, 0, 1, "boato", true);
    assert!(trust(&hit, 1, 2) == 0 && grudge(&hit, 1, 2) > 0);
    assert!(!hit.plots.events[0].known);
    until(&w, 0, 1, "boato", false);
    // O boato corre e um dia topa com a própria Bia.
    let mut w = hit;
    for _ in 0..400 {
        w.tick += 30;
        for p in &mut w.people {
            for s in &mut p.life.shade.secrets {
                s.at = w.tick - 30;
            }
        }
        whisper::upkeep(&mut w);
        if w.plots.events.iter().any(|e| e.target == "Bia" && !e.ok) {
            break;
        }
    }
    let e = &w.plots.events[0];
    assert!(e.known && e.who == "Ana" && e.target == "Bia");
    assert!(grudge(&w, 1, 0) > 0 && w.people[0].life.shade.notoriety > 0);
}
#[test]
fn rumor_can_end_a_partnership() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    for (a, b) in [(1, "Bia"), (2, "Davi")] {
        w.people[a].life.partners.push(b.into());
        w.people[a].ties.insert(b.into(), 5);
    }
    assert!(split(&mut w, 1, 2));
    assert!(w.people[1].life.partners.is_empty() && w.people[2].life.partners.is_empty());
    assert_eq!(w.people[1].ties["Bia"], 1);
}
#[test]
fn blackmail_pays_or_exposes() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    dark(&mut w, 0);
    learn(&mut w.people[0], "Davi", "roubar", "Bia", 10);
    let t = Temper::of(&w.people[0]);
    assert!(chances(&w, 0, &t).iter().any(|c| c.act == "chantagear"));
    let yes = until(&w, 0, 1, "chantagear", true);
    assert!(grudge(&yes, 1, 0) > 0);
    let no = until(&w, 0, 1, "chantagear", false);
    assert!(no.people[0].life.shade.secrets.is_empty());
    assert!(grudge(&no, 2, 1) > 0, "a vítima do roubo fica sabendo");
}
#[test]
fn bribe_erases_the_secret_or_is_told() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    learn(&mut w.people[1], "Ana", "roubar", "Bia", 10);
    let yes = until(&w, 0, 1, "subornar", true);
    assert!(yes.people[1].life.shade.secrets.is_empty());
    let no = until(&w, 0, 1, "subornar", false);
    assert_eq!(no.people[1].life.shade.secrets.len(), 1);
    assert!(no.plots.events[0].known);
}
fn wood() -> Land {
    let mut w = scene(&["Ana", "Davi", "Bia", "Caio"]);
    dark(&mut w, 0);
    w.people[0].life.ambition = "controlar o comércio clandestino de madeira".into();
    w.people[0].goods.insert("Tábua".into(), 12);
    w.people[0].coins = 20;
    w.people[1].goods.insert("Tábua".into(), 10);
    w.people[2].bag = [3, 0, 2];
    w
}
#[test]
fn monopoly_raises_prices_and_falls() {
    let w = wood();
    let t = Temper::of(&w.people[0]);
    let c = chances(&w, 0, &t);
    assert!(c.iter().any(|c| c.act == "monopolizar" && c.why.contains("madeira")), "{c:?}");
    let mut w = until(&w, 0, 1, "monopolizar", true);
    assert_eq!(w.plots.gangs.values().next().unwrap().grip, "madeira");
    let shop = &w.people[0];
    assert!(shop.life.shade.squeeze >= 1);
    let mut free = shop.clone();
    free.life.shade = Default::default();
    assert!(economy::quote_board(shop).0 > economy::quote_board(&free).0);
    // Quem não tem madeira paga mais caro no balcão.
    let (coins, rich) = (w.people[0].coins, wealth(&w));
    w.people[2].coins = 0;
    w.people[2].goods.insert("Pedra".into(), 20);
    let spent = wealth(&w);
    w.tick = 5010;
    market::upkeep(&mut w);
    assert!(w.people[2].boards() == 1 && w.people[2].goods["Pedra"] <= 16);
    assert_eq!(spent, wealth(&w));
    assert!(rich[COINS] >= coins);
    // Estoque acaba, domínio acaba.
    let mut gone: Land = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    gone.people[0].goods.insert("Tábua".into(), 0);
    gone.people[0].bag[1] = 0;
    market::upkeep(&mut gone);
    assert!(gone.people.iter().all(|p| p.life.shade.squeeze == 0));
    // Vizinhos fartos derrubam o preço.
    for k in [1, 2] {
        w.people[k].life.shade.grudge.insert("Ana".into(), 70);
    }
    let before = wealth(&w);
    market::upkeep(&mut w);
    assert!(w.plots.gangs.values().all(|g| g.grip.is_empty()));
    assert_eq!(before, wealth(&w));
    assert!(!w.plots.events[0].ok && w.plots.events[0].known);
}
#[test]
fn hungry_neighbour_is_fed_even_without_money() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    w.people[0].goods.insert("Peixe".into(), 20);
    let name = gang::ensure(&mut w, 0);
    w.plots.gangs.get_mut(&name).unwrap().grip = "comida".into();
    w.people[1].bag = [0; 3];
    w.people[1].hunger = 75;
    market::upkeep(&mut w);
    assert_eq!(count(&w.people[1], "Peixe"), 1);
}
#[test]
fn monopoly_changes_the_fruit_and_wood_trade() {
    let mut w = scene(&["Ana", "Davi"]);
    w.people[0].bag = [4, 0, 0];
    w.people[1].bag = [0, 4, 0];
    w.people[1].hunger = 40;
    w.people[0].life.shade.hold = "comida".into();
    w.people[0].life.shade.squeeze = 2;
    let (a, b) = w.people.split_at_mut(1);
    economy::trade(&mut a[0], &mut b[0], 1);
    assert_eq!((w.people[0].bag, w.people[1].bag), ([3, 3, 0], [1, 1, 0]));
}
#[test]
fn peaceful_people_see_almost_nothing() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    for p in &mut w.people {
        p.life.identity.value = 3;
        p.life.identity.points[7] = 5;
    }
    let t = Temper::of(&w.people[0]);
    // Continuam possíveis para o conselho do jogador, mas ninguém pacífico puxa sozinho.
    let all = chances(&w, 0, &t);
    assert!(!all.is_empty() && all.iter().all(|c| c.weight == 1), "{all:?}");
}

/// Vale social rápido: tramas reais, com caminhada em linha reta e coleta resumida.
fn brisk(seed: u32, days: usize) -> (Land, Tally) {
    let mut tally = Tally::default();
    let mut w = Land::new(seed, false);
    w.settle_fifty();
    let homes: Vec<_> = w.people.iter().map(|p| p.pos).collect();
    while w.tick < days * 1440 {
        w.tick += 1;
        let t = w.tick;
        let gangs: Vec<_> = w.plots.gangs.values().map(|g| g.boss.clone()).collect();
        assert!(gangs.iter().all(|b| find(&w, b).is_some()));
        w.schemes();
        for i in 0..w.people.len() {
            let goal = find(&w, &w.people[i].seek)
                .map(|j| w.people[j].pos)
                .unwrap_or_else(|| {
                    // Passeio de sempre: perto de casa, às vezes até a banda vizinha.
                    let day = chaos(seed, t / 240, i);
                    let span = if day.is_multiple_of(7) { 70 } else { 12 };
                    let (x, y) = xy(homes[i]);
                    index(
                        (x + day / 7 % (2 * span)).saturating_sub(span).min(WIDTH - 1),
                        (y + day / 999 % (2 * span)).saturating_sub(span).min(639),
                    )
                });
            let ((x, y), (u, v)) = (xy(w.people[i].pos), xy(goal));
            let near = distance(w.people[i].pos, goal) <= 2;
            w.people[i].pos = match (near, x.cmp(&u), y.cmp(&v)) {
                (true, ..) => index(x, y),
                (_, std::cmp::Ordering::Less, _) => index(x + 1, y),
                (_, std::cmp::Ordering::Greater, _) => index(x - 1, y),
                (_, _, std::cmp::Ordering::Less) => index(x, y + 1),
                _ => index(x, y - 1),
            };
            if (t + i * 7).is_multiple_of(180) {
                let a = &mut w.people[i];
                a.hunger = (chaos(seed, t, i) % 48) as i32;
                let item = ["Fruta", "Tora", "Tábua", "Peixe", "Minério", "Fruta"][chaos(seed ^ 9, t, i) % 6];
                put(a, item, 2);
                for f in ["Fruta", "Tora"] {
                    take(a, f, 1);
                }
            }
        }
        if t.is_multiple_of(5) {
            for i in 0..w.people.len() {
                for j in 0..i {
                    if w.can_hear(i, j) {
                        let (a, b) = (w.people[i].name.clone(), w.people[j].name.clone());
                        w.people[i].ties.entry(b).or_insert(1);
                        w.people[j].ties.entry(a).or_insert(1);
                    }
                }
            }
        }
        if t.is_multiple_of(60) {
            tally.read(&w);
        }
    }
    (w, tally)
}
#[derive(Default, Debug)]
struct Tally {
    seen: std::collections::BTreeSet<(usize, String, String, String)>,
    count: BTreeMap<(String, bool), usize>,
    texts: Vec<String>,
}
impl Tally {
    fn read(&mut self, w: &Land) {
        for e in w.plots.events.iter().rev() {
            if self.seen.insert((e.at, e.act.clone(), e.who.clone(), e.text.clone())) {
                *self.count.entry((e.act.clone(), e.ok)).or_default() += 1;
                self.texts.push(format!("D{} {} {}", e.at / 1440 + 1, if e.known { "·" } else { "?" }, e.text));
            }
        }
    }
}
#[test]
fn ten_days_of_power() {
    let mut with_band = 0;
    for seed in [518, 7, 42, 1999, 2026, 31337] {
        let (w, tally) = brisk(seed, 10);
        let sizes: Vec<_> = w
            .plots
            .gangs
            .iter()
            .map(|(n, g)| format!("{n} ({}, {}, cofre {}+{})", g.members.len(), g.grip, g.vault, g.stash.values().sum::<u32>()))
            .collect();
        println!("semente {seed}: {sizes:?}\n  {} atos: {:?}", tally.seen.len(), tally.count);
        if seed == 518 {
            tally.texts.iter().rev().take(40).for_each(|t| println!("  {t}"));
        }
        let largest = w.plots.gangs.values().map(|g| g.members.len()).max().unwrap_or(0);
        let met = tally.count.contains_key(&("recrutar".into(), true));
        with_band += usize::from(met);
        assert!(largest <= 10, "o vale virou um bando só");
        let inside: usize = w.plots.gangs.values().map(|g| g.members.len()).sum();
        assert!(inside * 2 < w.people.len(), "metade do vale em bandos");
    }
    assert!(with_band >= 4, "só {with_band} de 6 sementes formaram bando");
}
/// Simulação completa, lenta. `NEXORIA_POWER_TICKS=14400 cargo test full_valley -- --ignored --nocapture`
#[test]
#[ignore]
fn full_valley() {
    let ticks = std::env::var("NEXORIA_POWER_TICKS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1440);
    let seed = std::env::var("NEXORIA_POWER_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(518);
    let mut w = Land::new(seed, false);
    w.settle_fifty();
    // Comparação: o mesmo vale sem trama nenhuma.
    if std::env::var_os("NEXORIA_POWER_OFF").is_some() {
        w.people.iter_mut().for_each(|p| p.life.shade.next = usize::MAX);
    }
    let mut dead = vec![false; 200];
    let (start, mut tally) = (std::time::Instant::now(), Tally::default());
    let (mut spent, mut began) = (std::time::Duration::ZERO, BTreeMap::<String, usize>::new());
    let mut going = vec![false; 200];
    for _ in 0..ticks {
        w.step();
        for (i, p) in w.people.iter().enumerate() {
            if p.hp <= 0 && !dead[i] {
                dead[i] = true;
                println!("morte t{} {} · {} · fome {} sede {} · {:?}", w.tick, p.name, p.action, p.hunger, p.thirst, p.log.iter().take(6).collect::<Vec<_>>());
            }
            let on = p.life.shade.scheme.as_ref();
            if let Some(s) = on.filter(|_| !going[i]) {
                *began.entry(s.act.clone()).or_default() += 1;
            }
            going[i] = on.is_some();
        }
        if w.tick.is_multiple_of(60) {
            tally.read(&w);
        }
        if w.tick.is_multiple_of(30) {
            let s = std::time::Instant::now();
            for i in 0..w.people.len() {
                std::hint::black_box(w.chances(i));
            }
            spent += s.elapsed();
        }
        if w.tick.is_multiple_of(1440) {
            println!("dia {} · {:?} · {} vivos · bandos {:?}", w.tick / 1440, start.elapsed(), w.people.iter().filter(|p| p.hp > 0).count(),
                w.plots.gangs.iter().map(|(n, g)| (n, g.members.len(), &g.grip, g.vault, g.stash.values().sum::<u32>())).collect::<Vec<_>>());
        }
    }
    println!("semente {seed} · {ticks} ticks em {:?} · chances de todos: {:?} por rodada", start.elapsed(), spent / (ticks as u32 / 30).max(1));
    println!("tramas iniciadas {began:?}\nterminadas {:?}\nbandos {:?}", tally.count, w.plots.gangs);
    tally.texts.iter().for_each(|t| println!("  {t}"));
    assert!(w.people.iter().filter(|p| p.hp <= 0).all(|p| p.action != "Inanição"));
}
/// Toda nota de trama passa pelo filtro, qualquer que seja o texto.
#[test]
fn every_plot_note_is_hidden_from_others() {
    let mut w = scene(&["Ana", "Davi", "Bia"]);
    dark(&mut w, 0);
    w.people[0].life.shade.grudge.insert("Bia".into(), 60);
    learn(&mut w.people[0], "Davi", "roubar", "Bia", 10);
    learn(&mut w.people[1], "Ana", "roubar", "Bia", 10);
    let mut banded: Land = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    band(&mut banded, &[0, 1]);
    let mut stock = wood();
    stock.people[1].life.shade.grudge.clear();
    let mut seen = 0;
    for (base, act, i, j) in [
        (&w, "recrutar", 0, 1), (&w, "boato", 0, 1), (&w, "chantagear", 0, 1), (&w, "subornar", 0, 1),
        (&banded, "cobrar", 0, 2), (&banded, "golpe", 1, 0), (&banded, "romper", 1, 0), (&stock, "monopolizar", 0, 1),
    ] {
        for ok in [true, false] {
            if act == "romper" && !ok {
                continue;
            }
            let after = until(base, i, j, act, ok);
            let a = &after.people[i];
            // Quem age esconde tudo: diário, marcos e contexto.
            for line in a.log.iter().filter(|l| !l.contains("Cheguei ao vale") && !l.contains("Minha parceria")) {
                assert!(line.contains(SECRET) && guide::private(line), "{act}: {line}");
                seen += 1;
            }
            assert!(a.life.milestones.iter().all(|m| !m.2.contains(SECRET) || guide::private(&m.2)));
            let mut mind = after.mind_context(i);
            guide::hush(&mut mind);
            assert!(!mind.to_string().contains(SECRET), "{act}");
            for other in 0..after.people.len() {
                let mut all = json!([after.mind_context(other), after.people[other].recall(act, 0)]);
                guide::discreet(&mut all);
                assert!(!all.to_string().contains(SECRET));
            }
            // Quem aceitou suborno ou pagou chantagem também não conta.
            if ok && matches!(act, "subornar" | "chantagear" | "recrutar") {
                assert!(after.people[j].log[0].contains(SECRET), "{}", after.people[j].log[0]);
            }
        }
    }
    assert!(seen >= 15);
    // Mudar só o que está na cabeça do outro não muda as possibilidades de Ana.
    let t = Temper::of(&w.people[0]);
    let before = chances(&w, 0, &t);
    let s = &mut w.people[1].life.shade;
    s.secrets.clear();
    s.grudge.insert("Ana".into(), 90);
    s.grudge.insert("Bia".into(), 90);
    s.dread.insert("Ana".into(), 90);
    s.scheme = Some(Scheme::default());
    s.tips.push_front(Tip { act: "matar".into(), target: "Ana".into(), ..Default::default() });
    assert_eq!(before, chances(&w, 0, &t));
    assert!(before.iter().all(|c| c.act != "subornar"), "Ana não percebeu testemunha");
    w.people[0].life.shade.seen_by.insert("Davi".into(), 4000);
    assert!(chances(&w, 0, &t).iter().any(|c| c.act == "subornar"));
}
