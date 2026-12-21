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
    for _ in 0..1500 {
        w.step()
    }
    assert!(w.people.iter().all(|a| a.home.is_some()));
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
        Request::Poll {},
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
    assert_eq!(recovered.people[0].visits.len(), 4096)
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
    assert_eq!(w.people.len(), 2);
    let packet = reply(&mut w, &mut ids, session("aa"), Request::Poll {}, "LOCAL");
    let view: serde_json::Value = serde_json::from_str(&packet).unwrap();
    let names: Vec<_> = view["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p[3].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Lia") && names.contains(&"Noa"));
    assert_eq!(view["folk"].as_array().unwrap().len(), 2);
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
                    land: solo(),
                    accounts: BTreeMap::from([("aa".into(), 0)]),
                },
            ),
            (
                "AMIGOS".into(),
                Room {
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
    (0..4096)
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
