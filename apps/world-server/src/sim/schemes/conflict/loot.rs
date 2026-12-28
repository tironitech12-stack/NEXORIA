//! Posse que troca de mão. Tudo passa por `shift`: o que sai de um entra no outro, unidade por unidade.
use super::*;
use crate::sim::arms;

const FOOD: [&str; 7] = ["Carne", "Peixe", "Pão", "Pão fermentado", "Lámen", "Mel", "Fruta"];
/// Embarcação não se leva no bolso: quem está na água ficaria preso sem ela.
const BOATS: [&str; 5] = ["Jangada", "Veleiro", "Navio", "Lancha", "Submarino"];

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Loot {
    /// 0 fruta, 1 madeira, 2 fibra.
    Bag(usize),
    Stone,
    Coins,
    Good(String),
    Tool(String),
    Knife,
    Axe,
}
/// O que dá vontade de tomar, com o motivo e a força desse motivo.
pub(super) struct Wish {
    pub loot: Loot,
    pub base: i32,
    pub hunger: bool,
    pub why: String,
}
impl Wish {
    pub fn what(&self) -> String {
        kind(&self.loot)
    }
}
/// Nome da coisa sem quantidade: "moedas", "comida", "um arco".
fn kind(loot: &Loot) -> String {
    match loot {
        Loot::Bag(0) => "comida guardada".into(),
        Loot::Bag(1) => "madeira de sobra".into(),
        Loot::Bag(_) => "fibra de sobra".into(),
        Loot::Stone => "pedra de sobra".into(),
        Loot::Coins => "moedas".into(),
        Loot::Good(name) if FOOD.contains(&name.as_str()) => "comida guardada".into(),
        Loot::Good(name) => format!("bastante {}", name.to_lowercase()),
        Loot::Tool(name) => one(name),
        Loot::Knife => "uma faca".into(),
        Loot::Axe => "um machado".into(),
    }
}
pub(super) fn one(tool: &str) -> String {
    let low = tool.to_lowercase();
    let first = low.split(' ').next().unwrap_or("");
    let article = if first.ends_with('a') || first == "foice" { "uma" } else { "um" };
    format!("{article} {low}")
}
/// Quantidade por extenso para o relato: "3 moedas", "1 fruta", "um arco".
pub(super) fn label(loot: &Loot, n: u32) -> String {
    let count = |single: &str, plural: &str| {
        format!("{n} {}", if n == 1 { single } else { plural })
    };
    match loot {
        Loot::Bag(0) => count("fruta", "frutas"),
        Loot::Bag(1) => count("tora", "toras"),
        Loot::Bag(_) => count("fibra", "fibras"),
        Loot::Stone => count("pedra", "pedras"),
        Loot::Coins => count("moeda", "moedas"),
        Loot::Good(name) => match name.as_str() {
            "Tábua" => count("tábua", "tábuas"),
            "Peixe" => count("peixe", "peixes"),
            "Carne" => count("porção de carne", "porções de carne"),
            "Cabo" => count("cabo", "cabos"),
            "Lasca" => count("lasca", "lascas"),
            other => count("unidade de ", "unidades de ") + &other.to_lowercase(),
        },
        Loot::Tool(_) | Loot::Knife | Loot::Axe => kind(loot),
    }
}
pub(super) fn food(a: &Person) -> u32 {
    a.bag[0] as u32
        + FOOD.iter().filter_map(|k| a.goods.get(*k)).fold(0u32, |n, k| n.saturating_add(*k))
}
pub(super) fn stock(a: &Person, loot: &Loot) -> u32 {
    match loot {
        Loot::Bag(k) => a.bag[*k] as u32,
        Loot::Stone => a.stone as u32,
        Loot::Coins => a.coins,
        Loot::Good(name) => a.goods.get(name).copied().unwrap_or(0),
        Loot::Tool(name) => u32::from(a.has(name)),
        Loot::Knife => u32::from(a.knife),
        Loot::Axe => u32::from(a.axe),
    }
}
fn room(a: &Person, loot: &Loot) -> u32 {
    let held = stock(a, loot);
    match loot {
        Loot::Bag(_) | Loot::Stone => u8::MAX as u32 - held,
        Loot::Coins | Loot::Good(_) => u32::MAX - held,
        Loot::Tool(_) | Loot::Knife | Loot::Axe => 1 - held,
    }
}
fn set(a: &mut Person, loot: &Loot, n: u32) {
    match loot {
        Loot::Bag(k) => a.bag[*k] = n as u8,
        Loot::Stone => a.stone = n as u8,
        Loot::Coins => a.coins = n,
        Loot::Good(name) => {
            a.goods.insert(name.clone(), n);
        }
        Loot::Tool(name) => {
            if n == 0 {
                a.tools.retain(|k| k != name);
            } else {
                a.tools.push(name.clone());
            }
        }
        Loot::Knife => a.knife = n > 0,
        Loot::Axe => a.axe = n > 0,
    }
}
/// Passa até `n` unidades. Se não couber em quem recebe, o resto continua com quem tinha.
pub(super) fn shift(w: &mut Land, from: usize, to: usize, loot: &Loot, n: u32) -> u32 {
    let n = n.min(stock(&w.people[from], loot)).min(room(&w.people[to], loot));
    if from == to || n == 0 {
        return 0;
    }
    let left = stock(&w.people[from], loot) - n;
    let gain = stock(&w.people[to], loot) + n;
    set(&mut w.people[from], loot, left);
    set(&mut w.people[to], loot, gain);
    n
}
/// Quanto dá para levar de uma vez, escondido ou à força.
pub(super) fn handful(owner: &Person, loot: &Loot) -> u32 {
    let held = stock(owner, loot);
    match loot {
        Loot::Coins => held.div_ceil(2).min(12),
        Loot::Tool(_) | Loot::Knife | Loot::Axe => 1,
        _ => held.div_ceil(2).min(3),
    }
}
/// Melhor alvo de cobiça de `a` nas coisas de `b`, se existir algum.
pub(super) fn wish(a: &Person, b: &Person) -> Option<Wish> {
    let mut best: Option<Wish> = None;
    let mut offer = |loot: Loot, base: i32, hunger: bool, why: String| {
        if best.as_ref().is_none_or(|x| base > x.base) {
            best = Some(Wish { loot, base, hunger, why });
        }
    };
    let name = &b.name;
    if a.hunger >= 35
        && food(a) == 0
        && let Some(loot) = pantry(b)
    {
        let why = if a.hunger >= 65 {
            format!("Não aguento mais a fome e {name} tem comida")
        } else {
            format!("Estou com fome e {name} tem comida guardada")
        };
        offer(loot, a.hunger - 20, true, why);
    }
    if b.coins >= a.coins.saturating_add(3) {
        let gap = (b.coins - a.coins).min(20) as i32;
        offer(Loot::Coins, 18 + gap / 3, false, format!("{name} junta moedas e eu conto as minhas"));
    }
    if !a.axe && b.axe {
        offer(Loot::Axe, 23, false, format!("{name} tem machado e eu trabalho sem nada"));
    }
    if !a.knife && b.knife {
        offer(Loot::Knife, 21, false, format!("Uma faca como a de {name} me pouparia dias"));
    }
    if let Some(tool) = b.tools.iter().find(|k| !a.has(k)) {
        let low = tool.to_lowercase();
        offer(Loot::Tool(tool.clone()), 22, false, format!("{name} tem {low} e eu não"));
    }
    for (k, word) in [(1, "madeira"), (2, "fibra")] {
        if a.bag[k] <= 1 && b.bag[k] >= 3 {
            offer(Loot::Bag(k), 16, false, format!("Me falta {word} e {name} tem de sobra"));
        }
    }
    if a.bag[0] == 0 && b.bag[0] >= 3 {
        offer(Loot::Bag(0), 15, false, format!("{name} guarda fruta demais para uma pessoa só"));
    }
    if a.stone <= 1 && b.stone >= 4 {
        offer(Loot::Stone, 14, false, format!("Preciso de pedra e {name} tem um monte"));
    }
    let pile = b
        .goods
        .iter()
        .filter(|(k, n)| {
            **n >= 4
                && a.goods.get(*k).copied().unwrap_or(0) <= 1
                && !BOATS.contains(&k.as_str())
        })
        .max_by_key(|(_, n)| **n);
    if let Some((k, _)) = pile {
        let low = k.to_lowercase();
        offer(Loot::Good(k.clone()), 17, false, format!("{name} acumula {low} e eu quase não tenho"));
    }
    best
}
fn pantry(b: &Person) -> Option<Loot> {
    if b.bag[0] > 0 {
        return Some(Loot::Bag(0));
    }
    FOOD.iter()
        .find(|k| b.goods.get(**k).is_some_and(|n| *n > 0))
        .map(|k| Loot::Good((*k).into()))
}
/// O que quem matou leva do corpo: comida, moedas e as ferramentas que ainda não tem.
pub(super) fn strip(w: &mut Land, body: usize, to: usize) -> Vec<String> {
    let b = &w.people[body];
    let mut want = vec![Loot::Coins, Loot::Bag(0), Loot::Knife, Loot::Axe];
    want.extend(b.tools.iter().cloned().map(Loot::Tool));
    want.extend(FOOD.iter().map(|k| Loot::Good((*k).into())));
    let mut taken = vec![];
    for loot in want {
        let n = shift(w, body, to, &loot, u32::MAX);
        if n > 0 {
            taken.push(label(&loot, n));
        }
    }
    // Armas e proteções construídas também mudam de dono; o resto da obra fica onde está.
    let (arms, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut w.people[body].business.creations)
        .into_iter()
        .partition(|c| arms::carried(&c.design));
    w.people[body].business.creations = rest;
    taken.extend(arms.iter().map(|c| one(&c.design.name)));
    w.people[to].business.creations.extend(arms);
    taken
}
