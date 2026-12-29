mod dialogue;
mod discovery;
mod geography;
mod settlers;
mod visits;
// Keep the original strip first so all saved tile and sector IDs remain valid.
const STRIP: usize = 64 * 640;
// Nove faixas de 64 colunas. A ordem no vetor é a de quando cada uma nasceu (mundos salvos
// guardam índices): 5 e 7 são a neve, no extremo oeste, e 6 e 8 o deserto, no leste.
const WIDTH: usize = 576;
pub const AREA: usize = WIDTH * 640;
/// Mundo salvo antes dos extremos; também era o sentinela de "sem lugar".
const OLD_AREA: usize = STRIP * 5;
const COLUMN: [usize; 9] = [4, 5, 6, 2, 3, 1, 7, 0, 8];
const AT_COLUMN: [usize; 9] = [7, 5, 3, 4, 0, 1, 2, 6, 8];
fn xy(p: usize) -> (usize, usize) {
    (COLUMN[p / STRIP % 9] * 64 + p % 64, p % STRIP / 64)
}
fn index(x: usize, y: usize) -> usize {
    AT_COLUMN[x / 64 % 9] * STRIP + y * 64 + x % 64
}
pub(crate) mod atlas;
mod building;
mod catalog;
mod cave;
mod civilization;
mod economy;
use economy::{settle_purse, trade};
mod actions;
mod arms;
mod cognition;
mod conversation;
mod creations;
mod housing;
mod kin;
mod learning;
pub mod life;
pub(crate) mod matter;
mod memory;
mod navigation;
mod player;
mod projects;
pub mod roster;
pub mod schemes;
mod walls;
mod work;
use bevy_ecs::prelude::*;
use creations::{Creation, Design};
pub use housing::staged;
use navigation::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[derive(Clone, Serialize, Deserialize, Default, Debug)]
pub struct Person {
    #[serde(default)]
    pub citizen: civilization::Citizen,
    #[serde(default)]
    pub life: life::Life,
    pub name: String,
    pub pos: usize,
    pub look: usize,
    pub profile: usize,
    pub hp: i32,
    pub hunger: i32,
    pub thirst: i32,
    pub energy: i32,
    pub bag: [u8; 3],
    pub skill: bool,
    pub home: Option<usize>,
    pub action: String,
    pub log: VecDeque<String>,
    pub chat: VecDeque<String>,
    #[serde(default)]
    pub chat_peers: VecDeque<Option<usize>>,
    pub ties: BTreeMap<String, u32>,
    pub born: usize,
    pub sick: bool,
    #[serde(default)]
    pub stone: u8,
    #[serde(default)]
    pub goods: BTreeMap<String, u32>,
    #[serde(default)]
    pub journal: discovery::Journal,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub traits: [u8; 6],
    #[serde(default)]
    pub style: crate::skin::Style,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub focus: String,
    #[serde(default)]
    pub until: usize,
    #[serde(default)]
    pub target: Option<usize>,
    #[serde(default)]
    pub prey: Option<usize>,
    #[serde(default)]
    pub recent: VecDeque<usize>,
    #[serde(default, with = "visits")]
    pub visits: Vec<u16>,
    #[serde(default)]
    visit_at: Option<usize>,
    #[serde(default)]
    pub knife: bool,
    #[serde(default)]
    pub axe: bool,
    #[serde(default)]
    pub floor: bool,
    #[serde(default)]
    pub fire: bool,
    #[serde(default)]
    pub fire_fuel: u16,
    #[serde(default)]
    pub hearth: bool,
    #[serde(default)]
    pub clothes: bool,
    #[serde(default)]
    pub needle: bool,
    #[serde(default)]
    pub furnace: Option<usize>,
    #[serde(default)]
    pub furnace_fuel: u16,
    #[serde(default)]
    pub atlas: Vec<atlas::Cell>,
    #[serde(default)]
    cell_at: Option<usize>,
    #[serde(default)]
    pub business: projects::Enterprise,
    #[serde(skip)]
    pub customer: bool,
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub purse: bool,
    #[serde(default)]
    pub purse_settled: bool,
    #[serde(default)]
    pub minted: u32,
    #[serde(default)]
    pub dismantle: Option<usize>,
    #[serde(default)]
    pub cave_seen: bool,
    #[serde(default)]
    pub seek: String,
    #[serde(default)]
    pub seek_cell: Option<usize>,
    #[serde(default)]
    pub duration: u8,
    wait: u8,
    hint: usize,
    tries: u8,
    #[serde(skip, default)]
    pub claims: Vec<(usize, u8)>,
    /// Onde há gente e bicho agora: parede não se assenta em cima.
    #[serde(skip, default)]
    pub bodies: Vec<usize>,
    #[serde(skip, default)]
    pub company: Vec<serde_json::Value>,
    #[serde(default)]
    pub sex: u8,
    #[serde(default)]
    pub player: bool,
    #[serde(default)]
    pub manual: String,
    #[serde(default)]
    pub walk: Option<usize>,
    #[serde(default)]
    pub hail: String,
    #[serde(default)]
    pub hail_who: Option<usize>,
    #[serde(default)]
    pub trust: BTreeMap<String, u8>,
    #[serde(default)]
    pub lead: String,
    #[serde(default)]
    pub lead_at: Option<usize>,
    #[serde(default = "grown")]
    pub adult: bool,
    #[serde(default)]
    pub stage: u8,
    #[serde(default)]
    pub parents: Vec<String>,
    #[serde(default)]
    pub tastes: Vec<String>,
    #[serde(default)]
    pub due: Option<usize>,
    #[serde(default)]
    pub other_parent: String,
    #[serde(default)]
    pub next_child: usize,
    #[serde(default)]
    pub romance: BTreeMap<String, u16>,
    #[serde(default)]
    pub lodge: housing::Lodge,
    /// Vida abandonada sem uso: o número dela pode receber quem chegar.
    #[serde(default)]
    pub vacated: bool,
}
fn grown() -> bool {
    true
}
#[derive(Resource, Serialize, Deserialize)]
pub struct Land {
    #[serde(default)]
    pub village: civilization::Village,
    pub tick: usize,
    pub tiles: Vec<u8>,
    #[serde(default)]
    pub ecology: u8,
    #[serde(skip)]
    pub depth: BTreeMap<usize, u8>,
    pub people: Vec<Person>,
    pub animals: Vec<usize>,
    #[serde(default)]
    pub animal_kinds: Vec<u8>,
    pub seed: u32,
    #[serde(default)]
    pub buildings: Vec<projects::Building>,
    #[serde(default)]
    pub plots: schemes::Chronicle,
    #[serde(skip)]
    pub walls: walls::Walls,
    /// Números dos jogadores veteranos que estão aqui agora; os outros ficam fora de guerra.
    #[serde(skip)]
    pub present: BTreeSet<usize>,
}
impl Land {
    pub fn new(seed: u32, demo: bool) -> Self {
        let mut n = seed;
        let mut tiles = vec![];
        for p in 0..4096 {
            let (x, y) = ((p % 64) as f64, (p / 64) as f64);
            let d = (x - 35. - 6. * (y / 6.).sin() - 2. * (y / 3.7).cos()).abs();
            n = n.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = n >> 24;
            let forest = (x / 3.).sin() + (y / 4.).cos();
            tiles.push(if d < 2.6 {
                1
            } else if d < 3.5 {
                0
            } else if r < 12 {
                2
            } else if r < 21 {
                4
            } else if r < 31 {
                5
            } else if r < if forest > 0.4 { 107 } else { 48 } {
                3
            } else {
                0
            });
        }
        let mut w = Land {
            village: Default::default(),
            tick: 0,
            tiles,
            ecology: 0,
            depth: Default::default(),
            people: vec![],
            animals: vec![1427, 1943, 2326, 2130, 1753, 2457, 1680],
            animal_kinds: vec![],
            seed,
            buildings: vec![],
            plots: Default::default(),
            walls: Default::default(),
            present: Default::default(),
        };
        w.restore();
        if demo {
            for (i, name) in [
                "Iara", "Luan", "Cora", "Tomé", "Sol", "Nilo", "Bia", "Yuri", "Mira", "Kai", "Lia",
                "Raul",
            ]
            .iter()
            .enumerate()
            {
                w.add(name, i % 3, i % 4);
            }
        }
        w
    }
    /// Devolve o número de quem chegou: o de uma vaga abandonada ou um novo.
    pub fn add(&mut self, name: &str, profile: usize, look: usize) -> usize {
        let spare = self.people.iter().position(|p| p.vacated);
        let i = spare.unwrap_or(self.people.len());
        let mut a = Person {
            name: name.into(),
            profile,
            look,
            pos: 32 * 64 + 22 + i % 4 + 64 * (i / 4 % 3),
            hp: 100,
            energy: 95,
            hunger: 48,
            thirst: 58,
            born: self.tick,
            action: "Observando a margem".into(),
            ..Default::default()
        };
        a.life.born(name, self.tick);
        a.adult = true;
        a.stage = 4;
        a.sex = player::sex_from_name(name);
        economy::settle_purse(&mut a);
        a.note(self.tick, "Cheguei ao vale.");
        if spare.is_some() {
            self.forget(i);
            self.people[i] = a;
        } else {
            self.people.push(a);
        }
        i
    }
    pub fn living(&self) -> usize {
        self.people.iter().filter(|p| p.hp > 0).count()
    }
    /// O vale comporta `MAX_PEOPLE` vivos. Mortos continuam na lista (os índices são identidades),
    /// mas não ocupam vaga; o segundo teto só protege a memória.
    pub fn full(&self) -> bool {
        self.living() >= crate::MAX_PEOPLE
            || (self.people.len() >= crate::MAX_PEOPLE * 20
                && !self.people.iter().any(|p| p.vacated))
    }
    pub fn step(&mut self) {
        self.tick += 1;
        let t = self.tick;
        if t.is_multiple_of(600) {
            for a in self.people.iter_mut().filter(|a| a.hp <= 0) {
                a.visits = vec![];
                a.atlas = vec![];
            }
        }
        while self.animals.len() < cave::FAUNA {
            let i = self.animals.len();
            self.animals.push(crate::sim::AREA);
            self.animal_kinds.push(cave::species(i, t, self.seed));
        }
        if self.animal_kinds.len() != self.animals.len() {
            self.restore();
        }
        let mut born = vec![];
        self.refresh_walls();
        let _walls = navigation::walled(&self.walls);
        for (i, p) in self.animals.iter_mut().enumerate() {
            if *p == crate::sim::AREA {
                if (t + i).is_multiple_of(43) {
                    let mut q = (t * 71 + i * 193 + self.seed as usize) % crate::sim::AREA;
                    if let Some(strip) = cave::home_strip(i) {
                        q = strip * STRIP + q % STRIP;
                    }
                    if self.tiles[q] == 0 && !navigation::solid(q) && self.people.iter().all(|a| distance(q, a.pos) > 6) {
                        *p = q;
                        born.push(i);
                    }
                }
                continue;
            }
            // O yeti é arisco: sente gente de longe e dispara na direção contrária.
            let near = (i >= 25 && self.animal_kinds[i] == cave::YETI)
                .then(|| {
                    self.people
                        .iter()
                        .filter(|a| a.hp > 0 && distance(*p, a.pos) <= cave::WARY)
                        .map(|a| a.pos)
                        .min_by_key(|&q| distance(*p, q))
                })
                .flatten();
            // Em fuga anda duas vezes em cada três passos: dá para alcançar, mas custa.
            let due = if near.is_some() {
                !(t + i).is_multiple_of(3)
            } else {
                (t + i).is_multiple_of(4)
            };
            if due {
                let choices: Vec<_> = adjacent(*p)
                    .filter(|q| !cave::blocked(self.tiles[*q]) && !cave::is_cave(self.tiles[*q]))
                    .filter(|q| !navigation::solid(*q))
                    .filter(|q| cave::home_strip(i).is_none_or(|s| q / STRIP == s))
                    .collect();
                if let Some(from) = near {
                    if let Some(&q) = choices
                        .iter()
                        .filter(|&&q| distance(q, from) > distance(*p, from))
                        .max_by_key(|&&q| distance(q, from))
                    {
                        *p = q;
                    }
                } else if !choices.is_empty() {
                    *p = choices[((t * 71 + i * 17) ^ (t / 8)) % choices.len()]
                }
            }
        }
        for i in born {
            self.animal_kinds[i] = cave::species(i, t, self.seed);
        }
        self.end_distant_talks();
        self.schemes();
        self.guide_seeks();
        self.sync_social();
        self.keep_pacts();
        economy::notice_shops(self);
        for i in 0..self.people.len() {
            let shop = self.people[i].shop_pos();
            self.people[i].customer = shop.is_some_and(|pos| {
                self.people.iter().enumerate().any(|(j, b)| {
                    i != j && b.hp > 0 && b.business.order == Some(pos) && distance(b.pos, pos) <= 1
                })
            });
            let claims = self.claimed();
            let mother_pos = if self.people[i].adult {
                None
            } else {
                self.people[i].parents.first().and_then(|name| {
                    self.people
                        .iter()
                        .find(|p| p.name == *name && p.hp > 0)
                        .map(|p| p.pos)
                })
            };
            let building = self.people[i].business.idea.as_ref().filter(|d| !d.pieces.is_empty()).map(|d| d.built);
            let bodies = building.map(|_| {
                self.people
                    .iter()
                    .enumerate()
                    .filter(|(j, p)| *j != i && p.hp > 0)
                    .map(|(_, p)| p.pos)
                    .chain(self.animals.iter().copied().filter(|&p| p < crate::sim::AREA))
                    .collect::<Vec<_>>()
            });
            // As paredes podem ter mudado no turno de quem veio antes.
            self.refresh_walls();
            let _walls = navigation::walled(&self.walls);
            let held = self.people[i].hp > 0
                && self.people[i].stage > 0
                && !self.plots.civic.jailed.contains_key(&self.people[i].name)
                && self.break_out(i);
            let (before, rest) = self.people.split_at_mut(i);
            let a = &mut rest[0];
            if a.hp <= 0 {
                continue;
            }
            if let Some(due) = a.life.garden
                && due <= t
            {
                if let Some(q) = a.life.plot
                    && self.tiles[q] == 7
                {
                    self.tiles[q] = 8;
                    a.life.cultivated = true;
                    a.note(t, "Colheita disponível perto do abrigo.")
                }
                a.life.garden = None;
            }
            cognition::observe(a, &self.tiles);
            a.survey(t, &self.tiles);
            if a.fire {
                a.hearth = true;
            }
            a.burn_fuel(t);
            a.claims = claims;
            a.bodies = bodies.unwrap_or_default();
            let previous_action = a.action.clone();
            let previous_pos = a.pos;
            let _sail = navigation::sailing(a.sails());
            if self.plots.civic.jailed.contains_key(&a.name) {
                Land::serve_time(a, t);
            } else if held {
                // Este turno foi gasto abrindo caminho.
            } else if !a.adult {
                a.act_child(t, &mut self.tiles, mother_pos);
            } else if a.player {
                a.act_player(t, &mut self.tiles, &mut self.animals);
            } else {
                learning::review(a, t);
                a.think(t, &mut self.tiles, &mut self.animals);
            }
            if a.adult && a.hp > 0 {
                a.collect_geology(t, &mut self.tiles);
                a.research(t, &self.tiles);
            }
            if a.player && !a.model.is_empty() && a.action != previous_action {
                a.trace(t, &format!("Atividade · {}", a.action));
            }
            drop(_sail);
            if matches!(self.tiles[a.pos], 1 | 23) && !a.sails() {
                a.pos = if cave::blocked(self.tiles[previous_pos]) {
                    cave::nearest_bank(previous_pos, &self.tiles)
                } else {
                    previous_pos
                };
                a.walk = None;
            }
            a.life.cause = cognition::motive(a);
            if a.hp <= 0 {
                continue;
            }
            if cave::is_cave(self.tiles[a.pos]) && t.is_multiple_of(6) {
                a.energy = (a.energy - 1).max(0);
            }
            let pos = a.pos;
            for (j, b) in before
                .iter_mut()
                .enumerate()
                .filter(|(_, b)| b.hp > 0 && dialogue::audible(&self.tiles, pos, b.pos))
            {
                if !a.ties.contains_key(&b.name) {
                    a.note(t, &format!("Conheci {}.", b.name));
                    b.note(t, &format!("Conheci {}.", a.name));
                    a.ties.insert(b.name.clone(), 1);
                    b.ties.insert(a.name.clone(), 1);
                }
                cognition::contact(a, b, t);
                cognition::contact(b, a, t);
                let busy = (a.focus == "conversa" && t < a.until && a.hail != b.name)
                    || (b.focus == "conversa" && t < b.until && b.hail != a.name);
                if !busy
                    && a.life.dialogue.is_none()
                    && b.life.dialogue.is_none()
                    && std::env::var_os("NEXORIA_WORLD_MODEL").is_none()
                {
                    cognition::greet(a, b, t, i, j);
                }
                if t.is_multiple_of(3) {
                    trade(a, b, t);
                    trade(b, a, t);
                }
                projects::sale(a, b, t);
                projects::sale(b, a, t);
            }
        }
        self.end_distant_talks();
        self.finish_hails();
        self.family_life();
        self.settlement();
        self.lodging();
        self.sync_buildings();
    }
    fn keep_pacts(&mut self) {
        let t = self.tick;
        let snapshot: Vec<_> = self
            .people
            .iter()
            .map(|p| (p.name.clone(), p.pos, p.hp > 0))
            .collect();
        for a in &mut self.people {
            let Some(pact) = a.life.pact.clone() else {
                continue;
            };
            let partner = snapshot
                .iter()
                .find(|(name, _, alive)| *alive && name == &pact.with);
            if a.hp <= 0 || t >= pact.until || partner.is_none() {
                if a.hp > 0 && !pact.with.is_empty() {
                    a.note(t, &format!("O combinado com {} terminou.", pact.with));
                }
                a.drop_pact();
                if a.seek == pact.with {
                    a.seek.clear();
                }
                continue;
            }
            if a.focus == "conversa" && t < a.until {
                continue;
            }
            let (_, pos, _) = partner.unwrap();
            if pact.goal == "construir" && !a.skill {
                continue;
            }
            a.focus = pact.goal.clone();
            a.until = pact.until;
            if a.home.is_some() && distance(a.pos, *pos) > 3 {
                a.seek = pact.with.clone();
                a.seek_cell = None;
                a.focus = "encontrar".into();
                a.target = Some(*pos);
            } else if a.seek == pact.with {
                a.seek.clear();
                a.focus = pact.goal.clone();
            }
        }
    }
    fn guide_seeks(&mut self) {
        let snapshot: Vec<_> = self
            .people
            .iter()
            .map(|p| (p.name.clone(), p.pos, p.hp > 0))
            .collect();
        let t = self.tick;
        let tiles = self.tiles.clone();
        for a in &mut self.people {
            if a.hp <= 0 || !a.guide_ready() {
                continue;
            }
            if !a.seek.is_empty() {
                if let Some((_, pos, true)) = snapshot
                    .iter()
                    .find(|(name, _, alive)| *alive && name.eq_ignore_ascii_case(&a.seek))
                {
                    a.target = Some(*pos);
                    a.seek_cell = Some(atlas::cell_id(*pos));
                    a.focus = "encontrar".into();
                    a.until = t + 40;
                } else {
                    a.seek.clear();
                }
            } else if let Some(cell) = a.seek_cell {
                if atlas::cell_id(a.pos) == cell {
                    a.seek_cell = None;
                } else if let Some(dest) = a.walkable_in_cell(&tiles, cell) {
                    a.target = Some(dest);
                    a.focus = "encontrar".into();
                    a.until = t + 40;
                }
            }
        }
    }
    pub fn old_cabin(&self, i: usize) -> Option<usize> {
        let home = self.people.get(i)?.home;
        let pos = self.people[i].pos;
        (0..self.tiles.len().min(crate::sim::AREA))
            .filter(|&p| self.tiles[p] == 6 && home != Some(p))
            .filter(|&p| self.people.iter().all(|a| a.hp <= 0 || a.home != Some(p)))
            .min_by_key(|&p| distance(p, pos))
    }
    pub fn advise_dismantle(&mut self, i: usize, text: &str) {
        if !conversation::wants_dismantle(text) {
            return;
        }
        let cabin = self.old_cabin(i);
        let tick = self.tick;
        let a = &mut self.people[i];
        let reply = if !a.skill {
            "Ainda não sei desmontar uma cabana. Preciso entender as amarras primeiro.".into()
        } else if let Some(site) = cabin {
            a.dismantle = Some(site);
            a.target = Some(site);
            format!(
                "Consigo. A cabana antiga está em {}. Vou até lá, desmontar e guardar 2 toras e 1 fibra.",
                atlas::pos_name(site)
            )
        } else if a.stage() >= 1 {
            "A cabana antiga já virou esta casa de madeira. Não sobrou outra cabana para desmontar."
                .into()
        } else if a.home.is_some() {
            "A cabana ainda é meu abrigo. Se eu desmontar, fico sem casa.".into()
        } else {
            "Não há cabana antiga para desmontar.".into()
        };
        if let Some(entry) = a.chat.front_mut()
            && let Some((head, _)) = entry.split_once('\n')
        {
            *entry = format!("{head}\n{}  ·  IA local  ·  {reply}", a.name);
        }
        a.note(tick, "Recebi o pedido de desmontar a cabana antiga.");
    }
    pub fn advise_seek(&mut self, i: usize, text: &str) {
        let folded = text.to_lowercase();
        let going = [
            "vá até",
            "va ate",
            "vá para",
            "va para",
            "procure",
            "encontre",
            "encontrar",
            "setor",
            "célula",
            "celula",
            "vá ao",
            "va ao",
            "chama",
            "chame",
            "chamar",
            "pedir ajuda",
            "peça ajuda",
            "peca ajuda",
        ]
        .iter()
        .any(|k| folded.contains(k));
        if !going {
            return;
        }
        let others: Vec<_> = self
            .people
            .iter()
            .enumerate()
            .filter(|(j, p)| *j != i && p.hp > 0)
            .map(|(_, p)| p.name.clone())
            .collect();
        let named = others
            .iter()
            .find(|name| folded.contains(&name.to_lowercase()))
            .cloned()
            .or_else(|| {
                (others.len() == 1
                    && ["chama", "chame", "chamar", "ajuda", "ele", "ela"]
                        .iter()
                        .any(|k| folded.contains(k)))
                .then(|| others[0].clone())
            });
        let person = &mut self.people[i];
        if let Some(name) = named {
            person.seek = name;
            person.seek_cell = None;
            person.focus = "encontrar".into();
            person.until = self.tick + 180;
            person.note(
                self.tick,
                &format!("Recebi o conselho de ir até {}.", person.seek),
            );
            return;
        }
        if let Some(cell) = atlas::parse_cell(&folded) {
            person.seek.clear();
            person.seek_cell = Some(cell);
            person.focus = "encontrar".into();
            person.until = self.tick + 180;
            person.note(
                self.tick,
                &format!(
                    "Recebi o conselho de ir ao setor {}.",
                    atlas::cell_name(cell)
                ),
            );
        }
    }
    pub fn folk(&self) -> Vec<serde_json::Value> {
        self.people
            .iter()
            .enumerate()
            .map(|(i, a)| {
                serde_json::json!({
                    "social": self.gesture(i).map(|(kind, with)| serde_json::json!({"kind": kind, "with": with})),
                    "name": a.name,
                    "pos": a.pos,
                    "cell": atlas::pos_name(a.pos),
                    "alive": a.hp > 0,
                    "action": a.action,
                    "specialty": a.life.specialty,
                    "role": a.life.pact.as_ref().map(|p| &p.goal),
                    "sales": a.business.sales,
                    "focus": a.focus,
                    "cause": a.life.cause,
                    "ambition": a.life.ambition,
                    "short_plan": a.life.short_plan,
                    "strategy": a.life.strategy,
                    "mind": if a.model.is_empty() { &a.life.mind } else { &a.model },
                    "pact": a.life.pact.as_ref().map(|p| p.task.as_str()).unwrap_or(""),
                    "dialogue": if a.player { "" } else { &a.life.last_line },
                    "ally": a.life.pact.as_ref().map(|p|p.with.as_str()).unwrap_or(""),
                    "partners": a.life.partners,
                    "sex": a.sex,
                    "player": a.player,
                    "lead": a.lead,
                    "age": a.life.age,
                    "adult": a.adult,
                    "stage": a.stage,
                    "parents": a.parents,
                    "tastes": a.tastes,
                    "expecting": a.due.is_some(),
                    "goods": a.goods,
                    "fruta": a.bag[0],
                    "gang": a.life.shade.gang,
                    "notoriety": a.life.shade.notoriety,
                    "slain_by": if a.life.shade.exposed { a.life.shade.slain_by.as_str() } else { "" },
                })
            })
            .collect()
    }
    pub fn company(&self, i: usize) -> Vec<serde_json::Value> {
        let Some(me) = self.people.get(i) else {
            return Vec::new();
        };
        let sight = 8 + me.life.identity.points[11] as usize;
        self.people
            .iter()
            .enumerate()
            .filter(|(j, other)| *j != i && other.hp > 0 && (distance(me.pos,other.pos)<=sight || me.ties.contains_key(&other.name)))
            .map(|(_, other)| {
                let dist = distance(me.pos, other.pos);
                if dist>sight {return serde_json::json!({"nome":other.name,"conhecido":true,"avistado":false,"perto":false,"encontros":me.ties.get(&other.name)});}
                serde_json::json!({
                    "nome": other.name,
                    "setor": atlas::pos_name(other.pos),
                    "distancia": dist,
                    "perto": dist <= 2,
                    "avistado": dist <= sight,
                    "conhecido": me.ties.contains_key(&other.name),
                    "encontros": me.ties.get(&other.name).copied().unwrap_or(0),
                    "parceiro": me.life.partners.iter().any(|n| n == &other.name),
                    "atividade": other.action,
                    "abrigo": other.home.is_some(),
                    "sexo": other.sex,
                    "confianca": other.trust.get(&me.name).copied().unwrap_or(0),
                    "seguindo": other.lead == me.name,
                    "combinado": me.life.pact.as_ref().filter(|p| p.with == other.name).map(|p| p.task.clone()),
                })
            })
            .collect()
    }
    pub fn player_advice(&mut self, i: usize, text: &str) {
        // Reuse local dialogue rules with only the player's own conversation.
        let a = &mut self.people[i];
        std::mem::swap(&mut a.chat, &mut a.life.player_chat);
        std::mem::swap(&mut a.life.visitor_name, &mut a.life.player_name);
        let archive = std::mem::take(&mut a.life.archive);
        let peers = std::mem::take(&mut a.chat_peers);
        // Só o dono manda desmontar: esta é a conversa dele com o próprio personagem.
        let t = self.tick;
        if let Some(reply) = self.people[i].dismantle_request(text) {
            let a = &mut self.people[i];
            a.hear(format!(
                "{:02}:{:02}  Você  ·  {text}\n{}  ·  IA local  ·  {reply}",
                t / 60 % 24,
                t % 60,
                a.name
            ));
        } else if !self.converse(i, text) {
            self.advise_seek(i, text);
            self.advise_dismantle(i, text);
        }
        let a = &mut self.people[i];
        a.life.archive = archive;
        a.chat_peers = peers;
        std::mem::swap(&mut a.life.visitor_name, &mut a.life.player_name);
        std::mem::swap(&mut a.chat, &mut a.life.player_chat);
        a.life.player_chat.truncate(24);
    }
    /// Devolve true se a fala era sobre tramas: aí o conselho já foi pesado e respondido.
    pub fn converse(&mut self, i: usize, text: &str) -> bool {
        if schemes::guide::hint(self, i, text) {
            return true;
        }
        let company = self.company(i);
        self.people[i].company = company;
        self.people[i].talk(text, self.tick);
        false
    }
    #[allow(clippy::too_many_arguments)]
    pub fn apply_council(
        &mut self,
        i: usize,
        other: &str,
        agreed: bool,
        task: &str,
        goal: &str,
        goal_other: &str,
        line: &str,
        reply: &str,
    ) {
        let Some(j) = self
            .people
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(other) && p.hp > 0)
        else {
            return;
        };
        if i == j {
            return;
        }
        let tick = self.tick;
        let name = self.people[i].name.clone();
        let stamp = format!("{:02}:{:02}", tick / 60 % 24, tick % 60);
        let talk = format!("{stamp}  {name}  ·  {line}\n{other}  ·  {reply}");
        self.people[i].hear_from(Some(j), talk.clone());
        self.people[j].hear_from(Some(i), talk);
        if !agreed {
            self.people[i].drop_pact();
            self.people[j].drop_pact();
            self.people[i].note(tick, &format!("Não combinamos nada com {other}."));
            self.people[j].note(tick, &format!("Não combinamos nada com {name}."));
            return;
        }
        let task = task.chars().take(120).collect::<String>();
        if task.is_empty() {
            return;
        }
        for (who, partner, goal) in [(i, other, goal), (j, name.as_str(), goal_other)] {
            if !matches!(
                goal,
                "madeira" | "construir" | "minerar" | "caçar" | "explorar"
            ) {
                continue;
            }
            self.people[who].life.pact = Some(life::Pact {
                with: partner.into(),
                goal: goal.into(),
                task: task.clone(),
                until: tick + 360,
                asked: true,
            });
            self.people[who].note(tick, &format!("Combinamos com {partner}: {task}."));
            if goal == "construir" {
                self.people[who]
                    .propose_creation(task.as_str(), &format!("Obra combinada com {partner}"));
            }
        }
    }
    pub fn stance(&self, i: usize) -> serde_json::Value {
        let a = &self.people[i];
        serde_json::json!({
            "sociabilidade": a.life.identity.points[8],
            "empatia": a.life.identity.points[7],
            "agressividade": a.life.identity.points[9],
            "cautela": a.traits[4],
            "valor": a.life.identity.value,
            "parceiros": a.life.partners,
            "encontros": a.ties,
            "combinado": a.life.pact,
        })
    }
}
const RECIPES: [(&str, u8, u8, u8); 3] =
    [("Picareta", 0, 1, 2), ("Lança", 0, 1, 1), ("Arco", 2, 2, 0)];
impl Person {
    pub(crate) fn trace(&mut self, t: usize, text: &str) {
        self.life.decisions.push_front(format!(
            "D{} · {:02}:{:02}   {text}",
            t / 1440 + 1,
            t / 60 % 24,
            t % 60
        ));
        self.life.decisions.truncate(80);
    }
    fn execute_plan(&mut self, t: usize, m: &mut [u8], animals: &[usize]) -> bool {
        if t >= self.life.ai_until
            || self.focus != self.life.ai_goal
            || self.until != self.life.ai_until
            || self.life.pact.is_some()
            || !self.manual.is_empty()
        {
            return false;
        }
        if (self.home.is_none() || !self.knife || !self.axe)
            && !matches!(self.focus.as_str(), "ficar" | "descansar")
        {
            return false;
        }
        match self.focus.as_str() {
            "explorar" => self.explore(m, t),
            "pescar" if cognition::keep_fishing(self) => self.fish(t, m),
            "ficar" | "descansar" => self.stay_put(t, m),
            "madeira" if self.bag[1] < 7 => self.seek(t, m, 3, "Buscando madeira", "Coletando", 7),
            "caverna" => self.follow_cave_hint(t, m),
            "caçar" if self.has("Lança") => self.hunt(t, m, animals),
            "minerar" if self.has("Picareta") => {
                self.seek(t, m, 4, "Buscando minério", "Extraindo minério", 10)
            }
            "construir" => {
                self.grow(t);
                return self.creation_work(t, m);
            }
            _ => return false,
        }
        true
    }
    pub(crate) fn note(&mut self, t: usize, msg: &str) {
        self.life.record(t, self.pos, msg);
        self.log.push_front(format!(
            "D{} · {:02}:{:02}   {msg}",
            t / 1440 + 1,
            t / 60 % 24,
            t % 60
        ));
        self.log.truncate(150)
    }
    pub(crate) fn hear(&mut self, line: String) {
        self.hear_from(None, line);
    }
    pub(crate) fn hear_from(&mut self, peer: Option<usize>, line: String) {
        self.chat_peers.resize(self.chat.len().min(24), None);
        self.chat_peers.push_front(peer);
        self.chat_peers.truncate(24);
        self.chat.push_front(line);
        if self.chat.len() > 24
            && let Some(old) = self.chat.pop_back()
        {
            self.life.archive.push_front(old);
            self.life.archive.truncate(200);
        }
    }
    #[cfg(test)]
    fn live(&mut self, t: usize, m: &mut [u8], wolf: usize) {
        cognition::observe(self, m);
        self.claims.clear();
        self.think(t, m, &mut [wolf]);
    }
    fn think(&mut self, t: usize, m: &mut [u8], animals: &mut [usize]) {
        life::physiology(self, t);
        self.mind(t, m, animals);
    }
    pub(super) fn mind(&mut self, t: usize, m: &mut [u8], animals: &mut [usize]) {
        let wolf = animals[0];
        if self.hp <= 0 {
            self.action = if self.sick {
                "Doença"
            } else if self.thirst == 100 {
                "Desidratação"
            } else if self.hunger == 100 {
                "Inanição"
            } else {
                "Velhice"
            }
            .into();
            self.note(t, &format!("Fim da vida · {}", self.action));
            return;
        }
        self.touch_visit();
        self.mark_cell(t);
        let p = self.pos;
        if distance(p, wolf)
            < 3 + self.traits[4] as usize
                + if self.prompt.to_lowercase().contains("cautel") {
                    2
                } else {
                    0
                }
        {
            self.life.danger = Some(wolf);
            self.target = None;
            self.life.fear = 95 - self.life.identity.points[6] * 10;
            self.wait = 0;
            self.duration = 0;
            self.action = "Fugindo do lobo".into();
            if let Some(q) = adjacent(p)
                .filter(|&q| !cave::blocked(m[q]) && !navigation::solid(q))
                .max_by_key(|&q| distance(q, wolf))
            {
                self.pos = q
            }
            if distance(p, wolf) == 0 {
                self.life.wound = t;
                self.life.pain = 55;
                self.hp = (self.hp - 10).max(1);
                self.note(t, "Mordida de lobo.")
            }
            return;
        }
        if self.wait > 0 {
            self.progress(t, m, animals);
            return;
        }
        if self.focus == "pescar" && self.hunger < 40 && !cognition::keep_fishing(self) {
            self.until = t;
            self.life.ai_until = t;
        }
        if self.player
            && self.manual == "parar"
            && !self.life.explicit_stop
            && self.walk.is_none()
            && self.hail_who.is_none()
            && !(self.focus == "conversa" && t < self.until)
        {
            self.manual.clear();
            if self.focus == "parar" {
                self.focus.clear();
            }
            self.until = t;
        }
        self.note_cave(t, m);
        if self.in_cave(m)
            && (self.thirst >= 40 || self.hunger >= 45 || self.energy < 28)
            && self.cave_work(t, m)
        {
            return;
        }
        if self.thirst >= 55 || (self.hint > t && self.thirst >= 25) {
            self.seek(t, m, 1, "Indo ao rio", "Bebendo água", 5)
        } else if self.hunger >= 50 && self.goods.get("Carne").copied().unwrap_or(0) > 0 {
            self.start("Preparando caça", 6)
        } else if self.hunger >= 50 && self.goods.get("Peixe").copied().unwrap_or(0) > 0 {
            self.start("Preparando peixe", 6)
        } else if self.hunger >= 50 && self.bag[0] > 0 {
            self.start("Comendo fruta", 5)
        } else if self.life.waste >= 60 {
            self.start("Buscando privacidade", 6)
        } else if self.life.hygiene < 25 || (self.life.wound > 0 && self.life.hygiene < 50) {
            self.seek(t, m, 1, "Indo se lavar", "Lavando-se", 8)
        } else if self.energy < 18
            || (self.hp < 40
                && self.energy < 80
                && self.hunger < 50
                && self.thirst < 55
                && !self.sick
                && self.home.is_some())
            || self.life.sleep > 85
            || (self.life.temperature < 362 && self.energy < 55)
        {
            if let Some(h) = self.home
                && h != p
                && let Some(q) = route(p, m, |q| q == h)
            {
                self.pos = q;
                self.action = "Voltando ao abrigo".into()
            } else {
                self.start("Descansando", self.rest_time())
            }
        } else if self.life.dialogue.is_some() && self.hunger < 50 {
            self.action = "Conversando pessoalmente".into();
        } else if !self.hail.is_empty() && self.focus == "conversa" && t < self.until {
            self.action = format!("Conversando com {}", self.hail);
        } else if !self.lead.is_empty() && self.guide_ready() {
            self.follow_lead(t, m);
        } else if t < self.until && self.focus == "encontrar" {
            self.seek_friend(t, m)
        } else if self.hunger >= 50 || (self.profile == 1 && self.bag[0] == 0) {
            self.seek(t, m, 2, "Procurando frutos", "Coletando", 5)
        } else if self.dismantle.is_some() {
            self.work_dismantle(t, m)
        } else if (self.player && self.manual_work(t, m, animals))
            || self.execute_plan(t, m, animals)
        {
        } else if self.home.is_none() {
            if self.profile == 2 && self.bag[2] == 0 {
                self.seek(t, m, 5, "Buscando fibras", "Coletando", 6)
            } else if self.bag[1] < if self.skill { 2 } else { 1 } {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
            } else if self.bag[2] == 0 {
                self.seek(t, m, 5, "Buscando fibras", "Coletando", 6)
            } else if !self.skill {
                self.start("Testando amarras", 14)
            } else {
                self.seek(t, m, 0, "Buscando clareira", "Erguendo abrigo", 24)
            }
        } else if !self.knife {
            if self.stone < 2 {
                self.seek(t, m, 4, "Buscando pedras", "Coletando", 8)
            } else {
                self.start("Lascando pedras", 18)
            }
        } else if !self.axe {
            if self.stone == 0 {
                self.seek(t, m, 4, "Buscando pedras", "Coletando", 8)
            } else if self.bag[1] == 0 {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
            } else if self.bag[2] == 0 {
                self.seek(t, m, 5, "Buscando fibras", "Coletando", 3)
            } else {
                self.start("Encaixando lâmina", 20)
            }
        } else if (cognition::wants_pick(self) || cognition::wants_hunt_gear(self))
            && (!self.has("Picareta") || !self.has("Lança"))
            && self.goods.get("Cabo").copied().unwrap_or(0) == 0
            && self.goods.get("Tábua").copied().unwrap_or(0) > 0
        {
            self.start("Talhando cabos", 8)
        } else if self.goods.get("Tábua").copied().unwrap_or(0) < 2
            && (!self.floor
                || ((cognition::wants_pick(self) || cognition::wants_hunt_gear(self))
                    && !self.has("Lança"))
                || self.focus == "madeira" && t < self.until
                || self.focus == "construir" && t < self.until)
        {
            if self.bag[1] > 0 {
                self.start("Desdobrando tora", 12)
            } else {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 4)
            }
        } else if !self.floor
            && let Some(h) = self.home
            && let Some(q) = route(p, m, |q| q == h)
        {
            if q == p {
                self.start("Instalando assoalho", 18)
            } else {
                self.action = "Levando tábuas ao abrigo".into();
                self.pos = q
            }
        } else if self.axe
            && self.bag[1] >= 3
            && self.goods.get("Lenha").copied().unwrap_or(0) < 3
            && !self.in_cave(m)
        {
            self.start("Rachando lenha", 7)
        } else if self.bag[0] < 2
            && self.life.plot.is_some_and(|q| m.get(q) == Some(&8))
            && let Some(q) = route(p, m, |q| Some(q) == self.life.plot)
        {
            if p == q {
                self.start("Coletando", 5)
            } else {
                self.pos = q;
                self.action = "Indo colher no pomar".into()
            }
        } else if self.has("Picareta")
            && self.stone < 3
            && self.business.idea.is_none()
            && !matches!(
                self.focus.as_str(),
                "ficar" | "descansar" | "encontrar" | "conversa" | "construir" | "madeira"
            )
            && !self.in_cave(m)
            && self
                .life
                .observed
                .iter()
                .any(|(&q, &v)| v == 4 && m.get(q) == Some(&4) && distance(p, q) <= 12)
        {
            self.seek(t, m, 4, "Buscando pedras", "Coletando", 8)
        } else if self.lodge.job.is_some() && self.housing_work(m) {
            // Casa nova: levar o material ao lote e erguer.
        } else if self.business.idea.is_some() {
            if t >= self.until {
                cognition::decide(self, t);
            }
            if self.creation_work(t, m) {
            } else if self.focus == "pescar" && cognition::keep_fishing(self) {
                self.fish(t, m)
            } else if matches!(self.focus.as_str(), "ficar" | "descansar") {
                self.stay_put(t, m)
            }
        } else if t < self.until && self.focus == "madeira" && self.bag[1] < 7 {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4)
        } else if self.has("Picareta")
            && self.goods.get("Minério").copied().unwrap_or(0) < 2
            && ((t < self.until && self.focus == "minerar")
                || (t >= self.until
                    && self.furnace.is_some()
                    && self.goods.get("Metal").copied().unwrap_or(0) == 0
                    && !self.has("Picareta de metal")))
        {
            self.seek(t, m, 4, "Buscando minério", "Extraindo minério", 10)
        } else if (self.focus != "caverna" || t >= self.until)
            && self.floor
            && self.home.is_some()
            && self.axe
            && self.has("Picareta")
            && self.craft_work(t, m)
        {
            // craft_work already chose the next action.
        } else if t < self.until && self.focus == "explorar" {
            self.explore(m, t)
        } else if t < self.until && self.focus == "caverna" {
            self.follow_cave_hint(t, m)
        } else if t < self.until && self.focus == "pescar" && cognition::keep_fishing(self) {
            self.fish(t, m)
        } else if t < self.until
            && matches!(self.focus.as_str(), "ficar" | "descansar")
            && !self.needs_gear()
        {
            self.stay_put(t, m)
        } else if let Some(&(tool, w, f, k)) = RECIPES
            .iter()
            .find(|r| !self.has(r.0) && cognition::wants_recipe(self, r.0))
        {
            if self.stone < k {
                self.seek(t, m, 4, "Buscando pedras", "Coletando", 7)
            } else if self.bag[1] < w {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 4)
            } else if self.bag[2] < f {
                self.seek(t, m, 5, "Buscando fibras", "Coletando", 3)
            } else {
                self.start(&format!("Fabricando {tool}"), 16)
            }
        } else if self.bag[1] < 3
            && self.business.idea.is_none()
            && matches!(self.focus.as_str(), "madeira" | "construir")
        {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4)
        } else if self.bag[2] < 2
            && (self.focus == "construir"
                || cognition::wants_pick(self)
                || cognition::wants_hunt_gear(self))
        {
            self.seek(t, m, 5, "Buscando fibras", "Coletando", 3)
        } else if self.bag[0] == 0
            && self.hunger >= 28
            && !(cognition::likes_fish(self) && cognition::river_known(self))
        {
            self.seek(t, m, 2, "Procurando frutos", "Coletando", 5)
        } else {
            if t >= self.until {
                cognition::decide(self, t);
            }
            if self.focus == "construir" {
                self.grow(t);
            }
            if self.focus == "construir" && self.creation_work(t, m) {
                return;
            }
            if !matches!(self.focus.as_str(), "ficar" | "pescar" | "descansar")
                && (self.craft_work(t, m) || self.plan_work(t, m) || self.buy(t, m))
            {
                return;
            }
            if self.cave_work(t, m) {
                return;
            }
            if cognition::wants_garden(self)
                && self.life.garden.is_none()
                && self.life.plot.is_none_or(|q| m[q] != 8)
                && self.home.is_some_and(|h| {
                    adjacent(h).any(|q| m[q] == 0 && !projects::tile_taken(m, &self.claims, q))
                        || projects::open_near(m, &self.claims, h).is_some()
                })
                && (!self.life.cultivated || self.bag[0] >= 2 || self.life.identity.goal == 0)
                && self.bag[0] > 0
                && let Some(q) = route(p, m, |q| Some(q) == self.home)
            {
                if q == p {
                    self.start("Plantando sementes", 15)
                } else {
                    self.pos = q;
                    self.action = "Levando sementes ao abrigo".into()
                }
                return;
            }
            if self.focus == "pescar" && cognition::keep_fishing(self) {
                self.fish(t, m);
                return;
            }
            if matches!(self.focus.as_str(), "ficar" | "descansar") {
                self.stay_put(t, m);
                return;
            }
            if self.focus == "encontrar" && t < self.until {
                self.seek_friend(t, m);
                return;
            }
            let personality = self.prompt.to_lowercase();
            let interest = cognition::priority(self, t);
            let mine = self.goods.get("Minério").copied().unwrap_or(0);
            let food = self.goods.get("Carne").copied().unwrap_or(0)
                + self.goods.get("Peixe").copied().unwrap_or(0);
            if matches!(interest, "ficar" | "descansar")
                && self.home.is_some()
                && self.axe
                && self.has("Picareta")
            {
                self.stay_put(t, m);
            } else if interest == "pescar" && cognition::keep_fishing(self) {
                self.fish(t, m)
            } else if interest == "madeira" {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 4)
            } else if interest == "explorar" {
                self.explore(m, t)
            } else if interest == "minerar" && self.has("Picareta") && mine < 9 {
                self.seek(
                    t,
                    m,
                    4,
                    "Buscando minério",
                    "Extraindo minério",
                    if self.has("Picareta de metal") { 6 } else { 10 },
                )
            } else if interest == "caçar"
                && self.has("Lança")
                && !personality.contains("vegetarian")
                && !personality.contains("não caçar")
                && !self.avoids_hunt()
                && food < 8
            {
                self.hunt(t, m, animals)
            } else {
                self.explore(m, t)
            }
        }
    }
    fn stay_put(&mut self, _t: usize, m: &[u8]) {
        if self.focus == "descansar" || self.energy < 70 {
            if let Some(h) = self.home
                && h != self.pos
                && let Some(q) = route(self.pos, m, |q| q == h)
            {
                self.pos = q;
                self.action = "Voltando ao abrigo".into();
                return;
            }
            self.start("Descansando", 10);
            return;
        }
        if let Some(h) = self.home
            && h != self.pos
            && let Some(q) = route(self.pos, m, |q| q == h)
        {
            self.pos = q;
            self.action = "Voltando ao abrigo".into();
            return;
        }
        self.action = if self.home.is_some() {
            "Ficando no abrigo".into()
        } else {
            "Observando o vale".into()
        };
        self.wait = 8;
    }
    fn fish(&mut self, t: usize, m: &[u8]) {
        if !cognition::river_known(self) {
            self.explore(m, t);
            return;
        }
        self.seek(t, m, 1, "Indo pescar", "Pescando", 8);
    }
    fn needs_gear(&self) -> bool {
        RECIPES
            .iter()
            .any(|recipe| !self.has(recipe.0) && cognition::wants_recipe(self, recipe.0))
            || (self.has("Picareta") && self.stone < 3)
    }
    pub(super) fn has(&self, name: &str) -> bool {
        self.tools.iter().any(|s| s == name)
    }
    fn touch_visit(&mut self) {
        if self.visit_at == Some(self.pos) {
            return;
        }
        if self.visits.len() != crate::sim::AREA {
            self.visits.resize(crate::sim::AREA, 0);
        }
        self.visits[self.pos] = self.visits[self.pos].saturating_add(1);
        self.visit_at = Some(self.pos);
        self.ensure_atlas();
    }
    fn visit_count(&self, q: usize) -> u16 {
        self.visits.get(q).copied().unwrap_or(0)
    }
    fn remember_step(&mut self) {
        let cap = 20 + 8 * self.life.identity.points[10] as usize;
        self.recent.push_back(self.pos);
        while self.recent.len() > cap {
            self.recent.pop_front();
        }
    }
    fn explore_radius(&self) -> usize {
        8 + 4 * self.traits[3] as usize
            + if self.prompt.to_lowercase().contains("explor") {
                6
            } else {
                0
            }
    }
    fn best_explore_target(
        &self,
        dist: &[u16],
        min_d: usize,
        max_d: usize,
        skip_recent: bool,
    ) -> Option<usize> {
        let mut best: Option<(u16, u16, u16, usize, usize)> = None;
        for (q, &steps) in dist.iter().enumerate() {
            let steps = steps as usize;
            if steps < min_d || steps > max_d || steps == u16::MAX as usize {
                continue;
            }
            if skip_recent && self.recent.contains(&q) {
                continue;
            }
            let key = (
                self.cell_visits(q),
                self.visit_count(q),
                steps as u16,
                (q.wrapping_mul(73) + self.look.wrapping_mul(29)) % 997,
                q,
            );
            if best.is_none_or(|current| key < current) {
                best = Some(key);
            }
        }
        best.map(|(_, _, _, _, q)| q)
    }
    fn choose_explore_target(&self, m: &[u8]) -> Option<usize> {
        let dist = walk_steps(self.pos, m);
        let radius = self.explore_radius();
        for skip_recent in [true, false] {
            let local = self.best_explore_target(&dist, 6, radius, skip_recent);
            let wide = self.best_explore_target(&dist, 6, 128, skip_recent);
            match (local, wide) {
                (Some(local), Some(wide))
                    if (self.cell_visits(local), self.visit_count(local))
                        <= (self.cell_visits(wide), self.visit_count(wide)) =>
                {
                    return Some(local);
                }
                (_, Some(wide)) => return Some(wide),
                (Some(local), None) => return Some(local),
                (None, None) => {}
            }
        }
        self.best_explore_target(&dist, 1, 128, false)
    }
    fn guide_ready(&self) -> bool {
        self.thirst < 55 && self.hunger < 50 && self.energy >= 18
    }
    fn seek_friend(&mut self, t: usize, m: &[u8]) {
        let Some(dest) = self.target.filter(|&p| p < crate::sim::AREA) else {
            self.action = "Procurando alguém no vale".into();
            return;
        };
        let same_cell = atlas::cell_id(self.pos) == atlas::cell_id(dest);
        if distance(self.pos, dest) <= 2 || (self.seek.is_empty() && same_cell) {
            let cell = atlas::pos_name(self.pos);
            if !self.seek.is_empty() {
                self.note(
                    t,
                    &format!("Cheguei perto de {} no setor {cell}.", self.seek),
                );
                self.action = format!("Perto de {}", self.seek);
            } else {
                self.note(t, &format!("Cheguei ao setor {cell}."));
                self.action = format!("No setor {cell}");
            }
            self.seek.clear();
            self.seek_cell = None;
            self.focus.clear();
            self.until = 0;
            self.target = None;
            return;
        }
        let goal = if cave::blocked(m[dest]) {
            self.walkable_in_cell(m, atlas::cell_id(dest))
                .unwrap_or(dest)
        } else {
            dest
        };
        if let Some(q) = route(self.pos, m, |r| r == goal) {
            self.pos = q;
            self.action = if self.seek.is_empty() {
                format!("Indo ao setor {}", atlas::pos_name(dest))
            } else {
                format!("Indo encontrar {}", self.seek)
            };
        } else {
            self.action = "Procurando caminho até o setor".into();
        }
    }
    fn walkable_in_cell(&self, m: &[u8], cell: usize) -> Option<usize> {
        (0..crate::sim::AREA)
            .filter(|&p| atlas::cell_id(p) == cell && !cave::blocked(m[p]) && !navigation::solid(p))
            .min_by_key(|&p| distance(self.pos, p))
    }
    fn explore(&mut self, m: &[u8], t: usize) {
        self.touch_visit();
        self.mark_cell(t);
        let p = self.pos;
        self.remember_step();
        if self.target == Some(p) {
            self.target = None;
            if self.cell_visits(p) <= 1 {
                self.note(
                    t,
                    &format!(
                        "Percorri a célula {} em busca de recursos.",
                        atlas::pos_name(p)
                    ),
                )
            }
        }
        if self.target.is_none() {
            self.target = self
                .sample_site(m)
                .or_else(|| self.choose_explore_target(m));
        }
        if let Some(dest) = self.target
            && let Some(q) = route(p, m, |r| r == dest)
        {
            self.pos = q;
            self.action = "Explorando o vale".into()
        } else {
            self.target = None;
            self.action = "Avaliando terreno".into()
        }
    }
    pub fn sails(&self) -> bool {
        ["Jangada", "Veleiro", "Navio", "Lancha", "Submarino"]
            .iter()
            .any(|k| self.goods.get(*k).is_some_and(|n| *n > 0))
            || self
                .business
                .creations
                .iter()
                .any(|c| c.effect.as_deref() == Some("barco"))
    }
    fn work_dismantle(&mut self, t: usize, m: &[u8]) {
        let Some(site) = self.dismantle.filter(|&p| p < m.len()) else {
            self.dismantle = None;
            return;
        };
        if m[site] != 6 || self.home == Some(site) {
            self.dismantle = None;
            self.note(t, "A cabana antiga já não está lá.");
            return;
        }
        if self.bag[1] > 253 || self.bag[2] > 254 {
            self.action = "Bolsa cheia para desmontar".into();
            return;
        }
        if let Some(q) = route(self.pos, m, |q| q == site) {
            if self.pos == site {
                self.start("Desmontando cabana", 16)
            } else {
                self.pos = q;
                self.action = "Indo desmontar a cabana".into()
            }
        } else {
            self.dismantle = None;
            self.note(t, "Não achei caminho até a cabana antiga.");
        }
    }
    fn start(&mut self, s: &str, d: u8) {
        self.action = s.into();
        let points = self.life.identity.points;
        let gain = match s {
            "Coletando" => {
                u8::from(points[0] >= 4)
                    + u8::from(self.life.skills.get("Coleta").copied().unwrap_or(0) >= 8)
            }
            "Testando amarras" => points[3].saturating_sub(2),
            "Erguendo abrigo" => points[0].saturating_sub(2),
            x if x.starts_with("Fabricando") => points[2].saturating_sub(2),
            _ => 0,
        };
        self.duration = d.saturating_sub(gain).max(1);
        self.wait = self.duration
    }
    fn seek(&mut self, t: usize, m: &[u8], kind: u8, walk: &str, work: &str, d: u8) {
        let mut goals = vec![false; crate::sim::AREA];
        // A hungry inhabitant can use either a known fruit or a reachable riverbank.
        let forage = kind == 2 && self.hunger >= 50 && !self.in_cave(m);
        let mut banks = vec![false; crate::sim::AREA];
        if kind != 0 {
            let mut found = false;
            for (&q, &v) in &self.life.observed {
                if m.get(q) != Some(&v) {
                    continue;
                }
                if forage && v == 1 {
                    for r in adjacent(q) {
                        banks[r] = true;
                        found = true;
                    }
                }
                if v == kind
                    || (kind == 2 && (v == 8 || (self.in_cave(m) && v == cave::SHROOM)))
                    || (kind == 1 && self.in_cave(m) && v == cave::POOL)
                {
                    found = true;
                    if kind == 1 {
                        for r in adjacent(q) {
                            goals[r] = true
                        }
                    } else {
                        goals[q] = true
                    }
                }
            }
            if !found {
                self.explore(m, t);
                return;
            }
        }
        let mut safe = Vec::new();
        if let Some(d) = self.life.danger
            && self.life.fear > 0
        {
            safe = m.to_vec();
            for (i, tile) in safe.iter_mut().enumerate() {
                if distance(i, d) < 3 && i != self.pos {
                    *tile = cave::WALL;
                }
            }
        }
        let terrain = if safe.is_empty() { m } else { &safe };
        match route_destination(self.pos, terrain, |q| {
            if kind == 0 {
                m[q] == 0 && projects::fits(m, &self.claims, q, 6, None)
            } else {
                goals[q] || banks[q]
            }
        }) {
            Some((q, _)) if q == self.pos && banks[q] && !goals[q] => self.start("Pescando", 8),
            Some((q, _)) if q == self.pos => self.start(work, d),
            Some((q, dest)) => {
                self.pos = q;
                self.action = if forage && banks[dest] && !goals[dest] {
                    "Indo pescar".into()
                } else {
                    walk.into()
                }
            }
            None => self.explore(m, t),
        }
    }
}
pub fn advance(mut land: ResMut<Land>) {
    land.step()
}
#[cfg(test)]
mod checks {
    use super::*;
    fn person() -> Person {
        Person {
            pos: 128,
            hp: 100,
            energy: 90,
            ..Default::default()
        }
    }
    #[test]
    fn tools_and_pace() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        for _ in 0..380 {
            w.step()
        }
        let a = &w.people[0];
        assert!(a.knife && a.axe && a.home.is_some());
        assert!(a.energy >= 63 && a.thirst < 25 && a.hunger < 16);
        assert!(a.floor && a.goods["Lasca"] > 0);
        for _ in 0..420 {
            w.step()
        }
        let a = &w.people[0];
        assert!(a.home.is_some() && a.floor);
        assert!(
            !cognition::wants_pick(a) || a.has("Picareta"),
            "quem quer minerar faz a picareta"
        );
        assert!(
            !cognition::wants_hunt_gear(a) || a.has("Lança"),
            "quem quer caçar faz a lança"
        );
        for _ in 0..400 {
            w.step()
        }
        let a = &w.people[0];
        assert!(a.atlas.iter().any(|c| c.seen && c.visits > 0));
        assert!(
            a.fire
                || a.life.plot.is_some()
                || a.life.garden.is_some()
                || a.business.goal >= 1
                || a.business.wish.is_some()
                || !a.business.creations.is_empty()
                || matches!(
                    a.focus.as_str(),
                    "ficar" | "pescar" | "descansar" | "explorar"
                )
        );
    }
    #[test]
    fn exploring_far_from_home() {
        let mut a = person();
        a.home = Some(1024);
        a.pos = 2200;
        for t in 1..60 {
            let prev = a.pos;
            a.explore(&[0; crate::sim::AREA], t);
            assert_eq!(distance(prev, a.pos), 1)
        }
    }
    #[test]
    fn recent_keeps_latest_steps() {
        let mut a = person();
        a.life.identity.points[10] = 0;
        let mut before = vec![];
        for t in 1..=30 {
            before.push(a.pos);
            a.explore(&[0; crate::sim::AREA], t);
        }
        assert_eq!(a.recent.len(), 20);
        assert_eq!(Vec::from(a.recent.clone()), before[10..].to_vec());
        assert_ne!(before[0], before[10]);
    }
    #[test]
    fn explores_less_visited_ground() {
        let mut a = person();
        a.pos = 32 * 64 + 32;
        a.visits = vec![4; crate::sim::AREA];
        for (q, visits) in a.visits.iter_mut().enumerate() {
            if q / 64 > 40 {
                *visits = 0;
            }
        }
        a.explore(&[0; crate::sim::AREA], 1);
        let dest = a.target.expect("destino de exploração");
        assert_eq!(a.visit_count(dest), 0);
        assert!(dest / 64 > 40);
    }
    #[test]
    fn notes_new_area_once() {
        let mut a = person();
        a.pos = 100;
        a.target = Some(100);
        a.survey(8, &[0; crate::sim::AREA]);
        a.explore(&[0; crate::sim::AREA], 8);
        assert_eq!(a.log.iter().filter(|s| s.contains("Registrei")).count(), 1);
        a.explore(&[0; crate::sim::AREA], 9);
        a.pos = 100;
        a.target = Some(100);
        a.cell_at = None;
        a.survey(20, &[0; crate::sim::AREA]);
        a.explore(&[0; crate::sim::AREA], 20);
        assert_eq!(a.log.iter().filter(|s| s.contains("Registrei")).count(), 1);
    }
    #[test]
    fn hunt_once() {
        let mut a = person();
        a.tools.push("Lança".into());
        a.prey = Some(1);
        a.start("Caçando com lança", 1);
        let mut animals = [700, 129];
        a.think(1, &mut [0; crate::sim::AREA], &mut animals);
        assert_eq!(animals[1], crate::sim::AREA);
        assert_eq!(a.goods["Carne"], 2);
        a.prey = Some(1);
        a.start("Caçando com lança", 1);
        a.think(2, &mut [0; crate::sim::AREA], &mut animals);
        assert_eq!(a.goods["Carne"], 2)
    }
    #[test]
    fn tool_costs() {
        let mut a = person();
        let mut m = [0; crate::sim::AREA];
        a.stone = 1;
        a.start("Lascando pedras", 1);
        a.live(1, &mut m, 800);
        assert!(!a.knife);
        a.stone = 2;
        a.start("Lascando pedras", 2);
        a.live(2, &mut m, 800);
        assert!(!a.knife);
        a.live(3, &mut m, 800);
        assert!(a.knife);
        assert_eq!(a.stone, 0);
        a.skill = true;
        a.stone = 1;
        a.bag = [0, 1, 0];
        a.start("Encaixando lâmina", 1);
        a.live(4, &mut m, 800);
        assert!(!a.axe);
        a.bag[2] = 1;
        a.start("Encaixando lâmina", 1);
        a.live(5, &mut m, 800);
        assert!(a.axe);
        assert_eq!(a.bag, [0; 3]);
        assert_eq!(a.stone, 0);
    }
    #[test]
    fn danger_interrupts() {
        let mut a = person();
        a.start("Descansando", 10);
        a.live(1, &mut [0; crate::sim::AREA], 129);
        assert_eq!(a.wait, 0);
        assert_eq!(a.action, "Fugindo do lobo");
        assert_ne!(a.pos, 128);
    }
    #[test]
    fn profiles() {
        let mut a = person();
        let mut b = person();
        b.profile = 2;
        let mut m = [0; crate::sim::AREA];
        m[129] = 3;
        m[192] = 5;
        a.live(1, &mut m, 800);
        b.live(1, &mut m, 800);
        assert_eq!((a.pos, b.pos), (129, 192));
    }
    #[test]
    fn research() {
        let mut a = person();
        a.bag = [0, 1, 1];
        let mut m = [0; crate::sim::AREA];
        for t in 1..15 {
            a.live(t, &mut m, 800);
            assert!(!a.skill)
        }
        a.live(15, &mut m, 800);
        assert!(a.skill);
        assert_eq!(a.bag, [0; 3]);
        assert!(!person().skill);
        a.start("Erguendo abrigo", 1);
        a.live(16, &mut m, 800);
        assert!(a.home.is_none());
    }
    #[test]
    fn unreachable() {
        let mut a = person();
        a.thirst = 60;
        let mut m = [0; crate::sim::AREA];
        a.live(1, &mut m, 800);
        assert_eq!(a.bag, [0; 3]);
        assert_eq!(distance(a.pos, 128), 1);
        assert!(!adjacent(128).any(|p| p == 127))
    }
    #[test]
    fn barter() {
        let mut a = person();
        let mut b = person();
        a.bag[0] = 1;
        b.bag[1] = 1;
        b.hunger = 60;
        trade(&mut a, &mut b, 1);
        trade(&mut a, &mut b, 1);
        assert_eq!((a.bag, b.bag), ([0, 1, 0], [1, 0, 0]));
    }
    #[test]
    fn old_cabin_dismantle_recovers_materials() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.tiles.fill(0);
        w.animals = vec![crate::sim::AREA; 25];
        w.animal_kinds = vec![0; 25];
        let home = 20 * 64 + 20;
        let cabin = 20 * 64 + 24;
        {
            let a = &mut w.people[0];
            a.skill = true;
            a.home = Some(home);
            a.business.sites.push(home);
            a.pos = home;
            a.hunger = 10;
            a.thirst = 10;
            a.energy = 90;
            a.life.hygiene = 80;
            a.bag = [2, 4, 2];
            a.floor = true;
            a.knife = true;
            a.axe = true;
        }
        w.tiles[home] = 9;
        w.tiles[cabin] = 6;
        let ask = "vc consegue desmontar sua cabana antiga e reaproveita recursos?";
        w.people[0].talk(ask, w.tick);
        w.advise_dismantle(0, ask);
        assert_eq!(w.people[0].dismantle, Some(cabin));
        assert!(
            w.people[0].chat[0].contains("Consigo"),
            "{}",
            w.people[0].chat[0]
        );
        assert!(
            w.people[0].chat[0].contains("2 toras"),
            "{}",
            w.people[0].chat[0]
        );
        for _ in 0..48 {
            w.step();
            if w.tiles[cabin] == 0 {
                break;
            }
        }
        assert_eq!(w.tiles[cabin], 0);
        assert_eq!(w.tiles[home], 9);
        assert_eq!(w.people[0].bag[1], 6);
        assert_eq!(w.people[0].bag[2], 3);
        assert!(w.people[0].dismantle.is_none());
        assert!(
            w.people[0]
                .log
                .iter()
                .any(|line| line.contains("Desmontei a cabana antiga")),
            "{:?}",
            w.people[0].log
        );
    }
    #[test]
    fn current_cabin_is_not_dismantled() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.tiles.fill(0);
        let home = 20 * 64 + 20;
        w.people[0].skill = true;
        w.people[0].home = Some(home);
        w.tiles[home] = 6;
        let ask = "desmonte sua cabana antiga";
        w.people[0].talk(ask, w.tick);
        w.advise_dismantle(0, ask);
        assert!(w.people[0].dismantle.is_none());
        assert_eq!(w.tiles[home], 6);
        assert!(
            w.people[0].chat[0].contains("ainda é meu abrigo"),
            "{}",
            w.people[0].chat[0]
        );
    }
    #[test]
    fn the_dead_leave_room_for_others() {
        let mut w = Land::new(518, false);
        for i in 0..crate::MAX_PEOPLE {
            w.add(&format!("P{i}"), 0, 0);
        }
        assert!(w.full());
        w.people[3].hp = 0;
        assert!(!w.full());
        w.tick = 599;
        w.step();
        assert!(w.people[3].visits.is_empty() && w.people[3].hp <= 0);
    }
    #[test]
    fn company_lists_the_other_inhabitant() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.add("ze", 1, 1);
        w.people[0].pos = 100;
        w.people[1].pos = 130;
        w.people[0].ties.insert("ze".into(), 1);
        let company = w.company(0);
        assert_eq!(company.len(), 1);
        assert_eq!(company[0]["nome"], "ze");
        assert_eq!(company[0]["conhecido"], true);
        w.converse(0, "pq nao chama ele pra te ajudar?");
        assert!(
            w.people[0].chat[0].contains("ze"),
            "{}",
            w.people[0].chat[0]
        );
        w.advise_seek(0, "pq nao chama ele pra te ajudar?");
        assert_eq!(w.people[0].seek, "ze");
        assert_eq!(w.people[0].focus, "encontrar");
    }
    #[test]
    fn neighbors_stop_and_talk() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.add("ze", 1, 1);
        w.tiles.fill(0);
        let spot = 20 * 64 + 20;
        w.people[0].pos = spot;
        w.people[1].pos = spot + 1;
        for person in &mut w.people {
            person.thirst = 10;
            person.hunger = 10;
            person.energy = 90;
            person.wait = 4;
        }
        if !w.animals.is_empty() {
            w.animals[0] = 4000;
        }
        let mut talked = false;
        for _ in 0..12 {
            for person in &mut w.people {
                person.thirst = 10;
                person.hunger = 10;
                person.energy = 90;
                person.pos = if person.name == "Tironi" {
                    spot
                } else {
                    spot + 1
                };
                if person.focus != "conversa" {
                    person.wait = 4;
                }
            }
            if !w.animals.is_empty() {
                w.animals[0] = 4000;
            }
            w.step();
            if w.people[0]
                .log
                .iter()
                .any(|line| line.contains("Conversei com ze"))
                && w.people[1]
                    .log
                    .iter()
                    .any(|line| line.contains("Conversei com Tironi"))
            {
                talked = true;
                break;
            }
        }
        assert!(talked, "{:?} {:?}", w.people[0].log, w.people[1].log);
        assert!(
            w.people[0].action.contains("Conversando")
                || w.people[1].action.contains("Conversando"),
            "{} / {}",
            w.people[0].action,
            w.people[1].action
        );
        assert!(
            w.people[0].chat.iter().any(|line| line.contains("Oi")),
            "{:?}",
            w.people[0].chat
        );
        assert!(w.people[0].ties.get("ze").copied().unwrap_or(0) >= 2);
        assert!(
            w.people[0]
                .log
                .iter()
                .any(|line| line.contains("Combinamos com ze")),
            "{:?}",
            w.people[0].log
        );
        assert_eq!(
            w.people[0].life.pact.as_ref().map(|p| p.with.as_str()),
            Some("ze")
        );
        assert_eq!(
            w.people[1].life.pact.as_ref().map(|p| p.with.as_str()),
            Some("Tironi")
        );
    }
}
