//! Bens de uma pessoa vistos de um jeito só: mochila, mercadorias e moedas.
use super::*;

pub(super) const COINS: &str = "moedas";
const BAG: [&str; 3] = ["Fruta", "Tora", "Fibra"];

pub(super) fn count(a: &Person, item: &str) -> u32 {
    match BAG.iter().position(|b| *b == item) {
        Some(k) => a.bag[k] as u32,
        None if item == COINS => a.coins,
        None => a.goods.get(item).copied().unwrap_or(0),
    }
}
/// Recebe até caber. Devolve o que entrou.
pub(super) fn put(a: &mut Person, item: &str, n: u32) -> u32 {
    match BAG.iter().position(|b| *b == item) {
        Some(k) => {
            let n = n.min((u8::MAX - a.bag[k]) as u32);
            a.bag[k] += n as u8;
            n
        }
        None if item == COINS => {
            let n = n.min(u32::MAX - a.coins);
            a.coins += n;
            n
        }
        None => {
            let slot = a.goods.entry(item.into()).or_default();
            let n = n.min(u32::MAX - *slot);
            *slot += n;
            n
        }
    }
}
pub(super) fn take(a: &mut Person, item: &str, n: u32) -> u32 {
    let n = n.min(count(a, item));
    match BAG.iter().position(|b| *b == item) {
        Some(k) => a.bag[k] -= n as u8,
        None if item == COINS => a.coins -= n,
        None if n > 0 => *a.goods.get_mut(item).unwrap() -= n,
        None => {}
    }
    n
}
/// Passa de uma pessoa a outra. O que não couber fica com quem tinha.
pub(super) fn pass(w: &mut Land, from: usize, to: usize, item: &str, n: u32) -> u32 {
    let n = n.min(count(&w.people[from], item));
    let n = put(&mut w.people[to], item, n);
    take(&mut w.people[from], item, n)
}
pub(super) fn worth(item: &str) -> u32 {
    match item {
        "Fruta" | "Peixe" | "Carne" | "Pão" | "Tábua" | "Minério" | "Cobre" => 2,
        "Metal" | "Ferro" | "Ouro" | "Prata" => 4,
        _ => 1,
    }
}
pub(super) const FOOD: [&str; 4] = ["Peixe", "Carne", "Pão", "Fruta"];
pub(super) fn food(a: &Person) -> u32 {
    FOOD.iter().map(|f| count(a, f)).sum()
}
/// O que a pessoa pode ceder sem passar aperto. Comida fica fora se ela tem pouco ou está com fome.
pub(super) fn spare(a: &Person, item: &str) -> u32 {
    let have = count(a, item);
    if FOOD.contains(&item) {
        let keep = if a.hunger >= 45 { 5 } else { 3 };
        return have.min(food(a).saturating_sub(keep));
    }
    have.saturating_sub(match item {
        COINS => 0,
        "Tábua" => 2,
        "Tora" | "Lenha" => 3,
        "Metal" => 1,
        _ => 2,
    })
}
/// Itens que a pessoa pode ceder, moeda primeiro e depois o de maior valor.
pub(super) fn offers(a: &Person, except: &[&str]) -> Vec<(String, u32)> {
    let mut all: Vec<(String, u32)> = [COINS, "Fruta", "Tora", "Fibra"]
        .into_iter()
        .map(String::from)
        .chain(a.goods.keys().filter(|k| !BAG.contains(&k.as_str())).cloned())
        .filter(|k| !except.contains(&k.as_str()))
        .map(|k| (k.clone(), spare(a, &k)))
        .filter(|(_, n)| *n > 0)
        .collect();
    all.sort_by_key(|(k, n)| (k != COINS, std::cmp::Reverse(worth(k)), std::cmp::Reverse(*n)));
    all
}
/// Valor total que a pessoa consegue ceder (comida contada em conjunto, sem repetir a reserva).
pub(super) fn means(a: &Person, except: &[&str]) -> u32 {
    let foods = |k: &str| FOOD.contains(&k);
    let all = offers(a, except);
    let edible: u32 = all.iter().filter(|(k, _)| foods(k)).map(|(_, n)| n).sum();
    let other: u32 = all
        .iter()
        .filter(|(k, _)| !foods(k))
        .map(|(k, n)| worth(k) * n)
        .sum();
    other + 2 * edible.min(food(a).saturating_sub(if a.hunger >= 45 { 5 } else { 3 }))
}
/// Reúne bens de `a` até somar `value`. Só olha; quem move é quem chama.
pub(super) fn bundle(a: &Person, value: u32, except: &[&str]) -> Option<Vec<(String, u32)>> {
    let (mut left, mut out) = (value, vec![]);
    let mut edible = food(a).saturating_sub(if a.hunger >= 45 { 5 } else { 3 });
    for (item, mut n) in offers(a, except) {
        if FOOD.contains(&item.as_str()) {
            n = n.min(edible);
        }
        let n = n.min(left.div_ceil(worth(&item)));
        if n == 0 {
            continue;
        }
        if FOOD.contains(&item.as_str()) {
            edible -= n;
        }
        left = left.saturating_sub(n * worth(&item));
        out.push((item, n));
        if left == 0 {
            return Some(out);
        }
    }
    None
}
/// Paga `value` em moeda ou mercadoria. Devolve a descrição do que passou, ou nada se não deu.
pub(super) fn pay(w: &mut Land, from: usize, to: usize, value: u32, except: &[&str]) -> Option<String> {
    let all = bundle(&w.people[from], value, except)?;
    // Mochila cheia de quem recebe: melhor não fechar negócio do que pagar pela metade.
    if all.iter().any(|(k, n)| {
        BAG.contains(&k.as_str()) && count(&w.people[to], k) + n > u8::MAX as u32
    }) {
        return None;
    }
    for (item, n) in &all {
        pass(w, from, to, item, *n);
    }
    Some(list(&all))
}
pub(super) fn label(item: &str, n: u32) -> String {
    let s = if n == 1 { "" } else { "s" };
    match item {
        COINS => format!("{n} moeda{s}"),
        "Fruta" | "Tora" | "Fibra" | "Tábua" | "Peixe" | "Carne" | "Lasca" | "Pedra" => {
            format!("{n} {}{s}", item.to_lowercase())
        }
        "Pão" => format!("{n} {}", if n == 1 { "pão" } else { "pães" }),
        _ => format!("{n} de {}", item.to_lowercase()),
    }
}
pub(super) fn list(all: &[(String, u32)]) -> String {
    let parts: Vec<_> = all.iter().map(|(k, n)| label(k, *n)).collect();
    match parts.split_last() {
        None => "nada".into(),
        Some((one, [])) => one.clone(),
        Some((last, head)) => format!("{} e {last}", head.join(", ")),
    }
}
