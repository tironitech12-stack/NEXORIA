use super::*;

const WARLIKE: &str = "Sou violento e agressivo, adoro guerra e não tenho medo de nada.";
const PEACEFUL: &str = "Não mato ninguém. Odeio violência e guerra.";

/// Dois reinos vizinhos: Ana (com Davi) e Cora (com Luan). Bia não é de ninguém.
fn valley() -> Land {
    let mut w = Land::new(518, false);
    for name in ["Ana", "Davi", "Cora", "Luan", "Bia"] {
        w.add(name, 0, 0);
    }
    for (i, id) in [(0, "fundar_rei:Ana"), (1, "aderir:Ana"), (2, "fundar_chefe:Cora"), (3, "aderir:Cora")] {
        assert!(w.choose_chance(i, id, "teste"), "{id}");
    }
    w
}
fn realm(w: &Land, leader: &str) -> Option<String> {
    w.plots.civic.provinces.iter().find(|(_, p)| p.leader == leader).map(|p| p.0.clone())
}
fn offered(w: &Land, i: usize, act: &str) -> bool {
    w.chances(i).iter().any(|c| c.act == act)
}
/// Só a guerra anda: ninguém sorteia trama no meio do teste.
fn still(w: &mut Land) {
    for a in &mut w.people {
        a.life.shade.next = usize::MAX / 2;
        a.life.shade.scheme = None;
        a.hunger = 0;
        a.thirst = 0;
        a.energy = 100;
    }
}
fn run(w: &mut Land, ticks: usize) {
    for _ in 0..ticks {
        w.tick += 1;
        w.schemes();
    }
}
fn face_to_face(w: &mut Land) {
    let at = w.people[0].pos;
    for (i, a) in w.people.iter_mut().enumerate() {
        a.pos = if i == 2 { at + 1 } else if i == 0 { at } else { at + 40 + i };
    }
}
fn fought(w: &Land) -> bool {
    !w.plots.war.active.is_empty() || !w.plots.war.truce.is_empty()
}

#[test]
fn no_war_without_a_leaders_decision_however_long() {
    let mut w = valley();
    for i in [0, 2] {
        w.people[i].prompt = WARLIKE.into();
    }
    w.people[0].life.shade.grudge.insert("Cora".into(), 100);
    w.people[2].life.shade.grudge.insert("Ana".into(), 100);
    assert!(offered(&w, 0, "guerrear"), "a ideia está ao alcance de quem lidera");
    for _ in 0..6000 {
        for a in &mut w.people {
            a.hp = 100;
            a.hunger = 0;
            a.thirst = 0;
            a.energy = 100;
        }
        w.step();
        assert!(!fought(&w), "tick {}", w.tick);
    }
}

#[test]
fn only_a_leader_can_declare() {
    let mut w = valley();
    assert!(!offered(&w, 1, "guerrear") && !offered(&w, 4, "guerrear"));
    assert!(!w.choose_chance(1, "guerrear:Cora", "modelo"));
    assert!(!w.choose_chance(0, "guerrear:Davi", "modelo"), "não se guerreia contra quem não lidera");
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert_eq!(w.plots.war.active.len(), 1);
    assert!(!offered(&w, 0, "guerrear") && !offered(&w, 2, "guerrear"), "uma guerra por vez");
    for k in 0..4 {
        assert!(w.people[k].log.iter().any(|l| l.contains("guerra")), "diário de {k}");
    }
    assert!(w.plots.events.iter().any(|e| e.act == "guerrear" && e.known));
}

#[test]
fn a_model_that_declines_starts_nothing() {
    let mut w = valley();
    let asked = w.plot_context(0);
    w.heed(0, &asked, &json!({"trama": "nada"}), "modelo");
    assert!(!fought(&w));
}

#[test]
fn advice_is_only_advice() {
    for (prompt, target, war) in [
        (WARLIKE, "Cora", true),
        (PEACEFUL, "Cora", false),
        ("", "Cora", false),
        (WARLIKE, "", false),
    ] {
        let mut w = valley();
        w.people[0].player = true;
        w.present.insert(0);
        w.people[0].prompt = prompt.into();
        still(&mut w);
        let said = if target.is_empty() { "Declare guerra!".to_string() } else { format!("Declare guerra a {target}!") };
        assert!(guide::hint(&mut w, 0, &said), "{said}");
        run(&mut w, 20);
        assert_eq!(!w.plots.war.active.is_empty(), war, "{prompt:?} {target:?}");
    }
}

#[test]
fn advice_may_name_the_realm_instead_of_the_person() {
    let mut w = valley();
    w.people[0].player = true;
    w.present.insert(0);
    w.people[0].prompt = WARLIKE.into();
    still(&mut w);
    let name = realm(&w, "Cora").unwrap();
    assert!(guide::hint(&mut w, 0, &format!("Invada a província de {name}")));
    run(&mut w, 20);
    assert_eq!(w.plots.war.active.len(), 1);
}

#[test]
fn new_and_absent_players_are_left_alone() {
    let mut w = valley();
    w.people[2].player = true;
    assert!(!offered(&w, 0, "guerrear"), "líder ausente ou novo não é atacado");
    assert!(!w.choose_chance(0, "guerrear:Cora", "modelo"));
    w.present.insert(2);
    assert!(offered(&w, 0, "guerrear"));
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    // Saiu no meio da guerra: ninguém encosta nela.
    w.present.clear();
    still(&mut w);
    face_to_face(&mut w);
    run(&mut w, 600);
    assert_eq!(w.people[2].hp, 100);
    assert!(realm(&w, "Cora").is_some());
}

#[test]
fn an_absent_member_is_not_hit_and_does_not_enlist() {
    let mut w = valley();
    w.people[3].player = true;
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert!(!offered(&w, 3, "alistar"));
}

#[test]
fn members_choose_to_fight_and_may_give_up() {
    let mut w = valley();
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert_eq!(w.plots.war.active[0].troops.len(), 1, "ninguém é convocado à força");
    assert!(w.choose_chance(1, "alistar:Ana", "modelo"));
    assert!(w.choose_chance(3, "alistar:Cora", "modelo"));
    assert!(w.plots.war.active[0].troops.contains("Davi"));
    assert!(w.plots.war.active[0].guards.contains("Luan"));
    assert!(w.choose_chance(1, "desertar:Ana", "modelo"));
    assert!(!w.plots.war.active[0].troops.contains("Davi"));
}

#[test]
fn the_winner_takes_the_domain_by_fighting() {
    let mut w = valley();
    let lost = realm(&w, "Cora").unwrap();
    let won = realm(&w, "Ana").unwrap();
    w.people[0].axe = true;
    // Cora é jogadora presente: cai, mas sai viva.
    w.people[2].player = true;
    w.present.insert(2);
    w.people[2].hp = 30;
    face_to_face(&mut w);
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    still(&mut w);
    run(&mut w, MUSTER - 1);
    assert_eq!(w.people[2].hp, 30, "há um tempo para responder antes do primeiro golpe");
    run(&mut w, 600);
    assert!(w.plots.war.active.is_empty());
    assert!(!w.plots.civic.provinces.contains_key(&lost));
    let members = &w.plots.civic.provinces[&won].members;
    assert!(["Ana", "Davi", "Cora", "Luan"].iter().all(|n| members.contains(*n)), "{members:?}");
    assert!(w.plots.events.iter().any(|e| e.act == "conquista"));
    let map = w.plots_view(None);
    assert_eq!(map["civic"]["provinces"].as_array().unwrap().len(), 1);
}

#[test]
fn surrender_hands_over_without_blood_and_brings_a_truce() {
    let mut w = valley();
    let lost = realm(&w, "Cora").unwrap();
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert!(w.choose_chance(2, "render:Ana", "modelo"));
    assert!(!w.plots.civic.provinces.contains_key(&lost));
    assert!(w.people.iter().all(|p| p.hp == 100));
    assert!(!offered(&w, 0, "guerrear"));
}

#[test]
fn peace_needs_both_and_retreat_needs_one() {
    let mut w = valley();
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert!(w.choose_chance(0, "pazear:Cora", "modelo"));
    assert_eq!(w.plots.war.active.len(), 1);
    assert!(w.choose_chance(2, "pazear:Ana", "modelo"));
    assert!(w.plots.war.active.is_empty());
    assert_eq!(w.plots.civic.provinces.len(), 2);
    assert!(!w.choose_chance(0, "guerrear:Cora", "modelo"), "trégua");
    w.tick += TRUCE + 1;
    upkeep(&mut w);
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert!(w.choose_chance(0, "recuar:Cora", "modelo"));
    assert!(w.plots.war.active.is_empty());
    assert_eq!(w.plots.civic.provinces.len(), 2);
}

#[test]
fn a_campaign_with_no_outcome_dissolves() {
    let mut w = valley();
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    still(&mut w);
    // Sem forças para marchar.
    w.people[0].energy = 0;
    w.people[0].pos = w.people[2].pos + 200;
    run(&mut w, CAMPAIGN + 1);
    assert!(w.plots.war.active.is_empty());
    assert_eq!(w.plots.civic.provinces.len(), 2);
}

#[test]
fn bands_go_to_war_too() {
    let mut w = Land::new(518, false);
    for name in ["Ana", "Davi", "Cora", "Luan"] {
        w.add(name, 0, 0);
    }
    for (name, boss, hand) in [("Lobos", 0, 1), ("Corvos", 2, 3)] {
        let (a, b) = (w.people[boss].name.clone(), w.people[hand].name.clone());
        w.plots.gangs.insert(name.into(), Gang { boss: a.clone(), members: vec![a, b], ..Default::default() });
        for k in [boss, hand] {
            w.people[k].life.shade.gang = name.into();
        }
    }
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    assert!(w.choose_chance(2, "render:Ana", "modelo"));
    assert!(!w.plots.gangs.contains_key("Corvos"));
    assert_eq!(w.plots.gangs["Lobos"].members.len(), 4);
    assert!(w.people.iter().all(|p| p.life.shade.gang == "Lobos"));
}

#[test]
fn walls_shelter_and_stop_the_blade() {
    let mut w = valley();
    w.tiles.fill(0);
    let plan = building::drawn(&json!([
        {"tipo":"parede","x":0,"y":0,"l":9,"a":1},
        {"tipo":"parede","x":0,"y":8,"l":9,"a":1},
        {"tipo":"parede","x":0,"y":1,"l":1,"a":7},
        {"tipo":"parede","x":8,"y":1,"l":1,"a":7}
    ]));
    let a = &mut w.people[2];
    assert!(a.propose_creation("muro 9x9", ""));
    let mut d = a.business.idea.take().unwrap();
    d.built = building::cells(&plan);
    d.pieces = plan;
    d.origin = Some(index(20, 20));
    a.business.creations.push(creations::Creation::new(index(20, 20), a.name.clone(), d, 0, None));
    w.people[2].pos = index(21, 24);
    w.people[0].pos = index(19, 24);
    w.refresh_walls();
    assert!(w.walls.between(index(19, 24), index(21, 24)), "a lâmina não atravessa parede");
    assert!(!w.walls.between(index(21, 24), index(23, 24)));
    let side = ["Cora".to_string()].into();
    assert!(w.walls.shelters(&side, index(24, 24), index(10, 24)));
    assert!(!w.walls.shelters(&side, index(24, 24), index(23, 24)), "lá dentro não há cobertura");
    assert!(w.choose_chance(0, "guerrear:Cora", "modelo"));
    still(&mut w);
    run(&mut w, MUSTER + 9);
    assert_eq!(w.people[2].hp, 100, "o muro segura o primeiro ataque");
    run(&mut w, 2 * BREACH);
    assert!(!w.walls.between(index(19, 24), index(21, 24)), "o atacante encostado abre um vão");
}

#[test]
fn an_old_valley_loads_without_wars() {
    let c: Chronicle = serde_json::from_str("{}").unwrap();
    assert!(c.war.active.is_empty() && c.war.truce.is_empty());
}
