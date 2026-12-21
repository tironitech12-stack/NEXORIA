//! Aparência do habitante: gênero, roupa, acessório e desenho próprio.
//! O desenho é "RRGGBB….IIII…": de 1 a 15 cores, um ponto e 20x29 índices
//! hexadecimais, um por pixel, em que 0 é transparente.
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub const PIXELS: usize = 20 * 29;
pub const COLORS: usize = 15;
const MAX_LEN: usize = COLORS * 6 + 1 + PIXELS;
const MIN_INK: usize = 20;
pub const COOLDOWN: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub gender: u8,
    pub wear: [u8; 2],
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sprite: String,
    #[serde(skip)]
    changed: Option<Instant>,
}

impl Style {
    pub fn check(&self) -> Result<(), &'static str> {
        if self.gender > 1 || self.wear.iter().any(|&v| v > 3) {
            return Err("Aparência inválida.");
        }
        if !self.sprite.is_empty() && !valid(&self.sprite) {
            return Err("Desenho inválido.");
        }
        Ok(())
    }
    /// Troca a aparência respeitando o intervalo mínimo entre mudanças.
    pub fn replace(&mut self, new: Style) -> Result<(), &'static str> {
        new.check()?;
        if self.changed.is_some_and(|t| t.elapsed() < COOLDOWN) {
            return Err("Aguarde alguns segundos para mudar a aparência de novo.");
        }
        *self = Style {
            changed: Some(Instant::now()),
            ..new
        };
        Ok(())
    }
    /// Identifica o desenho no snapshot; 0 quando não há. Quem não o conhece pede com Sprites.
    pub fn revision(&self) -> u32 {
        if self.sprite.is_empty() {
            return 0;
        }
        let hash = self.sprite.bytes().fold(2166136261u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(16777619)
        });
        hash.max(1)
    }
}

fn valid(sprite: &str) -> bool {
    if sprite.len() > MAX_LEN {
        return false;
    }
    let Some((palette, pixels)) = sprite.split_once('.') else {
        return false;
    };
    let hex = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    let colors = palette.len() / 6;
    palette.len().is_multiple_of(6)
        && (1..=COLORS).contains(&colors)
        && pixels.len() == PIXELS
        && hex(palette)
        && hex(pixels)
        && pixels
            .chars()
            .all(|c| c.to_digit(16).is_some_and(|v| v as usize <= colors))
        && pixels.bytes().filter(|&b| b != b'0').count() >= MIN_INK
}
