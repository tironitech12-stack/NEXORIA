//! Evolução das moradias: cabana -> casa de madeira -> tijolo -> moderna -> prédio -> prédio alto.
//! A pessoa escolhe (ambição, recursos e gosto), a oficina do vale produz os materiais, um lote
//! livre é reservado e o próprio morador ergue a obra. Sem lote, a casa não cresce.
use super::projects::{is_building, sprites_overlap};
use super::*;

pub const BRICK: u8 = 26;
pub const MODERN: u8 = 27;
pub const FLATS: u8 = 28;
pub const TOWER: u8 = 29;
/// Marcos do vale entram na reserva de terreno com códigos a partir deste.
pub const MARK: u8 = 200;
const REACH: usize = 14;
/// Árvores, moitas e pedras que o dono aceita tirar do lote quando não há um já limpo.
const CLEARING: usize = 8;
const PATIENCE: usize = 4 * 1440;

pub struct Tier {
    pub kind: u8,
    pub title: &'static str,
    pub era: usize,
    /// Obra do vale que precisa existir antes.
    pub after: &'static str,
    /// Do mais elaborado ao mais simples, para um item não gastar outro já separado.
    pub needs: &'static [(&'static str, u32)],
    pub coins: u32,
    pub time: u8,
    /// Adultos que cabem.
    pub room: usize,
    will: i32,
}
pub const TIERS: [Tier; 5] = [
    Tier {
        kind: 9,
        title: "Casa de madeira",
        era: 1,
        after: "Celeiro",
        needs: &[("Tábua", 8), ("Fibra", 2), ("Pedra", 2)],
        coins: 0,
        time: 50,
        room: 1,
        will: 4,
    },
    Tier {
        kind: BRICK,
        title: "Casa de tijolo",
        era: 2,
        after: "Forno",
        needs: &[("Tijolo", 10), ("Tábua", 4)],
        coins: 0,
        time: 60,
        room: 1,
        will: 5,
    },
    Tier {
        kind: MODERN,
        title: "Casa moderna",
        era: 3,
        after: "Gerador",
        needs: &[
            ("Vidro", 4),
            ("Fio", 2),
            ("Aço", 2),
            ("Tijolo", 8),
            ("Energia", 2),
        ],
        coins: 1,
        time: 70,
        room: 2,
        will: 7,
    },
    Tier {
        kind: FLATS,
        title: "Prédio baixo",
        era: 4,
        after: "Fábrica",
        needs: &[
            ("Vidro", 6),
            ("Fio", 4),
            ("Aço", 4),
            ("Tijolo", 14),
            ("Energia", 4),
        ],
        coins: 2,
        time: 90,
        room: 4,
        will: 9,
    },
    Tier {
        kind: TOWER,
        title: "Prédio alto",
        era: 4,
        after: "Plataforma",
        needs: &[
            ("Liga", 3),
            ("Circuito", 2),
            ("Vidro", 10),
            ("Aço", 8),
            ("Tijolo", 12),
            ("Energia", 6),
        ],
        coins: 4,
        time: 120,
        room: 8,
        will: 11,
    },
];

/// 0 sem casa, 1 cabana, 2 madeira, 3 tijolo, 4 moderna, 5 prédio baixo, 6 prédio alto.
pub fn level(tile: u8) -> u8 {
    match tile {
        6 => 1,
        9 => 2,
        BRICK..=TOWER => tile - BRICK + 3,
        _ => 0,
    }
}
pub fn is_home(tile: u8) -> bool {
    level(tile) > 0
}
pub fn tier(kind: u8) -> Option<&'static Tier> {
    TIERS.iter().find(|t| t.kind == kind)
}
fn next(tile: u8) -> Option<&'static Tier> {
    match level(tile) {
        0 => None,
        n => TIERS.get(n as usize - 1),
    }
}
pub(super) fn art_size(kind: u8) -> (f32, f32) {
    match kind {
        BRICK => (72.0, 66.0),
        MODERN => (84.0, 60.0),
        FLATS => (92.0, 108.0),
        TOWER => (92.0, 172.0),
        // Celeiro, moinho... até a base lunar, na ordem de civilization::PLACES.
        k if k >= MARK => {
            const W: [u8; 20] = [
                64, 56, 48, 64, 72, 72, 72, 56, 56, 56, 80, 80, 72, 48, 64, 80, 80, 40, 48, 72,
            ];
            const H: [u8; 20] = [
                52, 72, 44, 40, 56, 60, 60, 52, 48, 52, 64, 40, 60, 40, 40, 64, 56, 80, 40, 56,
            ];
            let i = (k - MARK) as usize % 20;
            (W[i] as f32, H[i] as f32)
        }
        _ => (24.0, 24.0),
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Site {
    pub pos: usize,
    pub kind: u8,
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Lodge {
    /// Conforto da casa atual, igual a `level`.
    pub level: u8,
    /// Casa que o jogador sugeriu e a pessoa aceitou.
    pub wish: u8,
    /// Decidiu ficar na casa simples.
    pub simple: bool,
    /// Ergueu o prédio onde mora; os outros são inquilinos.
    pub owner: bool,
    /// Sem lote por perto: só volta a procurar depois deste tique.
    pub retry: usize,
    pub job: Option<Site>,
    pub done: bool,
}
#[derive(Clone, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Order {
    pub who: usize,
    pub pos: usize,
    pub kind: u8,
    pub since: usize,
    pub paid: bool,
    pub progress: u8,
}
impl Order {
    pub fn missing(&self, stock: &BTreeMap<String, u32>) -> Option<&'static str> {
        if self.paid {
            return None;
        }
        tier(self.kind)?
            .needs
            .iter()
            .find(|(k, n)| stock.get(*k).copied().unwrap_or(0) < *n)
            .map(|(k, _)| *k)
    }
}

fn says(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}
const PLAIN: &[&str] = &[
    "cabana", "simples", "humilde", "sossego", "quiet", "rustic", "natureza", "mato",
];
const GRAND: &[&str] = &[
    "modern",
    "predio",
    "rico",
    "riqueza",
    "luxo",
    "cidade",
    "conforto",
    "progresso",
    "tecnolog",
    "poder",
    "fama",
    "engenh",
    "arquitet",
];

impl Person {
    /// Quanto a pessoa quer uma casa melhor. `None`: prefere ficar como está.
    fn house_drive(&self) -> Option<i32> {
        if self.lodge.simple {
            return None;
        }
        let mut voice = conversation::fold(&self.prompt);
        for extra in self
            .tastes
            .iter()
            .chain([&self.life.identity.belief, &self.life.ambition])
        {
            voice.push(' ');
            voice.push_str(&conversation::fold(extra));
        }
        let grand = says(&voice, GRAND);
        if says(&voice, PLAIN) && !grand {
            return None;
        }
        let own = self
            .name
            .bytes()
            .fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b as u32));
        Some(
            self.life.identity.points[5] as i32 * 2
                + (own >> 3) as i32 % 4
                + if grand { 4 } else { 0 }
                + (self.coins / 10).min(2) as i32,
        )
    }
    pub fn rest_time(&self) -> u8 {
        match self.lodge.level {
            6 => 5,
            4 | 5 => 6,
            3 => 7,
            _ if self.stage() >= 1 => 8,
            _ if self.floor => 9,
            _ if self.home.is_some() => 12,
            _ => 24,
        }
    }
    /// Conselho do jogador sobre a moradia. A pessoa pesa e pode recusar.
    pub fn housing_chat(&mut self, s: &str, t: usize) -> Option<String> {
        if says(
            s,
            &[
                "vida simples",
                "fique na cabana",
                "ficar na cabana",
                "casa simples",
            ],
        ) {
            self.lodge.simple = true;
            self.lodge.wish = 0;
            return Some("Combinado. Fico com a minha casa como está, sem obra maior.".into());
        }
        let kind = if says(s, &["predio alto", "arranha-ceu", "arranha ceu"]) {
            TOWER
        } else if says(s, &["predio", "apartamento"]) {
            FLATS
        } else if s.contains("casa moderna") {
            MODERN
        } else if s.contains("casa de tijolo") {
            BRICK
        } else {
            return None;
        };
        let spec = tier(kind)?;
        let list = spec
            .needs
            .iter()
            .map(|(k, n)| format!("{n} de {}", k.to_lowercase()))
            .collect::<Vec<_>>()
            .join(", ");
        if self.home.is_none() {
            return Some("Primeiro preciso de um abrigo. Depois penso em casa melhor.".into());
        }
        if self.lodge.level >= level(kind) {
            return Some("Já moro em uma casa desse nível ou melhor.".into());
        }
        if self.house_drive().is_none() && !self.lodge.simple {
            return Some("Gosto da vida simples. Prefiro ficar na casa que tenho.".into());
        }
        self.lodge.simple = false;
        self.lodge.wish = kind;
        self.note(t, &format!("Quero morar melhor · {}.", spec.title));
        Some(format!(
            "Gostei da ideia. Vou melhorando a casa, um passo de cada vez. {} pede {list}, com a oficina do vale produzindo, e um lote livre.",
            spec.title
        ))
    }
    pub(super) fn housing_work(&mut self, m: &[u8]) -> bool {
        let Some(site) = self.lodge.job.clone() else {
            return false;
        };
        let Some(spec) = tier(site.kind) else {
            return false;
        };
        if self.lodge.done {
            return false;
        }
        if self.pos == site.pos {
            self.start(&format!("Construindo · {}", spec.title), spec.time);
            return true;
        }
        self.go_to(m, site.pos, &format!("Levando materiais · {}", spec.title))
    }
    /// Fim do turno de obra. Quem troca a casa no mapa é o vale, que confere o lote outra vez.
    pub(super) fn housing_done(&mut self) -> bool {
        let done = self.lodge.job.as_ref().is_some_and(|s| {
            s.pos == self.pos
                && tier(s.kind).is_some_and(|k| self.action == format!("Construindo · {}", k.title))
        });
        if done {
            self.lodge.done = true;
            self.action = "Conferindo a obra".into();
        }
        done
    }
}

fn shift(p: usize, dx: i32, dy: i32) -> Option<usize> {
    let (x, y) = xy(p);
    let (x, y) = (x as i32 + dx, y as i32 + dy);
    (x >= 0 && x < WIDTH as i32 && y >= 0 && y < 640).then(|| index(x as usize, y as usize))
}
/// Blocos que a obra ocupa: o corpo do desenho e três fileiras à frente sem árvore nem água.
fn lot(pos: usize, kind: u8) -> Option<(Vec<usize>, Vec<usize>)> {
    let (w, h) = art_size(kind);
    let side = ((w / 2.0 - 12.0) / TILE_PX).ceil() as i32;
    let up = ((h - 12.0) / TILE_PX).ceil() as i32;
    let (mut body, mut front) = (vec![], vec![]);
    for dx in -side..=side {
        for dy in -up..=3 {
            let q = shift(pos, dx, dy)?;
            if dy <= 0 { body.push(q) } else { front.push(q) }
        }
    }
    Some((body, front))
}
const TILE_PX: f32 = 24.0;

impl Land {
    /// Terreno já ocupado ou prometido, com os marcos do vale e os prédios.
    pub fn claimed(&self) -> Vec<(usize, u8)> {
        let mut out = self.holds();
        out.extend(self.marks());
        for a in &self.people {
            // Só os altos: os menores já são achados na vizinhança do mapa.
            if let Some(h) = a.home.filter(|&h| h < AREA)
                && self.tiles[h] >= FLATS
                && self.tiles[h] <= TOWER
                && !out.contains(&(h, self.tiles[h]))
            {
                out.push((h, self.tiles[h]));
            }
        }
        if let Some(o) = &self.village.order {
            out.push((o.pos, o.kind));
        }
        out
    }
    /// A casa `kind` cabe em `pos`? `old` é a casa atual, que sai dali.
    pub fn lot_free(&self, pos: usize, kind: u8, old: usize, taken: &[(usize, u8)]) -> bool {
        self.lot_clears(pos, kind, old, taken, 0)
    }
    fn lot_clears(
        &self,
        pos: usize,
        kind: u8,
        old: usize,
        taken: &[(usize, u8)],
        most: usize,
    ) -> bool {
        let Some((body, front)) = lot(pos, kind) else {
            return false;
        };
        let mut wild = 0;
        let mut count = |tile: u8, yes: bool| {
            wild += usize::from(yes && matches!(tile, 2..=5));
            yes && wild <= most
        };
        body.iter().all(|&q| {
            let k = self.tiles[q];
            matches!(k, 2..=5) && count(k, true) || k == 0 || (q == old && is_home(k))
        }) && front.iter().all(|&q| {
            let k = self.tiles[q];
            matches!(k, 3 | 4) && count(k, true) || (!matches!(k, 3 | 4) && navigation::passable(k))
        }) && taken
            .iter()
            .all(|&(q, k)| q == old || !sprites_overlap(pos, kind, q, k))
    }
    fn neighbors_of_lot(&self, who: usize) -> Vec<(usize, u8)> {
        let mut taken = self.holds();
        taken.extend(self.marks());
        taken.extend(
            self.buildings
                .iter()
                .filter(|b| is_building(self.tiles[b.pos]))
                .map(|b| (b.pos, self.tiles[b.pos])),
        );
        taken.extend(
            self.people
                .iter()
                .filter_map(|a| a.home.filter(|&h| h < AREA))
                .map(|h| (h, self.tiles[h])),
        );
        // Canteiro ainda sem broto também é terreno de alguém.
        taken.extend(
            self.people
                .iter()
                .filter_map(|a| a.life.plot)
                .map(|p| (p, 7)),
        );
        if let Some(o) = self.village.order.as_ref().filter(|o| o.who != who) {
            taken.push((o.pos, o.kind));
        }
        taken
    }
    /// O próprio lugar primeiro; senão, o lote livre alcançável mais perto.
    pub(super) fn find_lot(&self, who: usize, kind: u8) -> Option<usize> {
        let home = self.people[who].home?;
        let taken = self.neighbors_of_lot(who);
        if self.lot_free(home, kind, home, &taken) {
            return Some(home);
        }
        let r = REACH as i32;
        let mut spots: Vec<usize> = (-r..=r)
            .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
            .filter_map(|(dx, dy)| shift(home, dx, dy))
            .filter(|&q| distance(q, home) <= REACH && self.tiles[q] == 0)
            .collect();
        spots.sort_by_key(|&q| (distance(q, home), q));
        let mut steps = None;
        let mut search = |most: usize| {
            spots.iter().copied().find(|&q| {
                self.lot_clears(q, kind, home, &taken, most)
                    && steps.get_or_insert_with(|| walk_steps(home, &self.tiles))[q] != u16::MAX
            })
        };
        search(0).or_else(|| {
            if self.lot_clears(home, kind, home, &taken, CLEARING) {
                return Some(home);
            }
            search(CLEARING)
        })
    }
    /// Tira o mato do lote e entrega tudo à oficina do vale.
    fn clear_lot(&mut self, pos: usize, kind: u8) -> usize {
        let Some((body, front)) = lot(pos, kind) else {
            return 0;
        };
        let mut cut = 0;
        for (q, ahead) in body
            .into_iter()
            .map(|q| (q, false))
            .chain(front.into_iter().map(|q| (q, true)))
        {
            let gains: &[(&str, u32)] = match self.tiles[q] {
                2 if !ahead => &[("Fruta", 1)],
                3 => &[("Tora", 2), ("Lenha", 1)],
                4 => &[("Pedra", 4)],
                5 if !ahead => &[("Fibra", 1)],
                _ => continue,
            };
            self.tiles[q] = 0;
            cut += 1;
            for &(k, n) in gains {
                self.village.put(k, n);
            }
        }
        cut
    }
    /// Troca a casa no mapa e leva junto todos os que moravam nela.
    pub(super) fn raise_home(&mut self, who: usize, pos: usize, kind: u8) {
        let Some(old) = self.people[who].home else {
            return;
        };
        if old != pos {
            self.tiles[old] = 0;
        }
        self.tiles[pos] = kind;
        for (i, a) in self.people.iter_mut().enumerate() {
            if a.home != Some(old) {
                continue;
            }
            a.home = Some(pos);
            for site in a.business.sites.iter_mut().filter(|s| **s == old) {
                *site = pos;
            }
            a.settle_in(pos, level(kind));
            a.lodge.owner = i == who;
        }
    }
    fn close_order(&mut self, refund: bool) {
        let Some(o) = self.village.order.take() else {
            return;
        };
        if refund && o.paid {
            for &(k, n) in tier(o.kind).map_or(&[][..], |s| s.needs) {
                self.village.put(k, n);
            }
        }
        if let Some(a) = self.people.get_mut(o.who) {
            a.lodge.job = None;
            a.lodge.done = false;
        }
        // Metade do tempo da oficina continua com as obras do vale.
        self.village.rest = self.tick + (self.tick - o.since).clamp(240, 1440);
    }
    pub(super) fn lodging(&mut self) {
        let t = self.tick;
        if !t.is_multiple_of(10) || self.tiles.len() != AREA {
            return;
        }
        for a in &mut self.people {
            a.lodge.level = a.home.map_or(0, |h| level(self.tiles[h]));
        }
        if self.village.order.is_some() {
            self.advance_order();
        } else if t >= self.village.rest && t.is_multiple_of(60) {
            self.open_order();
        }
        if t.is_multiple_of(60) {
            self.move_in();
        }
    }
    fn open_order(&mut self) {
        let t = self.tick;
        let alive = self.living();
        let count = |kind: u8| self.buildings.iter().filter(|b| b.kind == kind).count();
        let (flats, towers) = (count(FLATS), count(TOWER));
        let mut queue: Vec<(bool, i32, usize, u8)> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, a)| a.hp > 0 && a.adult && a.floor && a.axe && t >= a.lodge.retry)
            .filter_map(|(i, a)| {
                let spec = next(*self.tiles.get(a.home?)?)?;
                let asked = level(a.lodge.wish) >= level(spec.kind);
                let drive = a.house_drive()?;
                let shared = a.lodge.level >= 4
                    && !a.lodge.owner
                    && self
                        .people
                        .iter()
                        .any(|b| b.hp > 0 && b.home == a.home && b.lodge.owner);
                (!shared
                    && (asked || drive >= spec.will)
                    && a.coins >= spec.coins
                    && self.village.era >= spec.era
                    && self.village.qty(spec.after) > 0
                    // Prédio só faz sentido com gente para morar nele.
                    && (spec.kind != FLATS || flats <= alive / 6)
                    && (spec.kind != TOWER || towers <= alive / 12))
                    .then_some((asked, drive - spec.will, i, spec.kind))
            })
            .collect();
        queue.sort_by_key(|&(asked, will, i, _)| (!asked, -will, i));
        for (_, _, i, kind) in queue.into_iter().take(6) {
            let Some(pos) = self.find_lot(i, kind) else {
                self.people[i].lodge.retry = t + 1440;
                continue;
            };
            let title = tier(kind).unwrap().title;
            self.village.order = Some(Order {
                who: i,
                pos,
                kind,
                since: t,
                ..Default::default()
            });
            self.people[i].note(
                t,
                &format!("Decidi morar melhor · {title}. Encomendei os materiais à oficina."),
            );
            return;
        }
        // Ninguém quer ou não cabe: procurar de novo só daqui a pouco.
        self.village.rest = t + 240;
    }
    fn advance_order(&mut self) {
        let t = self.tick;
        let Some(mut o) = self.village.order.clone() else {
            return;
        };
        let Some(spec) = tier(o.kind) else {
            self.close_order(false);
            return;
        };
        let ready = self.people.get(o.who).is_some_and(|a| {
            a.hp > 0
                && a.home
                    .is_some_and(|h| next(self.tiles[h]).is_some_and(|n| n.kind == o.kind))
        });
        if !ready || t > o.since + PATIENCE {
            self.close_order(true);
            return;
        }
        let home = self.people[o.who].home.unwrap();
        let taken = self.neighbors_of_lot(o.who);
        let most = if o.paid { 0 } else { CLEARING };
        let free = self.lot_clears(o.pos, o.kind, home, &taken, most);
        if !o.paid {
            if !free {
                match self.find_lot(o.who, o.kind) {
                    Some(p) => o.pos = p,
                    None => {
                        self.close_order(true);
                        return;
                    }
                }
            }
            if o.missing(&self.village.stock).is_none() {
                if self.people[o.who].coins < spec.coins {
                    self.close_order(true);
                    return;
                }
                for &(k, n) in spec.needs {
                    self.village.take(k, n);
                }
                o.paid = true;
                let cut = self.clear_lot(o.pos, o.kind);
                let a = &mut self.people[o.who];
                a.lodge.done = false;
                a.lodge.job = Some(Site {
                    pos: o.pos,
                    kind: o.kind,
                });
                a.note(t, &format!("Recebi os materiais · {}.", spec.title));
                if cut > 0 {
                    a.note(
                        t,
                        "Limpei o lote e entreguei a madeira e as pedras à oficina.",
                    );
                }
            }
            self.village.order = Some(o);
            return;
        }
        let a = &self.people[o.who];
        if !a.lodge.done {
            if a.pos == o.pos && a.action.starts_with("Construindo") && a.duration > 0 {
                let part = 100 - (a.wait as usize * 100 / a.duration as usize).min(100);
                o.progress = o.progress.max(part as u8).min(99);
            }
            self.village.order = Some(o);
            return;
        }
        if !free {
            self.people[o.who].note(t, "Obra adiada · o lote deixou de estar livre.");
            self.close_order(true);
            return;
        }
        self.raise_home(o.who, o.pos, o.kind);
        self.village.collect(spec.coins);
        let a = &mut self.people[o.who];
        a.coins -= spec.coins;
        if level(a.lodge.wish) <= level(o.kind) {
            a.lodge.wish = 0;
        }
        let name = a.name.clone();
        a.note(t, &format!("Obra concluída · {}.", spec.title));
        self.village
            .record(t, format!("{name} ergueu {}", spec.title.to_lowercase()));
        self.close_order(false);
    }
    /// Um morador de cabana, ou sem casa, aluga uma vaga livre e desmonta a cabana antiga.
    fn move_in(&mut self) {
        let t = self.tick;
        let homes: Vec<(usize, usize, usize)> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, a)| a.lodge.owner && a.hp > 0)
            .filter_map(|(i, a)| {
                let h = a.home?;
                let room = tier(self.tiles[h])?.room;
                let used = self
                    .people
                    .iter()
                    .filter(|b| b.hp > 0 && b.adult && b.home == Some(h))
                    .count();
                (room > used).then_some((i, h, room))
            })
            .collect();
        let busy = self.village.order.as_ref().map(|o| o.who);
        for (host, h, _) in homes {
            let owner = self.people[host].name.clone();
            let guest = self
                .people
                .iter()
                .enumerate()
                .filter(|&(i, a)| {
                    a.hp > 0
                        && a.adult
                        && Some(i) != busy
                        && a.lodge.level <= 1
                        && a.action != "Erguendo abrigo"
                        && a.coins >= 1
                        && a.ties.contains_key(&owner)
                        && distance(a.home.unwrap_or(a.pos), h) <= 40
                        && a.house_drive().is_some_and(|d| d >= 5 || a.home.is_none())
                })
                .max_by_key(|&(i, a)| {
                    (
                        a.home.is_none(),
                        a.trust.get(&owner).copied().unwrap_or(0),
                        std::cmp::Reverse(i),
                    )
                })
                .map(|(i, _)| i);
            let Some(i) = guest else { continue };
            if let Some(old) = self.people[i].home
                && self.tiles[old] == 6
                && !self
                    .people
                    .iter()
                    .enumerate()
                    .any(|(j, b)| j != i && b.hp > 0 && b.home == Some(old))
            {
                self.tiles[old] = 0;
                self.village.put("Tora", 2);
                self.village.put("Fibra", 1);
                self.people[i].business.sites.retain(|&s| s != old);
            }
            let kind = self.tiles[h];
            self.people[host].coins += 1;
            let a = &mut self.people[i];
            a.coins -= 1;
            a.home = Some(h);
            a.settle_in(h, level(kind));
            a.lodge.owner = false;
            a.note(
                t,
                &format!("Aluguei uma vaga no prédio de {owner} por 1 moeda."),
            );
            self.people[host].note(t, "Um novo morador entrou no prédio.");
            return;
        }
    }
    /// O que o cliente precisa para desenhar a obra em andamento.
    pub fn housing_view(&self) -> serde_json::Value {
        match &self.village.order {
            Some(o) if o.paid => {
                serde_json::json!({"pos":o.pos,"kind":o.kind,"progress":o.progress,"who":o.who})
            }
            _ => serde_json::Value::Null,
        }
    }
}
impl Person {
    fn settle_in(&mut self, pos: usize, level: u8) {
        self.lodge.level = level;
        self.floor = true;
        // Sem isto o plano "Casa de madeira" tentaria reformar a casa nova.
        if self.business.sites.is_empty() {
            self.business.sites.push(pos);
        }
    }
}

/// Fases prontas para teste e gravação; só existe com NEXORIA_TEST (veja `main`).
pub fn staged(phase: &str) -> Option<Land> {
    let (phase, works) = match phase.split_once('+') {
        Some((p, "obra")) => (p, true),
        None => (phase, false),
        _ => return None,
    };
    let (era, plan): (usize, &[u8]) = match phase {
        "cabana" => (0, &[6]),
        "madeira" => (1, &[9, 9, 6]),
        "tijolo" => (2, &[BRICK, BRICK, 9]),
        "moderna" => (3, &[MODERN, MODERN, BRICK]),
        "predio" => (4, &[FLATS, MODERN, FLATS, BRICK]),
        "torre" => (5, &[TOWER, FLATS, TOWER, MODERN]),
        "rua" => (5, &[6, 9, BRICK, MODERN, FLATS, TOWER]),
        _ => return None,
    };
    const NAMES: [&str; 24] = [
        "Iara", "Luan", "Cora", "Tomé", "Sol", "Nilo", "Bia", "Yuri", "Mira", "Kai", "Lia", "Raul",
        "Ana", "Davi", "Nina", "Otto", "Eva", "Caio", "Rosa", "Ivo", "Lua", "Beto", "Dora", "Tito",
    ];
    let mut w = Land::new(518, false);
    // Os mesmos lotes em todas as fases: cada casa evolui no próprio lugar.
    let mut lots: Vec<usize> = vec![];
    for y in (22..60).step_by(11) {
        let mut x = 130;
        while x < 190 && lots.len() < 12 {
            let p = index(x, y);
            let dry = lot(p, TOWER).is_some_and(|(a, b)| {
                a.iter()
                    .chain(&b)
                    .all(|&q| navigation::passable(w.tiles[q]) && !cave::is_cave(w.tiles[q]))
            });
            if dry {
                lots.push(p);
                x += 5;
            } else {
                x += 1;
            }
        }
    }
    for &p in &lots {
        for q in lot(p, TOWER).map(|(a, b)| [a, b].concat())? {
            w.tiles[q] = 0;
        }
    }
    for (i, name) in NAMES.iter().enumerate() {
        w.add(name, i % 3, i % 4);
        let slot = i % lots.len();
        let home = lots[slot];
        let kind = plan[slot % plan.len()];
        // O segundo grupo só entra onde há vaga; o resto fica sem casa.
        let shared = i >= lots.len();
        let a = w.people.last_mut().unwrap();
        a.pos = shift(home, (i % 3) as i32 - 1, 1).unwrap_or(home);
        (a.skill, a.knife, a.axe, a.hearth) = (true, true, true, true);
        (a.hunger, a.thirst, a.energy, a.coins) = (8, 8, 95, 6);
        a.tools = vec!["Picareta".into(), "Lança".into(), "Arco".into()];
        if shared && tier(kind).is_none_or(|t| t.room < 2) {
            continue;
        }
        w.tiles[home] = kind;
        a.home = Some(home);
        a.floor = true;
        a.fire = kind <= BRICK;
        a.fire_fuel = projects::HEARTH_CAP;
        a.lodge.owner = !shared;
        a.lodge.level = level(kind);
        if kind != 6 {
            a.business.sites.push(home);
        }
    }
    w.sync_buildings();
    w.village.stage_era(era);
    w.ensure_landmarks();
    w.tick = 600;
    // Cenário parado: ninguém troca de casa sozinho durante a gravação.
    w.village.rest = usize::MAX / 2;
    if works {
        let kind = plan[0];
        let i = level(kind).checked_sub(2)? as usize;
        let before = if i == 0 { 6 } else { TIERS[i - 1].kind };
        w.tiles[lots[0]] = before;
        for a in w.people.iter_mut().filter(|a| a.home == Some(lots[0])) {
            a.lodge.level = level(before);
        }
        let a = &mut w.people[0];
        a.pos = lots[0];
        a.lodge.job = Some(Site { pos: lots[0], kind });
        w.village.order = Some(Order {
            who: 0,
            pos: lots[0],
            kind,
            since: w.tick,
            paid: true,
            progress: 0,
        });
    }
    w.sync_buildings();
    Some(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlaps(w: &Land) -> Vec<String> {
        let mut all: Vec<(usize, u8)> = (0..AREA)
            .filter(|&p| is_building(w.tiles[p]))
            .map(|p| (p, w.tiles[p]))
            .collect();
        all.extend(w.marks());
        let mut bad = vec![];
        for (i, &(p, k)) in all.iter().enumerate() {
            for &(q, l) in &all[i + 1..] {
                // Só interessa quando há moradia nova no par.
                let new = |k| (BRICK..=TOWER).contains(&k);
                if (new(k) || new(l)) && sprites_overlap(p, k, q, l) {
                    bad.push(format!("{k}@{:?} x {l}@{:?}", xy(p), xy(q)));
                }
            }
            if (BRICK..=TOWER).contains(&k) {
                let (body, front) = lot(p, k).unwrap();
                for q in body.into_iter().filter(|&q| q != p) {
                    if w.tiles[q] != 0 {
                        bad.push(format!(
                            "{k}@{:?} cobre bloco {} em {:?}",
                            xy(p),
                            w.tiles[q],
                            xy(q)
                        ));
                    }
                }
                for q in front {
                    if matches!(w.tiles[q], 1 | 3 | 23) {
                        bad.push(format!(
                            "{k}@{:?} atrás de {} em {:?}",
                            xy(p),
                            w.tiles[q],
                            xy(q)
                        ));
                    }
                }
            }
        }
        bad
    }
    fn keen(w: &mut Land, i: usize) {
        let a = &mut w.people[i];
        a.life.identity.points[5] = 5;
        a.prompt = "Quero uma casa moderna e morar num prédio.".into();
        a.coins = 20;
        a.floor = true;
        a.axe = true;
        (a.skill, a.knife) = (true, true);
        a.tools = vec!["Picareta".into(), "Lança".into(), "Arco".into()];
    }
    fn care(w: &mut Land) {
        for a in &mut w.people {
            (a.hunger, a.thirst, a.energy, a.hp) = (5, 5, 90, 100);
            (a.life.sleep, a.life.waste, a.life.hygiene) = (0, 0, 100);
            a.life.years = 999;
            a.sick = false;
        }
    }

    #[test]
    fn every_phase_opens_clean() {
        for phase in [
            "cabana", "madeira", "tijolo", "moderna", "predio", "torre", "rua",
        ] {
            let w = staged(phase).unwrap();
            assert_eq!(overlaps(&w), Vec::<String>::new(), "{phase}");
            let text = serde_json::to_string(&w).unwrap();
            let mut again: Land = serde_json::from_str(&text).unwrap();
            again.restore();
            assert_eq!(again.tiles, w.tiles, "{phase}");
            let homes = |w: &Land| w.people.iter().map(|a| a.home).collect::<Vec<_>>();
            assert_eq!(homes(&again), homes(&w), "{phase}");
        }
        assert!(staged("nada").is_none());
    }
    #[test]
    fn worker_climbs_every_tier_with_village_goods() {
        let mut w = staged("cabana").unwrap();
        w.people.truncate(6);
        w.village.stage_era(5);
        w.village.rest = 0;
        keen(&mut w, 0);
        for a in w.people.iter_mut().skip(1) {
            a.lodge.simple = true;
        }
        let mut seen = vec![];
        for _ in 0..30_000 {
            care(&mut w);
            w.step();
            let now = w.people[0].lodge.level;
            if seen.last() != Some(&now) && now > 0 {
                seen.push(now);
                eprintln!("nível {now} no tique {}", w.tick);
            }
            if now == 6 {
                break;
            }
        }
        assert_eq!(seen, [1, 2, 3, 4, 5, 6], "{}", w.civilization()["status"]);
        assert_eq!(overlaps(&w), Vec::<String>::new());
        // Quem prefere vida simples continua na cabana.
        assert!((1..6).all(|i| w.people[i].home.is_none_or(|h| w.tiles[h] == 6)));
    }
    #[test]
    fn nothing_is_built_without_materials_or_era() {
        let mut w = staged("madeira").unwrap();
        w.village.rest = 0;
        keen(&mut w, 0);
        for a in w.people.iter_mut().skip(1) {
            a.lodge.simple = true;
        }
        w.tick = 1200;
        w.lodging();
        assert!(w.village.order.is_none(), "tijolo pede a era Medieval");
        w.village.stage_era(2);
        w.village.stock.remove("Tijolo");
        w.village.rest = 0;
        w.lodging();
        let o = w.village.order.clone().unwrap();
        assert_eq!((o.kind, o.paid), (BRICK, false));
        assert_eq!(o.missing(&w.village.stock), Some("Tijolo"));
        w.village.put("Tijolo", 10);
        w.village.put("Tábua", 4);
        let before = w.village.qty("Tijolo");
        w.lodging();
        assert_eq!(w.village.qty("Tijolo"), before - 10);
        // Interrompida: tudo volta.
        w.people[0].hp = 0;
        w.lodging();
        assert_eq!(w.village.qty("Tijolo"), before);
        assert!(w.village.order.is_none());
    }
    #[test]
    fn crowded_lot_keeps_the_house() {
        let mut w = staged("tijolo").unwrap();
        w.village.stage_era(5);
        let home = w.people[0].home.unwrap();
        for p in 0..AREA {
            if w.tiles[p] == 0 {
                w.tiles[p] = 3;
            }
        }
        assert_eq!(w.find_lot(0, MODERN), None);
        w.village.rest = 0;
        keen(&mut w, 0);
        w.tick = 1200;
        w.lodging();
        assert_eq!(w.tiles[home], BRICK);
        assert!(w.village.order.is_none());
    }
    #[test]
    fn neighbors_rent_rooms_and_survive_reload() {
        let mut w = staged("torre").unwrap();
        let host = w.people[0].name.clone();
        let tower = w.people[0].home.unwrap();
        let i = w.people.len() - 1;
        for a in &mut w.people[12..] {
            a.home = None;
            a.lodge.level = 0;
            a.business.sites.clear();
        }
        w.people[i].ties.insert(host, 3);
        w.people[i].coins = 3;
        w.move_in();
        assert_eq!(w.people[i].home, Some(tower));
        assert!(w.people[i].floor && w.people[i].coins == 2);
        w.restore();
        assert_eq!(w.people[i].home, Some(tower));
        assert_eq!(w.people[0].home, Some(tower));
        w.sync_buildings();
        let b = w.buildings.iter().find(|b| b.pos == tower).unwrap();
        assert_eq!(b.owner, w.people[0].name);
        assert_eq!(b.residents.len(), 2);
    }
    #[test]
    fn player_advice_is_weighed() {
        let mut w = staged("cabana").unwrap();
        w.people[0].talk("Que tal morar num prédio?", 5);
        assert_eq!(w.people[0].lodge.wish, FLATS);
        w.people[1].prompt = "Amo a vida simples na minha cabana.".into();
        w.people[1].talk("Que tal morar num prédio?", 5);
        assert_eq!(w.people[1].lodge.wish, 0);
    }
    #[test]
    fn old_save_opens_the_same() {
        let w = staged("madeira").unwrap();
        let mut v = serde_json::to_value(&w).unwrap();
        for a in v["people"].as_array_mut().unwrap() {
            a.as_object_mut().unwrap().remove("lodge");
        }
        let village = v["village"].as_object_mut().unwrap();
        village.remove("order");
        village.remove("rest");
        let mut old: Land = serde_json::from_value(v).unwrap();
        old.restore();
        assert_eq!(old.tiles, w.tiles);
        assert!(old.people.iter().all(|a| a.lodge.job.is_none()));
    }
    /// Vale inteiro, 60 moradores ambiciosos espalhados: ninguém se sobrepõe nem fica preso.
    #[test]
    fn sixty_people_across_the_map_never_overlap() {
        let mut w = Land::new(518, false);
        w.settle_fifty();
        while w.people.len() < 60 {
            let n = w.people.len();
            w.add(&format!("Vizinho {n}"), n % 3, n % 4);
        }
        w.village.stage_era(5);
        for i in 0..60 {
            keen(&mut w, i);
            let near = w.people[i].pos;
            let claims = w.claimed();
            let q = (0..AREA)
                .filter(|&q| {
                    distance(q, near) < 30 && projects::fits(&w.tiles, &claims, q, 6, None)
                })
                .min_by_key(|&q| distance(q, near))
                .unwrap();
            w.tiles[q] = 6;
            w.people[i].home = Some(q);
        }
        w.sync_buildings();
        // O teste mede terreno, não a oficina: materiais prontos e obra sem espera.
        for round in 0..1500 {
            for t in &TIERS {
                for &(k, n) in t.needs {
                    w.village.stock.insert(k.into(), n * 2);
                }
            }
            w.village.rest = 0;
            w.tick += 60;
            w.lodging();
            for a in w.people.iter_mut().filter(|a| a.lodge.job.is_some()) {
                a.lodge.done = true;
                a.coins = 20;
            }
            w.ecology();
            w.sync_buildings();
            if round % 100 == 0 {
                assert_eq!(overlaps(&w), Vec::<String>::new(), "tique {}", w.tick);
            }
        }
        for _ in 0..300 {
            care(&mut w);
            w.step();
        }
        assert_eq!(overlaps(&w), Vec::<String>::new());
        let mut most = [0; 7];
        for a in &w.people {
            most[a.lodge.level as usize] += 1;
        }
        let mut kinds: BTreeMap<u8, usize> = BTreeMap::new();
        for b in &w.buildings {
            *kinds.entry(b.kind).or_default() += 1;
        }
        eprintln!("moradores por nível {most:?}, casas {kinds:?}");
        assert!(most[4..].iter().sum::<usize>() > 5);
        for a in w.people.iter().filter(|a| a.hp > 0) {
            assert!(
                adjacent(a.pos).any(|q| navigation::passable(w.tiles[q])),
                "{} preso",
                a.name
            );
            let steps = walk_steps(a.home.unwrap_or(a.pos), &w.tiles);
            assert!(
                (0..AREA).any(|q| w.tiles[q] == 1 && adjacent(q).any(|r| steps[r] != u16::MAX))
            );
        }
    }
}
