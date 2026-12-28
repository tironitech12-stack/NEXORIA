use super::settle_purse;
use super::*;

pub const WALL: u8 = 14;
pub const FLOOR: u8 = 15;
pub const MOUTH: u8 = 16;
pub const ORE: u8 = 17;
pub const POOL: u8 = 18;
pub const SHROOM: u8 = 19;
pub const MOUTH_POS: usize = 15 * 64 + 12;

pub fn is_cave(tile: u8) -> bool {
    (WALL..=SHROOM).contains(&tile) || (80..=129).contains(&tile)
}

pub fn blocked(tile: u8) -> bool {
    matches!(tile, 1 | 23 | 24) || tile == WALL || tile == POOL
}

pub(super) fn nearest_bank(pos: usize, tiles: &[u8]) -> usize {
    (0..tiles.len())
        .filter(|&q| !blocked(tiles[q]) && !is_cave(tiles[q]) && !super::navigation::solid(q))
        .min_by_key(|&q| distance(pos, q))
        .unwrap_or(pos)
}

pub fn walk_cave(tile: u8) -> bool {
    matches!(tile, FLOOR | MOUTH | ORE | SHROOM | 80..=129)
}

fn put(tiles: &mut [u8], x: usize, y: usize, tile: u8) {
    if x < 64 && y < 64 {
        tiles[y * 64 + x] = tile;
    }
}

pub fn carve(tiles: &mut [u8]) {
    for y in 5..=15 {
        for x in 8..=17 {
            put(tiles, x, y, WALL);
        }
    }
    for y in 6..=14 {
        for x in 9..=16 {
            put(tiles, x, y, FLOOR);
        }
    }
    for y in 9..=10 {
        put(tiles, 12, y, WALL);
        put(tiles, 13, y, WALL);
    }
    put(tiles, 11, 6, POOL);
    put(tiles, 12, 6, POOL);
    put(tiles, 15, 6, ORE);
    put(tiles, 10, 8, ORE);
    put(tiles, 14, 8, SHROOM);
    put(tiles, 11, 11, ORE);
    put(tiles, 15, 12, SHROOM);
    put(tiles, 10, 13, ORE);
    put(tiles, 12, 15, MOUTH);
    put(tiles, 13, 15, MOUTH);
    put(tiles, 12, 16, MOUTH);
    put(tiles, 13, 16, MOUTH);
    for y in 16..=18 {
        for x in 11..=14 {
            if tiles[y * 64 + x] == 1 {
                continue;
            }
            if !is_cave(tiles[y * 64 + x]) {
                tiles[y * 64 + x] = 0;
            }
        }
    }
}

pub fn present(tiles: &[u8]) -> bool {
    tiles.iter().any(|&t| t == MOUTH || t == WALL)
}

impl Land {
    fn expand_cave(&mut self) {
        // Each gallery can be added independently without rebuilding depleted veins.
        let claims = self.holds();
        for (left, right, gate, y, pond, vein) in [(2, 8, 8, 9, 4, 6), (17, 24, 17, 11, 22, 19)] {
            if self.tiles[y * 64 + gate] != WALL {
                continue;
            }
            let occupied = |q: usize| {
                let (x, row) = (q % 64, q / 64);
                (left..=right).contains(&x) && (5..=14).contains(&row)
            };
            if claims.iter().any(|&(q, _)| occupied(q))
                || self
                    .people
                    .iter()
                    .any(|a| occupied(a.pos) || a.life.plot.is_some_and(occupied))
                || self
                    .tiles
                    .iter()
                    .enumerate()
                    .any(|(i, k)| occupied(i) && matches!(k, 1 | 6..=13))
            {
                continue;
            }
            for row in 5..=14 {
                for x in left..=right {
                    let edge = x == left || x == right || row == 5 || row == 14;
                    let corner = (x == left + 1 || x == right - 1) && (row == 6 || row == 13);
                    put(
                        &mut self.tiles,
                        x,
                        row,
                        if edge || corner { WALL } else { FLOOR },
                    );
                }
            }
            for row in y..=y + 1 {
                put(&mut self.tiles, gate, row, FLOOR);
            }
            for (x, row, k) in [
                (pond, 7, POOL),
                (pond, 8, POOL),
                (pond, 12, ORE),
                (vein, 7, ORE),
                (vein, 12, SHROOM),
                (pond, 10, WALL),
                (vein, 9, SHROOM),
            ] {
                put(&mut self.tiles, x, row, k);
            }
        }
    }

    pub fn restore(&mut self) {
        let extended = self.tiles.len() == 4096;
        if extended {
            for p in &mut self.animals {
                if *p == 4096 {
                    *p = AREA;
                }
            }
            if !present(&self.tiles) {
                carve(&mut self.tiles);
            }
            geography::extend(self);
        }
        if self.tiles.len() == STRIP {
            for p in &mut self.animals {
                if *p == STRIP {
                    *p = AREA;
                }
            }
            geography::widen(self);
        }
        if self.tiles.len() == crate::sim::OLD_AREA {
            for p in &mut self.animals {
                if *p == crate::sim::OLD_AREA {
                    *p = AREA;
                }
            }
            geography::frontiers(self);
        }
        if self.tiles.len() != crate::sim::AREA {
            return;
        }
        if !present(&self.tiles) {
            carve(&mut self.tiles);
        }
        self.expand_cave();
        geography::populate(self, extended);
        if self.animal_kinds.len() != self.animals.len() {
            self.animal_kinds = self
                .animals
                .iter()
                .enumerate()
                .map(|(i, _)| species(i, self.tick, self.seed))
                .collect();
        }
        while self.animals.len() < FAUNA {
            let i = self.animals.len();
            self.animals.push(crate::sim::AREA);
            self.animal_kinds.push(species(i, self.tick, self.seed));
        }
        for person in &mut self.people {
            settle_purse(person);
            person.energy = person.energy.max(0);
            if person.pos < AREA && matches!(self.tiles[person.pos], 1 | 23) {
                if !person.sails() {
                    person.pos = nearest_bank(person.pos, &self.tiles);
                    person.walk = None;
                }
            } else if person.pos < crate::sim::AREA && blocked(self.tiles[person.pos]) {
                person.pos = MOUTH_POS;
            }
            if person.fire && person.fire_fuel == 0 {
                person.fire_fuel = if person.business.sites.is_empty() {
                    projects::FIRE_LIGHT
                } else {
                    projects::HEARTH_LIGHT
                };
            }
            if !person.fire {
                person.fire_fuel = 0;
            }
            if person.furnace.is_none() {
                person.furnace_fuel = 0;
            }
        }
        for (i, pos) in self.animals.iter_mut().enumerate() {
            if *pos < crate::sim::AREA && (blocked(self.tiles[*pos]) || is_cave(self.tiles[*pos])) {
                *pos = crate::sim::AREA;
            }
            if i == 0 {
                self.animal_kinds[0] = 0;
            }
        }
        self.settle_builds();
        self.sync_buildings();
    }
}

// Bichos dos extremos, a partir do índice 25: 6 camelo, 7 escorpião (deserto);
// 8 urso-polar, 9 pinguim, 10 yeti (neve).
pub(crate) const YETI: u8 = 10;
/// A quantos blocos de gente o yeti já foge.
pub(crate) const WARY: usize = 12;
const FAR: [u8; 14] = [6, 6, 6, 7, 7, 7, 8, 8, 9, 9, 9, 9, 10, 10];
pub const FAUNA: usize = 25 + FAR.len();
/// Faixa de onde o bicho não sai.
pub fn home_strip(i: usize) -> Option<usize> {
    let kind = *i.checked_sub(25).and_then(|k| FAR.get(k))?;
    // Metade em cada faixa do seu lado; o yeti só no extremo.
    Some(match (kind, i % 2) {
        (10, _) => 7,
        (8 | 9, 0) => 5,
        (8 | 9, _) => 7,
        (_, 0) => 6,
        _ => 8,
    })
}

pub(crate) fn is_yeti(i: usize) -> bool {
    i.checked_sub(25).and_then(|k| FAR.get(k)) == Some(&YETI)
}

pub fn species(i: usize, t: usize, seed: u32) -> u8 {
    if let Some(&kind) = i.checked_sub(25).and_then(|k| FAR.get(k)) {
        kind
    } else if i == 0 {
        0
    } else {
        1 + ((i * 3 + t + seed as usize) % 5) as u8
    }
}

impl Person {
    pub(super) fn in_cave(&self, m: &[u8]) -> bool {
        self.pos < m.len() && is_cave(m[self.pos])
    }
    pub(super) fn seen_cave(&self) -> bool {
        self.life
            .observed
            .values()
            .any(|&t| t == MOUTH || t == FLOOR || t == ORE)
            || self.cave_seen
    }
    pub(super) fn note_cave(&mut self, t: usize, m: &[u8]) {
        if self.cave_seen || !self.in_cave(m) {
            return;
        }
        self.cave_seen = true;
        self.note(t, "Descobri uma caverna e entrei para explorar.");
    }
    fn needs_to_leave_cave(&self) -> bool {
        self.energy < 22
            || self.life.sleep > 85
            || (self.life.temperature < 362 && self.energy < 55)
    }
    pub(super) fn cave_work(&mut self, t: usize, m: &mut [u8]) -> bool {
        if !self.in_cave(m) && !self.seen_cave() {
            return false;
        }
        let p = self.pos;
        if self.in_cave(m)
            && self.needs_to_leave_cave()
            && let Some(q) = route(p, m, |q| !is_cave(m[q]))
            && q != p
        {
            self.pos = q;
            self.action = "Saindo da caverna".into();
            return true;
        }
        if self.in_cave(m)
            && self.thirst >= 50
            && let Some(q) = route(p, m, |q| adjacent(q).any(|r| m[r] == POOL))
        {
            if q == p {
                self.start("Bebendo água da caverna", 5);
            } else {
                self.pos = q;
                self.action = "Indo à água subterrânea".into();
            }
            return true;
        }
        if self.in_cave(m)
            && self.hunger >= 50
            && let Some(q) = route(p, m, |q| m[q] == SHROOM)
        {
            if q == p {
                self.start("Coletando", 4);
            } else {
                self.pos = q;
                self.action = "Buscando cogumelos".into();
            }
            return true;
        }
        if self.has("Picareta")
            && self.goods.get("Minério").copied().unwrap_or(0) < 6
            && let Some(q) = route(p, m, |q| m[q] == ORE)
        {
            if q == p {
                self.start(
                    "Extraindo minério",
                    if self.has("Picareta de metal") { 6 } else { 10 },
                );
            } else {
                self.pos = q;
                self.action = "Explorando veios da caverna".into();
            }
            return true;
        }
        if self.seen_cave()
            && (self.focus == "explorar"
                || self.focus == "caverna"
                || self.life.identity.goal == 1
                || t % 17 < 6)
            && let Some(q) = route(p, m, |q| walk_cave(m[q]) && self.visit_count(q) == 0)
        {
            if q == p {
                self.action = "Explorando a caverna".into();
            } else {
                self.pos = q;
                self.action = if is_cave(m[q]) {
                    "Entrando na caverna".into()
                } else {
                    "Indo à caverna".into()
                };
            }
            return true;
        }
        if self.in_cave(m) {
            self.explore(m, t);
            if self.action == "Explorando o vale" {
                self.action = "Explorando a caverna".into();
            }
            return true;
        }
        false
    }
    pub(super) fn follow_cave_hint(&mut self, t: usize, m: &mut [u8]) {
        if self.seen_cave() {
            if self.cave_work(t, m) {
                return;
            }
            self.explore(m, t);
            return;
        }
        let p = self.pos;
        if let Some(dest) = self.target {
            let cell = atlas::cell_id(dest);
            if atlas::cell_id(p) != cell {
                if let Some(q) = route(p, m, |r| atlas::cell_id(r) == cell && !blocked(m[r]))
                    && q != p
                {
                    self.pos = q;
                    self.action = "Indo ver a caverna".into();
                    return;
                }
            } else if self.action == "Indo ver a caverna" {
                self.note(
                    t,
                    &format!("Cheguei a {} e procuro a caverna.", atlas::cell_name(cell)),
                );
            }
        }
        let anchor = self.target.unwrap_or(p);
        if let Some(q) = route(p, m, |r| {
            distance(r, anchor) <= 14 && self.visit_count(r) == 0 && !blocked(m[r]) && m[r] != 1
        }) && q != p
        {
            self.pos = q;
            self.action = "Procurando a caverna".into();
            return;
        }
        self.explore(m, t);
        if self.action == "Explorando o vale" {
            self.action = "Procurando a caverna".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_world_has_reachable_cave() {
        let w = Land::new(518, false);
        assert_eq!(w.tiles[MOUTH_POS], MOUTH);
        assert!(w.tiles.contains(&WALL));
        assert!(w.tiles.contains(&ORE));
        assert!(w.tiles.contains(&POOL));
        let start = 32 * 64 + 22;
        assert!(route(start, &w.tiles, |q| q == MOUTH_POS).is_some());
        assert!(route(MOUTH_POS, &w.tiles, |q| w.tiles[q] == ORE).is_some());
        assert!(route(start, &w.tiles, |q| w.tiles[q] == WALL).is_none());
    }
    #[test]
    fn galleries_are_reachable_and_stay_depleted() {
        let mut w = Land::new(518, false);
        for x in [4, 22] {
            let target = 12 * 64 + x;
            assert_eq!(w.tiles[target], ORE);
            assert!(route(MOUTH_POS, &w.tiles, |q| q == target).is_some());
            w.tiles[target] = FLOOR;
            w.restore();
            assert_eq!(w.tiles[target], FLOOR);
        }
    }
    #[test]
    fn cave_ore_is_finite() {
        let mut a = Person {
            pos: 6 * 64 + 15,
            hp: 100,
            tools: vec!["Picareta".into()],
            ..Default::default()
        };
        let mut w = Land::new(518, false);
        assert_eq!(w.tiles[a.pos], ORE);
        a.start("Extraindo minério", 1);
        a.progress(1, &mut w.tiles, &mut w.animals);
        assert_eq!(a.goods["Minério"], 2);
        assert_eq!(w.tiles[6 * 64 + 15], FLOOR);
        a.start("Extraindo minério", 1);
        a.progress(2, &mut w.tiles, &mut w.animals);
        assert_eq!(a.goods["Minério"], 2);
    }
    #[test]
    fn cave_advice_makes_him_go_look() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        let start = w.people[0].pos;
        {
            let a = &mut w.people[0];
            a.skill = true;
            a.home = Some(start);
            a.knife = true;
            a.axe = true;
            a.floor = true;
            a.tools = vec!["Picareta".into(), "Lança".into(), "Arco".into()];
            a.bag = [3, 5, 4];
            a.goods.insert("Tábua".into(), 4);
            a.goods.insert("Cabo".into(), 2);
            a.hunger = 8;
            a.thirst = 8;
            a.energy = 92;
            a.cave_seen = false;
            a.talk("caverna esta perto de c3", w.tick);
            assert_eq!(a.focus, "caverna");
            assert!(a.chat[0].contains("Fiquei curioso"));
            assert!(a.chat[0].contains("c3"));
        }
        for _ in 0..24 {
            w.step();
        }
        let a = &w.people[0];
        assert_ne!(a.pos, start);
        assert!(
            a.action.contains("caverna") || a.focus == "caverna",
            "ação atual: {}",
            a.action
        );
        assert!(distance(a.pos, cell_spot_for_test()) < distance(start, cell_spot_for_test()));
    }
    fn cell_spot_for_test() -> usize {
        (2 * 8 + 4) * 64 + 2 * 8 + 4
    }
    #[test]
    fn tired_thirsty_person_leaves_cave_instead_of_looping_at_mouth() {
        let mut w = Land::new(518, false);
        w.add("Tironi", 0, 0);
        w.animals[0] = crate::sim::AREA;
        {
            let a = &mut w.people[0];
            a.pos = 14 * 64 + 13;
            a.cave_seen = true;
            a.energy = 4;
            a.thirst = 62;
            a.hunger = 62;
            a.life.sleep = 100;
            a.home = Some(32 * 64 + 22);
            a.skill = true;
            a.knife = true;
            a.axe = true;
            a.floor = true;
            a.hp = 100;
            a.bag = [1, 3, 2];
            a.goods.insert("Carne".into(), 4);
        }
        assert!(is_cave(w.tiles[w.people[0].pos]));
        let mut left = false;
        for _ in 0..16 {
            w.step();
            let a = &w.people[0];
            if a.pos < w.tiles.len() && !is_cave(w.tiles[a.pos]) {
                left = true;
                break;
            }
        }
        let a = &w.people[0];
        assert!(
            left,
            "preso na caverna em ({}, {}) fazendo {}",
            a.pos % 64,
            a.pos / 64,
            a.action
        );
        assert!(a.energy >= 0, "energia negativa: {}", a.energy);
        for _ in 0..12 {
            w.step();
            let a = &w.people[0];
            assert!(
                a.pos >= w.tiles.len() || !is_cave(w.tiles[a.pos]),
                "voltou para a caverna em ({}, {}) fazendo {}",
                a.pos % 64,
                a.pos / 64,
                a.action
            );
        }
    }
    #[test]
    fn restore_keeps_raft_and_rescues_pedestrian() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w.add("Bia", 0, 0);
        let river = (0..AREA)
            .find(|&p| w.tiles[p] == 1 && adjacent(p).any(|q| w.tiles[q] == 0))
            .unwrap();
        w.people[0].pos = river;
        w.people[1].pos = river;
        w.people[0].goods.insert("Jangada".into(), 1);
        w.restore();
        assert_eq!(w.people[0].pos, river);
        assert_eq!(distance(w.people[1].pos, river), 1);
        assert!(!blocked(w.tiles[w.people[1].pos]));
    }
    #[test]
    fn restore_adds_cave_to_old_map() {
        let mut w = Land::new(518, false);
        w.tiles.fill(0);
        w.animal_kinds.clear();
        w.restore();
        assert!(present(&w.tiles));
        assert_eq!(w.animal_kinds.len(), w.animals.len());
    }
}
