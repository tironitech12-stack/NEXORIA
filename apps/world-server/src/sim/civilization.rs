use super::*;
use std::collections::BTreeSet;

const ERAS: [&str; 6] = [
    "Primitiva",
    "Agrícola",
    "Medieval",
    "Industrial",
    "Tecnológica",
    "Espacial",
];
const ROLES: [&str; 6] = [
    "Agricultura",
    "Carpintaria",
    "Mineração",
    "Engenharia",
    "Pesquisa",
    "Comércio",
];
type Items = &'static [(&'static str, u32)];
struct Recipe {
    item: &'static str,
    amount: u32,
    inputs: Items,
    station: &'static str,
    role: usize,
    cycles: usize,
}
macro_rules! recipe {
    ($name:literal,$n:literal,$station:literal,$role:literal,$time:literal,$($input:literal:$qty:literal),+) => {
        Recipe { item:$name, amount:$n, station:$station,role:$role,cycles:$time,inputs:&[$(($input,$qty)),+] }
    };
}
// Stations are retained. Inputs are reserved by the single village queue.
const BOOK: &[Recipe] = &[
    recipe!("Tábua",3,"",1,12,"Tora":1),
    recipe!("Metal",1,"Fornalha",2,40,"Minério":2,"Carvão":1),
    // Sem a fornalha de um morador, o vale ergue a própria: nenhum projeto espera para sempre.
    recipe!("Fornalha",1,"",2,40,"Pedra":6,"Lenha":2),
    recipe!("Celeiro",1,"",1,90,"Tábua":6,"Fibra":2),
    recipe!("Semente",3,"Celeiro",0,30,"Fruta":1),
    recipe!("Trigo",6,"Celeiro",0,260,"Semente":1,"Água":1),
    recipe!("Moinho",1,"",1,110,"Pedra":2,"Tábua":4),
    recipe!("Farinha",4,"Moinho",0,50,"Trigo":2),
    recipe!("Forno",1,"",1,65,"Argila":3,"Lenha":1),
    recipe!("Pão",6,"Forno",0,45,"Farinha":2,"Água":1,"Lenha":1),
    recipe!("Curral",1,"",1,100,"Tábua":6,"Fibra":2),
    recipe!("Rebanho",1,"Curral",0,180,"Animal":2,"Trigo":2),
    recipe!("Carvão",3,"Forno",2,80,"Tora":1),
    recipe!("Ferro",3,"Fornalha",2,90,"Minério":2,"Carvão":1),
    recipe!("Enxada",1,"Fornalha",2,60,"Ferro":1,"Tábua":1),
    recipe!("Tijolo",6,"Forno",1,60,"Argila":2,"Carvão":1),
    recipe!("Mercado",1,"Celeiro",5,150,"Tijolo":4,"Tábua":4),
    recipe!("Carroça",1,"Mercado",1,110,"Ferro":1,"Tábua":3),
    recipe!("Conselho",1,"Mercado",5,160,"Tijolo":4,"Pão":2),
    recipe!("Ponte",1,"Conselho",3,180,"Tábua":6,"Ferro":1),
    recipe!("Biblioteca",1,"Conselho",4,200,"Tijolo":6,"Tábua":3),
    recipe!("Aço",4,"Fornalha",2,100,"Ferro":2,"Carvão":1),
    recipe!("Engrenagem",3,"Fornalha",3,80,"Aço":1),
    recipe!("Caldeira",1,"Biblioteca",3,130,"Aço":2,"Engrenagem":1),
    recipe!("Vapor",4,"Caldeira",3,45,"Água":1,"Carvão":1),
    recipe!("Motor",1,"Caldeira",3,120,"Vapor":1,"Engrenagem":2,"Aço":1),
    recipe!("Fio",6,"Fornalha",2,65,"Cobre":1),
    recipe!("Gerador",1,"Motor",3,140,"Fio":2,"Aço":2),
    recipe!("Energia",16,"Gerador",3,40,"Vapor":1),
    recipe!("Fábrica",1,"Motor",3,200,"Aço":2,"Energia":2,"Tijolo":5),
    recipe!("Ferrovia",1,"Fábrica",3,200,"Aço":3,"Energia":2,"Engrenagem":2),
    recipe!("Vidro",4,"Forno",2,70,"Areia":2,"Carvão":1),
    recipe!("Laboratório",1,"Fábrica",4,160,"Vidro":2,"Energia":2,"Tijolo":4),
    recipe!("Silício",4,"Laboratório",4,140,"Quartzo":1,"Carvão":1,"Energia":3),
    recipe!("Circuito",4,"Fábrica",3,130,"Silício":2,"Fio":2,"Energia":2),
    recipe!("Computador",1,"Laboratório",4,180,"Circuito":2,"Vidro":1,"Energia":1),
    recipe!("Bateria",2,"Fábrica",3,100,"Metal":1,"Fio":1,"Energia":2),
    recipe!("Sensor",2,"Laboratório",4,75,"Circuito":1,"Vidro":1),
    recipe!("Irrigação",1,"Computador",3,120,"Sensor":1,"Bateria":1,"Fio":1),
    recipe!("Medicamento",4,"Laboratório",4,110,"Erva":2,"Energia":1,"Água":1),
    recipe!("Hospital",1,"Computador",4,150,"Medicamento":1,"Tijolo":6,"Energia":2),
    recipe!("Alumínio",4,"Fábrica",2,130,"Bauxita":2,"Carvão":1,"Energia":3),
    recipe!("Liga",4,"Fábrica",3,140,"Alumínio":3,"Cobre":1,"Energia":2),
    recipe!("Cimento",3,"Forno",1,70,"Calcário":2,"Argila":1,"Carvão":1),
    recipe!("Concreto",4,"",1,50,"Cimento":1,"Areia":2,"Pedra":1,"Água":1),
    recipe!("Papel",4,"Moinho",0,50,"Fibra":2,"Água":1),
    recipe!("Tecido",2,"",0,50,"Fibra":3),
    recipe!("Borracha",3,"Forno",2,60,"Látex":2,"Enxofre":1),
    recipe!("Lente",1,"",4,60,"Vidro":1,"Areia":1),
    recipe!("Combustível",3,"Laboratório",4,80,"Petróleo":2,"Energia":1),
    recipe!("Motor elétrico",1,"Fábrica",3,90,"Fio":3,"Aço":1,"Borracha":1),
    recipe!("Motor a combustão",1,"Fábrica",3,120,"Aço":2,"Engrenagem":2,"Fio":1),
    recipe!("Rádio",1,"Laboratório",4,80,"Circuito":1,"Fio":2,"Bateria":1),
    recipe!("Painel solar",1,"Laboratório",4,100,"Silício":2,"Vidro":1,"Fio":1),
    // Eletrólise da água: dois de hidrogênio para um de oxigênio, que sai junto.
    recipe!("Hidrogênio líquido",4,"Laboratório",4,150,"Água":4,"Energia":5),
    recipe!("Oxigênio líquido",2,"Laboratório",4,80,"Energia":3),
    recipe!("Tanque criogênico",1,"Fábrica",3,110,"Liga":2,"Tecido":1),
    recipe!("Motor de foguete",1,"Fábrica",3,170,"Aço":2,"Liga":1,"Cobre":1,"Engrenagem":1,"Sensor":1),
    recipe!("Navegação",1,"Computador",4,150,"Circuito":2,"Sensor":1,"Bateria":1),
    recipe!("Plataforma",1,"Fábrica",3,180,"Concreto":8,"Aço":4),
    recipe!("Foguete",1,"Plataforma",3,240,"Liga":4,"Motor de foguete":1,"Tanque criogênico":2,"Navegação":1,"Hidrogênio líquido":4,"Oxigênio líquido":2),
    recipe!("Módulo",1,"Fábrica",3,190,"Liga":2,"Bateria":2,"Painel solar":2,"Oxigênio líquido":1,"Semente":2,"Água":2),
    recipe!("Em órbita",1,"Plataforma",4,160,"Foguete":1,"Módulo":1,"Pão":4),
    recipe!("Base lunar",1,"Computador",4,160,"Em órbita":1,"Hidrogênio líquido":2,"Oxigênio líquido":1,"Energia":3),
];
const MILESTONES: &[&[&str]] = &[
    &["Celeiro", "Moinho", "Forno", "Curral", "Rebanho", "Enxada"],
    &["Mercado", "Carroça", "Conselho", "Ponte", "Biblioteca"],
    &["Caldeira", "Motor", "Gerador", "Fábrica", "Ferrovia"],
    &["Laboratório", "Computador", "Irrigação", "Hospital"],
    &["Plataforma", "Foguete", "Módulo", "Em órbita", "Base lunar"],
];
fn recipe(item: &str) -> Option<&'static Recipe> {
    BOOK.iter().find(|r| r.item == item)
}
pub(super) fn makes() -> impl Iterator<Item = &'static str> {
    BOOK.iter().map(|r| r.item)
}
#[cfg(test)]
pub(super) fn inputs(item: &str) -> impl Iterator<Item = &'static str> {
    recipe(item).into_iter().flat_map(|r| {
        r.inputs
            .iter()
            .map(|(k, _)| *k)
            .chain((!r.station.is_empty() && r.station != "Fornalha").then_some(r.station))
    })
}
/// "Foguete · 4 Liga, 1 Motor de foguete… em Plataforma".
pub(super) fn made_of(item: &str) -> Option<String> {
    let r = recipe(item)?;
    let inputs: Vec<_> = r.inputs.iter().map(|(k, n)| format!("{n} {k}")).collect();
    let place = if r.station.is_empty() {
        String::new()
    } else {
        format!(", com {}", r.station)
    };
    Some(format!("{item} leva {}{place}", inputs.join(", ")))
}
/// Oficinas e marcos do vale: a última unidade não sai para obra de ninguém.
/// O que o vale guarda para viver antes de ceder a um projeto. Mesmos pisos de `urgent`.
pub(super) fn daily(item: &str, pop: u32) -> u32 {
    match item {
        "Pão" => 2 * pop + 4,
        "Energia" => 5,
        "Trigo" => 2,
        "Medicamento" => 1,
        _ => 0,
    }
}
pub(super) fn reserve(item: &str) -> u32 {
    u32::from(PLACES.contains(&item) || BOOK.iter().any(|r| r.station == item))
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Village {
    /// Alterna a oficina entre os planos do vale e os projetos das pessoas.
    pub(super) turn: usize,
    pub(super) settled: bool,
    pub(super) era: usize,
    pub(super) stock: BTreeMap<String, u32>,
    learned: BTreeSet<String>,
    built: BTreeSet<String>,
    job: Option<Job>,
    #[serde(skip)]
    interrupted: bool,
    pub harvests: u32,
    crops: u32,
    deliveries: u32,
    status: String,
    history: VecDeque<String>,
    last: usize,
    bridge: Option<usize>,
    colony: Option<Colony>,
    herd: u32,
    families: Vec<Family>,
    trades: u32,
    tax: u32,
    landmarks: Vec<Landmark>,
    pub(super) order: Option<housing::Order>,
    /// Antes deste tique a oficina não aceita nova encomenda de moradia.
    pub(super) rest: usize,
}
#[derive(Serialize, Deserialize)]
struct Family {
    parents: [usize; 2],
    born: usize,
    adult: bool,
}
impl Village {
    /// O número `i` vai receber outra pessoa.
    pub(super) fn forget(&mut self, i: usize) {
        self.families.retain(|f| f.adult || !f.parents.contains(&i));
        if self.job.as_ref().is_some_and(|j| j.worker == i) {
            self.job = None;
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Job {
    item: String,
    worker: usize,
    due: usize,
}
#[derive(Serialize, Deserialize)]
struct Colony {
    water: u32,
    air: u32,
    food: u32,
    power: u32,
    days: u32,
}
#[derive(Clone, Serialize, Deserialize)]
struct Landmark {
    name: String,
    pos: usize,
}
const PLACES: &[&str] = &[
    "Celeiro",
    "Moinho",
    "Forno",
    "Curral",
    "Mercado",
    "Conselho",
    "Biblioteca",
    "Caldeira",
    "Motor",
    "Gerador",
    "Fábrica",
    "Ferrovia",
    "Laboratório",
    "Computador",
    "Irrigação",
    "Hospital",
    "Plataforma",
    "Foguete",
    "Módulo",
    "Base lunar",
];
#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Citizen {
    pub harvests: u32,
    pub discoveries: BTreeSet<String>,
    pub parents: Vec<String>,
    pub work: u32,
}
impl Village {
    pub(super) fn qty(&self, k: &str) -> u32 {
        self.stock.get(k).copied().unwrap_or(0)
    }
    pub(super) fn put(&mut self, k: &str, n: u32) {
        let v = self.stock.entry(k.into()).or_default();
        *v = v.saturating_add(n)
    }
    pub(super) fn take(&mut self, k: &str, n: u32) -> bool {
        if self.qty(k) < n {
            return false;
        }
        if n > 0 {
            *self.stock.get_mut(k).unwrap() -= n;
        }
        true
    }
    pub(super) fn record(&mut self, t: usize, msg: String) {
        self.last = t;
        if self.history.len() >= 12 {
            self.history.pop_front();
        }
        self.history
            .push_back(format!("Dia {} · {msg}", t / 1440 + 1));
    }
    pub(super) fn collect(&mut self, coins: u32) {
        self.tax += coins;
    }
    /// Vale montado em uma era, só para os cenários de teste de `housing::staged`.
    pub(super) fn stage_era(&mut self, era: usize) {
        self.settled = true;
        self.era = era.min(ERAS.len() - 1);
        for item in MILESTONES.iter().take(era).copied().flatten() {
            self.built.insert((*item).into());
            self.learned.insert((*item).into());
            if PLACES.contains(item) {
                self.stock.insert((*item).into(), 1);
            }
        }
        self.stock.insert("Pão".into(), 90);
        if era > 0 {
            self.stock.insert("Fornalha".into(), 1);
        }
        for (item, from) in [("Tijolo", 1), ("Aço", 2), ("Energia", 3), ("Vidro", 3)] {
            if era >= from {
                self.stock.insert(item.into(), 24);
            }
        }
        self.status = "Mantendo reservas e serviços".into();
    }
    fn need(&self, item: &str) -> String {
        if let Some(r) = recipe(item) {
            if !r.station.is_empty() && self.qty(r.station) == 0 {
                return self.need(r.station);
            }
            for &(k, n) in r.inputs {
                if self.qty(k) < n {
                    return self.need(k);
                }
            }
        }
        item.into()
    }
    fn urgent(&self, pop: u32) -> Option<&str> {
        if self.qty("Forno") > 0 && self.qty("Moinho") > 0 && self.qty("Pão") < 2 * pop + 4 {
            return Some("Pão");
        }
        if self.qty("Hospital") > 0 && self.qty("Medicamento") == 0 {
            return Some("Medicamento");
        }
        if self.qty("Gerador") > 0 && self.qty("Energia") < 5 {
            return Some("Energia");
        }
        if self.herd > 0 && self.qty("Trigo") < 2 {
            return Some("Trigo");
        }
        if let Some(k) = self.order.as_ref().and_then(|o| o.missing(&self.stock)) {
            return Some(k);
        }
        None
    }
    fn objective(&self) -> Option<&str> {
        if self.era == 0 && self.crops < 3 && self.qty("Rebanho") > 0 {
            return Some("Trigo");
        }
        let remaining: Vec<&str> = MILESTONES
            .get(self.era)?
            .iter()
            .copied()
            .filter(|k| !self.built.contains(*k))
            .collect();
        remaining
            .iter()
            .copied()
            .find(|k| {
                recipe(k).is_some_and(|r| {
                    (r.station.is_empty() || self.qty(r.station) > 0)
                        && r.inputs.iter().all(|&(item, n)| self.qty(item) >= n)
                })
            })
            .or_else(|| remaining.first().copied())
    }
    fn finish(&mut self, t: usize, people: &mut [Person]) {
        self.interrupted = false;
        let Some(j) = self.job.take() else { return };
        let Some(r) = recipe(&j.item) else { return };
        if people.get(j.worker).is_none_or(|a| a.hp <= 0) {
            for &(k, n) in r.inputs {
                self.put(k, n)
            }
            self.status = "Trabalho interrompido · materiais devolvidos".into();
            self.interrupted = true;
            return;
        }
        if t < j.due {
            self.job = Some(j);
            return;
        }
        let a = &mut people[j.worker];
        a.citizen.work += 1;
        a.citizen.discoveries.insert(j.item.clone());
        self.put(r.item, r.amount);
        if r.item == "Tábua" {
            self.put("Lasca", 1)
        }
        if r.item == "Hidrogênio líquido" {
            self.put("Oxigênio líquido", 2)
        }
        if r.item == "Trigo" {
            self.crops += 1
        }
        if r.item == "Rebanho" {
            self.herd = 2
        }
        if r.item == "Base lunar" {
            self.colony = Some(Colony {
                water: 4,
                air: 4,
                food: 4,
                power: 4,
                days: 0,
            })
        }
        self.built.insert(j.item.clone());
        if self.learned.insert(j.item.clone()) {
            a.note(t, &format!("Ensinei ao vale a produzir {}.", j.item));
            self.record(t, format!("{} desenvolveu {}", a.name, j.item));
        }
    }
}

impl Land {
    /// Marcos do vale como terreno ocupado.
    pub(super) fn marks(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        self.village.landmarks.iter().filter_map(|l| {
            let i = PLACES.iter().position(|n| *n == l.name)?;
            Some((l.pos, housing::MARK + i as u8))
        })
    }
    /// Lugar limpo, sem cobrir casa, obra, árvore ou outro marco; em último caso, só um bloco vazio.
    fn landmark_spot(&self, name: &str) -> Option<usize> {
        let kind = housing::MARK + PLACES.iter().position(|n| *n == name)? as u8;
        let mut used = self.claimed();
        used.extend(self.buildings.iter().map(|b| (b.pos, b.kind)));
        self.landmark_place(|w, p| w.lot_free(p, kind, usize::MAX, &used))
            .or_else(|| {
                self.landmark_place(|_, p| {
                    used.iter()
                        .all(|&(q, k)| !projects::sprites_overlap(p, kind, q, k))
                })
            })
            .or_else(|| self.landmark_place(|_, _| true))
    }
    fn landmark_place(&self, fits: impl Fn(&Self, usize) -> bool) -> Option<usize> {
        let taken: BTreeSet<usize> = self.village.landmarks.iter().map(|l| l.pos).collect();
        let origin = self
            .people
            .iter()
            .find_map(|a| a.home)
            .or_else(|| self.people.first().map(|a| a.pos))
            .unwrap_or(0);
        let (ox, oy) = xy(origin);
        let mut best = None;
        let mut best_d = usize::MAX;
        for p in 0..crate::sim::AREA.min(self.tiles.len()) {
            if self.tiles[p] != 0 || taken.contains(&p) {
                continue;
            }
            if self
                .people
                .iter()
                .any(|a| a.home == Some(p) || (a.hp > 0 && a.pos == p))
            {
                continue;
            }
            let (x, y) = xy(p);
            let d = ox.abs_diff(x) + oy.abs_diff(y);
            if d < 4 || d >= best_d || !fits(self, p) {
                continue;
            }
            best_d = d;
            best = Some(p);
        }
        best
    }
    pub(super) fn ensure_landmarks(&mut self) {
        let missing: Vec<&str> = PLACES
            .iter()
            .copied()
            .filter(|name| {
                self.village.built.contains(*name)
                    && !self.village.landmarks.iter().any(|l| l.name == *name)
            })
            .collect();
        for name in missing {
            let Some(pos) = self.landmark_spot(name) else {
                break;
            };
            self.village.landmarks.push(Landmark {
                name: name.into(),
                pos,
            });
        }
    }
}

impl Land {
    fn gather_for_vale(&mut self, k: &str, i: usize) -> bool {
        let a = &mut self.people[i];
        let steps = walk_steps(a.pos, &self.tiles);
        let nearest = |kind: u8| {
            self.tiles
                .iter()
                .enumerate()
                .filter(|(p, v)| **v == kind && steps[*p] != u16::MAX)
                .min_by_key(|(p, _)| steps[*p])
                .map(|(p, _)| p)
        };
        let mut count = 1;
        match k {
            "Animal" => {
                let Some(p) = self
                    .animals
                    .iter_mut()
                    .skip(1)
                    .find(|p| **p < crate::sim::AREA && steps[**p] != u16::MAX)
                else {
                    return false;
                };
                *p = crate::sim::AREA;
            }
            "Argila" | "Areia" | "Cobre" | "Quartzo" | "Bauxita" | "Calcário" | "Petróleo"
            | "Enxofre" | "Sal" | "Estanho" | "Zinco" | "Algodão" | "Látex" => {
                let source = if k == "Látex" { "Seringueira" } else { k };
                let Some(id) = geography::ORES.iter().position(|&s| s == source) else {
                    return false;
                };
                let id = id as u8 + 30;
                let Some(p) = nearest(id).or_else(|| nearest(id + 50)) else {
                    return false;
                };
                self.tiles[p] = if self.tiles[p] >= 80 { cave::FLOOR } else { 0 };
                count = 4;
            }
            "Água" => {
                if !self
                    .tiles
                    .iter()
                    .enumerate()
                    .any(|(p, &v)| v == 1 && adjacent(p).any(|q| steps[q] != u16::MAX))
                {
                    return false;
                }
                count = 4;
            }
            "Tora" | "Lenha" => {
                let Some(p) = nearest(3) else { return false };
                self.tiles[p] = 0;
                self.village.put("Tora", 2);
                self.village.put("Lenha", 1);
                count = 0;
            }
            "Fibra" | "Erva" | "Fruta" => {
                let Some(p) = nearest(if k == "Fruta" { 2 } else { 5 }) else {
                    return false;
                };
                self.tiles[p] = 0;
            }
            "Pedra" | "Minério" => {
                let Some(p) = nearest(4).or_else(|| nearest(cave::ORE)) else {
                    return false;
                };
                self.tiles[p] = if self.tiles[p] == 4 { 0 } else { cave::FLOOR };
                count = 4;
            }
            _ => return false,
        }
        a.energy = (a.energy - 2).max(0);
        a.citizen.work += 1;
        self.village.put(k, count);
        self.village.status = format!("{} · coleta de {k}", a.name);
        true
    }
    pub(super) fn ecology(&mut self) {
        let t = self.tick;
        if !t.is_multiple_of(120) {
            return;
        }
        let claims = self.claimed();
        for (kind, cap) in [(2, 110), (3, 420), (5, 110)] {
            if self.tiles.iter().filter(|&&v| v == kind).count() >= cap {
                continue;
            }
            let start =
                (t / 120 * 137 + self.seed as usize + kind as usize * 421) % crate::sim::AREA;
            if let Some(p) = (0..96)
                .map(|i| (start + i * 37) % crate::sim::AREA)
                .find(|&p| {
                    self.tiles[p] == 0
                        && !self
                            .people
                            .iter()
                            .any(|a| a.pos == p || a.life.plot == Some(p))
                        && !projects::tile_taken(&self.tiles, &claims, p)
                        // Copa alta: não cresce tapando a fachada de quem está logo atrás.
                        && (kind != 3
                            || p % STRIP < 192
                            || (1..=3).all(|n| {
                                !projects::tile_taken(&self.tiles, &claims, p - 64 * n)
                            }))
                })
            {
                self.tiles[p] = kind;
            }
        }
    }
    pub(super) fn settlement(&mut self) {
        let living = self.living();
        let t = self.tick;
        self.ecology();
        self.ensure_landmarks();
        if !t.is_multiple_of(10) {
            return;
        }
        self.village.finish(t, &mut self.people);
        // Estoque de versões antigas: o propelente vira os dois líquidos de que é feito.
        let old = self.village.qty("Propelente");
        if self.village.take("Propelente", old) && old > 0 {
            self.village.put("Hidrogênio líquido", old * 2);
            self.village.put("Oxigênio líquido", old);
        }
        self.deliver_parts();
        self.ensure_landmarks();
        if self.village.interrupted {
            return;
        }
        let members: Vec<usize> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, a)| a.hp > 0 && a.home.is_some())
            .map(|(i, _)| i)
            .collect();
        let pop = members.len() as u32;
        if pop == 0 {
            self.village.status = "Aguardando moradia habitada".into();
            return;
        }
        let wanted = self.commission();
        let v = &mut self.village;
        v.harvests = self.people.iter().map(|a| a.citizen.harvests).sum();
        if members.iter().any(|&i| self.people[i].furnace.is_some()) {
            v.stock.insert("Fornalha".into(), 1);
        }
        if t.is_multiple_of(1440)
            && pop < 3
            && living < super::super::MAX_PEOPLE / 2
            && members.iter().any(|&i| self.people[i].stage() >= 1)
        {
            let name = format!("Migrante {}", self.people.len() + 1);
            v.record(t, format!("{name} chegou ao vale"));
            self.add(&name, pop as usize % 3, pop as usize % 4);
            return;
        }
        if pop < 3 {
            v.status = "Reunir 3 moradores com abrigo · uma casa atrai migrantes".into();
            return;
        }
        if !members
            .iter()
            .any(|&i| self.people[i].axe && self.people[i].has("Picareta"))
        {
            v.status = "Faltam machado e picareta".into();
            return;
        }
        for &i in &members {
            let a = &mut self.people[i];
            if a.hunger >= 65 && v.take("Pão", 1) {
                a.hunger = (a.hunger - 35).max(0);
                v.deliveries += 1
            }
            if a.sick && v.qty("Hospital") > 0 && v.take("Medicamento", 1) {
                a.sick = false;
                a.life.wound = 0;
                a.note(t, "Recebi tratamento no hospital.")
            }
            if t.is_multiple_of(720)
                && v.qty("Mercado") > 0
                && a.coins > 0
                && a.bag[0] < 3
                && v.qty("Pão") > pop * 2
                && v.take("Pão", 1)
            {
                a.coins -= 1;
                v.tax += 1;
                v.trades += 1;
                a.hunger = (a.hunger - 25).max(0);
            }
        }
        if t.is_multiple_of(1440) {
            if v.herd > 0 && v.take("Trigo", 1) {
                v.herd = (v.herd + 1).min(12);
                v.put("Leite", v.herd / 2);
            } else if v.herd > 0 {
                v.herd -= 1;
            }
            for &i in &members {
                let a = &mut self.people[i];
                if a.hunger >= 20 && v.take("Leite", 1) {
                    a.hunger -= 20
                }
                if v.qty("Biblioteca") > 0 {
                    a.citizen.discoveries.extend(v.learned.iter().cloned())
                }
            }
            if let Some(c) = &mut v.colony {
                // A solar day charges the battery. Ice extraction, air recycling and the greenhouse each draw one unit.
                c.power = (c.power + 3).min(8);
                if c.power >= 3 && c.water > 0 && c.air > 0 && c.food > 0 {
                    c.power -= 3;
                    c.water = (c.water + 2).min(10) - 2;
                    c.air = (c.air + 1).min(10) - 1;
                    c.food = (c.food + 1).min(10) - 1;
                    c.days += 1;
                }
            }
            if v.era >= 1
                && living + v.families.iter().filter(|f| !f.adult).count()
                    < super::super::MAX_PEOPLE / 2
            {
                let pair = members
                    .iter()
                    .copied()
                    .filter(|&i| {
                        self.people[i].citizen.parents.is_empty()
                            && !v.families.iter().any(|f| f.parents.contains(&i))
                    })
                    .take(2)
                    .collect::<Vec<_>>();
                if pair.len() == 2 && v.qty("Pão") >= 2 * pop + 2 && v.take("Pão", 2) {
                    v.families.push(Family {
                        parents: [pair[0], pair[1]],
                        born: t,
                        adult: false,
                    });
                    v.record(
                        t,
                        format!(
                            "Nasceu uma criança de {} e {}",
                            self.people[pair[0]].name, self.people[pair[1]].name
                        ),
                    );
                }
            }
            if let Some(f) = v
                .families
                .iter_mut()
                .find(|f| !f.adult && t >= f.born + 18 * 365 * 1440)
                && living < super::super::MAX_PEOPLE / 2
            {
                f.adult = true;
                let [x, y] = f.parents;
                let names = vec![self.people[x].name.clone(), self.people[y].name.clone()];
                let profile = self.people[x].profile;
                let look = self.people[y].look;
                let child = self.add(
                    &format!("Descendente {}", self.people.len() + 1),
                    profile,
                    look,
                );
                self.people[child].citizen.parents = names;
                return;
            }
        }
        if v.qty("Ponte") > 0 && v.bridge.is_none() {
            let row = 32 * 64;
            for (p, tile) in self.tiles.iter_mut().enumerate().skip(row).take(64) {
                if *tile == 1 {
                    *tile = 22;
                    v.bridge = Some(p)
                }
            }
        }
        if v.job.is_some() {
            return;
        }
        v.turn = v.turn.wrapping_add(1);
        let mut reason = None;
        let target = v.urgent(pop).map(str::to_owned).or_else(|| {
            wanted
                .filter(|_| v.turn % 2 == 1)
                .map(|(item, name)| {
                    reason = Some(name);
                    item
                })
                .or_else(|| v.objective().map(str::to_owned))
        });
        let Some(target) = target else {
            if v.era == 0 && (v.herd == 0 || v.crops < 3 || v.qty("Pão") < 2 * pop) {
                v.status = "Consolidar rebanho, três safras e reserva de pão".into();
                return;
            }
            if v.era == 4 && v.colony.as_ref().is_none_or(|c| c.days < 3) {
                v.status = "Validando três dias de autonomia lunar".into();
                return;
            }
            if v.era < 5 {
                v.era += 1;
                v.record(t, format!("Início da era {}", ERAS[v.era]));
                for &i in &members {
                    self.people[i].note(t, &format!("O vale entrou na era {}.", ERAS[v.era]))
                }
            }
            v.status = "Mantendo reservas e serviços".into();
            return;
        };
        let k = v.need(&target);
        let target = reason.unwrap_or(target);
        // A locally discovered surplus can supply the shared workshop.
        if k != "Fio"
            && let Some(i) = members.iter().copied().find(|&i| {
                let a = &self.people[i];
                !a.player
                    && a.goods.get(&k).is_some_and(|&n| n > 1)
                    && a.journal.learned.values().any(|v| v == &k)
            })
        {
            *self.people[i].goods.get_mut(&k).unwrap() -= 1;
            v.put(&k, 1);
            v.status = format!("{} entregou {k} à oficina.", self.people[i].name);
            return;
        }
        let r = recipe(&k);
        let role = r.map_or(
            match k.as_str() {
                "Tora" | "Lenha" => 1,
                "Minério" | "Pedra" | "Quartzo" | "Cobre" | "Bauxita" => 2,
                _ => 0,
            },
            |r| r.role,
        );
        let Some(i) = members
            .iter()
            .copied()
            .filter(|&i| {
                let a = &self.people[i];
                a.energy >= 25 && a.hunger < 70 && a.thirst < 70 && !a.sick
            })
            .min_by_key(|&i| (i % 6 != role, self.people[i].citizen.work))
        else {
            v.status = "Equipe em recuperação".into();
            return;
        };
        if let Some(r) = r {
            for &(name, n) in r.inputs {
                v.take(name, n);
            }
            let mut time = r.cycles;
            if i % 6 == role {
                time = time * 4 / 5
            }
            if k == "Trigo" && v.qty("Enxada") > 0 {
                time = time * 3 / 4
            }
            if k == "Trigo" && v.qty("Irrigação") > 0 && v.take("Energia", 1) {
                time /= 2
            }
            if k == "Tábua" && v.qty("Fábrica") > 0 && v.take("Energia", 1) {
                time = 4
            }
            let a = &mut self.people[i];
            a.energy -= 2;
            v.status = format!("{} · {} para {}", a.name, k, target);
            v.job = Some(Job {
                item: k,
                worker: i,
                due: t + time,
            });
        } else if !self.gather_for_vale(&k, i) {
            self.village.status = format!("Falta {k} para {target}");
        }
    }
    pub fn civilization(&self) -> serde_json::Value {
        let v = &self.village;
        let current = MILESTONES.get(v.era).copied().unwrap_or(&[]);
        serde_json::json!({
            "era":ERAS[v.era],"house":self.housing_view(),"next":ERAS.get(v.era+1),"stock":v.stock,"status":v.status,
            "remaining":current.iter().filter(|k|!v.built.contains(**k)).collect::<Vec<_>>(),
            "members":self.people.iter().filter(|a|a.hp>0 && a.home.is_some()).count(),
            "harvests":v.harvests,"crops":v.crops,"herd":v.herd,"history":v.history,
            "knowledge":v.learned.len(),"families":v.families.len(),"colony":v.colony,
            "trades":v.trades,"tax":v.tax,"deliveries":v.deliveries,"last":v.last,
            "built":v.built,"landmarks":v.landmarks,
            "inventions":BOOK.iter().map(|r| serde_json::json!({
                "name":r.item,
                "stock":v.qty(r.item),
                "built":v.built.contains(r.item) || v.learned.contains(r.item),
                "station":r.station,
                "amount":r.amount,
                "inputs":r.inputs.iter().map(|(k,n)| format!("{n} {k}")).collect::<Vec<_>>().join(", ")
            })).collect::<Vec<_>>(),
            "roles":self.people.iter().enumerate().filter(|(_,a)|a.hp>0 && a.home.is_some()).map(|(i,a)|format!("{} · {}",a.name,ROLES[i%6])).collect::<Vec<_>>()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn village() -> Land {
        let mut w = Land::new(518, false);
        for n in ["Ana", "Bia", "Lia"] {
            w.add(n, 0, 0);
            let a = w.people.last_mut().unwrap();
            a.home = Some(a.pos);
            a.axe = true;
            a.tools.push("Picareta".into());
        }
        w.people[0].furnace = Some(111);
        w
    }
    #[test]
    fn stock_survives_restart_and_interruption() {
        let mut w = village();
        w.village.put("Tora", 1);
        w.tick = 10;
        w.settlement();
        assert_eq!(w.village.qty("Tora"), 0);
        let mut w: Land = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        let i = w.village.job.as_ref().unwrap().worker;
        w.people[i].hp = 0;
        w.tick = 20;
        w.settlement();
        assert_eq!(w.village.qty("Tora"), 1);
        assert_eq!(w.village.qty("Tábua"), 0);
        w.tick = 30;
        w.settlement();
        assert_eq!(w.village.qty("Tora"), 1);
    }
    #[test]
    fn previous_saves_start_without_shared_goods() {
        let mut value = serde_json::to_value(village()).unwrap();
        value.as_object_mut().unwrap().remove("village");
        for a in value["people"].as_array_mut().unwrap() {
            a.as_object_mut().unwrap().remove("citizen");
        }
        let w: Land = serde_json::from_value(value).unwrap();
        assert_eq!(w.village.era, 0);
        assert!(w.village.stock.is_empty());
    }
    #[test]
    fn production_chain_reaches_moon() {
        let mut w = village();
        for t in (10..=60000).step_by(10) {
            w.tick = t;
            for a in &mut w.people {
                a.energy = 90;
            }
            w.settlement();
            if w.village.era == 5 {
                break;
            }
        }
        assert_eq!(w.village.era, 5, "{}", w.civilization());
        assert!(w.village.bridge.is_some());
        assert!(w.village.crops >= 3);
        assert!(w.village.colony.as_ref().unwrap().days >= 3);
        assert_eq!(w.village.qty("Foguete"), 0);
        assert_eq!(w.village.qty("Em órbita"), 0);
        assert!(w.village.landmarks.iter().any(|l| l.name == "Celeiro"));
        assert!(w.village.landmarks.iter().any(|l| l.name == "Hospital"));
        assert!(w.village.landmarks.iter().any(|l| l.name == "Base lunar"));
        let celeiro = w
            .village
            .landmarks
            .iter()
            .find(|l| l.name == "Celeiro")
            .unwrap()
            .pos;
        let hospital = w
            .village
            .landmarks
            .iter()
            .find(|l| l.name == "Hospital")
            .unwrap()
            .pos;
        assert_ne!(celeiro, hospital);
    }
    #[test]
    fn no_automatic_era_with_time_alone() {
        let mut w = Land::new(519, false);
        w.tick = 144000;
        w.settlement();
        assert_eq!(w.village.era, 0);
        assert!(w.village.stock.is_empty());
    }
}
