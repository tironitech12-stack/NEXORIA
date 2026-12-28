use super::*;

/// Campo aberto, sem lobo, com `n` adultos lado a lado.
fn field(n: usize) -> Land {
    let mut w = Land::new(518, false);
    w.tiles.fill(0);
    w.animals = vec![AREA; 25];
    w.animal_kinds = vec![0; 25];
    for (k, name) in ["Ana", "Davi", "Bia", "Caio"].iter().take(n).enumerate() {
        w.add(name, 0, 0);
        w.people[k].pos = 20 * 64 + 20 + k;
        w.people[k].hunger = 10;
        w.people[k].thirst = 10;
        w.people[k].bag = [3, 5, 5];
        w.people[k].coins = 4;
    }
    for i in 0..n {
        for j in 0..n {
            if i != j {
                let other = w.people[j].name.clone();
                w.people[i].ties.insert(other, 3);
            }
        }
    }
    w
}
fn shape(w: &mut Land, i: usize, honor: u8, courage: u8, violence: u8) {
    let p = &mut w.people[i].life.identity.points;
    p[6] = courage;
    p[7] = honor;
    p[9] = violence;
}
fn hate(w: &mut Land, i: usize, j: usize, n: u8) {
    let other = w.people[j].name.clone();
    w.people[i].life.shade.grudge.insert(other, n);
}
fn go(w: &mut Land, act: &str, i: usize, j: usize) {
    let s = Scheme {
        act: act.into(),
        target: w.people[j].name.clone(),
        ..Default::default()
    };
    assert!(super::act(w, i, j, &s));
}
fn weight(w: &Land, i: usize, act: &str) -> u8 {
    let m = Temper::of(&w.people[i]);
    super::chances(w, i, &m)
        .iter()
        .filter(|c| c.act == act)
        .map(|c| c.weight)
        .max()
        .unwrap_or(0)
}
/// Tudo o que existe nas bolsas, somado.
fn wealth(w: &Land) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::<String, u64>::new();
    let mut add = |k: &str, n: u64| *all.entry(k.into()).or_default() += n;
    for a in &w.people {
        for k in 0..3 {
            add(["fruta", "madeira", "fibra"][k], a.bag[k] as u64);
        }
        add("pedra", a.stone as u64);
        add("moeda", a.coins as u64);
        add("faca", a.knife as u64);
        add("machado", a.axe as u64);
        a.goods.iter().for_each(|(k, n)| add(k, *n as u64));
        a.tools.iter().for_each(|k| add(k, 1));
    }
    all
}
/// Repete a cena em ticks diferentes até ver sucesso e falha; confere que nada foi criado ou perdido.
fn both_ways(act: &str, build: impl Fn() -> Land) -> (Land, Land) {
    let (mut good, mut bad) = (None, None);
    let mut w = build();
    let people = w.people.clone();
    for t in 1..1500 {
        // Montar o vale é caro; só as pessoas e a crônica mudam entre tentativas.
        w.people = people.clone();
        w.plots = Default::default();
        w.tick = t;
        let before = wealth(&w);
        go(&mut w, act, 0, 1);
        assert_eq!(before, wealth(&w), "{act} no tick {t}");
        let e = w.plots.events.iter().find(|e| e.act == act).expect("relato");
        assert!(!e.text.is_empty() && !e.text.contains('{'), "{}", e.text);
        let slot = if e.ok { &mut good } else { &mut bad };
        if slot.is_none() {
            let mut copy = build();
            copy.people = w.people.clone();
            copy.plots = w.plots.clone();
            copy.tick = t;
            *slot = Some(copy);
        }
        if good.is_some() && bad.is_some() {
            break;
        }
    }
    (good.expect("algum sucesso"), bad.expect("alguma falha"))
}

#[test]
fn stealing_moves_things_or_fails() {
    let build = || {
        let mut w = field(3);
        w.people[0].bag[0] = 0;
        w.people[0].hunger = 60;
        w
    };
    let (good, bad) = both_ways("roubar", build);
    assert!(good.people[0].bag[0] > 0 && good.people[0].life.shade.thefts == 1);
    assert_eq!(bad.people[1].bag[0], 3);
    assert!(bad.people[1].life.shade.grudge["Ana"] >= 30);
    assert_eq!(bad.people[1].life.shade.secrets[0].who, "Ana");
}
#[test]
fn unseen_theft_stays_unknown() {
    let hidden = (1..400).find_map(|t| {
        let mut w = field(2);
        w.people[0].bag[0] = 0;
        w.people[0].hunger = 60;
        w.tick = t;
        go(&mut w, "roubar", 0, 1);
        (!w.plots.events[0].known).then_some(w)
    });
    let w = hidden.expect("um furto sem testemunha");
    assert!(w.people[1].life.shade.secrets.is_empty(), "desconfiança não é prova");
    assert_eq!(w.people[0].life.shade.notoriety, 0);
    assert!(w.people[1].log.iter().any(|l| l.contains("Não sei quem")));
}
#[test]
fn full_bag_keeps_the_rest_with_the_owner() {
    let mut w = field(2);
    w.people[0].stone = 254;
    w.people[1].stone = 9;
    assert_eq!(loot::shift(&mut w, 1, 0, &loot::Loot::Stone, 5), 1);
    assert_eq!((w.people[0].stone, w.people[1].stone), (255, 8));
    assert_eq!(loot::shift(&mut w, 1, 0, &loot::Loot::Stone, 5), 0);
    w.people[1].tools.push("Lança".into());
    let spear = loot::Loot::Tool("Lança".into());
    assert_eq!(loot::shift(&mut w, 1, 0, &spear, 9), 1);
    assert!(w.people[0].has("Lança") && !w.people[1].has("Lança"));
}
#[test]
fn threats_can_work_or_backfire() {
    let build = || {
        let mut w = field(2);
        shape(&mut w, 0, 0, 3, 5);
        w.people[1].coins = 20;
        w
    };
    let (good, _) = both_ways("ameacar", build);
    assert!(good.people[0].coins > 4);
    assert!(good.people[1].life.shade.dread["Ana"] >= 25);
}
#[test]
fn fights_hurt_but_do_not_kill() {
    let (good, bad) = both_ways("brigar", || field(3));
    for w in [&good, &bad] {
        assert!(w.people.iter().all(|p| p.hp >= 15));
        assert!(w.people[2].life.shade.secrets.iter().any(|s| s.who == "Ana"));
    }
    assert!(bad.people[0].life.wound > 0 && bad.people[0].hp < 100);
    let mut w = field(2);
    w.people[1].hp = 5;
    go(&mut w, "brigar", 0, 1);
    assert_eq!(w.people[1].hp, 5);
}
#[test]
fn revenge_closes_the_account() {
    let build = || {
        let mut w = field(2);
        hate(&mut w, 0, 1, 60);
        w.people[0].life.betrayed = Some("Davi".into());
        w
    };
    let (good, bad) = both_ways("vingar", build);
    assert!(good.people[0].life.shade.grudge.get("Davi").copied().unwrap_or(0) < 30);
    assert!(good.people[0].life.betrayed.is_none());
    assert!(bad.people[0].life.shade.grudge["Davi"] > 40);
    assert!(good.people[1].life.shade.grudge["Ana"] > 0, "o ciclo pode continuar");
}
#[test]
fn killing_leaves_a_clean_and_named_death() {
    let build = || {
        let mut w = field(3);
        shape(&mut w, 0, 0, 5, 5);
        w.people[0].tools.push("Lança".into());
        w.people[2].life.partners.push("Davi".into());
        w.people[2].seek = "Davi".into();
        w.people[2].life.shade.scheme = Some(Scheme {
            act: "reconciliar".into(),
            target: "Davi".into(),
            ..Default::default()
        });
        w
    };
    let (good, bad) = both_ways("matar", build);
    assert!(bad.people[1].hp >= 8 && bad.people[1].life.shade.slain_by.is_empty());
    let dead = &good.people[1];
    assert_eq!(dead.hp, 0);
    assert_eq!(dead.life.shade.slain_by, "Ana");
    assert!(dead.log[0].contains("Fim da vida · Morte violenta, por Ana"));
    assert!(dead.life.shade.scheme.is_none() && dead.life.pact.is_none());
    let friend = &good.people[2];
    assert!(friend.seek.is_empty() && friend.life.shade.scheme.is_none());
    assert!(friend.life.shade.grudge["Ana"] >= 90);
    assert_eq!(good.people[0].life.shade.kills, 1);
    // Com testemunha, os pertences ficam no corpo.
    assert_eq!(dead.bag, [3, 5, 5]);
    let mut w = good;
    w.step();
    assert!(!w.people[1].log.iter().any(|l| l.contains("Velhice")));
    assert_eq!(w.people[1].action, "Morte violenta");
    assert!(weight(&w, 2, "matar") > 0, "quem perdeu alguém pode querer vingança");
}
#[test]
fn a_killer_alone_may_take_the_belongings() {
    let found = (1..600).find_map(|t| {
        let mut w = field(2);
        shape(&mut w, 0, 0, 5, 5);
        w.people[1].tools.push("Arco".into());
        w.tick = t;
        let before = wealth(&w);
        go(&mut w, "matar", 0, 1);
        assert_eq!(before, wealth(&w));
        (w.people[1].hp == 0).then_some(w)
    });
    let w = found.expect("uma morte");
    assert_eq!(w.people[0].coins, 8);
    assert!(w.people[0].has("Arco"));
    assert!(!w.plots.events[0].known);
}
fn player_dies(violence: u8, warned: bool) -> Option<Land> {
    let mut w = field(2);
    shape(&mut w, 0, 0, 5, violence);
    w.people[0].tools.push("Lança".into());
    let p = &mut w.people[1];
    p.player = true;
    p.manual = "parar".into();
    p.walk = Some(99);
    p.hail_who = Some(0);
    p.lead = "Ana".into();
    if warned {
        p.life.shade.dread.insert("Ana".into(), 10);
    }
    let people = w.people.clone();
    for t in 1..800 {
        w.people = people.clone();
        w.tick = t;
        go(&mut w, "matar", 0, 1);
        if w.people[1].hp == 0 {
            return Some(w);
        }
    }
    None
}
#[test]
fn players_really_die() {
    let w = player_dies(5, false).expect("assassino de verdade não avisa");
    let p = &w.people[1];
    assert_eq!(p.life.shade.slain_by, "Ana");
    assert!(p.log[0].contains("Fim da vida · Morte violenta"));
    assert!(p.manual.is_empty() && p.walk.is_none() && p.hail_who.is_none() && p.lead.is_empty());
    // Quem não é assassino só mata o jogador depois de algum sinal.
    assert!(player_dies(3, false).is_none());
    assert!(player_dies(3, true).is_some());
}
#[test]
fn players_are_warned_about_deep_grudges() {
    let mut w = field(2);
    w.people[1].player = true;
    hate(&mut w, 0, 1, 80);
    w.tick = 60;
    super::upkeep(&mut w);
    assert!(w.people[1].log[0].starts_with("D1") && w.people[1].log[0].contains("Cuidado · Ana")
        || w.people[1].log[0].contains("Ana anda falando"));
    let lines = w.people[1].log.len();
    w.tick = 120;
    super::upkeep(&mut w);
    assert_eq!(w.people[1].log.len(), lines, "um aviso basta");
}
#[test]
fn denouncing_costs_the_culprit_their_name() {
    let build = || {
        let mut w = field(4);
        let s = Secret {
            who: "Davi".into(),
            act: "roubar".into(),
            victim: "Bia".into(),
            at: 0,
        };
        w.people[0].life.shade.secrets.push_front(s);
        w.people[2].trust.insert("Davi".into(), 40);
        w
    };
    let (good, bad) = both_ways("denunciar", build);
    assert!(good.people[1].life.shade.notoriety >= 14);
    assert!(good.people[2].trust["Davi"] < 40);
    assert!(good.people[2].life.shade.grudge["Davi"] >= 30);
    assert_eq!(bad.people[1].life.shade.notoriety, 0);
    for w in [good, bad] {
        assert!(w.people[0].life.shade.secrets.is_empty());
        assert!(w.people[1].life.shade.grudge["Ana"] > 0);
    }
}
#[test]
fn protecting_can_stop_the_hunter() {
    let build = || {
        let mut w = field(3);
        w.people[0].life.partners.push("Davi".into());
        w.people[2].action = "Indo encontrar Davi".into();
        w.people[2].life.shade.notoriety = 20;
        w.people[2].life.shade.scheme = Some(Scheme {
            act: "matar".into(),
            target: "Davi".into(),
            until: 9999,
            ..Default::default()
        });
        w
    };
    assert!(weight(&build(), 0, "proteger") > 20);
    let (good, bad) = both_ways("proteger", build);
    assert!(good.people[2].life.shade.scheme.is_none());
    assert!(bad.people[2].life.shade.scheme.is_some() && bad.people[0].hp < 100);
}
#[test]
fn making_peace_lowers_the_grudge() {
    let build = || {
        let mut w = field(2);
        hate(&mut w, 0, 1, 40);
        hate(&mut w, 1, 0, 60);
        w
    };
    let (good, bad) = both_ways("reconciliar", build);
    assert!(!good.people[0].life.shade.grudge.contains_key("Davi"));
    assert_eq!(good.people[1].life.shade.grudge["Ana"], 10);
    assert_eq!(bad.people[1].life.shade.grudge["Ana"], 55);
}
#[test]
fn reasons_are_needed_and_character_decides() {
    let mut w = field(2);
    let m = Temper::of(&w.people[0]);
    assert!(super::chances(&w, 0, &m).is_empty(), "sem motivo, sem trama");
    // Rancor fundo tenta gente comum pouco; honra e empatia no máximo derrubam de vez.
    hate(&mut w, 0, 1, 80);
    let common = weight(&w, 0, "matar");
    shape(&mut w, 0, 5, 2, 0);
    let kind = weight(&w, 0, "matar");
    shape(&mut w, 0, 0, 5, 5);
    let cruel = weight(&w, 0, "matar");
    assert!(kind < common && common < cruel, "{kind} {common} {cruel}");
    // Índole assassina não precisa de rancor.
    w.people[0].life.shade.grudge.clear();
    assert!(weight(&w, 0, "matar") >= 25);
    shape(&mut w, 0, 2, 2, 2);
    assert_eq!(weight(&w, 0, "matar"), 0);
}
#[test]
fn weak_reasons_stay_open_to_advice() {
    let mut w = field(2);
    hate(&mut w, 0, 1, 30);
    assert_eq!(weight(&w, 0, "matar"), 1, "gente comum, mágoa pequena");
    w.people[0].life.shade.grudge.clear();
    w.people[0].life.shade.tips.push_front(Tip {
        act: "matar".into(),
        target: "Davi".into(),
        ..Default::default()
    });
    assert_eq!(weight(&w, 0, "matar"), 1, "o conselho abre a possibilidade, não decide");
    // Pacífico continua com o veto do temperamento.
    shape(&mut w, 0, 5, 2, 0);
    assert!(w.chances(0).iter().all(|c| c.act != "matar"));
}
#[test]
fn reasons_use_only_what_the_person_can_know() {
    let mut w = field(3);
    let m = Temper::of(&w.people[0]);
    // O que está só na cabeça dos outros não muda nada para Ana.
    hate(&mut w, 1, 0, 90);
    let s = Secret {
        who: "Ana".into(),
        act: "roubar".into(),
        victim: "Bia".into(),
        at: 0,
    };
    w.people[1].life.shade.secrets.push_front(s);
    w.people[0].life.partners.push("Davi".into());
    w.people[2].life.shade.scheme = Some(Scheme {
        act: "matar".into(),
        target: "Davi".into(),
        ..Default::default()
    });
    assert!(super::chances(&w, 0, &m).is_empty());
    // Perceber que foi visto abre a porta para calar a testemunha.
    w.people[0].life.shade.seen_by.insert("Davi".into(), 0);
    assert!(weight(&w, 0, "ameacar") > 0 && weight(&w, 0, "matar") == 1);
}
#[test]
fn guilty_notes_stay_secret() {
    let mut w = field(3);
    shape(&mut w, 0, 0, 5, 5);
    w.people[0].tools.push("Lança".into());
    let people = w.people.clone();
    for t in 1..400 {
        w.people = people.clone();
        w.tick = t;
        go(&mut w, "matar", 0, 1);
        assert!(w.people[0].log[0].contains(SECRET), "{}", w.people[0].log[0]);
        if w.people[1].hp == 0 {
            assert!(w.people[2].log[0].contains(SECRET));
            assert!(w.people[0].life.shade.seen_by.contains_key("Bia"));
            return;
        }
    }
    panic!("nenhuma morte");
}
#[test]
fn a_murderous_prompt_leads_there() {
    let mut w = field(2);
    w.people[0].prompt = "Sou um assassino cruel, sem piedade, e quero matar meus rivais.".into();
    assert!(weight(&w, 0, "matar") >= 40);
}
#[test]
fn an_unseen_killer_stays_unnamed() {
    let mut w = field(2);
    w.people[1].life.shade.slain_by = "Ana".into();
    assert_eq!(w.folk()[1]["slain_by"], "");
    w.people[1].life.shade.exposed = true;
    assert_eq!(w.folk()[1]["slain_by"], "Ana");
}
/// Vila padrão com dois assassinos e um chefe de máfia, todos com prompt escrito por jogador.
#[test]
#[ignore = "leva vários minutos; NEXORIA_DIAS muda a duração"]
fn dark_prompts_in_a_whole_valley() {
    let days = std::env::var("NEXORIA_DIAS").ok().and_then(|d| d.parse().ok()).unwrap_or(5);
    let runs: Vec<_> = [518, 77, 2024]
        .map(|seed| {
            std::thread::spawn(move || {
                let mut w = Land::new(seed, false);
                w.settle_fifty();
                let mut cast = vec![];
                for (k, text) in [
                    "Sou um assassino cruel, sem piedade, e quero matar meus rivais.",
                    "Mato quem me trair. Adoro uma briga, resolvo na porrada.",
                    "Sou chefe da máfia. Quero dominar o vale, cobrar proteção e mandar em todos.",
                ].iter().enumerate() {
                    let i = (0..w.people.len()).filter(|&i| w.schemer(i)).nth(k * 7).unwrap();
                    w.people[i].prompt = (*text).into();
                    cast.push(w.people[i].name.clone());
                }
                let mut count = BTreeMap::<String, usize>::new();
                let mut story = vec![];
                for _ in 0..days * 1440 {
                    w.step();
                    let t = w.tick;
                    for e in w.plots.events.iter().take_while(|e| e.at == t) {
                        *count.entry(format!("{}{}", e.act, if e.ok { "" } else { " (falhou)" })).or_default() += 1;
                        if cast.contains(&e.who) || e.act == "matar" {
                            story.push(format!("  D{} · {} · {}", t / 1440 + 1, e.who, e.text));
                        }
                    }
                }
                let slain: Vec<_> = w.people.iter().filter(|p| !p.life.shade.slain_by.is_empty())
                    .map(|p| format!("{} por {}", p.name, p.life.shade.slain_by)).collect();
                let gangs: Vec<_> = w.plots.gangs.iter().map(|(n, g)| (n.clone(), g.boss.clone(), g.members.len())).collect();
                println!("vale {seed} · {days} dias · elenco {cast:?}\n  {count:?}\n  mortos: {slain:?} · vivos {}/{} · bandos {gangs:?}\n{}",
                    w.living(), w.people.len(), story.join("\n"));
                assert!(w.living() * 2 > w.people.len());
                assert!(w.people.iter().all(|p| p.adult || p.life.shade.slain_by.is_empty()));
            })
        })
        .into_iter()
        .map(|r| r.join())
        .collect();
    assert!(runs.iter().all(|r| r.is_ok()));
}
#[test]
fn children_are_never_touched() {
    let mut w = field(3);
    shape(&mut w, 0, 0, 5, 5);
    w.people[1].adult = false;
    hate(&mut w, 0, 1, 100);
    hate(&mut w, 1, 0, 100);
    let m = Temper::of(&w.people[0]);
    assert!(super::chances(&w, 0, &m).iter().all(|c| c.target != 1));
    assert!(w.chances(1).is_empty());
    assert!(!w.witnesses(0, 2).contains(&1));
}
#[test]
fn time_wears_feelings_down() {
    let mut w = field(2);
    hate(&mut w, 0, 1, 2);
    w.people[0].life.shade.dread.insert("Davi".into(), 1);
    w.people[0].life.shade.notoriety = 5;
    for t in [60, 120] {
        w.tick = t;
        super::upkeep(&mut w);
    }
    let shade = &w.people[0].life.shade;
    assert!(shade.grudge.is_empty() && shade.dread.is_empty());
    assert_eq!(shade.notoriety, 4);
}
#[test]
fn a_hungry_person_walks_to_the_food() {
    let mut w = field(2);
    w.people[0].hunger = 60;
    w.people[0].bag[0] = 0;
    w.people[1].pos += 9;
    let c = Chance {
        act: "roubar",
        target: 1,
        weight: 50,
        why: "fome".into(),
    };
    w.begin(0, c, "teste");
    for _ in 0..60 {
        w.step();
    }
    assert!(w.plots.events.iter().any(|e| e.act == "roubar"), "{:?}", w.people[0].log);
}

/// Vive `days` dias numa vila padrão e devolve quantos relatos houve de cada ato.
/// Com `calm`, ninguém trama: serve para separar o que é das tramas do que já era do vale.
fn live(seed: u32, days: usize, calm: bool) -> (Land, BTreeMap<String, usize>) {
    let started = std::time::Instant::now();
    let mut w = Land::new(seed, false);
    w.settle_fifty();
    let mut count = BTreeMap::<String, usize>::new();
    let mut lines = std::collections::BTreeSet::new();
    let mut story = vec![];
    // Menor alcance da crônica cheia: o poder consulta até 2 dias para trás.
    let mut reach = usize::MAX;
    for _ in 0..days * 1440 {
        if calm {
            w.people.iter_mut().for_each(|p| p.life.shade.next = usize::MAX);
        }
        w.step();
        let t = w.tick;
        if w.plots.events.len() == EVENTS {
            reach = reach.min(t - w.plots.events[EVENTS - 1].at);
        }
        for e in w.plots.events.iter().take_while(|e| e.at == t) {
            let ok = if e.ok { "" } else { " (falhou)" };
            *count.entry(format!("{}{ok}", e.act)).or_default() += 1;
            lines.insert(e.text.clone());
            story.push(format!("  D{} · {}", t / 1440 + 1, e.text));
        }
    }
    let slain = w.people.iter().filter(|p| !p.life.shade.slain_by.is_empty()).count();
    let alive = w.people.iter().filter(|p| p.hp > 0).count();
    let dead: Vec<_> = w
        .people
        .iter()
        .filter(|p| p.hp <= 0)
        .map(|p| format!("{} ({})", p.name, p.action))
        .collect();
    println!(
        "vale {seed} · sem tramas: {calm} · {days} dias · {count:?}\n  mortes violentas {slain} · vivos {alive}/{} · \
         {} frases distintas · {:?}\n  mortes: {dead:?}\n{}",
        w.people.len(),
        lines.len(),
        started.elapsed(),
        story.join("\n")
    );
    println!("  crônica cheia alcança {reach} ticks");
    assert!(reach >= 2880, "os acontecimentos inundaram a crônica");
    // Morte violenta em até 10% dos moradores, e nunca de criança.
    assert!(slain * 10 <= w.people.len(), "{slain} mortes violentas");
    assert!(w.people.iter().all(|p| p.adult || p.life.shade.slain_by.is_empty()));
    (w, count)
}
/// Um dia só, para caber na suíte. Dez dias: `cargo test ten_days -- --ignored --nocapture`.
#[test]
fn a_day_in_the_valley() {
    let (w, _) = live(518, 1, false);
    assert!(w.people.iter().all(|p| p.hp > 0 || !p.life.shade.slain_by.is_empty()));
}
#[test]
#[ignore = "leva vários minutos; NEXORIA_DIAS muda a duração"]
fn ten_days_in_three_valleys() {
    let days = std::env::var("NEXORIA_DIAS").ok().and_then(|d| d.parse().ok()).unwrap_or(10);
    let runs: Vec<_> = [(518, false), (77, false), (2024, false), (77, true)]
        .map(|(seed, calm)| std::thread::spawn(move || (calm, live(seed, days, calm).1)))
        .into_iter()
        .map(|run| run.join().expect("vale inteiro"))
        .collect();
    for (calm, count) in runs {
        let total = count.values().sum::<usize>();
        assert!(if calm { total == 0 } else { total >= days }, "{total} acontecimentos");
    }
}

fn armed(w: &mut Land, i: usize, name: &str) {
    let a = &mut w.people[i];
    for item in ["Tábua", "Cabo", "Metal"] {
        a.goods.insert(item.into(), 100);
    }
    a.bag[1] += 10;
    a.bag[2] += 10;
    a.stone += 10;
    assert!(a.propose_creation(name, ""));
    a.finish_creation(1, &mut w.tiles);
}
/// Quantas vezes, em muitos ticks, um ataque mortal mata.
fn deaths(attacker: &str, defence: &[&str]) -> usize {
    let mut base = field(2);
    shape(&mut base, 0, 0, 5, 5);
    if !attacker.is_empty() {
        armed(&mut base, 0, attacker);
    }
    for name in defence {
        armed(&mut base, 1, name);
        base.people[1].pos += 3;
    }
    base.people[1].pos = base.people[0].pos + 1;
    // De dia: à noite um assassino decidido quase não erra, com qualquer arma.
    // Um vale só, repetido: criar um novo a cada tentativa é caro.
    let mut w = field(2);
    (600..900)
        .filter(|&t| {
            w.people = base.people.clone();
            w.tick = t;
            go(&mut w, "matar", 0, 1);
            w.people[1].hp == 0
        })
        .count()
}
#[test]
fn built_weapons_and_armour_count_in_a_fight() {
    let bare = deaths("", &[]);
    let wood = deaths("Espada de madeira", &[]);
    let iron = deaths("Espada de ferro", &[]);
    assert!(bare < wood && wood < iron, "{bare} {wood} {iron}");
    assert!(iron < 300, "a melhor arma não é morte certa");
    let guarded = deaths("Espada de ferro", &["Armadura de ferro", "Escudo de ferro"]);
    assert!(guarded < iron, "{guarded} {iron}");
}
#[test]
fn a_weapon_is_looted_from_the_body() {
    let found = (1..600).find_map(|t| {
        let mut w = field(2);
        shape(&mut w, 0, 0, 5, 5);
        armed(&mut w, 1, "Espada de ferro");
        w.people[1].pos = w.people[0].pos + 1;
        w.tick = t;
        go(&mut w, "matar", 0, 1);
        (w.people[1].hp == 0).then_some(w)
    });
    let w = found.expect("uma morte");
    assert!(w.people[0].weapon_made().is_some());
    assert!(w.people[1].weapon_made().is_none());
}
