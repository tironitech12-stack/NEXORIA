use super::*;
use std::sync::OnceLock;

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub learned: BTreeMap<String, String>,
    pub misses: VecDeque<String>,
    pub last: String,
    next: usize,
    cursor: usize,
}

fn signature(method: &str, a: &str, b: &str) -> String {
    if b.is_empty() {
        format!("{method} · {a}")
    } else if a <= b {
        format!("{method} · {a} + {b}")
    } else {
        format!("{method} · {b} + {a}")
    }
}

// Only the resolver sees this table. Selection is based on possessions and personal history.
fn outcomes() -> &'static BTreeMap<String, &'static str> {
    static RULES: OnceLock<BTreeMap<String, &'static str>> = OnceLock::new();
    RULES.get_or_init(|| {
        let mut map = BTreeMap::new();
        for line in include_str!("discoveries.txt")
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let mut parts = line.split('|');
            let [method, a, b, result] =
                std::array::from_fn(|_| parts.next().unwrap().trim_end_matches('*'));
            assert!(
                parts.next().is_none() && map.insert(signature(method, a, b), result).is_none(),
                "{line}"
            );
        }
        map
    })
}

pub(super) fn results() -> impl Iterator<Item = &'static str> {
    outcomes().values().copied()
}
/// Equipamento marcado com `*` na tabela: participa e continua com quem fez o ensaio.
fn tools() -> &'static std::collections::BTreeSet<(String, String)> {
    static KEPT: OnceLock<std::collections::BTreeSet<(String, String)>> = OnceLock::new();
    KEPT.get_or_init(|| {
        include_str!("discoveries.txt")
            .lines()
            .filter(|s| s.contains('*') && !s.starts_with('#'))
            .filter_map(|line| {
                let mut parts = line.split('|');
                let (method, a, b) = (parts.next()?, parts.next()?, parts.next()?);
                let plain = |s: &str| s.trim_end_matches('*').to_string();
                let kept = if a.ends_with('*') { a } else { b };
                Some((signature(method, &plain(a), &plain(b)), plain(kept)))
            })
            .collect()
    })
}

impl Person {
    fn stock_of(&self, item: &str) -> u32 {
        self.goods.get(item).copied().unwrap_or_default()
    }
    fn hot(&self, m: &[u8], t: usize) -> bool {
        self.furnace
            .is_some_and(|p| distance(p, self.pos) <= 1 && self.furnace_fuel > 0)
            || (self.fire
                && self.fire_fuel > 0
                && self.home.is_some_and(|p| distance(p, self.pos) <= 1))
            || (self.stock_of("Coletor solar") > 0
                && (360..1080).contains(&(t % 1440))
                && !life::weather(t).0
                && !self.in_cave(m))
            || (self.stock_of("Núcleo termal") > 0
                && std::iter::once(self.pos)
                    .chain(adjacent(self.pos))
                    .any(|q| matches!(m[q], 79 | 129)))
    }
    pub(crate) fn experiment(
        &mut self,
        t: usize,
        m: &[u8],
        request: &str,
    ) -> Result<(), &'static str> {
        if self.hp <= 0 || !self.adult || self.wait > 0 || self.energy < 8 || t < self.journal.next
        {
            return Err("Descanse ou termine a tarefa antes do próximo ensaio.");
        }
        let mut parts = request.split('|');
        let (Some(method), Some(a), Some(b)) = (parts.next(), parts.next(), parts.next()) else {
            return Err("Ensaio inválido.");
        };
        if parts.next().is_some()
            || !matches!(method, "Aquecer" | "Misturar")
            || a.is_empty()
            || request.len() > 180
            || a == "Moeda"
            || b == "Moeda"
            || self.stock_of(a) < 1 + u32::from(a == b)
            || (!b.is_empty() && self.stock_of(b) == 0)
        {
            return Err("Escolha amostras disponíveis.");
        }
        if method == "Aquecer" && !self.hot(m, t) {
            return Err("Falta calor neste local. Aproxime-se de uma fonte ativa.");
        }
        let key = signature(method, a, b);
        self.energy -= 1;
        self.journal.next = t + 6;
        if let Some(&out) = outcomes().get(&key) {
            for name in [a, b].into_iter().filter(|s| !s.is_empty()) {
                if tools().contains(&(key.clone(), name.to_string())) {
                    continue;
                }
                *self.goods.get_mut(name).unwrap() -= 1;
            }
            *self.goods.entry(out.into()).or_default() += 1;
            let first = self
                .journal
                .learned
                .insert(key.clone(), out.into())
                .is_none();
            self.journal.last = format!("{key} → {out}");
            self.note(
                t,
                &format!(
                    "{} · {}",
                    if first { "Descoberta" } else { "Repetição" },
                    self.journal.last
                ),
            );
        } else {
            if !self.journal.misses.contains(&key) {
                self.journal.misses.push_back(key.clone());
                if self.journal.misses.len() > 96 {
                    self.journal.misses.pop_front();
                }
            }
            self.journal.last = format!("{key} · sem transformação");
        }
        Ok(())
    }

    fn trial(&mut self, m: &[u8], t: usize) -> Option<String> {
        let heat = self.hot(m, t);
        let samples: Vec<_> = self
            .goods
            .iter()
            .filter(|(k, n)| {
                **n > 0
                    && !matches!(k.as_str(), "Moeda" | "Peixe" | "Carne" | "Cabo" | "Metal")
                    && (**n > 1
                        || !matches!(k.as_str(), "Lenha" | "Tábua" | "Couro" | "Osso" | "Minério"))
            })
            .map(|(k, _)| k.as_str())
            .collect();
        let n = samples.len();
        if n == 0 {
            return None;
        }
        let span = n * (n + 1);
        let mut repeat = None;
        for _ in 0..(span * 2).min(160) {
            let i = self.journal.cursor % (span * 2);
            self.journal.cursor = self.journal.cursor.wrapping_add(1);
            let method = if i % 2 == 1 {
                if !heat {
                    continue;
                }
                "Aquecer"
            } else {
                "Misturar"
            };
            let x = i / 2 % n;
            let y = i / 2 / n;
            if y < x {
                continue;
            }
            let a = samples[x];
            let b = samples.get(y).copied().unwrap_or("");
            if a == b && self.stock_of(a) < 2 {
                continue;
            }
            let key = signature(method, a, b);
            if self.journal.misses.contains(&key) {
                continue;
            }
            let request = format!("{method}|{a}|{b}");
            if let Some(out) = self.journal.learned.get(&key) {
                if self.stock_of(out) == 0 {
                    repeat = Some(request);
                }
            } else {
                return Some(request);
            }
        }
        repeat
    }

    pub(super) fn research(&mut self, t: usize, m: &[u8]) {
        if self.furnace.is_some_and(|p| distance(p, self.pos) <= 1) && self.furnace_fuel == 0 {
            for fuel in ["Carvão", "Carvão vegetal", "Briquete", "Petróleo"] {
                if let Some(n) = self.goods.get_mut(fuel).filter(|n| **n > 0) {
                    *n -= 1;
                    self.furnace_fuel = projects::FURNACE_LIGHT;
                    self.note(t, &format!("Aqueci a fornalha com {fuel}."));
                    break;
                }
            }
        }
        if t.is_multiple_of(30) {
            let river = adjacent(self.pos).any(|q| m[q] == 1);
            let wind = !self.in_cave(m) && !(t / 60 + xy(self.pos).1).is_multiple_of(4);
            if (river
                && (self.stock_of("Roda d’água") > 0 || self.stock_of("Usina hidrelétrica") > 0))
                || (wind
                    && (self.stock_of("Moinho de vento") > 0
                        || self.stock_of("Turbina eólica") > 0))
            {
                let falls = river
                    && adjacent(self.pos)
                        .any(|q| m[q] == 1 && matches!(q / 64, 114 | 208 | 302 | 396));
                self.energy = (self.energy + if falls { 4 } else { 2 }).min(100);
            }
            for (item, relief) in [
                ("Pão", 26),
                ("Pão fermentado", 32),
                ("Lámen", 35),
                ("Mel", 10),
            ] {
                if self.hunger >= 50 && self.stock_of(item) > 0 {
                    *self.goods.get_mut(item).unwrap() -= 1;
                    self.hunger -= relief;
                    self.note(t, &format!("Comi {item}."));
                    break;
                }
            }
        }
        if self.player
            || self.wait > 0
            || t < self.journal.next
            || self.energy < 35
            || self.hunger >= 45
            || self.thirst >= 45
            || self.hp < 50
            || self.life.fear > 60
        {
            return;
        }
        if (t + self.look).is_multiple_of(18)
            && let Some(req) = self.trial(m, t)
        {
            let _ = self.experiment(t, m, &req);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn actor() -> Person {
        Person {
            hp: 100,
            adult: true,
            energy: 90,
            pos: 2000,
            ..Default::default()
        }
    }
    #[test]
    fn personal_blind_trials_persist_and_consume_only_on_success() {
        let mut a = actor();
        let m = vec![0; AREA];
        a.goods.insert("Cobre".into(), 2);
        a.goods.insert("Estanho".into(), 1);
        assert!(a.experiment(1, &m, "Aquecer|Cobre|Estanho").is_err());
        assert!(a.experiment(1, &m, "Misturar|Estanho|Estanho").is_err());
        assert!(a.experiment(1, &m, "Misturar|Cobre|Estanho|Ouro").is_err());
        a.experiment(1, &m, "Misturar|Cobre|Estanho").unwrap();
        assert_eq!(a.goods["Estanho"], 1);
        assert!(a.journal.learned.is_empty());
        assert_eq!(a.journal.misses.len(), 1);
        a.furnace = Some(a.pos);
        a.furnace_fuel = 10;
        a.experiment(8, &m, "Aquecer|Estanho|Cobre").unwrap();
        assert_eq!(a.goods["Estanho"], 0);
        assert_eq!(a.goods["Cobre"], 1);
        assert_eq!(a.goods["Bronze"], 1);
        assert!(actor().journal.learned.is_empty());
        let loaded: Person = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        assert_eq!(loaded.journal.learned.len(), 1);
        assert_eq!(
            loaded.journal.learned[&signature("Aquecer", "Cobre", "Estanho")],
            "Bronze"
        );
    }
    #[test]
    fn exploration_can_discover_without_prompt() {
        let mut a = actor();
        a.goods.insert("Algodão".into(), 2);
        let m = vec![0; AREA];
        for t in 1..=180 {
            a.research(t, &m);
        }
        assert!(a.journal.learned.values().any(|v| v == "Fio"));
        assert!(!a.journal.learned.values().any(|v| v == "Computador"));
    }
    #[test]
    fn every_chain_has_a_source() {
        let mut have = std::collections::BTreeSet::from([
            "",
            "Água",
            "Água do mar",
            "Sebo",
            "Osso",
            "Couro",
            "Chifre",
            "Mel",
            "Cera",
            "Látex",
            "Minério",
            "Metal",
            "Tábua",
            "Lenha",
        ]);
        have.extend(
            geography::ORES
                .into_iter()
                .filter(|k| !matches!(*k, "Nascente mineral" | "Colmeia" | "Seringueira")),
        );
        let rules = outcomes();
        loop {
            let old = have.len();
            for (key, &v) in rules {
                if key
                    .split_once(" · ")
                    .unwrap()
                    .1
                    .split(" + ")
                    .all(|k| have.contains(k))
                {
                    have.insert(v);
                }
            }
            if old == have.len() {
                break;
            }
        }
        for &v in rules.values() {
            assert!(have.contains(v), "unreachable {v}");
        }
    }
}
