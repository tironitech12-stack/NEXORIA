use super::*;

// 23 sea, 24 ridge, 25 beach. Deposit ids match the client legend.
const ORES: [&str; 17] = [
    "Argila",
    "Areia",
    "Calcário",
    "Carvão",
    "Ferro",
    "Bauxita",
    "Cobre",
    "Sal",
    "Enxofre",
    "Petróleo",
    "Quartzo",
    "Estanho",
    "Zinco",
    "Prata",
    "Ouro",
    "Diamante",
    "Níquel",
];

pub(super) fn extend(w: &mut Land) {
    let mut seed = w.seed;
    let mut roll = |limit: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed as u64 * limit as u64) >> 32) as usize
    };
    let m = &mut w.tiles;
    for y in 64..640 {
        let v = y as f64;
        let center =
            35. + 6. * (v / 6.).sin() + 2. * (v / 3.7).cos() + 5. * ((v - 64.) / 26.).sin();
        let width = 2.6 + 0.006 * (v - 64.) + 0.12 * (v - 530.).max(0.);
        for x in 0..64 {
            let u = x as f64;
            let shore = 574. + 7. * (u / 8.).sin() + 2. * (u / 3.).cos() - v;
            let bank = (u - center).abs() - width;
            let ridge = (u - 10. - 4. * (v / 10.).sin()).abs() < 5. + 3. * (v / 4.).cos()
                && (v / 15.).sin() > 0.05
                || u > 57. + 4. * (v / 9.).cos() && (v / 21.).cos() > 0.;
            let r = roll(1000);
            m.push(if shore < 0. {
                23
            } else if bank < 0. {
                1
            } else if shore < 4. {
                match r {
                    0..=79 => 37,
                    80..=229 => 31,
                    _ => 25,
                }
            } else if ridge {
                24
            } else if bank < 2. {
                match r {
                    0..=75 => 30,
                    76..=140 => 31,
                    141..=245 => 5,
                    _ => 0,
                }
            } else if r < 45 {
                2
            } else if r < 83 {
                4
            } else if r < 125 {
                5
            } else if r < 145 {
                if v > 360. && r < 128 {
                    39
                } else {
                    [32, 33, 34, 35, 36, 40][roll(6)]
                }
            } else if r < (285. + 125. * (u / 5.).sin() + 100. * (v / 7.).cos()) as usize {
                3
            } else {
                0
            });
        }
    }
    for n in 0..15 {
        let cy = 82 + n * 31 + roll(8);
        let cx = 9 + roll(5);
        let radius = 4 + roll(3);
        for y in cy - radius..=cy + radius {
            for x in cx - radius..=cx + radius {
                let d = x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2);
                if d > radius * radius {
                    continue;
                }
                m[y * 64 + x] = if d > (radius - 1).pow(2) {
                    14
                } else {
                    match roll(100) {
                        0..=6 => 17,
                        7..=10 => 19,
                        11..=12 => 18,
                        13..=20 => 34,
                        21..=25 => 33,
                        26..=29 => 36,
                        30..=32 => 38,
                        33..=34 => 42,
                        35 => 41,
                        36 => 46,
                        37 => 43,
                        _ => 15,
                    }
                };
            }
        }
        let p = cy * 64 + cx;
        m[p - 1] = if n == 8 {
            45
        } else if n % 5 == 0 {
            44
        } else {
            38
        };
        for y in cy - radius..=cy + radius {
            for x in cx - radius..=cx + radius {
                if x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2) > radius * radius {
                    continue;
                }
                let k = &mut m[y * 64 + x];
                if (30..=46).contains(k) {
                    *k += 50;
                }
            }
        }
        for j in 0..radius {
            m[p + j * 64] = 15;
        }
        m[p + radius * 64] = 16;
        for j in radius + 1..=radius + 5 {
            m[p + j * 64] = 0;
        }
    }
}

impl Person {
    pub(super) fn collect_geology(&mut self, t: usize, m: &mut [u8]) {
        let underground = m[self.pos] >= 80;
        let k = m[self.pos] % 50;
        let Some(&name) = ORES.get(k.wrapping_sub(30) as usize) else {
            return;
        };
        if !matches!(k, 30 | 31 | 37) && !self.has("Picareta") && !self.has("Picareta de metal") {
            return;
        }

        m[self.pos] = if underground { 15 } else { 0 };
        *self.goods.entry(name.into()).or_default() += 1;
        self.note(t, &format!("Coletei {name}."));
    }

    pub(super) fn refine(&mut self, t: usize) {
        if !self.furnace.is_some_and(|p| distance(p, self.pos) <= 1) {
            return;
        }
        if self.furnace_fuel == 0 {
            for fuel in ["Carvão", "Petróleo"] {
                if let Some(n) = self.goods.get_mut(fuel).filter(|n| **n > 0) {
                    *n -= 1;
                    self.furnace_fuel = projects::FURNACE_LIGHT;
                    self.note(t, &format!("Aqueci a fornalha com {fuel}."));
                    break;
                }
            }
        }
        if self.furnace_fuel == 0 {
            return;
        }
        for (raw, product) in [
            ("Ferro", "Metal"),
            ("Cobre", "Metal"),
            ("Bauxita", "Metal"),
            ("Estanho", "Metal"),
            ("Níquel", "Metal"),
            ("Zinco", "Metal"),
            ("Prata", "Metal"),
            ("Ouro", "Metal"),
            ("Areia", "Vidro"),
            ("Quartzo", "Vidro"),
            ("Argila", "Tijolo"),
            ("Calcário", "Cal"),
            ("Enxofre", "Fertilizante"),
        ] {
            if let Some(n) = self.goods.get_mut(raw).filter(|v| **v > 0) {
                *n -= 1;
                *self.goods.entry(product.into()).or_default() += 1;
                self.furnace_fuel -= 1;
                self.note(t, &format!("Processei {raw} em {product}."));
                break;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expansion_survives_reload() {
        let mut w = Land::new(519, false);
        w.tiles.truncate(4096);
        w.tiles[2002] = 6;
        w.animals[0] = 4096;
        let old = w.tiles.clone();
        w.restore();
        assert_eq!(&w.tiles[..4096], old);
        assert_eq!(w.animals[0], AREA);
        assert_eq!(w.tiles.len(), 40960);
        assert_eq!(atlas::parse_cell("h80"), Some(639));
        assert!(cave::blocked(w.tiles[AREA - 1]));
        let count = |k| w.tiles.iter().filter(|&&t| t == k).count();
        assert_eq!(count(95), 1);
        assert_eq!(count(94), 3);
        assert!(count(84) > count(94));
        let p = w.tiles.iter().position(|&k| k == 95).unwrap();
        let mut a = Person {
            pos: p,
            ..Default::default()
        };
        a.collect_geology(0, &mut w.tiles);
        assert_eq!(w.tiles[p], 95);
        a.tools.push("Picareta".into());
        a.collect_geology(1, &mut w.tiles);
        assert_eq!(a.goods["Diamante"], 1);
        w.restore();
        assert_eq!(w.tiles[p], 15);
    }
}
