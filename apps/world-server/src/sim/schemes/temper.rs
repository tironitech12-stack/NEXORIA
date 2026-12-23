//! Temperamento: o que inclina cada pessoa, lido da identidade, dos traços e do prompt.
use super::*;

/// Inclinações 0..=100. 50 é gente comum; o prompt do jogador pode levar aos extremos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Temper {
    pub greed: u8,
    pub violence: u8,
    pub cunning: u8,
    pub honor: u8,
    pub courage: u8,
}
impl Temper {
    pub(crate) fn of(a: &Person) -> Self {
        let p = a.life.identity.points;
        let at = |base: i32| base.clamp(0, 100) as u8;
        let plot = if a.life.intrigue { 30 } else { 0 };
        Self {
            greed: at(10 + p[5] as i32 * 14 + plot + if a.life.identity.value == 2 { 20 } else { 0 }),
            violence: at(p[9] as i32 * 16 - p[7] as i32 * 6),
            cunning: at(p[3] as i32 * 12 + plot),
            honor: at(30 + p[7] as i32 * 12 - plot + if a.life.identity.value == 3 { 20 } else { 0 }),
            courage: at(15 + p[6] as i32 * 15),
        }
    }
}
