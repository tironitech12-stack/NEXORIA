use super::*;
use serde_json::{Value, json};

fn smith() -> Person {
    Person {
        name: "Tironi".into(),
        home: Some(64 * 20 + 20),
        pos: 64 * 20 + 20,
        axe: true,
        hp: 100,
        bag: [0, 200, 200],
        stone: 200,
        ..Default::default()
    }
}
/// Pede e conclui a obra pelo caminho normal do jogo.
fn make(a: &mut Person, name: &str, detail: &str, materials: Value) {
    for item in ["Tábua", "Cabo", "Metal"] {
        a.goods.insert(item.into(), 100);
    }
    assert!(a.propose_made(name, detail, &materials), "{name}");
    let mut m = vec![0u8; AREA];
    a.pos += 3;
    a.finish_creation(1, &mut m);
}
fn made(name: &str, detail: &str) -> Person {
    let mut a = smith();
    make(&mut a, name, detail, Value::Null);
    a
}
fn power(name: &str, detail: &str) -> i32 {
    made(name, detail).weapon_made().map_or(0, |w| w.0)
}

#[test]
fn what_was_built_counts_as_a_weapon() {
    for name in ["Espada de ferro", "Lança de metal", "Clava", "Besta", "Adaga de pedra", "Tridente"] {
        assert!(power(name, "") > 0, "{name}");
    }
}

#[test]
fn invented_names_count_by_what_they_are() {
    assert!(power("Presa do Dragão", "Uma lâmina longa de metal presa num cabo, para lutar") > 0);
    assert!(power("Trovoada", "Arma que dispara virotes com gatilho") > 0);
    assert!(made("Casca do Besouro", "Para vestir no peito e se proteger na batalha").guard() > 0);
    assert_eq!(power("Sino dos Ventos", "Enfeite que canta"), 0);
    assert_eq!(power("Moinho", "Lâminas que giram com o vento"), 0);
    assert_eq!(power("Tambor de guerra", "Para animar a batalha"), 0);
    assert_eq!(power("Serrote", "Lâmina com cabo que corta madeira"), 0);
    assert!(power("Grande espada do castelo", "") > 0);
    for name in ["Grande muro com lanças", "Muro de lanças", "Museu da espada", "Espada de brinquedo", "Arco de flores", "Loja de armas"] {
        assert_eq!(power(name, ""), 0, "{name}");
    }
}

#[test]
fn material_and_shape_set_the_force() {
    let (wood, stone, metal) = (
        power("Espada de madeira", ""),
        power("Espada de pedra", ""),
        power("Espada de ferro", ""),
    );
    assert!(wood > 0 && wood < stone && stone < metal);
    assert!(power("Lança de metal", "") > power("Faca de metal", ""));
    // Madeira é o material certo de um arco; pedra não enverga.
    assert!(power("Arco de madeira", "") > power("Espada de madeira", ""));
    assert_eq!(power("Arco de pedra", ""), 0);
}

#[test]
fn the_material_is_really_paid() {
    let mut a = smith();
    make(&mut a, "Espada de ferro", "", Value::Null);
    assert!(a.goods["Metal"] < 100);
    // Sem metal na bolsa a espada de ferro não fica pronta.
    let mut b = smith();
    assert!(b.propose_creation("Espada de ferro", ""));
    b.finish_creation(1, &mut vec![0u8; AREA]);
    assert!(b.weapon_made().is_none());
}

#[test]
fn physics_rules_out_the_impossible() {
    for name in ["Espada de luz", "Lança de fumaça", "Clava de água", "Lança de 500 metros"] {
        assert_eq!(power(name, ""), 0, "{name}");
    }
}

#[test]
fn force_has_a_ceiling() {
    let p = made(
        "Espada colossal suprema",
        "Mata qualquer um com um toque, lâmina de aço",
    );
    assert!(p.weapon_made().is_none_or(|w| w.0 <= MAX));
    let mut a = smith();
    make(&mut a, "Lança divina de aço", "Mata todos", json!({"Liga": 5}));
    assert!(a.weapon_made().is_none_or(|w| w.0 <= MAX));
}

#[test]
fn talking_about_a_weapon_gives_none() {
    let mut a = smith();
    a.chat.push_back("Tenho uma espada de aço".into());
    a.log.push_back("Construí uma espada".into());
    assert!(a.propose_creation("Espada de ferro", ""));
    assert!(a.weapon_made().is_none(), "projeto não é arma");
}

#[test]
fn armor_and_shield_add_up_with_a_ceiling() {
    let mut a = smith();
    make(&mut a, "Escudo de ferro", "", Value::Null);
    let shield = a.guard();
    make(&mut a, "Armadura de ferro", "", Value::Null);
    assert!(shield > 0 && a.guard() > shield && a.guard() <= GUARD_MAX);
    assert!(a.weapon_made().is_none(), "proteção não é arma");
}

#[test]
fn spears_and_bows_serve_to_hunt() {
    assert_eq!(made("Lança de pedra", "").hunting_reach(), Some(1));
    assert_eq!(made("Besta", "").hunting_reach(), Some(5));
    assert_eq!(made("Clava", "").hunting_reach(), None);
    assert_eq!(made("Escudo", "").hunting_reach(), None);
}

#[test]
fn a_built_spear_brings_meat_home() {
    let mut a = made("Azagaia de metal", "");
    a.pos = 20 * 64 + 20;
    a.player = true;
    assert!(a.order("caçar", "", 2).is_ok());
    let mut animals = vec![AREA, a.pos + 1];
    let mut m = vec![0u8; AREA];
    for t in 3..40 {
        a.hunt(t, &m, &animals);
        if a.action.starts_with("Caçando") {
            break;
        }
    }
    for t in 40..80 {
        if a.wait > 0 {
            a.progress(t, &mut m, &mut animals);
        }
    }
    assert!(a.goods.get("Carne").copied().unwrap_or(0) > 0, "{}", a.action);
}
