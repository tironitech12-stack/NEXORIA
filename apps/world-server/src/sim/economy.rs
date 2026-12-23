use super::*;

pub const BOARD_BASE: i32 = 2;
pub const COINS_PER_METAL: u32 = 4;
const OLD_FREE_PURSE: u32 = 12;

pub(super) fn settle_purse(a: &mut Person) {
    if a.purse
        && !a.purse_settled
        && a.minted == 0
        && a.business.sales == 0
        && a.business.purchases == 0
    {
        a.coins = a.coins.saturating_sub(OLD_FREE_PURSE);
    }
    a.purse = true;
    a.purse_settled = true;
}

pub(super) fn spare_metal(a: &Person) -> u32 {
    let metal = a.goods.get("Metal").copied().unwrap_or(0);
    let reserved = u32::from(a.has("Martelo") && a.has("Picareta") && !a.has("Picareta de metal"));
    metal.saturating_sub(reserved)
}

pub(super) fn wants_coins(a: &Person) -> bool {
    a.has("Martelo") && a.furnace.is_some() && spare_metal(a) >= 1 && a.coins < 8
}

pub(super) fn willing_to_pay(a: &Person, price: u8) -> bool {
    if price == 0 || a.coins < price as u32 {
        return false;
    }
    let reserve = if a.hunger >= 35 { 4 } else { 2 };
    if a.coins < price as u32 + reserve && price > BOARD_BASE as u8 {
        return false;
    }
    if price >= 5 && a.life.identity.value != 2 && a.boards() > 0 {
        return false;
    }
    true
}

pub(super) fn quote_board(a: &Person) -> (u8, String) {
    let mut price = BOARD_BASE;
    let mut reasons = Vec::new();
    let stock = a.boards();
    if stock < 6 {
        price += 1;
        reasons.push("o estoque de tábuas está baixo");
    } else if stock >= 16 {
        price -= 1;
        reasons.push("tenho tábuas de sobra");
    }
    if a.life.identity.value == 2 || a.life.identity.points[5] >= 4 {
        price += 1;
        reasons.push("quero que a loja renda");
    }
    if a.life.identity.value == 3 || a.life.identity.points[7] >= 4 {
        price -= 1;
        reasons.push("não quero cobrar demais de quem precisa");
    }
    if a.coins < 4 {
        price = price.max(BOARD_BASE);
        reasons.push("meu saldo está curto e preciso vender");
    }
    if a.business.demand > a.business.offers.max(1) {
        price += 1;
        reasons.push("há mais interessados do que ofertas");
    } else if a.business.demand == 0 && a.business.offers > 0 && stock >= 8 {
        price -= 1;
        reasons.push("faltam compradores");
    } else if a.business.sales >= 3 && a.business.offers == 0 {
        price += 1;
        reasons.push("as tábuas saíram e a procura apareceu");
    }
    if a.life.identity.points[3] >= 4 {
        reasons.push("comparei o trabalho da serraria com o que posso pedir");
    }
    let squeeze = a.life.shade.squeeze as i32;
    if a.life.shade.hold == "madeira" {
        price += squeeze;
        reasons.push("a madeira daqui passa pela minha mão");
    } else if squeeze > 0 {
        price += squeeze;
        reasons.push("alguém segurou a madeira e ela sumiu do mercado");
    }
    let price = price.clamp(1, 6 + squeeze) as u8;
    if reasons.is_empty() {
        reasons.push("usei o trabalho da tábua como base");
    }
    let why = format!("Pensei no preço porque {}.", join_reasons(&reasons));
    (price, why)
}

fn join_reasons(reasons: &[&str]) -> String {
    match reasons {
        [] => "preciso dar um valor".into(),
        [one] => (*one).into(),
        [a, b] => format!("{a} e {b}"),
        _ => {
            let (last, head) = reasons.split_last().unwrap();
            format!("{} e {last}", head.join(", "))
        }
    }
}

pub(super) fn notice_shops(w: &mut Land) {
    let shops: Vec<(usize, String, u8, usize)> = w
        .people
        .iter()
        .filter(|p| p.hp > 0 && p.has_shop() && p.business.price > 0)
        .filter_map(|p| {
            p.shop_pos()
                .map(|pos| (pos, p.name.clone(), p.business.price, corner(p) as usize - 1))
        })
        .collect();
    if shops.is_empty() {
        return;
    }
    for a in &mut w.people {
        if a.hp <= 0 || a.has_shop() {
            continue;
        }
        if a.boards() >= 4 {
            a.business.order = None;
            continue;
        }
        let Some((pos, _, price, _)) = shops
            .iter()
            // Boicote: ninguém compra de quem odeia. E anda mais para fugir de monopólio.
            .filter(|(_, name, _, _)| {
                name != &a.name && a.life.shade.grudge.get(name).copied().unwrap_or(0) < 40
            })
            .min_by_key(|(pos, _, _, extra)| distance(a.pos, *pos) + extra * 30)
        else {
            a.business.order = None;
            continue;
        };
        a.business.seen_price = *price;
        if willing_to_pay(a, *price) {
            a.business.order = Some(*pos);
        } else if a.business.order == Some(*pos) {
            a.business.order = None;
        }
    }
    if w.tick.is_multiple_of(120) {
        let mut demand = std::collections::HashMap::<usize, u8>::new();
        for pos in w
            .people
            .iter()
            .filter(|p| p.hp > 0)
            .filter_map(|p| p.business.order)
        {
            let count = demand.entry(pos).or_default();
            *count = count.saturating_add(1);
        }
        for seller in w.people.iter_mut().filter(|p| p.hp > 0 && p.has_shop()) {
            let orders = seller
                .shop_pos()
                .and_then(|pos| demand.get(&pos))
                .copied()
                .unwrap_or(0);
            if orders != seller.business.demand {
                seller.business.demand = orders;
                seller.business.reprice = true;
            }
        }
    }
}

impl Person {
    pub fn reply_money(&self) -> String {
        let origin = if self.minted > 0 {
            format!(
                "Cunhei {} moedas na fornalha, com martelo e metal.",
                self.minted
            )
        } else if self.coins > 0 {
            "Essas moedas entraram por venda.".into()
        } else if !self.has("Martelo") || self.furnace.is_none() {
            "Ainda não cunhei. Preciso de fornalha, martelo e metal: 1 metal vira 4 moedas.".into()
        } else {
            "Ainda não cunhei. Com a fornalha acesa, 1 metal vira 4 moedas.".into()
        };
        format!("Meu saldo é {} moedas. {origin}", self.coins)
    }

    pub fn reply_price(&self) -> String {
        if !self.has_shop() {
            return format!(
                "Ainda não coloquei tábua à venda. Preciso da loja para pensar num preço. {}",
                self.reply_money()
            );
        }
        if self.business.price == 0 || self.business.reprice {
            return format!(
                "Ainda estou pensando no preço da tábua. Olho o estoque, o saldo de {} moedas e o trabalho que cada peça deu.",
                self.coins
            );
        }
        format!(
            "A tábua sai por {} moedas. {} Meu saldo é {} moedas e já fiz {} venda(s).",
            self.business.price,
            if self.business.price_why.is_empty() {
                "Pensei no valor antes de atender.".into()
            } else {
                self.business.price_why.clone()
            },
            self.coins,
            self.business.sales
        )
    }

    pub fn reply_shop(&self) -> String {
        if self.business.price == 0 {
            format!(
                "A loja de madeira já está pronta. Ainda vou definir o preço da tábua. Saldo · {} moedas.",
                self.coins
            )
        } else {
            format!(
                "A loja de madeira vende tábua a {} moedas. Já registrei {} vendas. Saldo · {} moedas.",
                self.business.price, self.business.sales, self.coins
            )
        }
    }
}

/// Quanto cada unidade custa a mais na mão de quem domina o recurso (1 = sem monopólio).
fn corner(a: &Person) -> u8 {
    1 + if a.life.shade.hold.is_empty() { 0 } else { a.life.shade.squeeze }
}
pub(super) fn trade(a: &mut Person, b: &mut Person, t: usize) {
    let same = !a.life.shade.gang.is_empty() && a.life.shade.gang == b.life.shade.gang;
    let ask = |p: &Person, item| if p.life.shade.hold == item && !same { corner(p) } else { 1 };
    let (logs, fruit) = (ask(a, "comida"), ask(b, "madeira"));
    if a.bag[0] >= fruit
        && b.bag[0] == 0
        && b.bag[1] >= logs
        && a.bag[1] == 0
        && (b.hunger > a.hunger || (b.bag[1] > 1 && a.hunger < 45))
    {
        a.bag[0] -= fruit;
        b.bag[0] = b.bag[0].saturating_add(fruit);
        b.bag[1] -= logs;
        a.bag[1] = a.bag[1].saturating_add(logs);
        a.note(t, &format!("Dei fruta a {} por madeira.", b.name));
        b.note(t, &format!("Troquei madeira por fruta com {}.", a.name));
        *a.ties.entry(b.name.clone()).or_default() += 1;
        *b.ties.entry(a.name.clone()).or_default() += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shopkeeper() -> Person {
        let mut a = Person {
            name: "Tironi".into(),
            hp: 100,
            coins: 12,
            purse: true,
            ..Default::default()
        };
        a.life.born("Tironi", 0);
        a.goods.insert("Tábua".into(), 8);
        a.business.sites = vec![1, 2, 3, 4, 5];
        a.business.goal = 5;
        a
    }

    #[test]
    fn demand_changes_board_price() {
        let mut a = shopkeeper();
        a.business.offers = 2;
        let low = quote_board(&a).0;
        a.business.demand = 4;
        assert!(quote_board(&a).0 > low);
    }

    #[test]
    fn wealth_asks_more_than_solidarity() {
        let mut rich = shopkeeper();
        rich.life.identity.value = 2;
        rich.life.identity.points[5] = 4;
        let mut kind = shopkeeper();
        kind.life.identity.value = 3;
        kind.life.identity.points[7] = 4;
        kind.goods.insert("Tábua".into(), 18);
        let (high, why) = quote_board(&rich);
        let (low, _) = quote_board(&kind);
        assert!(high > low, "{high} vs {low} · {why}");
        assert!(why.contains("Pensei no preço"));
    }

    #[test]
    fn buyer_keeps_reserve_when_price_is_high() {
        let mut buyer = Person {
            coins: 5,
            purse: true,
            minted: 4,
            hunger: 10,
            ..Default::default()
        };
        buyer.goods.insert("Tábua".into(), 1);
        assert!(!willing_to_pay(&buyer, 4));
        buyer.coins = 12;
        assert!(willing_to_pay(&buyer, 3));
    }

    #[test]
    fn new_person_starts_without_coins() {
        let mut w = Land::new(518, false);
        w.add("Lia", 0, 0);
        assert_eq!(w.people[0].coins, 0);
        assert!(w.people[0].purse_settled);
    }

    #[test]
    fn old_free_purse_is_removed_until_metal_is_minted() {
        let mut a = Person {
            coins: 12,
            purse: true,
            ..Default::default()
        };
        settle_purse(&mut a);
        assert_eq!(a.coins, 0);
        a.coins = 4;
        settle_purse(&mut a);
        assert_eq!(a.coins, 4);
        let mut minted = Person {
            coins: 4,
            purse: true,
            minted: 4,
            ..Default::default()
        };
        settle_purse(&mut minted);
        assert_eq!(minted.coins, 4);
    }
}
