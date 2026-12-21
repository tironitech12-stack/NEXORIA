use super::*;
pub(super) fn adjacent(p: usize) -> impl Iterator<Item = usize> {
    [p.wrapping_sub(64), p + 64, p.wrapping_sub(1), p + 1]
        .into_iter()
        .filter(move |&q| q < 4096 && (p % 64).abs_diff(q % 64) <= 1)
}
pub(super) fn distance(a: usize, b: usize) -> usize {
    (a % 64).abs_diff(b % 64) + (a / 64).abs_diff(b / 64)
}
pub(super) fn route(start: usize, map: &[u8], goal: impl Fn(usize) -> bool) -> Option<usize> {
    let mut queue = VecDeque::from([(start, start)]);
    let mut seen = [false; 4096];
    seen[start] = true;
    while let Some((p, step)) = queue.pop_front() {
        if goal(p) {
            return Some(step);
        }
        for q in adjacent(p) {
            if !seen[q] && !super::cave::blocked(map[q]) {
                seen[q] = true;
                queue.push_back((q, if p == start { q } else { step }));
            }
        }
    }
    None
}
pub(super) fn walk_steps(start: usize, map: &[u8]) -> Vec<u16> {
    let mut dist = vec![u16::MAX; 4096];
    let mut queue = VecDeque::from([start]);
    dist[start] = 0;
    while let Some(p) = queue.pop_front() {
        for q in adjacent(p) {
            if dist[q] == u16::MAX && !super::cave::blocked(map[q]) {
                dist[q] = dist[p] + 1;
                queue.push_back(q);
            }
        }
    }
    dist
}
