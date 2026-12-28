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
fn the_queue_holds_many_projects() {
    let mut a = maker();
    let made = (0..90).filter(|i| a.propose_made(&format!("Robô modelo {i}x"), "", &json!({"Aço": 1}))).count();
    assert_eq!((made, a.business.waiting.len()), (90, 90));
    assert_eq!(a.business.pending().len(), 8);
}

/// Protege a regra pedida pelo dono do jogo contra regressão: toda coisa que existe no mundo
/// real é aceita, mesmo sem modelo no catálogo e com o nome que for, e pode ser concluída
/// quando há os meios. Só fantasia, magia e o fisicamente impossível são refutados.
/// Na dúvida, aceita. Se este teste falhar, a mudança criou um limite ou um beco sem saída.
#[test]
fn any_real_thing_can_be_imagined_and_finished() {
    let real = [
        "Cadeira de balanço da vovó Zuleica",
        "Zorgonço de pendurar chapéu",
        "Engenhoca de coçar as costas às terças-feiras",
        "Açude dos três irmãos com pedrinhas",
        "Pérgula ornamental para observar as estrelas cadentes depois do jantar de domingo com toda a família reunida e o cachorro",
        "Ñandutí gigante",
        "Catapulta",
        "Lança de arremesso",
        "Portal de Flores",
        "Dragão de madeira",
        "Estátua de um unicórnio",
        "Gnomo de jardim",
        "Casa da imortalidade",
        "Biblioteca dos feitiços",
        "Relógio de sol",
        "Bicicleta de bambu",
        "Submarino amarelo",
        "Foguete",
        "um Trambolho Elétrico",
        "Muralha de pedra de 40 metros",
        "Torre de metal 4x4",
        "Ponte",
    ];
    let mut a = maker();
    a.knife = true;
    a.tools.push("Picareta".into());
    let mut m = vec![0; AREA];
    for y in 0..640 {
        m[y * 64 + 40] = 1;
    }
    for name in real {
        assert!(a.propose_creation(name, "Coisa que quero ter"), "{name} recusada");
    }
    for d in a.business.idea.iter().chain(&a.business.waiting) {
        assert!(d.law().is_empty(), "{}: {}", d.name, d.law());
        assert!(d.parts.keys().all(|k| village_makes(k)), "{}: {:?}", d.name, d.parts);
    }
    for t in 0..200_000 {
        if a.business.idea.is_none() {
            let Some(mut d) = a.business.waiting.pop() else { break };
            d.held = d.parts.clone();
            a.business.idea = Some(d);
        }
        for k in ["Tábua", "Cabo", "Metal"] {
            a.goods.insert(k.into(), 1000);
        }
        (a.bag, a.stone) = ([3, 200, 200], 12);
        if a.wait > 0 {
            a.progress(t, &mut m, &mut []);
        } else {
            let name = a.business.idea.as_ref().unwrap().name.clone();
            assert!(a.creation_work(t, &m), "{name} presa");
        }
    }
    assert!(a.business.idea.is_none() && a.business.waiting.is_empty(), "sobrou obra");
    assert_eq!(a.business.creations.len(), real.len());
    assert!(a.business.refuted.is_empty(), "{:?}", a.business.refuted);
}

#[test]
fn fantasy_and_the_impossible_are_refuted() {
    for name in [
        "Dragão",
        "um dragão vermelho",
        "Dragão de fogo",
        "Unicórnio",
        "Varinha mágica",
        "Portal dimensional",
        "Tapete voador",
        "Poção de invisibilidade",
        "Máquina do tempo",
        "Moto perpétuo",
        "Torre de teletransporte",
    ] {
        assert!(!judge(name, "", false).law.is_empty(), "{name}");
    }
    let mut a = maker();
    assert!(a.propose_made("Escudo", "", &json!({"Escama de dragão": 3})));
    let d = a.business.idea.as_ref().unwrap();
    assert!(!d.law().is_empty() && d.parts.is_empty());
}

/// Pedra, cabo e metal saem do mundo, partindo só de machado e moradia.
#[test]
fn materials_are_made_from_scratch() {
    let mut a = maker();
    a.pos = 64 * 10 + 10;
    a.home = Some(a.pos);
    let mut m = vec![0; AREA];
    for i in 0..300 {
        let (x, kind) = (i % 30, [3, 4, 5][i % 3]);
        let q = 64 * (14 + i / 30) + x;
        m[q] = kind;
        a.life.observed.insert(q, kind);
    }
    assert!(a.propose_made("Sino de bronze", "", &json!({"Metal": 2, "Pedra": 5, "Cabo": 1})));
    for t in 0..5_000 {
        if a.business.idea.is_none() {
            break;
        }
        if a.wait > 0 {
            a.progress(t, &mut m, &mut []);
        } else {
            a.creation_work(t, &m);
        }
    }
    assert_eq!(a.business.creations.len(), 1, "{} {:?} {}", a.action, a.goods, a.stone);
}

#[test]
fn a_part_without_source_does_not_block_the_others() {
    let mut w = village();
    w.people[0].propose_creation("Andaime metálico", "");
    w.people[1].propose_made("Sofá", "", &json!({"Látex": 2}));
    let mut asked = std::collections::BTreeSet::new();
    for turn in 0..8 {
        w.village.turn = turn;
        asked.insert(w.commission().unwrap().0);
    }
    assert_eq!(asked.len(), 2, "{asked:?}");
}

#[test]
fn the_queue_only_stops_abuse() {
    let mut a = maker();
    let made = (0..600).filter(|i| a.propose_creation(&format!("Banco {i}"), "")).count();
    // Um em mãos e a fila cheia.
    assert_eq!(a.business.waiting.len(), crate::sim::creations::WAITING);
    assert!(made <= crate::sim::creations::WAITING + 1);
    assert!(a.creation_request("construa um banco novo").unwrap().contains("na fila"));
}
