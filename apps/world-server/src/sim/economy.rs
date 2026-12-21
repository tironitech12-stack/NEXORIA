use super::*;
pub(super) fn trade(a: &mut Person, b: &mut Person, t: usize) {
    if a.bag[0] > 0
        && b.bag[0] == 0
        && b.bag[1] > 0
        && a.bag[1] == 0
        && (b.hunger > a.hunger || (b.bag[1] > 1 && a.hunger < 45))
    {
        a.bag[0] -= 1;
        b.bag[0] += 1;
        b.bag[1] -= 1;
        a.bag[1] += 1;
        a.note(t, &format!("Dei fruta a {} por madeira.", b.name));
        b.note(t, &format!("Troquei madeira por fruta com {}.", a.name));
        *a.ties.entry(b.name.clone()).or_default() += 1;
        *b.ties.entry(a.name.clone()).or_default() += 1;
    }
}
