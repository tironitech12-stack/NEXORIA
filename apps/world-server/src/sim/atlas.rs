use super::*;

pub const COLS: usize = 8;
pub const ROWS: usize = 80;
pub const CELLS: usize = COLS * ROWS * 9;
pub const SPAN: usize = 8;

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Cell {
    #[serde(skip_serializing_if = "empty")]
    pub visits: u16,
    #[serde(skip_serializing_if = "empty")]
    pub seen: bool,
    #[serde(skip_serializing_if = "empty")]
    pub fruit: u8,
    #[serde(skip_serializing_if = "empty")]
    pub wood: u8,
    #[serde(skip_serializing_if = "empty")]
    pub stone: u8,
    #[serde(skip_serializing_if = "empty")]
    pub fiber: u8,
    #[serde(skip_serializing_if = "empty")]
    pub water: u8,
    #[serde(skip_serializing_if = "empty")]
    pub homes: u8,
    #[serde(skip_serializing_if = "empty")]
    pub cave: u8,
    #[serde(skip_serializing_if = "empty")]
    pub last: usize,
}

fn empty<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

pub fn cell_id(p: usize) -> usize {
    let x = (p % 64) / SPAN;
    let y = (p / 64) / SPAN;
    y * COLS + x
}

pub fn cell_name(id: usize) -> String {
    let col = (b'a' + (id % COLS) as u8) as char;
    format!(
        "{}{col}{}",
        ["", "l", "ll", "oo", "o", "n", "s", "nn", "ss"][id / (COLS * ROWS)],
        id / COLS % ROWS + 1
    )
}

pub fn pos_name(p: usize) -> String {
    cell_name(cell_id(p))
}

pub fn cell_spot(id: usize) -> usize {
    let col = id % COLS;
    let row = id / COLS;
    (row * SPAN + SPAN / 2) * 64 + col * SPAN + SPAN / 2
}

pub fn parse_cell(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    for i in 0..bytes.len().saturating_sub(1) {
        let col = bytes[i];
        let row = bytes[i + 1..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .fold(0usize, |v, b| {
                v.saturating_mul(10).saturating_add((b - b'0') as usize)
            });
        if (b'a'..=b'h').contains(&col) && (1..=ROWS).contains(&row) {
            let strip = match &bytes[..i] {
                [.., b'l', b'l'] => 2,
                [.., b'o', b'o'] => 3,
                [.., b'o'] => 4,
                [.., b'n', b'n'] => 7,
                [.., b's', b's'] => 8,
                [.., b'n'] => 5,
                [.., b's'] => 6,
                [.., b'l'] => 1,
                _ => 0,
            };
            return Some(strip * COLS * ROWS + (row - 1) * COLS + (col - b'a') as usize);
        }
    }
    None
}

pub fn summary(cell: &Cell) -> String {
    let mut parts = vec![];
    if cell.wood > 0 {
        parts.push(format!("{} árvores", cell.wood));
    }
    if cell.stone > 0 {
        parts.push(format!("{} pedras", cell.stone));
    }
    if cell.fruit > 0 {
        parts.push(format!("{} frutas", cell.fruit));
    }
    if cell.fiber > 0 {
        parts.push(format!("{} fibras", cell.fiber));
    }
    if cell.water > 0 {
        parts.push("rio".into());
    }
    if cell.homes > 0 {
        parts.push("abrigo".into());
    }
    if cell.cave > 0 {
        parts.push("caverna".into());
    }
    if parts.is_empty() {
        "clareira".into()
    } else {
        parts.join(", ")
    }
}

impl Person {
    pub(super) fn ensure_atlas(&mut self) {
        if self.atlas.len() != CELLS {
            self.atlas.resize(CELLS, Cell::default());
        }
    }
    pub(super) fn survey(&mut self, t: usize, m: &[u8]) {
        self.ensure_atlas();
        let mut counts = vec![Cell::default(); CELLS];
        let mut known_cells = [false; CELLS];
        for &p in self.life.observed.keys().filter(|&&p| p < crate::sim::AREA) {
            known_cells[cell_id(p)] = true;
        }
        known_cells[cell_id(self.pos)] = true;
        for id in 0..CELLS {
            if !known_cells[id] && !self.atlas[id].seen {
                continue;
            }
            let corner = cell_spot(id) - 4 * 64 - 4;
            for offset in 0..64 {
                let p = corner + offset / 8 * 64 + offset % 8;
                let Some(&tile) = m.get(p) else { continue };
                match tile {
                    1 => counts[id].water = counts[id].water.saturating_add(1),
                    2 | 8 => counts[id].fruit = counts[id].fruit.saturating_add(1),
                    3 => counts[id].wood = counts[id].wood.saturating_add(1),
                    4 => counts[id].stone = counts[id].stone.saturating_add(1),
                    5 => counts[id].fiber = counts[id].fiber.saturating_add(1),
                    6 | 9..=13 | 26..=29 => counts[id].homes = counts[id].homes.saturating_add(1),
                    16 => counts[id].cave = counts[id].cave.saturating_add(1),
                    _ => {}
                }
            }
        }
        for (&p, &tile) in &self.life.observed {
            if p >= crate::sim::AREA {
                continue;
            }
            let id = cell_id(p);
            known_cells[id] = true;
            let cell = &mut counts[id];
            match tile {
                2 | 8 => cell.fruit = cell.fruit.max(1),
                3 => cell.wood = cell.wood.max(1),
                4 => cell.stone = cell.stone.max(1),
                5 => cell.fiber = cell.fiber.max(1),
                _ => {}
            }
        }
        let here = cell_id(self.pos);
        for (id, seen) in counts.into_iter().enumerate() {
            let known = known_cells[id] || id == here;
            if !known && !self.atlas[id].seen {
                continue;
            }
            let cell = &mut self.atlas[id];
            cell.fruit = seen.fruit;
            cell.wood = seen.wood;
            cell.stone = seen.stone;
            cell.fiber = seen.fiber;
            cell.water = seen.water;
            cell.homes = seen.homes;
            cell.cave = seen.cave;
            if known {
                cell.seen = true;
                cell.last = t;
            }
        }
    }
    pub(super) fn mark_cell(&mut self, t: usize) {
        self.ensure_atlas();
        let id = cell_id(self.pos);
        if self.cell_at == Some(id) {
            self.atlas[id].last = t;
            return;
        }
        let first = self.atlas[id].visits == 0;
        self.atlas[id].visits = self.atlas[id].visits.saturating_add(1);
        self.atlas[id].seen = true;
        self.atlas[id].last = t;
        self.cell_at = Some(id);
        if first {
            let name = cell_name(id);
            let detail = summary(&self.atlas[id]);
            self.note(t, &format!("Registrei a célula {name} · {detail}."));
        }
    }
    pub(super) fn cell_visits(&self, p: usize) -> u16 {
        self.atlas.get(cell_id(p)).map(|c| c.visits).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_follow_columns_and_rows() {
        assert_eq!(cell_name(cell_id(0)), "a1");
        assert_eq!(pos_name(2 * SPAN), "c1");
        assert_eq!(pos_name(SPAN * 64 + 2 * SPAN), "c2");
        assert_eq!(pos_name(2 * SPAN * 64 + 3 * SPAN), "d3");
    }
    #[test]
    fn first_visit_registers_cell() {
        let mut a = Person {
            pos: 2 * SPAN,
            hp: 100,
            ..Default::default()
        };
        let mut m = [0; crate::sim::AREA];
        m[2 * SPAN] = 3;
        a.survey(4, &m);
        a.mark_cell(4);
        assert!(a.atlas[cell_id(a.pos)].seen);
        assert_eq!(a.atlas[cell_id(a.pos)].visits, 1);
        assert!(a.log.iter().any(|s| s.contains("Registrei a célula c1")));
        a.mark_cell(5);
        assert_eq!(
            a.log
                .iter()
                .filter(|s| s.contains("Registrei a célula c1"))
                .count(),
            1
        );
    }
}
