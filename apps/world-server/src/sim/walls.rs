//! Paredes assentadas: onde ninguém passa, quem ficou fechado sem saída e que áreas estão muradas.
//! Tudo é recalculado só quando alguma parede muda, e só em volta de quem tem parede.
//! As obras entram como retângulos e a busca anda 64 casas por vez: o tamanho delas não pesa.
use super::navigation::{self, Bits, span};
use super::*;
use std::collections::HashMap;
use std::sync::Arc;

/// Folga em volta das paredes na busca de saída.
const MARGIN: usize = 8;

#[derive(Clone, Default)]
pub struct Walls {
    pub(super) solid: Arc<Bits>,
    /// Casas de onde não se chega a lugar aberto sem derrubar algo.
    trapped: Arc<Bits>,
    pub(super) walled: Vec<Walled>,
    sign: u64,
    /// O que cada dono cerca, guardado para só refazer as contas de quem mudou.
    known: HashMap<u64, Owner>,
}

#[derive(Clone, Default)]
struct Owner {
    walled: Vec<Walled>,
    boxes: Vec<Area>,
}

/// Área fechada por paredes, portas e portões de um dono.
#[derive(Clone, Debug)]
pub(super) struct Walled {
    pub owner: String,
    pub rect: [usize; 4],
    pub area: usize,
    pub spots: Vec<usize>,
}

#[derive(Clone, Copy)]
struct Area {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl Area {
    fn touches(&self, o: &Area) -> bool {
        self.x0 <= o.x1 + 1 && o.x0 <= self.x1 + 1 && self.y0 <= o.y1 + 1 && o.y0 <= self.y1 + 1
    }
    fn join(&mut self, o: Area) {
        self.x0 = self.x0.min(o.x0);
        self.y0 = self.y0.min(o.y0);
        self.x1 = self.x1.max(o.x1);
        self.y1 = self.y1.max(o.y1);
    }
    fn grown(&self, n: usize) -> Area {
        Area {
            x0: self.x0.saturating_sub(n),
            y0: self.y0.saturating_sub(n),
            x1: (self.x1 + n).min(WIDTH - 1),
            y1: (self.y1 + n).min(AREA / WIDTH - 1),
        }
    }
    fn of(cell: usize) -> Area {
        let (x, y) = xy(cell);
        Area { x0: x, y0: y, x1: x, y1: y }
    }
}

/// Junta retângulos que se encostam: quatro muros soltos formam um cercado só.
fn clusters(mut list: Vec<Area>) -> Vec<Area> {
    let mut out: Vec<Area> = vec![];
    while let Some(mut a) = list.pop() {
        while let Some(k) = out.iter().position(|b| a.touches(b)) {
            a.join(out.swap_remove(k));
        }
        out.push(a);
    }
    out
}

/// As casas de uma área, uma por bit, linha a linha.
struct Grid {
    area: Area,
    cols: usize,
    words: Vec<u64>,
}

impl Grid {
    /// `word(bx, y)` diz quais casas entram; o que cair fora da área é cortado.
    fn new(area: Area, word: impl Fn(usize, usize) -> u64) -> Self {
        let first = area.x0 / 64;
        let cols = area.x1 / 64 - first + 1;
        let words = (area.y0..=area.y1)
            .flat_map(|y| (first..first + cols).map(move |bx| (bx, y)))
            .map(|(bx, y)| word(bx, y) & span(bx, area.x0, area.x1))
            .collect();
        Grid { area, cols, words }
    }

    /// Coluna do mundo e linha da palavra `k`.
    fn place(&self, k: usize) -> (usize, usize) {
        (self.area.x0 / 64 + k % self.cols, self.area.y0 + k / self.cols)
    }

    /// Casas abertas alcançadas a partir da borda da área.
    fn reached(&self) -> Vec<u64> {
        let (cols, open) = (self.cols, &self.words);
        let rows = open.len() / cols;
        let (west, east) = (1u64 << (self.area.x0 % 64), 1u64 << (self.area.x1 % 64));
        let mut seen: Vec<u64> = (0..open.len())
            .map(|k| {
                let (r, c) = (k / cols, k % cols);
                if r == 0 || r == rows - 1 {
                    return open[k];
                }
                let edge = if c == 0 { west } else { 0 } | if c == cols - 1 { east } else { 0 };
                open[k] & edge
            })
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for r in (0..rows).chain((0..rows).rev()) {
                for c in (0..cols).chain((0..cols).rev()) {
                    let k = r * cols + c;
                    let mut from = seen[k];
                    if r > 0 {
                        from |= seen[k - cols];
                    }
                    if r + 1 < rows {
                        from |= seen[k + cols];
                    }
                    if c > 0 {
                        from |= seen[k - 1] >> 63;
                    }
                    if c + 1 < cols {
                        from |= seen[k + 1] << 63;
                    }
                    let now = spread(from, open[k]);
                    changed |= now != seen[k];
                    seen[k] = now;
                }
            }
        }
        seen
    }
}

/// Espalha `from` pelas vizinhas da mesma palavra, sem atravessar o que está fechado.
fn spread(from: u64, open: u64) -> u64 {
    let (mut east, mut west) = (from & open, from & open);
    let (mut over_east, mut over_west) = (open, open);
    for step in [1, 2, 4, 8, 16, 32] {
        east |= over_east & (east << step);
        over_east &= over_east << step;
        west |= over_west & (west >> step);
        over_west &= over_west >> step;
    }
    east | west
}

/// Posições dos bits ligados, da menor para a maior.
fn ones(mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (bits != 0).then(|| {
            let k = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            k
        })
    })
}

/// O que ficou fechado dentro da área, se algo ficou.
fn enclosed(owner: &str, c: Area, closed: impl Fn(usize, usize) -> u64) -> Option<Walled> {
    let mut grid = Grid::new(c, |bx, y| !closed(bx, y));
    let seen = grid.reached();
    for (word, seen) in grid.words.iter_mut().zip(seen) {
        *word &= !seen;
    }
    let total: usize = grid.words.iter().map(|w| w.count_ones() as usize).sum();
    // Encostado na borda do mundo não há lado de fora: isso não é cercado.
    if total == 0 {
        return None;
    }
    let n = (total / 16).clamp(1, 32);
    let mut spots = Vec::with_capacity(n);
    let mut before = 0;
    let mut r: Option<Area> = None;
    for (k, &word) in grid.words.iter().enumerate() {
        if word == 0 {
            continue;
        }
        let (bx, y) = grid.place(k);
        let ends = Area {
            x0: bx * 64 + word.trailing_zeros() as usize,
            x1: bx * 64 + 63 - word.leading_zeros() as usize,
            y0: y,
            y1: y,
        };
        match &mut r {
            Some(r) => r.join(ends),
            None => r = Some(ends),
        }
        let here = word.count_ones() as usize;
        while spots.len() < n && spots.len() * total / n < before + here {
            let bit = ones(word).nth(spots.len() * total / n - before).unwrap_or(0);
            spots.push(index(bx * 64 + bit, y));
        }
        before += here;
    }
    let r = r?;
    Some(Walled {
        owner: owner.into(),
        rect: [r.x0, r.y0, r.x1 - r.x0 + 1, r.y1 - r.y0 + 1],
        area: total,
        spots,
    })
}

fn designs(a: &Person) -> impl Iterator<Item = (usize, &creations::Design)> {
    a.business
        .creations
        .iter()
        .map(|c| (c.pos, &c.design))
        .chain(a.business.idea.iter().filter_map(|d| Some((d.origin?, d))))
        .filter(|(_, d)| !d.pieces.is_empty())
}

fn mix(s: u64, v: usize) -> u64 {
    s.wrapping_mul(1_099_511_628_211).wrapping_add(v as u64 + 1)
}

/// Marca do que as obras de uma pessoa fecham; `None` sem nenhuma parede de pé.
/// Assentar chão, teto ou portão não muda nada aqui.
fn key(i: usize, a: &Person) -> Option<u64> {
    let mut s = a.name.bytes().fold(mix(0, i), |s, b| mix(s, b.into()));
    let mut walls = false;
    for (at, d) in designs(a) {
        let built = building::wall_count(d);
        walls |= built > 0;
        for v in [at, built as usize, d.pieces.len(), d.holes.len()] {
            s = mix(s, v);
        }
        for p in &d.pieces {
            for v in [p.x, p.y, p.w, p.h] {
                s = mix(s, v.into());
            }
            s = p.kind.bytes().fold(s, |s, b| mix(s, b.into()));
        }
    }
    walls.then_some(s)
}

/// Paredes e passagens de uma pessoa, já sem os vãos derrubados.
fn paint(a: &Person, walls: &mut Bits, doors: &mut Bits) {
    walls.clear();
    doors.clear();
    for (at, d) in designs(a) {
        building::wall_rects(at, d).for_each(|r| walls.fill(r));
        building::door_rects(at, d).for_each(|r| doors.fill(r));
    }
    // Vão derrubado abre também o que outra obra minha pôs na mesma casa.
    for (at, d) in designs(a) {
        for q in building::holes(at, d) {
            walls.set(q, false);
            doors.set(q, false);
        }
    }
}

fn survey(a: &Person, walls: &Bits, doors: &Bits) -> Owner {
    let boxes: Vec<Area> = designs(a)
        .filter_map(|(at, d)| {
            building::wall_rects(at, d)
                .map(|[x, y, w, h]| Area { x0: x, y0: y, x1: x + w - 1, y1: y + h - 1 })
                .reduce(|mut a, b| {
                    a.join(b);
                    a
                })
        })
        .collect();
    let walled = clusters(boxes.clone())
        .into_iter()
        .filter_map(|c| {
            enclosed(&a.name, c.grown(1), |bx, y| walls.word(bx, y) | doors.word(bx, y))
        })
        .collect();
    Owner { walled, boxes }
}

impl Walls {
    pub(super) fn trapped(&self, p: usize) -> bool {
        self.trapped.has(p)
    }

    pub(super) fn refresh(&mut self, people: &[Person], tiles: &[u8]) {
        let owners: Vec<(usize, u64)> = people
            .iter()
            .enumerate()
            .filter_map(|(i, a)| Some((i, key(i, a)?)))
            .collect();
        let sign = owners.iter().fold(0, |s, &(_, k)| mix(s, k as usize));
        if sign == self.sign {
            return;
        }
        self.sign = sign;
        let mut solid = Bits::default();
        let (mut walls, mut doors) = (Bits::default(), Bits::default());
        let mut known = HashMap::with_capacity(owners.len());
        let (mut walled, mut boxes) = (vec![], vec![]);
        for (i, key) in owners {
            let a = &people[i];
            paint(a, &mut walls, &mut doors);
            solid.merge(&walls, &doors);
            let owner = self.known.remove(&key).unwrap_or_else(|| survey(a, &walls, &doors));
            walled.extend(owner.walled.iter().cloned());
            boxes.extend_from_slice(&owner.boxes);
            known.insert(key, owner);
        }
        let mut trapped = Bits::default();
        for c in clusters(boxes) {
            let grid = Grid::new(c.grown(MARGIN), |bx, y| {
                let row = index(bx * 64, y);
                let ground = tiles.get(row..row + 64).map_or(0, |row| {
                    row.iter()
                        .enumerate()
                        .fold(0u64, |w, (k, &t)| w | u64::from(navigation::walkable(t)) << k)
                });
                ground & !solid.word(bx, y)
            });
            for (k, seen) in grid.reached().into_iter().enumerate() {
                let (bx, y) = grid.place(k);
                trapped.add(bx, y, span(bx, grid.area.x0, grid.area.x1) & !seen);
            }
        }
        self.solid = Arc::new(solid);
        self.trapped = Arc::new(trapped);
        self.walled = walled;
        self.known = known;
    }

    /// Há parede entre as duas casas pelos dois caminhos retos em L?
    pub(super) fn between(&self, a: usize, b: usize) -> bool {
        let ((x, y), (u, v)) = (xy(a), xy(b));
        let blocked = |across_first: bool| {
            let (mut p, mut q) = (x, y);
            while (p, q) != (u, v) {
                if p != u && (across_first || q == v) {
                    p = if u > p { p + 1 } else { p - 1 };
                } else {
                    q = if v > q { q + 1 } else { q - 1 };
                }
                if self.solid.has(index(p, q)) {
                    return true;
                }
            }
            false
        };
        blocked(true) && blocked(false)
    }

    /// Quem está em `at` se abriga num cercado dos seus contra quem está em `from`, lá fora?
    pub(super) fn shelters(&self, side: &std::collections::BTreeSet<String>, at: usize, from: usize) -> bool {
        let inside = |r: [usize; 4], p: usize| {
            let (x, y) = xy(p);
            (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y)
        };
        self.walled
            .iter()
            .any(|a| side.contains(&a.owner) && inside(a.rect, at) && !inside(a.rect, from))
    }

    /// Primeiro passo de quem está fechado rumo ao lugar aberto, mesmo que seja uma parede.
    fn way_out(&self, from: usize, tiles: &[u8]) -> Option<usize> {
        let mut first = std::collections::HashMap::from([(from, from)]);
        let mut queue = VecDeque::from([from]);
        while let Some(p) = queue.pop_front() {
            if p != from && !self.solid.has(p) && !self.trapped.has(p) {
                return first.get(&p).copied();
            }
            for q in navigation::adjacent(p) {
                if !first.contains_key(&q) && navigation::walkable(tiles[q]) {
                    let step = if p == from { q } else { first[&p] };
                    first.insert(q, step);
                    queue.push_back(q);
                }
            }
        }
        None
    }
}

impl Land {
    /// Áreas muradas para o mapa de domínio; `province` diz quando já contam numa província.
    pub(crate) fn walled_view(&self) -> Vec<serde_json::Value> {
        self.walls
            .walled
            .iter()
            .map(|a| {
                let province = self.plots.civic.provinces.iter().find(|(_, p)| p.members.contains(&a.owner));
                serde_json::json!({"owner":a.owner,"rect":a.rect,"area":a.area,"spots":a.spots,"province":province.map(|p| p.0)})
            })
            .collect()
    }

    pub(super) fn refresh_walls(&mut self) {
        self.walls.refresh(&self.people, &self.tiles);
    }

    /// Ninguém fica preso: quem não tem saída derruba uma casa de parede e passa.
    pub(super) fn break_out(&mut self, i: usize) -> bool {
        let pos = self.people[i].pos;
        if !self.walls.trapped(pos) {
            return false;
        }
        let Some(q) = self.walls.way_out(pos, &self.tiles) else {
            return false;
        };
        let a = &mut self.people[i];
        a.walk = None;
        a.wait = 0;
        a.duration = 0;
        if !self.walls.solid.has(q) {
            a.pos = q;
            a.action = "Procurando a saída".into();
            return true;
        }
        a.action = "Derrubando parede para sair".into();
        let t = self.tick;
        a.note(t, "Fiquei sem saída e derrubei um pedaço de parede.");
        // O material continua contado na obra: o dono o recebe ao desmontar.
        for p in &mut self.people {
            building::open_hole(p, q);
        }
        self.refresh_walls();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: usize, y: usize) -> usize {
        index(x, y)
    }
    fn land() -> Land {
        let mut w = Land::new(7, false);
        w.tiles.fill(0);
        w.animals.clear();
        w.add("Ana", 0, 0);
        w.people[0].player = true;
        w.people[0].pos = at(100, 100);
        w
    }
    /// Obra pronta de uma planta desenhada, sem passar pela coleta de material.
    fn raise(w: &mut Land, owner: usize, origin: usize, plan: Vec<building::Piece>) {
        let a = &mut w.people[owner];
        assert!(a.propose_creation("muro 9x9", ""));
        let mut d = a.business.idea.take().unwrap();
        d.built = building::cells(&plan);
        d.pieces = plan;
        d.origin = Some(origin);
        a.business
            .creations
            .push(creations::Creation::new(origin, a.name.clone(), d, 0, None));
    }
    fn ring(door: &str) -> Vec<building::Piece> {
        let mut v = serde_json::json!([
            {"tipo":"parede","x":0,"y":0,"l":9,"a":1},
            {"tipo":"parede","x":0,"y":8,"l":9,"a":1},
            {"tipo":"parede","x":0,"y":1,"l":1,"a":7},
            {"tipo":"parede","x":8,"y":1,"l":1,"a":7}
        ]);
        if !door.is_empty() {
            v.as_array_mut()
                .unwrap()
                .push(serde_json::json!({"tipo":door,"x":3,"y":8,"l":3,"a":1}));
        }
        building::drawn(&v)
    }
    fn reaches(w: &Land, from: usize, to: usize) -> bool {
        let _g = navigation::walled(&w.walls);
        navigation::route(from, &w.tiles, |q| q == to).is_some()
    }

    /// A busca casa por casa, como referência para a de 64 em 64.
    fn naive(a: Area, open: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![];
        for y in a.y0..=a.y1 {
            for x in a.x0..=a.x1 {
                if (x == a.x0 || y == a.y0 || x == a.x1 || y == a.y1) && open(x, y) {
                    seen.insert((y, x));
                    stack.push((x, y));
                }
            }
        }
        while let Some((x, y)) = stack.pop() {
            for (u, v) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if (a.x0..=a.x1).contains(&u) && (a.y0..=a.y1).contains(&v) && open(u, v) && seen.insert((v, u)) {
                    stack.push((u, v));
                }
            }
        }
        seen.into_iter().collect()
    }

    #[test]
    fn the_fast_search_matches_the_cell_by_cell_one() {
        let mut seed = 1u64;
        for round in 0..200 {
            let mut random = || {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                (seed >> 33) as usize
            };
            let (x0, y0) = (random() % 440, random() % 600);
            let a = Area { x0, y0, x1: x0 + random() % 130, y1: y0 + random() % 30 };
            let mut closed = Bits::default();
            for y in a.y0..=a.y1 {
                for x in a.x0..=a.x1 {
                    if random() % 100 < 20 + round % 30 {
                        closed.set(index(x, y), true);
                    }
                }
            }
            let grid = Grid::new(a, |bx, y| !closed.word(bx, y));
            let mut got = vec![];
            for (k, word) in grid.reached().into_iter().enumerate() {
                let (bx, y) = grid.place(k);
                got.extend(ones(word).map(|bit| (y, bx * 64 + bit)));
            }
            got.sort_unstable();
            assert_eq!(got, naive(a, |x, y| !closed.has(index(x, y))), "rodada {round}");
        }
    }

    /// Obra gigante já adiantada de cada um dos construtores.
    fn giants(kind: &str) -> Land {
        let mut w = land();
        for k in 1..36u8 {
            w.add(&format!("Z{}{}", char::from(b'a' + k / 26), char::from(b'a' + k % 26)), 0, 0);
        }
        for a in &mut w.people {
            a.axe = true;
            a.home = Some(at(1, 1));
            a.pos = at(1, 1);
            a.creation_request("construa uma parede 6x1").unwrap();
            let d = a.business.idea.as_mut().unwrap();
            d.pieces = building::drawn(&serde_json::json!([{"tipo":kind,"x":0,"y":0,"l":576,"a":640}]));
            d.built = 576 * 10;
            d.origin = Some(at(0, 0));
        }
        w
    }

    /// Uma rodada de obra: cada construtor assenta um lote e as paredes são revistas.
    fn turn(w: &mut Land, t: usize) -> usize {
        let m = vec![0u8; AREA];
        let mut worst = 0;
        for i in 0..w.people.len() {
            let before = w.people[i].business.idea.as_ref().unwrap().built;
            worst = worst.max(crate::heap::allocated(|| {
                let a = &mut w.people[i];
                a.goods.insert("Tábua".into(), 1000);
                assert!(a.creation_work(t, &m));
                a.lay_pieces(t);
                w.refresh_walls();
            }));
            assert!(w.people[i].business.idea.as_ref().unwrap().built > before);
        }
        worst
    }

    #[test]
    fn giant_works_cost_each_tick_only_their_batch() {
        for (kind, budget) in [("portao", 64 * 1024), ("parede", 1024 * 1024)] {
            // Partida salva e reaberta: só as plantas vão para o disco.
            let saved = serde_json::to_string(&giants(kind)).unwrap();
            let mut w: Land = serde_json::from_str(&saved).unwrap();
            w.restore();
            w.refresh_walls();
            let start = std::time::Instant::now();
            let worst = turn(&mut w, 1).max(turn(&mut w, 2));
            let each = start.elapsed() / 72;
            // Casa por casa, um só lote passava de alguns megabytes.
            assert!(worst < budget, "{kind}: {worst} bytes num lote");
            assert!(each < std::time::Duration::from_millis(250), "{kind}: {each:?} por lote");
        }
    }

    #[test]
    fn walls_block_and_doors_and_gates_let_through() {
        for (door, open) in [("", false), ("porta", true), ("portão", true)] {
            let mut w = land();
            raise(&mut w, 0, at(20, 20), ring(door));
            w.refresh_walls();
            assert_eq!(reaches(&w, at(10, 24), at(24, 24)), open, "{door}");
            assert!(reaches(&w, at(10, 24), at(40, 24)), "dá a volta por fora");
        }
    }

    #[test]
    fn the_player_walks_through_the_gate_and_not_through_the_wall() {
        let mut w = land();
        raise(&mut w, 0, at(20, 20), ring("portao"));
        w.people[0].pos = at(24, 16);
        w.walk_to(0, at(24, 24)).unwrap();
        let mut path = vec![];
        for _ in 0..60 {
            w.step();
            path.push(xy(w.people[0].pos));
            if w.people[0].pos == at(24, 24) {
                break;
            }
        }
        assert_eq!(w.people[0].pos, at(24, 24));
        assert!(path.iter().any(|&(x, y)| y == 28 && (23..26).contains(&x)), "{path:?}");
    }

    #[test]
    fn nobody_stays_trapped_and_only_one_cell_falls() {
        let mut w = land();
        raise(&mut w, 0, at(20, 20), ring(""));
        w.add("Bia", 0, 0);
        w.people[1].player = true;
        w.people[1].pos = at(24, 24);
        w.refresh_walls();
        assert!(w.walls.trapped(at(24, 24)));
        for _ in 0..12 {
            w.step();
        }
        assert!(!w.walls.trapped(w.people[1].pos));
        assert_eq!(w.people[0].business.creations[0].design.holes.len(), 1);
        assert!(reaches(&w, at(10, 24), at(24, 24)));
    }

    #[test]
    fn a_wall_is_never_laid_on_someone() {
        let mut w = land();
        let a = &mut w.people[0];
        a.axe = true;
        a.home = Some(a.pos);
        a.creation_request("construa uma parede 6x1").unwrap();
        a.business.idea.as_mut().unwrap().origin = Some(at(100, 102));
        a.goods.insert("Tábua".into(), 100);
        a.bodies = vec![at(102, 102)];
        a.lay_pieces(1);
        assert_eq!(a.business.idea.as_ref().unwrap().built, 0);
        assert_eq!(a.boards(), 100);
        // Quem constrói sai de cima antes.
        a.bodies.clear();
        a.pos = at(101, 102);
        let m = vec![0u8; AREA];
        assert!(a.creation_work(1, &m));
        assert_ne!(a.pos, at(101, 102));
        a.lay_pieces(2);
        assert_eq!(a.business.creations.len(), 1);
    }

    #[test]
    fn the_plan_is_born_where_the_owner_is_or_asked() {
        let mut w = land();
        let a = &mut w.people[0];
        a.axe = true;
        a.home = Some(at(30, 30));
        a.pos = at(300, 300);
        a.goods.insert("Tábua".into(), 100);
        let m = vec![0u8; AREA];
        a.creation_request("construa uma parede 6x1").unwrap();
        assert!(a.creation_work(0, &m));
        let origin = a.business.idea.as_ref().unwrap().origin.unwrap();
        assert!(distance(origin, at(300, 300)) <= 4);
        a.business.idea = None;
        a.creation_request("construa uma parede 7x1 perto de casa").unwrap();
        assert_eq!(a.business.idea.as_ref().unwrap().anchor, a.home);
        a.business.idea = None;
        a.creation_request("construa uma parede 8x1 no setor b3").unwrap();
        let anchor = a.business.idea.as_ref().unwrap().anchor.unwrap();
        assert_eq!(anchor, atlas::cell_spot(atlas::parse_cell("b3").unwrap()));
    }

    #[test]
    fn walled_land_belongs_to_the_owner() {
        let mut w = land();
        raise(&mut w, 0, at(20, 20), ring("portao"));
        w.refresh_walls();
        assert_eq!(w.walls.walled.len(), 1);
        assert_eq!(w.walls.walled[0].area, 49);
        assert_eq!(w.walls.walled[0].rect, [21, 21, 7, 7]);
        let view = w.walled_view();
        assert_eq!(view[0]["owner"], "Ana");
        assert!(view[0]["spots"].as_array().is_some_and(|s| !s.is_empty()));
        // Um muro solto não cerca nada.
        let mut w = land();
        raise(&mut w, 0, at(20, 20), building::plan("muro de 30 metros"));
        w.refresh_walls();
        assert!(w.walls.walled.is_empty());
    }

    #[test]
    fn the_models_can_be_asked_for_by_name() {
        for ask in [
            "construa um portão",
            "construa um reino",
            "construa um castelo 20x16",
            "construa um muro com portão 20x15",
        ] {
            let mut w = land();
            let a = &mut w.people[0];
            a.creation_request(ask).unwrap();
            let d = a.business.idea.as_ref().unwrap_or_else(|| panic!("{ask}"));
            assert!(d.pieces.iter().any(|p| p.kind == "portao"), "{ask}");
        }
    }

    #[test]
    fn the_ready_models_open_a_gate() {
        let castle = building::plan("castelo 20x16");
        assert!(castle.iter().any(|p| p.kind == "portao" && p.w == 3));
        assert!(building::plan("reino").iter().any(|p| p.kind == "portao"));
        assert!(building::plan("portão").iter().all(|p| p.kind == "portao"));
        assert!(!building::plan("portão").is_empty());
        assert!(building::plan("castelo").is_empty());
    }
}
