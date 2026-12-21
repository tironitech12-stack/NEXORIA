use super::*;
const OLD: &str = r#"{"op":"Create","name":"Leo","look":0,"profile":0}"#;

fn drawing(colors: usize, index: char) -> String {
    format!(
        "{}.{}",
        "aa10ff".repeat(colors),
        index.to_string().repeat(skin::PIXELS)
    )
}
fn ask(
    w: &mut Land,
    ids: &mut BTreeMap<String, usize>,
    raw: serde_json::Value,
) -> serde_json::Value {
    let who = Session {
        key: "aa".into(),
        demo: false,
        room: "LOCAL".into(),
    };
    let req = serde_json::from_value(raw).unwrap();
    serde_json::from_str(&reply(w, ids, who, req, "LOCAL")).unwrap()
}
fn newcomer(sprite: &str) -> serde_json::Value {
    json!({"op":"Create","name":"Lia","look":2,"profile":0,
        "style":{"gender":1,"wear":[2,3],"sprite":sprite}})
}

#[test]
fn old_save_gets_default_look() {
    let mut w = Land::new(518, false);
    w.add("Ana", 0, 3);
    let mut state = serde_json::to_value(&w).unwrap();
    assert!(
        state["people"][0]
            .as_object_mut()
            .unwrap()
            .remove("style")
            .is_some()
    );
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL);")
        .unwrap();
    let legacy = json!({"worlds":[state],"accounts":{"aa":0}});
    db.execute("INSERT INTO saves VALUES(1,?1)", [legacy.to_string()])
        .unwrap();
    let save = Save::load(&db);
    let ana = &save.rooms["LOCAL"].land.people[0];
    assert_eq!(ana.look, 3);
    assert_eq!(ana.style, skin::Style::default());
    assert_eq!(ana.style.revision(), 0);
    assert!(serde_json::from_str::<Request>(OLD).is_ok());
}
#[test]
fn drawing_reaches_others_only_on_request() {
    let (mut w, mut ids) = (Land::new(518, false), BTreeMap::new());
    let art = drawing(15, 'f');
    let view = ask(&mut w, &mut ids, newcomer(&art));
    assert_eq!(view["error"], "");
    let me = view["id"].as_u64().unwrap() as usize;
    let looks = &view["people"][me][4];
    assert_eq!(
        looks.as_array().unwrap()[..6],
        [0, 0, 0, 1, 2, 3].map(|v| json!(v))
    );
    assert_ne!(looks[6], 0);
    assert!(!view.to_string().contains(&art));
    let view = ask(&mut w, &mut ids, json!({"op":"Sprites","ids":[me,99]}));
    assert_eq!(view["sprites"], json!({ me.to_string(): art }));
    let saved = serde_json::to_string(&w).unwrap();
    let back: Land = serde_json::from_str(&saved).unwrap();
    assert_eq!(back.people[me].style.sprite, art);
}
#[test]
fn bad_looks_are_refused() {
    let short = format!("{}0", drawing(1, '1'));
    let mut uneven = drawing(1, '1');
    uneven.remove(0);
    for sprite in [
        drawing(1, '2'),
        drawing(16, '1'),
        drawing(1, '0'),
        drawing(1, 'z'),
        drawing(1, 'é'),
        drawing(1, '1').replace("aa", "AA"),
        short,
        uneven,
        "1".repeat(9000),
        ".".into(),
    ] {
        let (mut w, mut ids) = (Land::new(518, false), BTreeMap::new());
        let view = ask(&mut w, &mut ids, newcomer(&sprite));
        assert_eq!(view["error"], "Desenho inválido.", "{sprite}");
        assert!(w.people.iter().all(|p| !p.player) && ids.is_empty());
    }
    for style in [
        json!({"gender":2}),
        json!({"wear":[4,0]}),
        json!({"wear":[0,4]}),
    ] {
        let (mut w, mut ids) = (Land::new(518, false), BTreeMap::new());
        let view = ask(
            &mut w,
            &mut ids,
            json!({"op":"Create","name":"Leo","look":0,"profile":0,"style":style}),
        );
        assert_eq!(view["error"], "Aparência inválida.");
        assert!(w.people.iter().all(|p| !p.player));
    }
    for raw in [
        r#"{"op":"Appearance","traits":[0,0,0],"style":{"gender":0,"hp":9}}"#,
        r#"{"op":"Appearance","traits":[0,0,0,3],"style":{}}"#,
        r#"{"op":"Appearance","traits":[0,0,0],"style":{},"look":1}"#,
        r#"{"op":"Appearance","traits":[0,0,0],"style":{"wear":[0,0,0]}}"#,
        r#"{"op":"Sprites","ids":[-1]}"#,
    ] {
        assert!(serde_json::from_str::<Request>(raw).is_err(), "{raw}");
    }
}
#[test]
fn look_changes_are_rate_limited_and_cosmetic() {
    let (mut w, mut ids) = (Land::new(518, false), BTreeMap::new());
    let change =
        |g: u8| json!({"op":"Appearance","traits":[1,2,3],"style":{"gender":g,"wear":[1,1]}});
    assert_eq!(
        ask(&mut w, &mut ids, change(0))["error"],
        "Aparência inválida."
    );
    ask(&mut w, &mut ids, newcomer(""));
    let me = ids["aa"];
    let before = w.people[me].clone();
    assert_eq!(ask(&mut w, &mut ids, change(0))["error"], "");
    let a = &w.people[me];
    assert_eq!((a.traits, a.style.wear), ([1, 2, 3, 0, 0, 0], [1, 1]));
    assert_eq!(
        (a.look, a.until, a.log.len()),
        (before.look, before.until, before.log.len())
    );
    let denied = ask(&mut w, &mut ids, change(1));
    assert!(denied["error"].as_str().unwrap().contains("Aguarde"));
    let a = &w.people[me];
    // O visual pode mudar; o sexo, de que a família depende, não.
    assert_eq!((a.style.gender, a.sex), (0, 1));
}
