use super::*;

pub const WALL: u8 = 14;
pub const FLOOR: u8 = 15;
pub const MOUTH: u8 = 16;
pub const ORE: u8 = 17;
pub const POOL: u8 = 18;
pub const SHROOM: u8 = 19;
pub const MOUTH_POS: usize = 15 * 64 + 12;

pub fn is_cave(tile: u8) -> bool {
    (WALL..=SHROOM).contains(&tile)
}

pub fn blocked(tile: u8) -> bool {
    tile == 1 || tile == WALL || tile == POOL
}

pub fn walk_cave(tile: u8) -> bool {
    matches!(tile, FLOOR | MOUTH | ORE | SHROOM)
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
    pub fn restore(&mut self) {
        if self.tiles.len() != 4096 {
            return;
        }
        if !present(&self.tiles) {
            carve(&mut self.tiles);
        }
        if self.animal_kinds.len() != self.animals.len() {
            self.animal_kinds = self
                .animals
                .iter()
                .enumerate()
                .map(|(i, _)| species(i, self.tick, self.seed))
                .collect();
        }
        while self.animals.len() < 25 {
            let i = self.animals.len();
            self.animals.push(4096);
            self.animal_kinds.push(species(i, self.tick, self.seed));
        }
        for person in &mut self.people {
            if person.pos < 4096 && blocked(self.tiles[person.pos]) {
                person.pos = MOUTH_POS;
            }
        }
        for (i, pos) in self.animals.iter_mut().enumerate() {
            if *pos < 4096 && (blocked(self.tiles[*pos]) || is_cave(self.tiles[*pos])) {
                *pos = 4096;
            }
            if i == 0 {
                self.animal_kinds[0] = 0;
            }
        }
    }
}

pub fn species(i: usize, t: usize, seed: u32) -> u8 {
    if i == 0 {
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
    pub(super) fn cave_work(&mut self, t: usize, m: &mut [u8]) -> bool {
        if !self.in_cave(m) && !self.seen_cave() {
            return false;
        }
        let p = self.pos;
        if self.in_cave(m)
            && self.energy < 22
            && let Some(q) = route(p, m, |q| m[q] == MOUTH || !is_cave(m[q]))
            && q != p
        {
            self.pos = q;
            self.action = "Saindo da caverna".into();
            return true;
        }
        if self.thirst >= 50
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
        if self.hunger >= 50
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
            && (self.focus == "explorar" || self.life.identity.goal == 1 || t % 17 < 6)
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
    fn restore_adds_cave_to_old_map() {
        let mut w = Land::new(518, false);
        w.tiles.fill(0);
        w.animal_kinds.clear();
        w.restore();
        assert!(present(&w.tiles));
        assert_eq!(w.animal_kinds.len(), w.animals.len());
    }
}
