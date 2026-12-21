use super::*;

pub const STARTING_COINS: u32 = 12;
pub const BOARD_BASE: i32 = 2;

pub(super) fn grant_purse(a: &mut Person) {
    if a.purse {
        return;
    }
    a.coins = a.coins.max(STARTING_COINS);
    a.purse = true;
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
    if a.business.sales >= 3 && a.business.offers == 0 {
        price += 1;
        reasons.push("as tábuas saíram e a procura apareceu");
    }
    if a.life.identity.points[3] >= 4 {
        reasons.push("comparei o trabalho da serraria com o que posso pedir");
    }
    let price = price.clamp(1, 6) as u8;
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
    let shops: Vec<(usize, String, u8, u8)> = w
        .people
        .iter()
        .filter(|p| p.hp > 0 && p.stage() == 5 && p.business.price > 0)
        .filter_map(|p| {
            p.business
                .sites
                .get(4)
                .copied()
                .map(|pos| (pos, p.name.clone(), p.business.price, p.business.offers))
        })
        .collect();
    if shops.is_empty() {
        return;
    }
    for a in &mut w.people {
        if a.hp <= 0 || a.stage() == 5 {
            continue;
        }
        if a.boards() >= 4 {
            a.business.order = None;
            continue;
        }
        let Some((pos, _, price, _)) = shops
            .iter()
            .filter(|(_, name, _, _)| name != &a.name)
            .min_by_key(|(pos, _, _, _)| distance(a.pos, *pos))
        else {
            continue;
        };
        a.business.seen_price = *price;
        if willing_to_pay(a, *price) {
            a.business.order = Some(*pos);
        } else if a.business.order == Some(*pos) {
            a.business.order = None;
        }
    }
}

impl Person {
    pub fn reply_money(&self) -> String {
        format!(
            "Meu saldo é {} moedas. {}",
            self.coins,
            if self.stage() >= 5 {
                self.reply_shop()
            } else {
                "Ainda não vendo na loja, então o dinheiro fica guardado para quando houver comércio.".into()
            }
        )
    }

    pub fn reply_price(&self) -> String {
        if self.stage() < 5 {
            return format!(
                "Ainda não coloquei tábua à venda. Preciso da loja para pensar num preço. Meu saldo é {} moedas.",
                self.coins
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

pub(super) fn trade(a: &mut Person, b: &mut Person, t: usize) {
    if a.bag[0] > 0
        && b.bag[0] == 0
        && b.bag[1] > 0
        && a.bag[1] == 0
        && (b.hunger > a.hunger || (b.bag[1] > 1 && a.hunger < 45))
    {
        a.bag[0] -= 1;
        b.bag[0] += 1;
        b.bag[1] -= 1;
        a.bag[1] += 1;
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
            hunger: 10,
            ..Default::default()
        };
        buyer.goods.insert("Tábua".into(), 1);
        assert!(!willing_to_pay(&buyer, 4));
        buyer.coins = 12;
        assert!(willing_to_pay(&buyer, 3));
    }
}
