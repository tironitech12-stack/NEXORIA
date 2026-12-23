//! Conflito direto: roubar, ameaçar, brigar, matar, vingar, denunciar, proteger, reconciliar.
use super::*;

pub(super) fn chances(_w: &Land, _i: usize, _temper: &Temper) -> Vec<Chance> {
    vec![]
}
/// Executa `s` com `i` ao lado de `j`. Devolve false se o ato não é deste módulo.
pub(super) fn act(_w: &mut Land, _i: usize, _j: usize, _s: &Scheme) -> bool {
    false
}
pub(super) fn upkeep(_w: &mut Land) {}
