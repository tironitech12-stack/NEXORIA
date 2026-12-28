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
    /// Quem mora nas casas em que cabe mais de uma pessoa.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub residents: Vec<String>,
    /// Lareira acesa: sai fumaça da chaminé.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub smoke: bool,
}
pub const FURNACE: u8 = 20;
const TILE: f32 = 24.0;
const GAP: f32 = 4.0;
pub fn is_building(tile: u8) -> bool {
    matches!(tile, 6 | 9..=13 | housing::BRICK..=housing::TOWER)
}
fn art_size(kind: u8) -> (f32, f32, f32) {
    match kind {
        6 => (48.0 * 0.88, 38.0 * 0.88, 0.0),
        9 => (72.0, 60.0, 0.0),
        10 => (52.0 * 0.95, 36.0 * 0.95, 0.0),
        11 => (64.0, 50.0, 0.0),
        12 => (68.0, 52.0, 0.0),
        13 => (70.0, 56.0, 0.0),
        FURNACE => (36.0 * 1.05, 40.0 * 1.05, 10.0),
        k if k >= housing::MARK => {
            let (w, h) = housing::art_size(k);
            (w, h, 6.0)
        }
        k => {
            let (w, h) = housing::art_size(k);
            (w, h, 0.0)
        }
    }
}
pub(super) fn sprite_rect(pos: usize, kind: u8) -> (f32, f32, f32, f32) {
    let (w, h, dy) = art_size(kind);
    let cx = (xy(pos).0) as f32 * TILE + 12.0;
    let cy = (xy(pos).1) as f32 * TILE + 12.0 + dy;
    (
        cx - w / 2.0 - GAP,
        cy - h - GAP,
        cx + w / 2.0 + GAP,
        cy + GAP,
    )
}
pub fn sprites_overlap(a: usize, ak: u8, b: usize, bk: u8) -> bool {
    let (al, at, ar, ab) = sprite_rect(a, ak);
    let (bl, bt, br, bb) = sprite_rect(b, bk);
    al < br && ar > bl && at < bb && ab > bt
}
pub fn spots(m: &[u8], extra: &[(usize, u8)]) -> Vec<(usize, u8)> {
    let mut out: Vec<_> = m
        .iter()
        .enumerate()
        .take(crate::sim::AREA)
        .filter(|&(_, &k)| is_building(k))
        .map(|(p, &k)| (p, k))
        .collect();
    for &(p, k) in extra {
        if p >= crate::sim::AREA {
            continue;
        }
        match out.iter_mut().find(|o| o.0 == p) {
            // Casa que vai crescer no lugar: vale o tamanho novo.
            Some(o) if k >= housing::BRICK => o.1 = o.1.max(k),
            Some(_) => {}
            None => out.push((p, k)),
        }
    }
    out
}
// Largest padded sprite here spans 92 pixels. Only nearby anchors can intersect.
// Taller homes (housing::FLATS and TOWER) always come in `extra`.
fn nearby<'a>(
    m: &'a [u8],
    extra: &'a [(usize, u8)],
    pos: usize,
) -> impl Iterator<Item = (usize, u8)> + 'a {
    let x = xy(pos).0;
    let y = xy(pos).1;
    (y.saturating_sub(4)..=(y + 4).min(639))
        .flat_map(move |row| {
            (x.saturating_sub(4)..=(x + 4).min(WIDTH - 1)).map(move |col| index(col, row))
        })
        .filter_map(move |p| {
            m.get(p)
                .copied()
                .filter(|&k| is_building(k))
                .map(|k| (p, k))
        })
        .chain(
            extra
                .iter()
                .copied()
                .filter(move |&(p, k)| p < m.len() && (!is_building(m[p]) || k >= housing::BRICK)),
        )
}
pub fn tile_taken(m: &[u8], extra: &[(usize, u8)], pos: usize) -> bool {
    if pos >= crate::sim::AREA {
        return true;
    }
    let left = (xy(pos).0) as f32 * TILE;
    let top = (xy(pos).1) as f32 * TILE;
    let right = left + TILE;
    let bottom = top + TILE;
    nearby(m, extra, pos).any(|(q, k)| {
        let (l, t, r, b) = sprite_rect(q, k);
        l < right && r > left && t < bottom && b > top
    })
}
pub fn fits(m: &[u8], extra: &[(usize, u8)], pos: usize, kind: u8, ignore: Option<usize>) -> bool {
    if pos >= crate::sim::AREA
        || m.len() < crate::sim::AREA
        || cave::blocked(m[pos])
        || cave::is_cave(m[pos])
    {
        return false;
    }
    let tile_ok = if kind == 9 {
        matches!(m[pos], 0 | 6 | 9)
    } else if kind == FURNACE {
        m[pos] == 0 || ignore == Some(pos)
    } else {
        m[pos] == 0 || (is_building(kind) && m[pos] == kind)
    };
    tile_ok
        && nearby(m, extra, pos).all(|(q, k)| {
            ignore == Some(q) || (q == pos && k == kind) || !sprites_overlap(pos, kind, q, k)
        })
}
pub fn open_near(m: &[u8], extra: &[(usize, u8)], home: usize) -> Option<usize> {
    (0..crate::sim::AREA)
        .filter(|&q| m[q] == 0 && !tile_taken(m, extra, q))
        .min_by_key(|&q| distance(q, home))
}
fn next_kind(stage: usize) -> u8 {
    9 + stage as u8
}
impl Land {
    pub fn sync_buildings(&mut self) {
        if self.tiles.len() != crate::sim::AREA {
            return;
        }
        let mut next = Vec::new();
        for pos in 0..crate::sim::AREA {
            let kind = self.tiles[pos];
            if !is_building(kind) {
                continue;
            }
            let owner = self
                .people
                .iter()
                .find(|a| {
                    (housing::is_home(kind)
                        && a.home == Some(pos)
                        && (kind < housing::BRICK || a.lodge.owner))
                        || (kind < housing::BRICK && a.business.sites.contains(&pos))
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
            let home = |a: &&Person| a.hp > 0 && a.home == Some(pos);
            let residents = if kind >= housing::MODERN {
                self.people
                    .iter()
                    .filter(home)
                    .map(|a| a.name.clone())
                    .collect()
            } else {
                vec![]
            };
            let smoke = matches!(kind, 9 | housing::BRICK)
                && self.people.iter().filter(home).any(|a| a.fire);
            next.push(Building {
                pos,
                kind,
                builder,
                owner,
                work,
                residents,
                smoke,
            });
        }
        self.buildings = next;
    }
    pub fn holds(&self) -> Vec<(usize, u8)> {
        let mut extra = Vec::new();
        for a in &self.people {
            extra.extend(a.business.creations.iter().map(|c| (c.pos, 21)));
            if a.wait > 0 && a.business.idea.is_some() && a.action.starts_with("Construindo") {
                extra.push((a.pos, 21));
            }
            if a.hp <= 0 {
                continue;
            }
            if let Some(p) = a.furnace {
                extra.push((p, FURNACE));
            }
            if let Some(p) = a.business.plot {
                extra.push((p, next_kind(a.stage())));
            }
            if a.action == "Erguendo abrigo" {
                extra.push((a.pos, 6));
            }
            if a.action == "Construindo · Fornalha" {
                extra.push((a.pos, FURNACE));
            }
        }
        extra
    }
    fn plot_for(
        &self,
        home: usize,
        kind: u8,
        ignore: Option<usize>,
        extra: &[(usize, u8)],
    ) -> Option<usize> {
        (0..crate::sim::AREA)
            .filter(|&q| ignore != Some(q) && fits(&self.tiles, extra, q, kind, ignore))
            .min_by_key(|&q| (distance(q, home), q))
    }
    pub fn settle_builds(&mut self) {
        if self.tiles.len() != crate::sim::AREA {
            return;
        }
        let mut kept_homes = Vec::new();
        for i in 0..self.people.len() {
            let Some(home) = self.people[i].home.filter(|&p| p < crate::sim::AREA) else {
                continue;
            };
            let kind = self.tiles[home];
            if !is_building(kind) {
                continue;
            }
            // Vizinhos do mesmo prédio dividem o endereço, e casa grande não troca de lugar.
            if kind >= housing::BRICK || kept_homes.iter().any(|&(q, _)| q == home) {
                kept_homes.push((home, kind));
                continue;
            }
            let overlap = kept_homes
                .iter()
                .any(|&(q, k)| sprites_overlap(home, kind, q, k));
            if overlap && let Some(q) = self.plot_for(home, kind, Some(home), &kept_homes) {
                self.tiles[home] = 0;
                self.tiles[q] = kind;
                self.people[i].home = Some(q);
                if self.people[i].pos == home {
                    self.people[i].pos = q;
                }
                for site in &mut self.people[i].business.sites {
                    if *site == home {
                        *site = q;
                    }
                }
                kept_homes.push((q, kind));
            } else {
                kept_homes.push((home, kind));
            }
        }
        for i in 0..self.people.len() {
            let home = self.people[i].home.unwrap_or(self.people[i].pos);
            let sites = self.people[i].business.sites.clone();
            for (n, site) in sites.into_iter().enumerate() {
                if site >= crate::sim::AREA || Some(site) == self.people[i].home {
                    continue;
                }
                let kind = self.tiles[site];
                if !is_building(kind) {
                    continue;
                }
                let extra = self.holds();
                if distance(site, home) <= 14 && fits(&self.tiles, &extra, site, kind, Some(site)) {
                    continue;
                }
                self.tiles[site] = 0;
                if let Some(q) = self.plot_for(home, kind, None, &self.holds()) {
                    self.tiles[q] = kind;
                    self.people[i].business.sites[n] = q;
                    if self.people[i].business.plot == Some(site) {
                        self.people[i].business.plot = Some(q);
                    }
                } else {
                    self.tiles[site] = kind;
                }
            }
            if let Some(plot) = self.people[i].furnace.filter(|&p| p < crate::sim::AREA) {
                let extra = self.holds();
                if (distance(plot, home) > 14
                    || !fits(&self.tiles, &extra, plot, FURNACE, Some(plot)))
                    && let Some(q) = self.plot_for(home, FURNACE, Some(plot), &extra)
                {
                    self.people[i].furnace = Some(q);
                }
            }
            if let Some(plot) = self.people[i].life.plot.filter(|&p| p < crate::sim::AREA)
                && matches!(self.tiles[plot], 7 | 8)
                && tile_taken(&self.tiles, &self.holds(), plot)
                && let Some(q) = open_near(&self.tiles, &self.holds(), home)
            {
                self.tiles[q] = self.tiles[plot];
                self.tiles[plot] = 0;
                self.people[i].life.plot = Some(q);
            }
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Enterprise {
    pub idea: Option<Design>,
    pub creations: Vec<Creation>,
    /// Projetos que dependem de peças do vale. Não prendem a pessoa: a vida segue.
    pub waiting: Vec<Design>,
    /// Ideias já testadas que a física não permite.
    pub refuted: Vec<String>,
    #[serde(default)]
    pub wish: Option<String>,
    #[serde(default)]
    pub shop: Option<usize>,
    pub goal: usize,
    pub sites: Vec<usize>,
    pub source: String,
    pub sales: u32,
    pub purchases: u32,
    pub offers: u8,
    pub demand: u8,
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
impl Enterprise {
    /// Resumo curto para a IA: o que espera peças e o que ainda falta.
    pub fn pending(&self) -> Vec<serde_json::Value> {
        self.waiting
            .iter()
            .take(8)
            .map(|d| {
                let left: matter::Parts = d
                    .parts
                    .iter()
                    .map(|(k, n)| (k.clone(), n - d.held.get(k).copied().unwrap_or(0).min(*n)))
                    .filter(|(_, n)| *n > 0)
                    .collect();
                serde_json::json!({"nome": d.name, "falta": left})
            })
            .collect()
    }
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
    pub fn has_shop(&self) -> bool {
        self.business.shop.is_some()
            || self.stage() >= 5
            || self
                .business
                .creations
                .iter()
                .any(|c| c.effect.is_some() && conversation::fold(&c.design.name).contains("loja"))
    }
    pub fn shop_pos(&self) -> Option<usize> {
        self.business.shop.or_else(|| {
            if self.stage() >= 5 {
                self.business.sites.get(4).copied()
            } else {
                self.business.sites.iter().copied().find(|&p| {
                    self.business.creations.iter().any(|c| {
                        c.pos == p
                            && c.effect.is_some()
                            && conversation::fold(&c.design.name).contains("loja")
                    })
                })
            }
        })
    }
    pub fn grow(&mut self, t: usize) {
        if self.hp <= 0
            || self.home.is_none()
            || !self.axe
            || self.business.idea.is_some()
            || self.business.wish.is_some()
            || self.business.goal > self.stage()
            || self.focus != "construir"
        {
            return;
        }
        if let Some(name) = catalog::choose(self, t) {
            self.business.wish = Some(name.clone());
            self.business.intention = format!("Construir {name}");
            self.note(t, &format!("Quero construir {name}."));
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
            let name = ["Casa", "Bancada", "Depósito", "Serraria", "Loja"][goal - 1];
            if !self.propose_creation(name, recipe.title) {
                self.propose(goal, "Conversa", t);
            }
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
    pub(super) fn load_wood(&mut self, t: usize, m: &[u8], boards: u32, logs: u8) -> bool {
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
    pub(super) fn furnace_plot(&self, m: &[u8]) -> Option<usize> {
        let home = self.home?;
        adjacent(home)
            .find(|&q| fits(m, &self.claims, q, FURNACE, None))
            .or_else(|| {
                (0..crate::sim::AREA)
                    .filter(|&q| fits(m, &self.claims, q, FURNACE, None))
                    .min_by_key(|&q| distance(q, home) * 10 + distance(q, self.pos))
            })
    }
    pub(super) fn go_to(&mut self, m: &[u8], dest: usize, walk: &str) -> bool {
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
        if !self.has("Martelo") && self.stock("Metal") >= 1 {
            if self.handles() == 0 {
                if self.boards() > 0 {
                    self.start("Talhando cabos", 6);
                    return true;
                }
                if self.bag[1] > 0 {
                    self.start("Desdobrando tora", 8);
                    return true;
                }
                if settled {
                    self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
                    return true;
                }
            } else {
                self.start("Forjando martelo", 12);
                return true;
            }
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
        if economy::wants_coins(self)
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
                    self.start("Cunhando moedas", 14);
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
        if let Some(store) = self.shop_pos() {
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
            if !self.customer {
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
                if let Some(q) = route(self.pos, m, |q| q == store) {
                    if q != self.pos {
                        self.pos = q;
                        self.action = "Indo à loja".into();
                    }
                    return true;
                }
                return false;
            }
            let guided = t < self.until
                && matches!(
                    self.focus.as_str(),
                    "explorar" | "minerar" | "caçar" | "madeira" | "caverna" | "encontrar"
                );
            if guided {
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
        } else if self
            .business
            .plot
            .is_none_or(|p| !fits(m, &self.claims, p, next_kind(stage), None))
        {
            self.business.plot = (0..crate::sim::AREA)
                .filter(|&q| fits(m, &self.claims, q, next_kind(stage), None))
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
            || (stage == 0 && !fits(m, &self.claims, self.pos, 9, Some(self.pos)))
            || (stage > 0 && !fits(m, &self.claims, self.pos, next_kind(stage), None))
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
            self.business.shop = self.business.sites.get(4).copied();
            self.business.reprice = true;
        }
        self.life.practice("Instalando assoalho", true);
        format!(
            "Obra concluída · {}. Usei {} tábuas, {} toras, {} fibras e {} cabos.",
            spec.title, spec.boards, spec.logs, spec.fiber, spec.handles
        )
    }
    pub(super) fn buy(&mut self, t: usize, m: &[u8]) -> bool {
        if self.has_shop()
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
        || seller.shop_pos() != Some(seller.pos)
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
        "D{} · {} › {} · 1 tábua por {} moedas · saldo {}",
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
        a.focus = "construir".into();
        a.prompt = "Quero construir obras no vale.".into();
        a.life.identity.points[5] = 5;
        a.grow(20);
        assert!(a.business.wish.is_some());
        assert!(a.log.iter().any(|s| s.contains("Quero construir")));
    }
    #[test]
    fn shop_does_not_force_the_next_work() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(10),
            hearth: true,
            furnace: Some(18),
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            prompt: "Vivo numa cabana e só pesco.".into(),
            ..Default::default()
        };
        a.business.sites = vec![10, 20, 30, 40, 50];
        a.business.goal = 5;
        a.life.observed.insert(11, 1);
        a.grow(20);
        assert!(a.business.wish.is_none());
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
        let mut m = [0; crate::sim::AREA];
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
    fn stacked_village_reserves_each_build() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.tiles.fill(0);
        let home = 2002;
        w.people[0].home = Some(home);
        w.people[0].business.sites = vec![home, 1810, 1940, 1936, 2131];
        w.people[0].furnace = Some(2066);
        w.people[0].life.plot = Some(1938);
        w.tiles[home] = 9;
        w.tiles[1810] = 10;
        w.tiles[1940] = 11;
        w.tiles[1936] = 12;
        w.tiles[2131] = 13;
        w.tiles[1938] = 8;
        assert!(sprites_overlap(home, 9, 1936, 12));
        assert!(sprites_overlap(home, 9, 2131, 13));
        assert!(sprites_overlap(home, 9, 2066, FURNACE));
        w.settle_builds();
        let sites = w.people[0].business.sites.clone();
        let furnace = w.people[0].furnace.unwrap();
        let mut spots = vec![(furnace, FURNACE)];
        for (i, &site) in sites.iter().enumerate() {
            let kind = 9 + i as u8;
            assert_eq!(w.tiles[site], kind);
            assert!(distance(site, home) <= 14);
            spots.push((site, kind));
        }
        assert!(distance(furnace, home) <= 14);
        for i in 0..spots.len() {
            for j in i + 1..spots.len() {
                assert!(
                    !sprites_overlap(spots[i].0, spots[i].1, spots[j].0, spots[j].1),
                    "{:?} overlaps {:?}",
                    spots[i],
                    spots[j]
                );
            }
        }
        let garden = w.people[0].life.plot.unwrap();
        assert!(!tile_taken(&w.tiles, &w.holds(), garden));
        assert!(!fits(&w.tiles, &w.holds(), 1936, 12, None));
    }
    #[test]
    fn workshop_needs_a_free_lot() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(12),
            pos: 12,
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            ..Default::default()
        };
        a.business.sites.push(12);
        a.business.goal = 2;
        a.goods.insert("Tábua".into(), 6);
        a.goods.insert("Cabo".into(), 2);
        let mut m = [0; crate::sim::AREA];
        m[12] = 9;
        m[13] = 10;
        assert!(a.plan_work(1, &m));
        let plot = a.business.plot.expect("lote livre");
        assert_ne!(plot, 12);
        assert_ne!(plot, 13);
        assert!(fits(&m, &[], plot, 10, None));
        assert!(!sprites_overlap(plot, 10, 12, 9));
        assert!(!sprites_overlap(plot, 10, 13, 10));
    }
    #[test]
    fn stocked_shop_leaves_time_to_advance() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(12),
            pos: 12,
            hearth: true,
            fire: true,
            fire_fuel: 200,
            furnace: Some(48),
            tools: vec![
                "Picareta".into(),
                "Lança".into(),
                "Arco".into(),
                "Picareta de metal".into(),
            ],
            ..Default::default()
        };
        a.business.sites = vec![12, 20, 28, 36, 44];
        a.business.goal = 5;
        a.business.price = 3;
        a.business.offers = 3;
        a.goods.insert("Metal".into(), 4);
        a.bag = [1, 3, 2];
        let m = [0; crate::sim::AREA];
        assert!(!a.plan_work(10, &m));
        assert!(!a.plan_work(100, &m));
        a.focus = "caçar".into();
        a.until = 200;
        assert!(!a.plan_work(40, &m));
        assert!(a.craft_work(100, &m));
        assert_eq!(a.action, "Desdobrando tora");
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
        sale(&mut seller, &mut buyer, 100);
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
        sale(&mut seller, &mut buyer, 100);
        assert_eq!(buyer.coins, 2);
        assert_eq!(seller.coins, 12);
        assert_eq!(buyer.boards(), 0);
    }
}
