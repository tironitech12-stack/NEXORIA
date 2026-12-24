use super::*;
use serde_json::json;

fn maker() -> Person {
    Person {
        name: "Ivo".into(),
        home: Some(130),
        pos: 130,
        axe: true,
        hp: 100,
        energy: 90,
        adult: true,
        ..Default::default()
    }
}
fn village() -> Land {
    let mut w = Land::new(518, false);
    for n in ["Ana", "Bia", "Lia"] {
        w.add(n, 0, 0);
        let a = w.people.last_mut().unwrap();
        a.home = Some(a.pos);
        a.axe = true;
        a.tools.push("Picareta".into());
    }
    w.people[0].furnace = Some(111);
    w
}

#[test]
fn rocket_needs_the_whole_valley() {
    let mut a = maker();
    let reply = a.creation_request("construa um foguete").unwrap();
    assert!(a.business.idea.is_none(), "não prende a pessoa");
    let d = &a.business.waiting[0];
    assert_eq!((d.boards, d.logs, d.metal), (0, 0, 0));
    assert_eq!(d.parts["Foguete"], 1);
    for k in [
        "Motor de foguete",
        "Tanque criogênico",
        "Hidrogênio",
        "Oxigênio",
        "Navegação",
        "Plataforma",
    ] {
        assert!(reply.contains(k), "{k}: {reply}");
    }
    // Só madeira, pedra e metal não bastam mais.
    a.bag = [0, 20, 20];
    a.goods.insert("Metal".into(), 20);
    assert!(!a.creation_work(1, &vec![0; AREA]));
    // Outra obra simples continua possível.
    assert!(a.propose_creation("Cerca", ""));
    assert!(a.business.idea.is_some());
}

#[test]
fn every_part_has_a_real_source() {
    for n in WORKS.iter().chain(IDEAS) {
        for (k, _) in n.parts {
            assert!(village_makes(k) || *k == "Urânio", "{k} em {}", n.words);
        }
    }
    for item in civilization::makes() {
        for k in civilization::inputs(item) {
            assert!(village_makes(k), "{k} em {item}");
        }
    }
    // Custos do catálogo apontam para obras que existem.
    for w in catalog::WORKS {
        assert!(judge(w.name, "", true).law.is_empty());
    }
}

#[test]
fn inventions_cost_what_they_are() {
    let car = judge("Carro voador elétrico", "", false).parts;
    assert!(car.contains_key("Motor a combustão") && car.contains_key("Borracha"));
    assert!(
        judge("Submarino amarelo", "", false)
            .parts
            .contains_key("Motor elétrico")
    );
    for plain in [
        "Museu do foguete",
        "Maquete de avião",
        "Carroça nova",
        "Cadeira de balanço",
        "Motorista",
        "Casa da árvore",
    ] {
        assert!(judge(plain, "", false).parts.is_empty(), "{plain}");
    }
    let mut a = maker();
    assert!(a.propose_made(
        "Colheitadeira",
        "colher trigo",
        &json!({"aço": 3, "engrenagens": 2, "Tábua": 4, "Kriptonita": 1})
    ));
    let d = &a.business.waiting[0];
    assert_eq!((d.parts["Aço"], d.parts["Engrenagem"], d.boards), (3, 2, 4));
    assert_eq!(d.unknown, ["Kriptonita"]);
    assert!(d.effect.is_empty(), "efeito não vem da descrição");
    // A IA não barateia o que está no catálogo.
    assert!(a.propose_made("Foguete", "", &json!({"Tábua": 1})));
    assert_eq!(a.business.waiting[1].parts["Foguete"], 1);
}

#[test]
fn impossible_ideas_are_tried_and_teach() {
    let mut a = maker();
    a.bag[1] = 4;
    let mut m = vec![0; AREA];
    let reply = a
        .creation_request("construa Moto perpétuo | energia para todos")
        .unwrap();
    assert!(reply.contains("protótipo"), "{reply}");
    a.finish_creation(5, &mut m);
    assert!(a.business.creations.is_empty() && a.business.idea.is_none());
    assert!(a.bag[1] < 4);
    assert!(
        a.log
            .iter()
            .any(|l| l.contains("mais energia do que recebe"))
    );
    assert!(!a.propose_creation("moto perpetuo", ""));
    assert!(
        a.creation_request("construa moto perpetuo")
            .unwrap()
            .contains("não funciona")
    );
    assert!(
        judge("Maquete de máquina do tempo", "", false)
            .law
            .is_empty()
    );
}

#[test]
fn old_unfinished_rocket_gets_the_real_cost() {
    let mut w = village();
    assert!(w.people[0].propose_creation("Cerca", ""));
    let mut v = serde_json::to_value(&w).unwrap();
    let idea = &mut v["people"][0]["business"]["idea"];
    idea["name"] = json!("Foguete");
    for k in ["parts", "held", "bill", "unknown", "since"] {
        idea.as_object_mut().unwrap().remove(k);
    }
    v["people"][0]["business"]
        .as_object_mut()
        .unwrap()
        .remove("waiting");
    let mut w: Land = serde_json::from_value(v).unwrap();
    w.deliver_parts();
    assert!(w.people[0].business.idea.is_none());
    assert_eq!(w.people[0].business.waiting[0].parts["Foguete"], 1);
}

#[test]
fn the_dead_give_the_parts_back() {
    let mut w = village();
    w.people[0].propose_creation("Andaime metálico", "");
    w.village.put("Aço", 2);
    w.deliver_parts();
    assert_eq!(w.village.qty("Aço"), 0);
    assert_eq!(w.people[0].business.waiting[0].held["Aço"], 2);
    w.people[0].hp = 0;
    w.deliver_parts();
    assert_eq!(w.village.qty("Aço"), 2);
}

#[test]
fn village_builds_a_personal_rocket_from_raw_matter() {
    let mut w = village();
    w.people[1].propose_creation("Foguete", "");
    for t in (10..=120000).step_by(10) {
        w.tick = t;
        for a in &mut w.people {
            a.energy = 90;
            a.hunger = 0;
            a.thirst = 0;
        }
        w.settlement();
        if w.people[1].business.idea.is_some() {
            println!("foguete pessoal: dia {}", t / 1440 + 1);
            break;
        }
    }
    let d = w.people[1]
        .business
        .idea
        .as_ref()
        .expect(&w.civilization()["status"].to_string());
    assert_eq!(d.held["Foguete"], 1);
    assert!(
        w.village.qty("Plataforma") >= 1,
        "a oficina não some na obra"
    );
}

#[test]
fn another_name_costs_the_same() {
    let listed = |k: &str| {
        let k = fold(k);
        WORKS.iter().any(|n| n.words.split('|').any(|w| w == k))
            || catalog::WORKS.iter().any(|w| fold(w.name) == k)
    };
    let rocket = judge("Foguete", "", true).parts;
    assert_eq!(judge("Um foguete", "", true).parts, rocket);
    for w in catalog::WORKS {
        let real = judge(w.name, "", true).parts;
        assert_eq!(judge(&format!("uma {}", w.name), "", true).parts, real, "{}", w.name);
        for other in w.aliases.iter().map(|a| a.to_string()).chain([format!("uma {}", w.name)]) {
            // Quem tem nome ou custo próprio ("posto de saúde", "base lunar") vale o seu.
            if catalog::infer(&other, "").name == w.name {
                let got = judge(&other, "", true).parts;
                assert!(got == real || listed(&other), "{other} · {}", w.name);
            }
        }
    }
    let mut a = maker();
    assert!(a.propose_creation("um foguete", ""));
    assert_eq!(a.business.waiting[0].parts, rocket);
}

#[test]
fn projects_spare_daily_needs_and_belong_to_residents() {
    let mut w = village();
    w.people[0].business.waiting.clear();
    assert!(w.people[0].propose_made("Balança elétrica", "", &json!({"Energia": 9, "Aço": 2})));
    let home = w.people[0].home.take();
    w.village.put("Energia", 7);
    w.village.put("Aço", 9);
    let held = |w: &Land, k: &str| {
        let d = w.people[0].business.waiting.iter().find(|d| d.name.starts_with("Balança"));
        d.unwrap().held.get(k).copied().unwrap_or(0)
    };
    w.deliver_parts();
    assert_eq!(held(&w, "Aço"), 0, "sem casa, só com os próprios bens");
    w.people[0].home = home.or(Some(w.people[0].pos));
    let had = w.village.qty("Energia");
    w.deliver_parts();
    assert_eq!(held(&w, "Aço"), 2);
    assert_eq!(held(&w, "Energia"), had - 5);
    assert_eq!(w.village.qty("Energia"), 5);
}

#[test]
fn the_queue_of_projects_has_an_end() {
    let mut a = maker();
    let made = (0..90).filter(|i| a.propose_made(&format!("Robô modelo {i}x"), "", &json!({"Aço": 1}))).count();
    assert_eq!((made, a.business.waiting.len()), (40, 40));
    assert_eq!(a.business.pending().len(), 8);
}
