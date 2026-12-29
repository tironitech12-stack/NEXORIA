use super::*;
fn solo() -> Land {
    let mut w = Land::new(518, false);
    w.add("Ana", 0, 0);
    w
}
#[test]
fn replay() {
    let mut a = solo();
    let mut b = solo();
    for _ in 0..380 {
        a.step();
        b.step()
    }
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    let p = &a.people[0];
    assert!(p.skill && p.home.is_some());
    assert!(p.log.iter().any(|s| s.contains("Bebi")));
    assert!(p.log.iter().any(|s| s.contains("Comi")));
}
#[test]
fn society() {
    let mut w = Land::new(519, true);
    for _ in 0..1800 {
        w.step()
    }
    assert!(
        w.people
            .iter()
            .filter(|a| a.adult && a.hp > 0 && a.parents.is_empty())
            .all(|a| a.home.is_some())
    );
    assert!(w.people.iter().any(|a| a.ties.values().any(|v| *v > 1)));
}
#[test]
fn private_state() {
    let mut w = solo();
    let mut ids = BTreeMap::new();
    let id = Session {
        key: "aa".into(),
        demo: false,
        room: "LOCAL".into(),
    };
    let create = || Request::Create {
        name: "Lia".into(),
        look: 0,
        traits: [0; 6],
        model: String::new(),
        prompt: "Explorador".into(),
        style: Default::default(),
        profile: 0,
        identity: Default::default(),
        sex: 0,
    };
    reply(&mut w, &mut ids, id.clone(), create(), "LOCAL");
    reply(&mut w, &mut ids, id.clone(), create(), "LOCAL");
    assert_eq!(w.people.len(), 2);
    reply(
        &mut w,
        &mut ids,
        id,
        Request::Talk {
            text: "Faça um abrigo".into(),
            who: None,
        },
        "LOCAL",
    );
    assert!(!w.people[1].skill);
    let s = reply(
        &mut w,
        &mut ids,
        Session {
            key: "bb".into(),
            demo: false,
            room: "LOCAL".into(),
        },
        Request::Poll { have: None },
        "LOCAL",
    );
    assert!(!s.contains("Faça um abrigo"));
    assert!(
        serde_json::from_str::<Request>(
            r#"{"op":"Create","name":"Leo","look":0,"profile":0,"pos":7}"#
        )
        .is_err()
    )
}
#[test]
fn death() {
    let mut w = solo();
    w.people[0].sick = true;
    for _ in 0..100 {
        w.step()
    }
    let s = serde_json::to_string(&w.people[0]).unwrap();
    assert_eq!(w.people[0].hp, 0);
    w.step();
    assert_eq!(s, serde_json::to_string(&w.people[0]).unwrap())
}
#[test]
fn restart() {
    let db = Connection::open_in_memory().unwrap();
    let mut s = Save::load(&db);
    s.rooms.get_mut("LOCAL").unwrap().land = solo();
    for _ in 0..120 {
        s.rooms.get_mut("LOCAL").unwrap().land.step()
    }
    let bytes = serde_json::to_string(&s).unwrap();
    db.execute("INSERT INTO saves VALUES(1,?1)", [&bytes])
        .unwrap();
    assert_eq!(bytes, serde_json::to_string(&Save::load(&db)).unwrap());
}

#[test]
fn migrate_old_person() {
    let w = solo();
    let mut state = serde_json::to_value(&w).unwrap();
    state["people"][0].as_object_mut().unwrap().remove("life");
    state["people"][0].as_object_mut().unwrap().remove("visits");
    let mut recovered: Land = serde_json::from_value(state).unwrap();
    recovered.step();
    assert_eq!(recovered.people[0].name, "Ana");
    assert!(recovered.people[0].life.height > 0);
    assert_eq!(recovered.people[0].visits.len(), crate::sim::AREA)
}
#[test]
fn no_overbudget_creation() {
    let mut w = solo();
    let mut ids = BTreeMap::new();
    let request = Request::Create {
        name: "Eva".into(),
        look: 0,
        profile: 1,
        traits: [1; 6],
        identity: life::Identity {
            points: [5; 12],
            ..Default::default()
        },
        model: String::new(),
        prompt: String::new(),
        sex: 1,
        style: Default::default(),
    };
    let answer = reply(
        &mut w,
        &mut ids,
        Session {
            key: "new".into(),
            demo: false,
            room: "LOCAL".into(),
        },
        request,
        "LOCAL",
    );
    assert!(answer.contains("30 pontos"));
    assert_eq!(w.people.len(), 1);
    assert!(ids.is_empty())
}
#[test]
fn migrate_legacy_save() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL);")
        .unwrap();
    let legacy = serde_json::json!({
        "worlds": [solo(), Land::new(519, true)],
        "accounts": {"aa": 0}
    });
    db.execute("INSERT INTO saves VALUES(1,?1)", [legacy.to_string()])
        .unwrap();
    let save = Save::load(&db);
    assert_eq!(save.rooms["LOCAL"].land.people[0].name, "Ana");
    assert_eq!(save.rooms["LOCAL"].accounts["aa"], 0);
    assert_eq!(save.demo.unwrap().people.len(), 12);
}
fn create_named(name: &str) -> Request {
    Request::Create {
        name: name.into(),
        look: 0,
        traits: [0; 6],
        model: String::new(),
        prompt: String::new(),
        style: Default::default(),
        profile: 0,
        identity: Default::default(),
        sex: 0,
    }
}
fn session(key: &str) -> Session {
    Session {
        key: key.into(),
        demo: false,
        room: "LOCAL".into(),
    }
}
#[test]
fn two_players_share_the_vale() {
    let mut w = Land::new(518, false);
    let mut ids = BTreeMap::new();
    reply(
        &mut w,
        &mut ids,
        session("aa"),
        create_named("Lia"),
        "LOCAL",
    );
    reply(
        &mut w,
        &mut ids,
        session("bb"),
        create_named("Noa"),
        "LOCAL",
    );
    assert!(
        w.people
            .iter()
            .any(|p| p.name == "Lia" && p.player && p.sex == 0)
    );
    assert!(w.people.iter().any(|p| p.name == "Noa" && p.player));
    assert!(w.people.iter().filter(|p| !p.player).count() >= 8);
    let packet = reply(
        &mut w,
        &mut ids,
        session("aa"),
        Request::Poll { have: None },
        "LOCAL",
    );
    let view: serde_json::Value = serde_json::from_str(&packet).unwrap();
    let names: Vec<_> = view["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p[3].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Lia") && names.contains(&"Noa"));
    assert!(view["folk"].as_array().unwrap().len() >= 10);
    assert!(view["sector"].as_str().unwrap().len() == 2);
    let denied = reply(
        &mut w,
        &mut ids,
        session("aa"),
        Request::CreateRoom {},
        "LOCAL",
    );
    assert!(denied.contains("mesmo vale"));
}
#[test]
fn leftover_rooms_join_the_vale() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL);")
        .unwrap();
    let mut extra = Land::new(777, false);
    extra.add("Noa", 0, 0);
    let save = Save {
        rooms: BTreeMap::from([
            (
                "LOCAL".into(),
                Room {
                    seen: Default::default(),
                    land: solo(),
                    accounts: BTreeMap::from([("aa".into(), 0)]),
                },
            ),
            (
                "AMIGOS".into(),
                Room {
                    seen: Default::default(),
                    land: extra,
                    accounts: BTreeMap::from([("bb".into(), 0)]),
                },
            ),
        ]),
        demo: Some(Land::new(519, true)),
        ..Default::default()
    };
    db.execute(
        "INSERT INTO saves VALUES(1,?1)",
        [serde_json::to_string(&save).unwrap()],
    )
    .unwrap();
    let loaded = Save::load(&db);
    assert_eq!(loaded.rooms.len(), 1);
    let names: Vec<_> = loaded.rooms["LOCAL"]
        .land
        .people
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    assert!(names.contains(&"Ana") && names.contains(&"Noa"));
    assert_eq!(loaded.rooms["LOCAL"].accounts["aa"], 0);
    assert_eq!(loaded.rooms["LOCAL"].accounts["bb"], 1);
}
fn tile_distance(a: usize, b: usize) -> usize {
    (a % 64).abs_diff(b % 64) + (a / 64).abs_diff(b / 64)
}
fn open_spot(w: &Land, cell: usize) -> usize {
    (0..crate::sim::AREA)
        .find(|&p| atlas::cell_id(p) == cell && w.tiles[p] != 1 && w.tiles[p] < 14)
        .unwrap_or_else(|| atlas::cell_spot(cell))
}
#[test]
fn advise_goes_to_friend_sector() {
    let mut w = Land::new(518, false);
    w.add("Lia", 0, 0);
    w.add("Noa", 0, 0);
    w.people[0].pos = open_spot(&w, 0);
    w.people[1].pos = open_spot(&w, 8);
    w.people[0].thirst = 10;
    w.people[0].hunger = 10;
    w.people[0].energy = 90;
    w.advise_seek(0, "Vá até Noa");
    assert_eq!(w.people[0].seek, "Noa");
    let start = tile_distance(w.people[0].pos, w.people[1].pos);
    for _ in 0..220 {
        w.people[0].thirst = 10;
        w.people[0].hunger = 10;
        w.people[0].energy = 90;
        w.step();
        if tile_distance(w.people[0].pos, w.people[1].pos) <= 2 {
            break;
        }
    }
    assert!(
        tile_distance(w.people[0].pos, w.people[1].pos) < start,
        "Lia deveria se aproximar de Noa"
    );
    assert!(
        atlas::cell_id(w.people[0].pos) == atlas::cell_id(w.people[1].pos)
            || tile_distance(w.people[0].pos, w.people[1].pos) <= 2
            || w.people[0].action.contains("encontrar")
            || w.people[0].action.contains("Perto de")
    );
}
#[test]
fn playable_character_talks_and_leads() {
    let mut w = Land::new(518, false);
    let mut ids = BTreeMap::new();
    let created = reply(
        &mut w,
        &mut ids,
        session("cc"),
        Request::Create {
            name: "Otto".into(),
            look: 1,
            traits: [1; 6],
            model: String::new(),
            prompt: String::new(),
            profile: 0,
            identity: Default::default(),
            sex: 1,
            style: Default::default(),
        },
        "LOCAL",
    );
    let view: serde_json::Value = serde_json::from_str(&created).unwrap();
    assert_eq!(view["error"], "");
    let me = view["id"].as_u64().unwrap() as usize;
    assert_eq!(w.people[me].sex, 1);
    assert!(w.people[me].player);
    assert!(w.people.iter().filter(|p| !p.player).count() >= 8);
    let npc = w.people.iter().position(|p| !p.player && p.hp > 0).unwrap();
    w.people[me].pos = w.people[npc].pos;
    let hailed = reply(
        &mut w,
        &mut ids,
        session("cc"),
        Request::Hail { who: npc },
        "LOCAL",
    );
    assert!(hailed.contains("Pode falar") || hailed.contains(&w.people[npc].name));
    let talked = reply(
        &mut w,
        &mut ids,
        session("cc"),
        Request::Talk {
            text: "Onde tem água?".into(),
            who: None,
        },
        "LOCAL",
    );
    assert!(
        talked.to_lowercase().contains("rio") || talked.contains("água") || talked.contains("agua")
    );
    w.people[npc].trust.insert("Otto".into(), 10);
    let led = reply(
        &mut w,
        &mut ids,
        session("cc"),
        Request::Talk {
            text: "Siga-me".into(),
            who: None,
        },
        "LOCAL",
    );
    assert!(led.contains("Vou com você") || w.people[npc].lead == "Otto");
    let dest = open_spot(&w, 3);
    reply(
        &mut w,
        &mut ids,
        session("cc"),
        Request::Walk { pos: dest },
        "LOCAL",
    );
    assert_eq!(w.people[me].walk, Some(dest));
}
#[test]
fn talk_goes_to_chosen_person() {
    let mut w = Land::new(518, false);
    let mut ids = BTreeMap::new();
    let created = reply(
        &mut w,
        &mut ids,
        session("dd"),
        Request::Create {
            name: "Otto".into(),
            look: 1,
            traits: [1; 6],
            model: String::new(),
            prompt: String::new(),
            profile: 0,
            identity: Default::default(),
            sex: 1,
            style: Default::default(),
        },
        "LOCAL",
    );
    let view: serde_json::Value = serde_json::from_str(&created).unwrap();
    let me = view["id"].as_u64().unwrap() as usize;
    let nearby = w.people.iter().position(|p| !p.player && p.hp > 0).unwrap();
    let chosen = w
        .people
        .iter()
        .enumerate()
        .find(|(i, p)| *i != nearby && !p.player && p.hp > 0)
        .map(|(i, _)| i)
        .unwrap();
    w.people[me].pos = w.people[nearby].pos;
    w.people[chosen].pos = w.people[me].pos + 64 * 8;
    let far = reply(
        &mut w,
        &mut ids,
        session("dd"),
        Request::Talk {
            text: "Como vai?".into(),
            who: Some(chosen),
        },
        "LOCAL",
    );
    assert!(far.contains("Chegue mais perto") || far.contains("conversar"));
    assert!(
        w.people[nearby]
            .chat
            .iter()
            .all(|line| !line.contains("Como vai?"))
    );
    assert_eq!(w.people[me].hail_who, Some(chosen));
    w.people[me].pos = w.people[chosen].pos;
    let talked = reply(
        &mut w,
        &mut ids,
        session("dd"),
        Request::Talk {
            text: "Como vai?".into(),
            who: Some(chosen),
        },
        "LOCAL",
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&talked).unwrap()["error"],
        ""
    );
    assert!(
        w.people[chosen]
            .chat
            .iter()
            .any(|line| line.contains("Como vai?"))
    );
    assert!(
        w.people[nearby]
            .chat
            .iter()
            .all(|line| !line.contains("Como vai?"))
    );
    assert_eq!(w.people[me].hail, w.people[chosen].name);
    assert_eq!(w.people[me].chat_peers[0], Some(chosen));
    assert_eq!(w.people[chosen].chat_peers[0], Some(me));
    let packet: serde_json::Value = serde_json::from_str(&talked).unwrap();
    assert!(
        packet["audible"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!(chosen))
    );
    let peers = w.people[me].chat_peers.clone();
    w.player_advice(me, "Oi");
    assert_eq!(w.people[me].chat_peers, peers);
}
#[test]
fn opposite_partners_raise_a_child() {
    let mut w = Land::new(518, false);
    w.add("Luan", 0, 1);
    w.add("Iara", 1, 0);
    w.people[0].sex = 0;
    w.people[1].sex = 1;
    w.people[0].adult = true;
    w.people[1].adult = true;
    w.people[0].pos = w.people[1].pos;
    w.people[0].life.partners.push("Iara".into());
    w.people[1].life.partners.push("Luan".into());
    w.people[1].romance.insert("Luan".into(), 6);
    w.tick = 14;
    w.step();
    assert!(w.people[1].due.is_some(), "Iara deveria esperar um bebê");
    for _ in 0..180 {
        w.people[0].pos = w.people[1].pos;
        w.people[0].hunger = 10;
        w.people[1].hunger = 10;
        w.people[0].thirst = 10;
        w.people[1].thirst = 10;
        w.step();
        if w.people.iter().any(|p| !p.adult) {
            break;
        }
    }
    let child = w.people.iter().find(|p| !p.adult).expect("bebê");
    assert_eq!(child.parents, vec!["Iara".to_string(), "Luan".to_string()]);
    assert!(child.log.iter().any(|line| line.contains("Nasci")));
    let child_name = child.name.clone();
    for _ in 0..420 {
        if let Some(mother) = w.people.iter().find(|p| p.name == "Iara") {
            let pos = mother.pos;
            if let Some(baby) = w.people.iter_mut().find(|p| p.name == child_name) {
                baby.hunger = 10;
                baby.thirst = 10;
                baby.pos = pos;
            }
        }
        w.people[0].hunger = 10;
        w.people[1].hunger = 10;
        w.step();
        if w.people.iter().any(|p| p.name == child_name && p.adult) {
            break;
        }
    }
    let grown = w.people.iter().find(|p| p.name == child_name).unwrap();
    assert!(grown.adult, "a criança deveria chegar à vida adulta");
    assert_eq!(grown.life.age, 18);
    assert!(!grown.tastes.is_empty());
    assert!(grown.prompt.contains("Iara") && grown.prompt.contains("Luan"));
    assert!(grown.life.identity.belief.contains("Cresci"));
    assert!(grown.log.iter().any(|line| line.contains("Cresci")));
}

#[test]
fn other_players_do_not_read_private_plans() {
    let mut w = solo();
    w.add("Bia", 1, 1);
    w.people[0].player = true;
    w.people[1].player = true;
    w.people[0].life.strategy = "segredo da Ana".into();
    w.people[0].life.short_plan = "plano da Ana".into();
    w.people[0].life.ambition = "ambicao da Ana".into();
    w.people[0].life.cause = "causa da Ana".into();
    // Um morador em acordo com a Ana não pode entregar o que combinaram.
    w.add("Caio", 2, 2);
    w.people[2].life.cause = "recado do parceiro".into();
    w.people[2].life.last_line = "fala do parceiro".into();
    let with = w.people[0].name.clone();
    w.people[2].life.pact = Some(crate::sim::life::Pact {
        with,
        goal: "meta secreta".into(),
        task: "tarefa secreta".into(),
        ..Default::default()
    });
    let mut ids = BTreeMap::from([("aa".to_string(), 0), ("bb".to_string(), 1)]);
    let mut view = |key: &str| {
        let session = Session {
            key: key.into(),
            demo: false,
            room: "LOCAL".into(),
        };
        reply(
            &mut w,
            &mut ids,
            session,
            Request::Poll { have: None },
            "LOCAL",
        )
    };
    let other = view("bb");
    for secret in [
        "segredo da Ana",
        "plano da Ana",
        "ambicao da Ana",
        "causa da Ana",
        "recado do parceiro",
        "fala do parceiro",
        "meta secreta",
        "tarefa secreta",
    ] {
        assert!(!other.contains(secret), "{secret}");
    }
    let own = view("aa");
    assert!(own.contains("segredo da Ana") && own.contains("plano da Ana"));
}
