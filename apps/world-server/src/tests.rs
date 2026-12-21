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
#[test]
fn rooms_keep_separate_people() {
    let mut first = Land::new(518, false);
    let mut second = Land::new(777, false);
    let mut a = BTreeMap::new();
    let mut b = BTreeMap::new();
    let create = |name: &str| Request::Create {
        name: name.into(),
        look: 0,
        traits: [0; 6],
        model: String::new(),
        prompt: String::new(),
        profile: 0,
        identity: Default::default(),
    };
    reply(
        &mut first,
        &mut a,
        Session {
            key: "aa".into(),
            demo: false,
            room: "SALA1".into(),
        },
        create("Lia"),
        "SALA1",
    );
    reply(
        &mut second,
        &mut b,
        Session {
            key: "bb".into(),
            demo: false,
            room: "SALA2".into(),
        },
        create("Noa"),
        "SALA2",
    );
    assert_eq!(first.people[0].name, "Lia");
    assert_eq!(second.people[0].name, "Noa");
    assert!(!a.contains_key("bb"));
    assert!(!b.contains_key("aa"));
}
