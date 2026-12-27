use super::*;

// 23 sea, 24 ridge, 25 beach. Deposit ids match the client legend.
pub(super) const ORES: [&str; 50] = [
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
    "Magnetita",
    "Malaquita",
    "Calcantita",
    "Scheelita",
    "Galena",
    "Cobalto",
    "Mica",
    "Fosfato",
    "Cinábrio",
    "Grafite",
    "Guano",
    "Conchas",
    "Uva",
    "Colmeia",
    "Seringueira",
    "Algodão",
    "Cânhamo",
    "Bambu",
    "Cedro",
    "Carvalho",
    "Balsa",
    "Trigo",
    "Painço",
    "Cana",
    "Beterraba",
    "Soja",
    "Casulo",
    "Girassol",
    "Gás natural",
    "Manganês",
    "Sal-gema",
    "Feldspato",
    "Nascente mineral",
];

/// Os extremos: neve a oeste e deserto a leste, cada um com uma serra na entrada.
pub(super) fn frontiers(w: &mut Land) {
    let mut seed = w.seed ^ 0xF20A;
    for (strip, snow) in [(5, true), (6, false), (7, true), (8, false)] {
        for p in strip * STRIP..(strip + 1) * STRIP {
            let (x, y) = ((p % 64) as f64, (p % STRIP / 64) as f64);
            // Quantas colunas faz desde o fim do vale antigo.
            let (col, _) = xy(p);
            let depth = if snow { 127usize.saturating_sub(col) } else { col.saturating_sub(448) } as f64;
            // A serra serpenteia e se abre em passagens a cada noventa linhas.
            let crest = 40. + 9. * (y / 37.).sin() + 4. * (y / 11.).cos();
            let pass = (y + if snow { 0. } else { 45. }) % 90. < 12.;
            let range = !pass && (depth - crest).abs() < 6. + 3. * (y / 17.).sin();
            let shore = 574. + 7. * (x / 8.).sin() + 2. * (x / 3.).cos() - y;
            let hills = (x / 11. + (y / 17.).cos()).sin() + (y / 13.).cos();
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let r = seed >> 22; // 0..1024
            // Lago gelado ou oásis a cada oitenta linhas.
            let pool = (x - 30. - 12. * (y / 80.).floor().sin()).hypot((y % 80. - 40.) * 1.4);
            w.tiles.push(if shore < 0. {
                23
            } else if shore < 4. {
                25
            } else if pool < 6. {
                1
            } else if range || !pass && hills > 1.55 && depth > 16. {
                24
            } else if snow {
                match r {
                    0..=89 => 3,
                    90..=109 => 4,
                    110..=129 => 5,
                    130..=137 => 2,
                    _ => 0,
                }
            } else if pool < 10. {
                match r {
                    0..=299 => 3,
                    300..=429 => 5,
                    430..=479 => 2,
                    _ => 0,
                }
            } else {
                match r {
                    0..=17 => 2,
                    18..=39 => 4,
                    40..=59 => 5,
                    60..=65 => 3,
                    _ => 0,
                }
            });
        }
    }
}

pub(super) fn widen(w: &mut Land) {
    let mut seed = w.seed ^ 0x59AF;
    for p in STRIP..crate::sim::OLD_AREA {
        let (x, y) = xy(p);
        let u = x as f64 - 256.;
        let v = y as f64;
        let inland = (-u).max(u - 63.);
        let shore = 574.
            + 7. * (u / 8.).sin()
            + 2. * (u / 3.).cos()
            + (inland / 50.).min(1.) * 19. * (u / 19.).sin()
            - v;
        let hills = (u / 13. + (v / 18.).cos()).sin() + (v / 11.).cos();
        let woods = (u / 7. + v / 31.).sin() + (v / 9. - u / 18.).cos();
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = seed >> 22;
        w.tiles.push(if shore < 0. {
            23
        } else if shore < 4. {
            match r {
                0..=65 => 37,
                66..=165 => 31,
                _ => 25,
            }
        } else if hills > 1.68 && inland > 3. {
            24
        } else if hills < -1.79 && inland > 5. {
            1
        } else if r < 38 {
            2
        } else if r < 76 {
            4
        } else if r < 112 {
            5
        } else if r < 133 {
            [32, 33, 34, 35, 36, 40][(r % 6) as usize]
        } else if (r as f64) < 291. + woods * 134. {
            3
        } else {
            0
        });
    }
}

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

// Distance along passable gallery floors, including bends and obstacles.
fn levels(m: &[u8]) -> BTreeMap<usize, u8> {
    let mut q = VecDeque::new();
    let mut levels = BTreeMap::new();
    for (p, &k) in m.iter().enumerate() {
        if k == cave::MOUTH {
            q.push_back((p, 0usize));
        }
    }
    while let Some((p, d)) = q.pop_front() {
        if levels.contains_key(&p) {
            continue;
        }
        levels.insert(
            p,
            match d {
                0..=2 => 1,
                3..=5 => 2,
                _ => 3,
            },
        );
        for n in adjacent(p) {
            if cave::walk_cave(m[n]) {
                q.push_back((n, d + 1));
            }
        }
    }
    levels
}

pub(super) fn populate(w: &mut Land, extended: bool) {
    w.depth = levels(&w.tiles);
    if w.ecology >= 1 && !extended {
        return;
    }
    let mut seed = w.seed ^ 0xB11E;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed as u64 * n as u64) >> 32) as usize
    };
    let old = w.tiles.clone();
    let mut protected = std::collections::BTreeSet::new();
    for a in &w.people {
        protected.extend(
            [Some(a.pos), a.home, a.furnace, a.life.plot, a.business.plot]
                .into_iter()
                .flatten(),
        );
        protected.extend(a.business.creations.iter().map(|c| c.pos));
    }
    protected.extend(w.holds().iter().map(|x| x.0));
    let mut deep = Vec::new();
    for (p, &k) in old.iter().enumerate() {
        if protected.contains(&p) || (extended && p < 4096 && (w.ecology > 0 || w.tick > 0)) {
            continue;
        }
        if p >= STRIP {
            break;
        }
        let y = p / 64;
        let near = |v| adjacent(p).any(|q| old[q] == v);
        let r = roll(1000);
        let mut pick = |a: &[u8]| a[roll(a.len())];
        let v = match k {
            15 | 80..=129 => {
                let Some(&level) = w.depth.get(&p) else {
                    continue;
                };
                // Keep mined floors empty in established saves. Seed new discoveries only once.
                if p >= 4096 && level == 3 && (k != 15 || w.tick == 0 || extended) {
                    deep.push(p);
                }
                if k == 15 && ((w.tick > 0 && !extended) || r >= 170) {
                    continue;
                }
                let raw = match level {
                    1 => pick(&[32, 32, 57, 57, 57, 54, 77, 40]),
                    2 => pick(&[33, 33, 34, 34, 48, 36, 53, 51, 42, 47, 40, 78, 76, 41, 49]),
                    _ if (y / 31) % 4 == 2 => pick(&[38, 38, 38, 55, 40, 48, 34, 56, 79]),
                    _ => pick(&[
                        34, 34, 40, 40, 36, 46, 52, 56, 43, 41, 47, 53, 76, 78, 50, 51,
                    ]),
                };
                raw + 50
            }
            25 if r < 180 => 58,
            37 if r < 380 => 58,
            32..=36 | 39 | 40 if y >= 64 => {
                if y > 360 && p % 64 > 40 {
                    pick(&[32, 33, 54, 39, 75, 32, 33, 32])
                } else if near(24) {
                    pick(&[40, 47, 48, 53, 34, 78])
                } else if y > 290 {
                    pick(&[35, 35, 32, 30, 40, 34])
                } else {
                    pick(&[32, 33, 34, 40, 78, 32])
                }
            }
            0 if near(1) && r < 170 => pick(&[30, 31, 47, 63, 64, 70]),
            0 if near(24) && r < 160 => {
                if (y / 31) % 4 == 2 {
                    pick(&[79, 38, 38, 40])
                } else {
                    pick(&[47, 48, 53, 78])
                }
            }
            0 if near(3) && r < 86 => {
                if y > 290 {
                    pick(&[61, 61, 64, 67, 70, 60, 73])
                } else {
                    pick(&[59, 60, 65, 66, 66, 73])
                }
            }
            0 if r < 42 => {
                if y > 260 {
                    pick(&[62, 69, 70, 72, 74])
                } else {
                    pick(&[59, 63, 68, 69, 71, 74])
                }
            }
            _ => continue,
        };
        w.tiles[p] = v;
    }
    // Scarce inclusions are sampled without replacement in accessible deep galleries.
    let mut gems = old
        .iter()
        .enumerate()
        .filter(|(p, k)| **k == 95 && !protected.contains(p))
        .count();
    let mut gold = old
        .iter()
        .enumerate()
        .filter(|(p, k)| **k == 94 && !protected.contains(p))
        .count();
    for k in [95, 94, 94, 94, 100, 105, 102, 99, 96, 91, 93] {
        if !extended && w.tick > 0 && matches!(k, 94 | 95) {
            let left = if k == 95 { &mut gems } else { &mut gold };
            if *left == 0 {
                continue;
            }
            *left -= 1;
        }
        if deep.is_empty() {
            break;
        }
        let p = deep.swap_remove(roll(deep.len()));
        w.tiles[p] = k;
    }
    // Keep small worlds playable when a whole vein type missed its random rolls.
    // Restrict replacement to a common deposit in the same geological band.
    for (id, level) in [
        (77, 1),
        (57, 1),
        (51, 2),
        (42, 2),
        (49, 2),
        (76, 2),
        (41, 2),
        (46, 3),
        (52, 3),
        (56, 3),
    ] {
        if w.tiles.contains(&id) || w.tiles.contains(&(id + 50)) {
            continue;
        }
        let sites: Vec<_> = w
            .depth
            .iter()
            .filter_map(|(&p, &z)| {
                (p >= 4096
                    && z == level
                    && !protected.contains(&p)
                    && (matches!(w.tiles[p], 82 | 83 | 84 | 86 | 90 | 98)
                        || (w.tiles[p] == 15 && (extended || w.tick == 0))))
                    .then_some(p)
            })
            .collect();
        if !sites.is_empty() {
            w.tiles[sites[roll(sites.len())]] = id + 50;
        }
    }
    w.ecology = 1;
}

fn harvest(k: u8, pick: bool) -> Option<u8> {
    if !(30..=129).contains(&k) {
        return None;
    }
    let id = if k >= 80 { k - 50 } else { k };
    if id == 79 || (!pick && !matches!(id, 30 | 31 | 37 | 47 | 57..=74)) {
        return None;
    }
    Some(id)
}
impl Person {
    fn can_mine(&self) -> bool {
        self.has("Picareta") || self.has("Picareta de metal")
    }
    pub(super) fn sample_site(&self, m: &[u8]) -> Option<usize> {
        if self.thirst >= 45 || self.hunger >= 45 || self.energy < 30 || self.life.sleep > 80 {
            return None;
        }
        let pick = self.can_mine();
        let mut sites = self
            .life
            .observed
            .iter()
            .filter_map(|(&p, &k)| {
                if cave::is_cave(k) != self.in_cave(m)
                    || distance(p, self.pos) > 10
                    || m.get(p) != Some(&k)
                    || harvest(k, pick).is_none()
                {
                    return None;
                }
                Some(p)
            })
            .collect::<Vec<_>>();
        sites.sort_by_key(|&p| distance(self.pos, p));
        sites
            .into_iter()
            .take(3)
            .find(|&p| route(self.pos, m, |q| q == p).is_some())
    }
    pub(super) fn collect_geology(&mut self, t: usize, m: &mut [u8]) {
        let k = m[self.pos];
        if let Some(id) = harvest(k, self.can_mine()) {
            let name = ORES[(id - 30) as usize];
            m[self.pos] = if k >= 80 {
                15
            } else if id == 58 {
                25
            } else {
                0
            };
            self.life.observed.remove(&self.pos);
            let mut add = |key: &str, n| *self.goods.entry(key.into()).or_default() += n;
            match id {
                60 => {
                    add("Mel", 1);
                    add("Cera", 1);
                }
                61 => add("Látex", 2),
                _ => add(
                    name,
                    if matches!(id, 43..=45 | 50 | 55) {
                        1
                    } else {
                        2
                    },
                ),
            }
            self.note(
                t,
                &format!("Amostra de {name} · setor {}.", atlas::pos_name(self.pos)),
            );
        }
        if t.is_multiple_of(8) {
            for (water, name) in [(1, "Água"), (23, "Água do mar")] {
                if adjacent(self.pos).any(|q| m[q] == water) {
                    let n = self.goods.entry(name.into()).or_default();
                    if *n < 3 {
                        *n += 1;
                    }
                }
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
        assert_eq!(w.tiles.len(), AREA);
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

#[cfg(test)]
#[test]
fn depth_and_resource_distribution() {
    for seed in [0, 518, 519, 999, u32::MAX] {
        let mut w = Land::new(seed, false);
        for (p, &k) in w.tiles.iter().enumerate() {
            match k {
                94 | 95 | 100 | 105 => assert_eq!(w.depth.get(&p), Some(&3)),
                107 => assert_eq!(w.depth.get(&p), Some(&1)),
                39 | 75 => assert!(p / 64 > 360 && p % 64 > 40),
                58 => assert!(p / 64 > 550),
                _ => {}
            }
        }
        assert_eq!(w.tiles.iter().filter(|&&k| k == 95).count(), 1);
        assert_eq!(w.tiles.iter().filter(|&&k| k == 94).count(), 3);
        for id in 30u8..=79 {
            assert!(
                w.tiles.iter().any(|&k| k == id || k == id + 50),
                "seed {seed} missing {}",
                ORES[(id - 30) as usize]
            );
        }
        let original = w.tiles.clone();
        w.restore();
        assert_eq!(w.tiles, original);
    }
}

#[cfg(test)]
#[test]
fn lateral_restore_and_crossings() {
    let mut w = Land::new(518, false);
    w.tiles.truncate(STRIP);
    w.tiles[2012] = 6;
    let old = w.tiles.clone();
    w.animals[0] = STRIP;
    w.restore();
    assert_eq!(&w.tiles[..STRIP], old);
    assert_eq!(w.animals[0], AREA);
    for x in [63, 127, 191, 255] {
        let a = index(x, 32);
        let b = index(x + 1, 32);
        assert_eq!(distance(a, b), 1);
        assert!(adjacent(a).any(|q| q == b));
        assert!(adjacent(b).any(|q| q == a));
        assert_eq!(
            atlas::parse_cell(&atlas::pos_name(a)),
            Some(atlas::cell_id(a))
        );
    }
    for p in 0..AREA {
        let (x, y) = xy(p);
        assert_eq!(index(x, y), p);
    }
    let tiles = w.tiles.clone();
    w.restore();
    assert_eq!(tiles, w.tiles);
}

#[cfg(test)]
#[test]
fn old_saves_gain_snow_and_desert() {
    let mut w = Land::new(518, false);
    let old = 5 * STRIP;
    w.tiles.truncate(old);
    w.animals[1] = old;
    let kept = w.tiles.clone();
    w.restore();
    assert_eq!(&w.tiles[..STRIP], &kept[..STRIP]);
    assert_eq!(w.tiles.len(), AREA);
    assert_eq!(w.animals[1], AREA);
    assert_eq!(xy(7 * STRIP).0, 0);
    assert_eq!(xy(8 * STRIP).0, 512);
    assert!(adjacent(7 * STRIP + 63).any(|q| xy(q).0 == 64));
    // A serra tem passagens: de cada margem do rio se chega à ponta daquele lado.
    let mut seen = vec![false; AREA];
    let mut queue = vec![index(288, 300), index(352, 300)];
    let (mut west, mut east) = (false, false);
    while let Some(p) = queue.pop() {
        if std::mem::replace(&mut seen[p], true) {
            continue;
        }
        west |= xy(p).0 == 2;
        east |= xy(p).0 == 573;
        queue.extend(adjacent(p).filter(|&q| !seen[q] && !matches!(w.tiles[q], 1 | 23 | 24)));
    }
    assert!(west && east, "extremo sem caminho");
    assert_eq!(atlas::parse_cell(&atlas::pos_name(6 * STRIP + 77)), Some(atlas::cell_id(6 * STRIP + 77)));
    for _ in 0..2000 {
        w.step();
    }
    for (i, &p) in w.animals.iter().enumerate().skip(25) {
        assert!(p == AREA || Some(p / STRIP) == super::cave::home_strip(i), "bicho {i} fora do bioma");
    }
    assert!(w.animals[25..].iter().any(|&p| p < AREA));
}

#[cfg(test)]
#[test]
fn the_yeti_runs_from_people() {
    let mut w = Land::new(518, false);
    let i = (25..super::cave::FAUNA).find(|&i| super::cave::is_yeti(i)).unwrap();
    for row in 90..131 {
        for col in 0..64 {
            w.tiles[7 * STRIP + row * 64 + col] = 0;
        }
    }
    w.add("Caçador", 0, 0);
    while w.animals.len() < super::cave::FAUNA {
        w.step();
    }
    let spot = 7 * STRIP + 110 * 64 + 32;
    w.people[0].pos = spot - 3;
    w.animals[i] = spot;
    let before = distance(spot, spot - 3);
    for _ in 0..6 {
        w.people[0].pos = spot - 3;
        w.step();
    }
    assert!(distance(w.animals[i], spot - 3) > before + 2, "o yeti não fugiu");
}
