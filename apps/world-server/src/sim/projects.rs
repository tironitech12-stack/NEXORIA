use super::*;

pub const FIRE_LIGHT: u16 = 420;
pub const FIRE_FEED: u16 = 240;
pub const FIRE_LOW: u16 = 90;
pub const FIRE_CAP: u16 = 840;
pub const HEARTH_LIGHT: u16 = 600;
pub const HEARTH_FEED: u16 = 300;
pub const HEARTH_CAP: u16 = 1080;
pub const FURNACE_LIGHT: u16 = 240;
pub const FURNACE_FEED: u16 = 120;
pub const FURNACE_LOW: u16 = 40;
pub const FURNACE_CAP: u16 = 480;

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Building {
    pub pos: usize,
    pub kind: u8,
    pub builder: String,
    pub owner: String,
    pub work: String,
}
pub fn is_building(tile: u8) -> bool {
    matches!(tile, 6 | 9..=13)
}
impl Land {
    pub fn sync_buildings(&mut self) {
        if self.tiles.len() != 4096 {
            return;
        }
        let mut next = Vec::new();
        for pos in 0..4096 {
            let kind = self.tiles[pos];
            if !is_building(kind) {
                continue;
            }
            let owner = self
                .people
                .iter()
                .find(|a| {
                    (matches!(kind, 6 | 9) && a.home == Some(pos))
                        || a.business.sites.contains(&pos)
                })
                .map(|a| a.name.clone())
                .unwrap_or_default();
            let work = self
                .people
                .iter()
                .find(|a| {
                    a.hp > 0
                        && a.pos == pos
                        && (a.action.starts_with("Construindo · ") || a.action == "Erguendo abrigo")
                })
                .map(|a| a.name.clone())
                .unwrap_or_default();
            let prev = self.buildings.iter().find(|b| b.pos == pos);
            let builder = match prev {
                Some(b) if b.kind == kind && !b.builder.is_empty() => b.builder.clone(),
                _ if !owner.is_empty() => owner.clone(),
                Some(b) => b.builder.clone(),
                None => String::new(),
            };
            next.push(Building {
                pos,
                kind,
                builder,
                owner,
                work,
            });
        }
        self.buildings = next;
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Enterprise {
    pub goal: usize,
    pub sites: Vec<usize>,
    pub source: String,
    pub sales: u32,
    pub purchases: u32,
    pub offers: u8,
    pub ledger: VecDeque<String>,
    pub plot: Option<usize>,
    pub order: Option<usize>,
    pub last_deal: usize,
    pub neighbor: bool,
    pub intention: String,
    pub price: u8,
    pub price_why: String,
    pub seen_price: u8,
    pub reprice: bool,
}
#[derive(Serialize)]
pub struct Plan {
    pub title: &'static str,
    pub boards: u32,
    pub logs: u8,
    pub fiber: u8,
    pub handles: u32,
    pub tools: usize,
    pub time: u8,
}
const fn plan(
    title: &'static str,
    boards: u32,
    logs: u8,
    fiber: u8,
    handles: u32,
    tools: usize,
    time: u8,
) -> Plan {
    Plan {
        title,
        boards,
        logs,
        fiber,
        handles,
        tools,
        time,
    }
}
pub const PLANS: [Plan; 5] = [
    plan("Casa de madeira", 20, 8, 10, 0, 2, 58),
    plan("Bancada", 6, 0, 0, 2, 2, 18),
    plan("Depósito", 12, 6, 0, 0, 2, 34),
    plan("Serraria manual", 20, 10, 0, 0, 4, 50),
    plan("Loja de madeira", 30, 12, 8, 0, 4, 64),
];
impl Person {
    pub fn boards(&self) -> u32 {
        self.goods.get("Tábua").copied().unwrap_or(0)
    }
    fn handles(&self) -> u32 {
        self.goods.get("Cabo").copied().unwrap_or(0)
    }
    fn stock(&self, name: &str) -> u32 {
        self.goods.get(name).copied().unwrap_or(0)
    }
    pub(super) fn burn_fuel(&mut self, t: usize) {
        if self.fire {
            if self.fire_fuel == 0 {
                self.fire_fuel = if self.stage() >= 1 {
                    HEARTH_LIGHT
                } else {
                    FIRE_LIGHT
                };
            }
            self.fire_fuel -= 1;
            if self.fire_fuel == 0 {
                self.fire = false;
                self.note(
                    t,
                    if self.stage() >= 1 {
                        "A lareira apagou · a lenha acabou."
                    } else {
                        "A fogueira apagou · a lenha acabou."
                    },
                );
            }
        } else {
            self.fire_fuel = 0;
        }
        if self.furnace.is_some() && self.furnace_fuel > 0 {
            self.furnace_fuel -= 1;
            if self.furnace_fuel == 0 {
                self.note(t, "A fornalha apagou · a lenha acabou.");
            }
        } else if self.furnace.is_none() {
            self.furnace_fuel = 0;
        }
    }
    pub(super) fn light_hearth(&mut self) {
        self.fire = true;
        self.fire_fuel = if self.stage() >= 1 {
            HEARTH_LIGHT
        } else {
            FIRE_LIGHT
        };
    }
    pub(super) fn feed_hearth(&mut self) {
        let (add, cap) = if self.stage() >= 1 {
            (HEARTH_FEED, HEARTH_CAP)
        } else {
            (FIRE_FEED, FIRE_CAP)
        };
        self.fire = true;
        self.fire_fuel = self.fire_fuel.saturating_add(add).min(cap);
    }
    pub fn stage(&self) -> usize {
        self.business.sites.len()
    }
    pub fn propose(&mut self, goal: usize, source: &str, t: usize) -> bool {
        if self.hp <= 0 || goal <= self.stage() || goal <= self.business.goal || goal > 5 {
            return false;
        }
        self.business.goal = goal;
        self.business.source = source.into();
        self.business.intention = format!("Construir {}", PLANS[goal - 1].title);
        self.note(
            t,
            &format!("Projeto de vida · {} ({source}).", PLANS[goal - 1].title),
        );
        true
    }
    pub fn grow(&mut self, t: usize) {
        if self.hp <= 0
            || !self.floor
            || !self.has("Picareta")
            || !self.has("Lança")
            || !self.has("Arco")
        {
            return;
        }
        let next = self.stage() + 1;
        if next <= 5 && self.business.goal < next {
            self.propose(next, "Evolução", t);
        }
    }
    pub fn project_chat(&mut self, s: &str, t: usize) -> Option<String> {
        let goal = if [
            "comércio",
            "comercio",
            "madeireira",
            "loja",
            "comerciante",
            "vender",
        ]
        .iter()
        .any(|v| s.contains(v))
        {
            5
        } else if s.contains("serraria") {
            4
        } else if s.contains("depósito") || s.contains("deposito") {
            3
        } else if s.contains("bancada") {
            2
        } else if s.contains("casa") {
            1
        } else {
            return None;
        };
        let recipe = &PLANS[goal - 1];
        if self.stage() >= goal {
            if goal == 5 {
                return Some(self.reply_shop());
            }
            return Some(format!(
                "A {} já está pronta. Já registrei {} vendas.",
                recipe.title, self.business.sales
            ));
        }
        let inquiry = [
            "quanto",
            "quantas",
            "quantos",
            "custo",
            "precisa",
            "necessário",
            "necessario",
        ]
        .iter()
        .any(|v| s.contains(v));
        if !inquiry {
            self.propose(goal, "Conversa", t);
        }
        let intent = if self.business.goal >= goal {
            format!("A {} está nos meus planos.", recipe.title)
        } else if inquiry {
            format!("Posso considerar a {}.", recipe.title)
        } else {
            format!("Ainda não vou assumir a {}.", recipe.title)
        };
        Some(format!(
            "{intent} Preciso de {} tábuas, {} toras, {} fibras e {} cabos. Tenho {} tábuas, {} toras, {} fibras e {} cabos. Já concluí {} etapa(s).",
            recipe.boards,
            recipe.logs,
            recipe.fiber,
            recipe.handles,
            self.boards(),
            self.bag[1],
            self.bag[2],
            self.handles(),
            self.stage()
        ))
    }
    fn load_wood(&mut self, t: usize, m: &[u8], boards: u32, logs: u8) -> bool {
        if self.boards() < boards && self.bag[1] > 0 {
            self.start("Desdobrando tora", if self.stage() >= 4 { 5 } else { 12 });
            true
        } else if self.boards() < boards || self.bag[1] < logs {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            true
        } else {
            false
        }
    }
    fn go_home(&mut self, m: &[u8], walk: &str) -> bool {
        let Some(home) = self.home else {
            return false;
        };
        if let Some(q) = route(self.pos, m, |q| q == home) {
            if q != self.pos {
                self.pos = q;
                self.action = walk.into();
            }
            true
        } else {
            false
        }
    }
    fn furnace_plot(&self, m: &[u8]) -> Option<usize> {
        let home = self.home?;
        adjacent(home)
            .find(|&q| m[q] == 0)
            .or_else(|| (0..4096).find(|&q| m[q] == 0 && (2..=6).contains(&distance(q, home))))
    }
    fn go_to(&mut self, m: &[u8], dest: usize, walk: &str) -> bool {
        if let Some(q) = route(self.pos, m, |q| q == dest) {
            if q != self.pos {
                self.pos = q;
                self.action = walk.into();
            }
            true
        } else {
            false
        }
    }
    pub(super) fn craft_work(&mut self, t: usize, m: &[u8]) -> bool {
        if !self.floor || self.home.is_none() {
            return false;
        }
        let house = self.stage() >= 1;
        let settled = self.business.goal == 0 || self.business.sites.len() >= self.business.goal;
        if settled && !self.hearth && self.stone < if house { 4 } else { 3 } {
            self.seek(t, m, 4, "Buscando pedras", "Coletando", 8);
            return true;
        }
        if self.hearth && self.fire && self.fire_fuel > 0 && self.fire_fuel < FIRE_LOW {
            if self.stock("Lenha") < 1 {
                if settled {
                    self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
                    return true;
                }
            } else if self.go_home(
                m,
                if house {
                    "Levando lenha à lareira"
                } else {
                    "Levando lenha à fogueira"
                },
            ) {
                if self.home == Some(self.pos) {
                    self.start(
                        if house {
                            "Alimentando lareira"
                        } else {
                            "Alimentando fogueira"
                        },
                        6,
                    );
                }
                return true;
            }
        }
        if self.hearth
            && !self.fire
            && settled
            && (self.stock("Lenha") < 2 || self.stock("Lasca") < 1)
        {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            return true;
        }
        if !self.hearth {
            if house
                && self.stone >= 4
                && self.boards() >= 2
                && self.go_home(m, "Levando pedras à casa")
            {
                if self.home == Some(self.pos) {
                    self.start("Montando lareira", 16);
                }
                return true;
            }
            if !house && self.stone >= 3 && self.go_home(m, "Levando pedras ao abrigo") {
                if self.home == Some(self.pos) {
                    self.start("Montando fogueira", 12);
                }
                return true;
            }
        }
        if self.hearth
            && !self.fire
            && self.stock("Lenha") >= 2
            && self.stock("Lasca") >= 1
            && self.go_home(m, "Levando lenha ao abrigo")
        {
            if self.home == Some(self.pos) {
                self.start(
                    if house {
                        "Acendendo lareira"
                    } else {
                        "Acendendo fogueira"
                    },
                    10,
                );
            }
            return true;
        }
        if !self.needle && self.stock("Osso") >= 1 && self.bag[2] >= 1 {
            self.start("Fazendo agulha de osso", 8);
            return true;
        }
        if self.stage() >= 1
            && !self.clothes
            && self.needle
            && self.stock("Couro") >= 3
            && self.go_home(m, "Levando couro ao abrigo")
        {
            if self.home == Some(self.pos) {
                self.start("Costurando couro", 14);
            }
            return true;
        }
        if settled && self.stage() >= 2 && self.furnace.is_none() && self.stone < 6 {
            self.seek(t, m, 4, "Buscando pedras", "Coletando", 8);
            return true;
        }
        if settled && self.stage() >= 2 && self.furnace.is_none() && self.stock("Lenha") < 2 {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            return true;
        }
        if self.stage() >= 2
            && self.furnace.is_none()
            && self.stone >= 6
            && self.stock("Lenha") >= 2
            && let Some(plot) = self.furnace_plot(m)
            && self.go_to(m, plot, "Levando pedras à fornalha")
        {
            if self.pos == plot {
                self.start("Construindo · Fornalha", 20);
            }
            return true;
        }
        if let Some(plot) = self.furnace
            && self.stock("Minério") >= 2
            && self.stock("Metal") < 4
        {
            if self.furnace_fuel == 0 {
                if self.stock("Lenha") < 2 {
                    if settled {
                        self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
                        return true;
                    }
                } else if self.go_to(m, plot, "Levando lenha à fornalha") {
                    if self.pos == plot {
                        self.start("Acendendo fornalha", 10);
                    }
                    return true;
                }
            } else if self.furnace_fuel < FURNACE_LOW && self.stock("Lenha") >= 1 {
                if self.go_to(m, plot, "Levando lenha à fornalha") {
                    if self.pos == plot {
                        self.start("Alimentando fornalha", 6);
                    }
                    return true;
                }
            } else if self.stock("Lenha") >= 1 && self.go_to(m, plot, "Levando minério à fornalha")
            {
                if self.pos == plot {
                    self.start("Fundindo minério", 16);
                }
                return true;
            }
        }
        if self.stock("Metal") >= 1
            && self.goods.get("Cabo").copied().unwrap_or(0) >= 1
            && !self.has("Martelo")
        {
            self.start("Forjando martelo", 12);
            return true;
        }
        if self.has("Martelo")
            && self.stock("Metal") >= 1
            && self.has("Picareta")
            && !self.has("Picareta de metal")
            && let Some(plot) = self.furnace
        {
            if self.furnace_fuel == 0 {
                if self.stock("Lenha") < 2 {
                    if settled {
                        self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
                        return true;
                    }
                } else if self.go_to(m, plot, "Levando lenha à fornalha") {
                    if self.pos == plot {
                        self.start("Acendendo fornalha", 10);
                    }
                    return true;
                }
            } else if self.go_to(m, plot, "Levando metal à fornalha") {
                if self.pos == plot {
                    self.start("Forjando picareta de metal", 18);
                }
                return true;
            }
        }
        false
    }
    pub(super) fn plan_work(&mut self, t: usize, m: &[u8]) -> bool {
        let stage = self.stage();
        if !self.floor || !self.axe || !self.knife || !self.skill {
            return false;
        }
        let Some(home) = self.home else {
            return false;
        };
        if stage == 5 {
            let store = self.business.sites[4];
            if self.business.price == 0 || self.business.reprice {
                if let Some(q) = route(self.pos, m, |q| q == store) {
                    if q == self.pos {
                        self.start("Definindo preço", 6)
                    } else {
                        self.pos = q;
                        self.action = "Indo à loja".into()
                    }
                    return true;
                }
                return false;
            }
            if self.business.offers < 3 {
                if self.load_wood(t, m, 4, 0) {
                    return true;
                }
                if self.pos == store {
                    self.start("Abastecendo loja", 7);
                    return true;
                }
            } else if t % 120 >= 80 {
                return false;
            }
            if let Some(q) = route(self.pos, m, |q| q == store) {
                if q == self.pos {
                    self.start("Atendendo na loja", 8)
                } else {
                    self.pos = q;
                    self.action = "Indo à loja".into()
                }
                return true;
            }
            return false;
        }
        if stage >= self.business.goal {
            return false;
        }
        let spec = &PLANS[stage];
        if self.tools.len() + 2 < spec.tools {
            return false;
        }
        if self.handles() < spec.handles && self.boards() > 0 {
            self.start("Talhando cabos", if stage >= 2 { 4 } else { 8 });
            return true;
        }
        if self.load_wood(t, m, spec.boards, spec.logs) {
            return true;
        }
        if self.bag[2] < spec.fiber {
            self.seek(t, m, 5, "Buscando fibras", "Coletando", 3);
            return true;
        }
        if stage == 0 {
            self.business.plot = Some(home)
        } else if self.business.plot.is_none_or(|p| m[p] != 0) {
            self.business.plot = (0..4096)
                .filter(|&q| {
                    m[q] == 0
                        && (3..=10).contains(&distance(q, home))
                        && self.business.sites.iter().all(|&r| distance(q, r) >= 3)
                })
                .min_by_key(|&q| distance(q, home) * 10 + distance(q, self.pos));
        }
        if let Some(site) = self.business.plot
            && let Some(q) = route(self.pos, m, |q| q == site)
        {
            if self.pos == site {
                self.start(&format!("Construindo · {}", spec.title), spec.time)
            } else {
                self.pos = q;
                self.action = format!("Levando materiais · {}", spec.title)
            }
            true
        } else {
            self.business.plot = None;
            false
        }
    }
    pub(super) fn finish_site(&mut self, m: &mut [u8]) -> String {
        let stage = self.stage();
        let Some(spec) = PLANS.get(stage) else {
            return "Projeto já encerrado.".into();
        };
        if self.business.goal <= stage
            || self.business.plot != Some(self.pos)
            || self.action != format!("Construindo · {}", spec.title)
            || !self.floor
            || !self.skill
            || !self.axe
            || !self.knife
            || self.tools.len() + 2 < spec.tools
            || (stage == 0 && (m[self.pos] != 6 || self.home != Some(self.pos)))
            || (stage > 0 && m[self.pos] != 0)
            || self.boards() < spec.boards
            || self.bag[1] < spec.logs
            || self.bag[2] < spec.fiber
            || self.handles() < spec.handles
        {
            self.business.plot = None;
            return "Obra adiada · terreno ou materiais indisponíveis.".into();
        }
        *self.goods.entry("Tábua".into()).or_default() -= spec.boards;
        *self.goods.entry("Cabo".into()).or_default() -= spec.handles;
        self.bag[1] -= spec.logs;
        self.bag[2] -= spec.fiber;
        m[self.pos] = 9 + stage as u8;
        self.business.sites.push(self.pos);
        self.business.plot = None;
        if self.stage() == 5 {
            self.business.reprice = true;
        }
        self.life.practice("Instalando assoalho", true);
        format!(
            "Obra concluída · {}. Usei {} tábuas, {} toras, {} fibras e {} cabos.",
            spec.title, spec.boards, spec.logs, spec.fiber, spec.handles
        )
    }
    pub(super) fn buy(&mut self, t: usize, m: &[u8]) -> bool {
        if self.stage() == 5
            || self.boards() >= 4
            || self.hunger >= 40
            || t < self.business.last_deal + 90
        {
            return false;
        }
        let Some(shop) = self.business.order else {
            return false;
        };
        let price = self.business.seen_price.max(1);
        if !economy::willing_to_pay(self, price) {
            if distance(self.pos, shop) <= 2 {
                self.note(
                    t,
                    &format!(
                        "Pensei em comprar tábua, mas {} moedas pesam no saldo de {}.",
                        price, self.coins
                    ),
                );
                self.business.order = None;
                self.business.last_deal = t;
            }
            return false;
        }
        if let Some(q) = route(self.pos, m, |q| distance(q, shop) <= 1) {
            if q == self.pos {
                self.start("Negociando tábuas", 5)
            } else {
                self.pos = q;
                self.action = "Visitando a madeireira".into()
            }
            return true;
        }
        false
    }
}
pub(super) fn sale(seller: &mut Person, buyer: &mut Person, t: usize) {
    let price = seller.business.price;
    if seller.business.offers == 0
        || price == 0
        || seller.hp <= 0
        || buyer.hp <= 0
        || seller.business.sites.get(4) != Some(&seller.pos)
        || buyer.business.order != Some(seller.pos)
        || distance(seller.pos, buyer.pos) > 1
        || buyer.action != "Negociando tábuas"
        || buyer.wait > 0
        || buyer.hunger >= 45
        || buyer.boards() >= 4
        || t < buyer.business.last_deal + 90
        || !economy::willing_to_pay(buyer, price)
    {
        return;
    }
    buyer.coins -= price as u32;
    seller.coins += price as u32;
    seller.business.offers -= 1;
    *buyer.goods.entry("Tábua".into()).or_default() += 1;
    seller.business.sales += 1;
    buyer.business.purchases += 1;
    buyer.business.last_deal = t;
    buyer.business.order = None;
    buyer.business.seen_price = price;
    if seller.business.sales.is_multiple_of(3) {
        seller.business.reprice = true;
    }
    let line = format!(
        "D{} · {} → {} · 1 tábua por {} moedas · saldo {}",
        1 + t / 1440,
        seller.name,
        buyer.name,
        price,
        seller.coins
    );
    for a in [seller, buyer] {
        a.business.ledger.push_front(line.clone());
        a.business.ledger.truncate(30);
        a.note(t, &line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tools_unlock_house_project() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(10),
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            ..Default::default()
        };
        a.grow(20);
        assert_eq!(a.business.goal, 1);
        assert!(a.log.iter().any(|s| s.contains("Casa de madeira")));
    }
    #[test]
    fn house_consumes_boards() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(12),
            pos: 12,
            bag: [0, 8, 10],
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            action: "Construindo · Casa de madeira".into(),
            ..Default::default()
        };
        a.goods.insert("Tábua".into(), 20);
        a.business.goal = 1;
        a.business.plot = Some(12);
        let mut m = [0; 4096];
        m[12] = 6;
        let msg = a.finish_site(&mut m);
        assert!(msg.contains("Casa de madeira"));
        assert_eq!(a.stage(), 1);
        assert_eq!(a.boards(), 0);
        assert_eq!(m[12], 9);
    }
    #[test]
    fn house_keeps_builder_and_owner() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        let a = &mut w.people[0];
        a.home = Some(12);
        a.business.sites.push(12);
        w.tiles[12] = 9;
        w.sync_buildings();
        assert_eq!(w.buildings.len(), 1);
        assert_eq!(w.buildings[0].kind, 9);
        assert_eq!(w.buildings[0].builder, "Tironi");
        assert_eq!(w.buildings[0].owner, "Tironi");
    }
    #[test]
    fn shop_sale_moves_coins_and_board() {
        let mut seller = Person {
            name: "Tironi".into(),
            hp: 100,
            pos: 20,
            coins: 12,
            purse: true,
            ..Default::default()
        };
        seller.business.sites = vec![1, 2, 3, 4, 20];
        seller.business.offers = 2;
        seller.business.price = 3;
        let mut buyer = Person {
            name: "Lia".into(),
            hp: 100,
            pos: 21,
            coins: 10,
            purse: true,
            hunger: 10,
            action: "Negociando tábuas".into(),
            wait: 0,
            ..Default::default()
        };
        buyer.business.order = Some(20);
        sale(&mut seller, &mut buyer, 40);
        assert_eq!(buyer.coins, 7);
        assert_eq!(seller.coins, 15);
        assert_eq!(buyer.boards(), 1);
        assert_eq!(seller.business.offers, 1);
        assert!(seller.business.ledger[0].contains("3 moedas"));
    }
    #[test]
    fn broke_buyer_keeps_coins() {
        let mut seller = Person {
            name: "Tironi".into(),
            hp: 100,
            pos: 20,
            coins: 12,
            purse: true,
            ..Default::default()
        };
        seller.business.sites = vec![1, 2, 3, 4, 20];
        seller.business.offers = 2;
        seller.business.price = 3;
        let mut buyer = Person {
            name: "Lia".into(),
            hp: 100,
            pos: 21,
            coins: 2,
            purse: true,
            hunger: 10,
            action: "Negociando tábuas".into(),
            ..Default::default()
        };
        buyer.business.order = Some(20);
        sale(&mut seller, &mut buyer, 40);
        assert_eq!(buyer.coins, 2);
        assert_eq!(seller.coins, 12);
        assert_eq!(buyer.boards(), 0);
    }
}
