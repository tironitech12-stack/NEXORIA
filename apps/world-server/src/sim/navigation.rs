use super::*;
use std::cell::Cell;

thread_local! {
    static WATER: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn allow_water(open: bool) {
    WATER.set(open);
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
            if !seen[q] && passable(map[q]) {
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
            if dist[q] == u16::MAX && passable(map[q]) {
                dist[q] = dist[p] + 1;
                queue.push_back(q);
            }
        }
    }
    dist
}
