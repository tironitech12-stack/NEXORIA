//! Conversa do jogador: conselho vira sugestão (`Tip`), que pesa na decisão sem mandar nela.
use super::*;

/// Peso final de uma possibilidade depois dos conselhos recentes do jogador.
pub(super) fn sway(_w: &Land, _i: usize, c: &Chance, _temper: &Temper) -> u8 {
    c.weight
}
/// Versão do acontecimento para quem não sabe o autor.
pub(super) fn veiled(e: &Event) -> String {
    format!("Algo aconteceu com {}. Ninguém sabe quem foi.", e.target)
}
