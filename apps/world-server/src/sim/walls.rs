//! Paredes assentadas: onde ninguém passa, quem ficou fechado sem saída e que áreas estão muradas.
//! Tudo é recalculado só quando alguma parede muda, e só em volta de quem tem parede.
use super::navigation::{self, Bits};
use super::*;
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

/// Casas da área alcançadas a partir da borda, andando só onde `open` deixa.
fn reached(a: Area, open: impl Fn(usize) -> bool) -> Vec<bool> {
    let (w, h) = (a.x1 - a.x0 + 1, a.y1 - a.y0 + 1);
    let mut seen = vec![false; w * h];
    let mut stack = vec![];
    for y in 0..h {
        for x in 0..w {
            if (x == 0 || y == 0 || x == w - 1 || y == h - 1) && open(index(a.x0 + x, a.y0 + y)) {
                seen[y * w + x] = true;
                stack.push((x, y));
            }
        }
    }
    while let Some((x, y)) = stack.pop() {
        for (u, v) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
            if u < w && v < h && !seen[v * w + u] && open(index(a.x0 + u, a.y0 + v)) {
                seen[v * w + u] = true;
                stack.push((u, v));
            }
        }
    }
    seen
}

fn designs(a: &Person) -> impl Iterator<Item = (usize, &creations::Design)> {
    a.business
        .creations
        .iter()
        .map(|c| (c.pos, &c.design))
        .chain(a.business.idea.iter().filter_map(|d| Some((d.origin?, d))))
        .filter(|(_, d)| !d.pieces.is_empty())
}

fn signature(people: &[Person]) -> u64 {
    let mut s = 0u64;
    for (i, a) in people.iter().enumerate() {
        for (at, d) in designs(a) {
            for v in [i, at, d.built as usize, d.pieces.len(), d.holes.len()] {
                s = s.wrapping_mul(1_099_511_628_211).wrapping_add(v as u64 + 1);
            }
        }
    }
    s
}

impl Walls {
    pub(super) fn trapped(&self, p: usize) -> bool {
        self.trapped.has(p)
    }

    pub(super) fn refresh(&mut self, people: &[Person], tiles: &[u8]) {
        let sign = signature(people);
        if sign == self.sign {
            return;
        }
        self.sign = sign;
        let mut solid = Bits::default();
        let mut boxes = vec![];
        let mut walled = vec![];
        for a in people {
            let (mut walls, mut doors) = (Bits::default(), Bits::default());
            let mut cells = vec![];
            let mut gates = vec![];
            let mut own = vec![];
            for (at, d) in designs(a) {
                let (built, open) = building::shape(at, d);
                let mut area: Option<Area> = None;
                for &q in &built {
                    match &mut area {
                        Some(a) => a.join(Area::of(q)),
                        None => area = Some(Area::of(q)),
                    }
                }
                own.extend(area);
                cells.extend(built);
                gates.extend(open);
            }
            if cells.is_empty() {
                continue;
            }
            for &q in &gates {
                doors.set(q, true);
            }
            for &q in &cells {
                walls.set(q, true);
            }
            // Vão derrubado abre também o que outra obra minha pôs na mesma casa.
            for (at, d) in designs(a) {
                for q in building::holes(at, d) {
                    walls.set(q, false);
                    doors.set(q, false);
                }
            }
            for &q in &cells {
                if walls.has(q) && !doors.has(q) {
                    solid.set(q, true);
                }
            }
            for c in clusters(own) {
                let c = c.grown(1);
                let closed = |q: usize| walls.has(q) || doors.has(q);
                let seen = reached(c, |q| !closed(q));
                let w = c.x1 - c.x0 + 1;
                let inside: Vec<usize> = seen
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| !**s)
                    .map(|(k, _)| index(c.x0 + k % w, c.y0 + k / w))
                    .filter(|&q| !closed(q))
                    .collect();
                // Encostado na borda do mundo não há lado de fora: isso não é cercado.
                if inside.is_empty() {
                    continue;
                }
                let mut r = Area::of(inside[0]);
                for &q in &inside {
                    r.join(Area::of(q));
                }
                let n = (inside.len() / 16).clamp(1, 32);
                walled.push(Walled {
                    owner: a.name.clone(),
                    rect: [r.x0, r.y0, r.x1 - r.x0 + 1, r.y1 - r.y0 + 1],
                    area: inside.len(),
                    spots: (0..n).map(|k| inside[k * inside.len() / n]).collect(),
                });
            }
            for (at, d) in designs(a) {
                let (built, _) = building::shape(at, d);
                if let Some(&first) = built.first() {
                    let mut area = Area::of(first);
                    for q in built {
                        area.join(Area::of(q));
                    }
                    boxes.push(area);
                }
            }
        }
        let mut trapped = Bits::default();
        for c in clusters(boxes) {
            let c = c.grown(MARGIN);
            let open = |q: usize| !solid.has(q) && tiles.get(q).is_some_and(|&t| navigation::walkable(t));
            let seen = reached(c, open);
            let w = c.x1 - c.x0 + 1;
            for (k, s) in seen.iter().enumerate() {
                if !s {
                    trapped.set(index(c.x0 + k % w, c.y0 + k / w), true);
                }
            }
        }
        self.solid = Arc::new(solid);
        self.trapped = Arc::new(trapped);
        self.walled = walled;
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
