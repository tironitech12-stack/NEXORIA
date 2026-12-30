use super::*;
use std::cell::{Cell, RefCell};
use std::sync::Arc;

thread_local! {
    static WATER: Cell<bool> = const { Cell::new(false) };
    static SOLID: RefCell<Arc<Bits>> = RefCell::default();
}

/// Colunas de 64 casas que formam a largura do mundo.
const BLOCKS: usize = crate::sim::WIDTH / 64;

/// As casas da coluna `bx` entre `x0` e `x1`, inclusive.
pub(super) fn span(bx: usize, x0: usize, x1: usize) -> u64 {
    let (lo, hi) = (x0.max(bx * 64), x1.min(bx * 64 + 63));
    if lo > hi {
        return 0;
    }
    (u64::MAX >> (63 - (hi - lo))) << (lo % 64)
}

/// Uma casa por bit; vazio enquanto não há parede no mundo.
/// Cada palavra guarda 64 casas seguidas de uma linha, então áreas se pintam de 64 em 64.
#[derive(Default, Clone)]
pub(super) struct Bits(Vec<u64>);

impl Bits {
    pub(super) fn set(&mut self, p: usize, on: bool) {
        self.grow();
        if on {
            self.0[p / 64] |= 1 << (p % 64);
        } else {
            self.0[p / 64] &= !(1 << (p % 64));
        }
    }
    /// Palavra da coluna `bx` na linha `y`.
    pub(super) fn word(&self, bx: usize, y: usize) -> u64 {
        self.0.get(index(bx * 64, y) / 64).copied().unwrap_or(0)
    }
    pub(super) fn add(&mut self, bx: usize, y: usize, bits: u64) {
        if bits == 0 {
            return;
        }
        self.grow();
        self.0[index(bx * 64, y) / 64] |= bits;
    }
    /// Liga um retângulo `[x, y, largura, altura]` dentro do mundo.
    pub(super) fn fill(&mut self, [x, y, w, h]: [usize; 4]) {
        for bx in x / 64..=((x + w - 1) / 64).min(BLOCKS - 1) {
            let bits = span(bx, x, x + w - 1);
            for row in y..y + h {
                self.add(bx, row, bits);
            }
        }
    }
    /// Soma as casas de `on` que não estão em `off`.
    pub(super) fn merge(&mut self, on: &Bits, off: &Bits) {
        if on.0.is_empty() {
            return;
        }
        self.grow();
        for (k, (to, &from)) in self.0.iter_mut().zip(&on.0).enumerate() {
            *to |= from & !off.0.get(k).copied().unwrap_or(0);
        }
    }
    pub(super) fn clear(&mut self) {
        self.0.fill(0);
    }
    fn grow(&mut self) {
        if self.0.is_empty() {
            self.0 = vec![0; crate::sim::AREA.div_ceil(64)];
        }
    }
    pub(super) fn has(&self, p: usize) -> bool {
        self.0.get(p / 64).is_some_and(|w| w & (1 << (p % 64)) != 0)
    }
}

pub(super) struct WallGuard(Arc<Bits>);

impl Drop for WallGuard {
    fn drop(&mut self) {
        SOLID.set(std::mem::take(&mut self.0));
    }
}

/// Enquanto o guarda vive, os caminhos respeitam estas paredes.
pub(super) fn walled(walls: &super::walls::Walls) -> WallGuard {
    WallGuard(SOLID.replace(walls.solid.clone()))
}

/// Há parede assentada nesta casa.
pub(super) fn solid(p: usize) -> bool {
    SOLID.with_borrow(|s| s.has(p))
}

pub(super) fn allow_water(open: bool) {
    WATER.set(open);
}

/// Chão que se pisa a pé, sem contar barco nem parede.
pub(super) fn walkable(tile: u8) -> bool {
    tile == 22 || !super::cave::blocked(tile)
}

pub(super) fn passable(tile: u8) -> bool {
    tile == 22 || (matches!(tile, 1 | 23) && WATER.get()) || !super::cave::blocked(tile)
}

pub(super) struct SailGuard;

impl Drop for SailGuard {
    fn drop(&mut self) {
        allow_water(false);
    }
}

pub(super) fn sailing(open: bool) -> SailGuard {
    allow_water(open);
    SailGuard
}

pub(super) fn adjacent(p: usize) -> impl Iterator<Item = usize> {
    let (x, y) = xy(p);
    [
        (x, y.wrapping_sub(1)),
        (x, y + 1),
        (x.wrapping_sub(1), y),
        (x + 1, y),
    ]
    .into_iter()
    .filter(|&(x, y)| x < WIDTH && y < 640)
    .map(|(x, y)| index(x, y))
}
pub(super) fn distance(a: usize, b: usize) -> usize {
    let (x, y) = xy(a);
    let (u, v) = xy(b);
    x.abs_diff(u) + y.abs_diff(v)
}
pub(super) fn route(start: usize, map: &[u8], goal: impl Fn(usize) -> bool) -> Option<usize> {
    route_destination(start, map, goal).map(|(step, _)| step)
}
pub(super) fn route_destination(
    start: usize,
    map: &[u8],
    goal: impl Fn(usize) -> bool,
) -> Option<(usize, usize)> {
    let mut queue = VecDeque::from([(start, start)]);
    let mut seen = vec![false; crate::sim::AREA];
    seen[start] = true;
    while let Some((p, step)) = queue.pop_front() {
        if goal(p) {
            return Some((step, p));
        }
        for q in adjacent(p) {
            if !seen[q] && passable(map[q]) && !solid(q) {
                seen[q] = true;
                queue.push_back((q, if p == start { q } else { step }));
            }
        }
    }
    None
}
pub(super) fn walk_steps(start: usize, map: &[u8]) -> Vec<u16> {
    let mut dist = vec![u16::MAX; crate::sim::AREA];
    let mut queue = VecDeque::from([start]);
    dist[start] = 0;
    while let Some(p) = queue.pop_front() {
        for q in adjacent(p) {
            if dist[q] == u16::MAX && passable(map[q]) && !solid(q) {
                dist[q] = dist[p] + 1;
                queue.push_back(q);
            }
        }
    }
    dist
}
