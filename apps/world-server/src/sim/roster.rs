//! Vagas do vale: quem abandonou uma vida recém-criada não a segura para sempre.
use super::*;

const MINUTE: u64 = 60;
const DAY: u64 = 86_400;

/// Quando a pessoa dona de uma vida esteve aqui e por quanto tempo já jogou.
#[derive(Clone, Copy, Serialize, Deserialize, Default, Debug)]
pub struct Presence {
    pub last: u64,
    pub played: u64,
}

/// Anota um pedido de quem tem uma vida. Intervalos curtos contam como tempo jogado.
pub fn touch(seen: &mut BTreeMap<String, Presence>, key: &str, now: u64) {
    match seen.get_mut(key) {
        Some(p) => {
            let gap = now.saturating_sub(p.last);
            if gap <= MINUTE {
                p.played = p.played.saturating_add(gap);
            }
            p.last = now;
        }
        None => {
            seen.insert(
                key.to_owned(),
                Presence {
                    last: now,
                    played: 0,
                },
            );
        }
    }
}

/// Vidas de partidas salvas antes deste registro contam como jogadas a sério.
pub fn adopt(seen: &mut BTreeMap<String, Presence>, accounts: &BTreeMap<String, usize>, now: u64) {
    for key in accounts.keys() {
        seen.entry(key.clone()).or_insert(Presence {
            last: now,
            played: DAY,
        });
    }
}

/// Vidas que podem entrar em guerra: dono aqui nos últimos dois minutos e com duas horas de jogo.
/// Jogador novo ou desconectado fica de fora.
pub fn at_play(
    accounts: &BTreeMap<String, usize>,
    seen: &BTreeMap<String, Presence>,
    now: u64,
) -> std::collections::BTreeSet<usize> {
    accounts
        .iter()
        .filter(|(key, _)| {
            seen.get(*key).is_some_and(|p| {
                now.saturating_sub(p.last) <= 2 * MINUTE && p.played >= 120 * MINUTE
            })
        })
        .map(|(_, &i)| i)
        .collect()
}

fn disposable(p: &Presence, person: &Person, now: u64) -> bool {
    let away = now.saturating_sub(p.last);
    person.business.creations.is_empty()
        && ((p.played < 10 * MINUTE && away >= 30 * MINUTE)
            || (p.played < 120 * MINUTE && away >= 3 * DAY)
            || away >= 30 * DAY)
}

impl Land {
    fn crowded(&self) -> bool {
        self.living() >= crate::MAX_PEOPLE
    }
    /// Abre espaço para uma vida nova, se o vale ou a lista estiverem cheios.
    pub fn make_room(
        &mut self,
        accounts: &mut BTreeMap<String, usize>,
        seen: &mut BTreeMap<String, Presence>,
        now: u64,
    ) {
        let leaving = if self.crowded() {
            accounts
                .iter()
                .filter_map(|(key, &i)| {
                    let (p, person) = (seen.get(key)?, self.people.get(i)?);
                    (person.hp > 0 && disposable(p, person, now)).then_some((p.last, i))
                })
                .min()
                .map(|v| v.1)
        } else if self.people.len() >= crate::MAX_PEOPLE * 20
            && !self.people.iter().any(|p| p.vacated)
        {
            // Lista no limite: a lembrança mais antiga de um morto cede o lugar.
            (0..self.people.len())
                .filter(|&i| self.people[i].hp <= 0)
                .min_by_key(|&i| self.people[i].born)
        } else {
            None
        };
        let Some(i) = leaving else { return };
        accounts.retain(|key, v| {
            let keep = *v != i;
            if !keep {
                seen.remove(key);
            }
            keep
        });
        let tick = self.tick;
        let a = &mut self.people[i];
        a.hp = 0;
        a.vacated = true;
        a.walk = None;
        a.action = "Partiu do vale".into();
        a.note(tick, "Parti do vale.");
    }
    /// Apaga o que os outros guardavam pelo número de quem saiu, antes de o reaproveitar.
    pub(super) fn forget(&mut self, i: usize) {
        self.village.forget(i);
        for a in &mut self.people {
            a.life.heard.retain(|&j| j != i);
            if a.hail_who == Some(i) {
                a.hail_who = None;
                a.walk = None;
            }
            if a.life
                .dialogue
                .as_ref()
                .is_some_and(|d| d.speaker == i || d.listener == i)
            {
                a.life.dialogue = None;
            }
            for peer in &mut a.chat_peers {
                if *peer == Some(i) {
                    *peer = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_valley(now: u64) -> (Land, BTreeMap<String, usize>, BTreeMap<String, Presence>) {
        let mut w = Land::new(518, false);
        let (mut accounts, mut seen) = (BTreeMap::new(), BTreeMap::new());
        for n in 0..crate::MAX_PEOPLE {
            let i = w.add(&format!("P{n}"), 0, 0);
            accounts.insert(format!("k{n}"), i);
            seen.insert(
                format!("k{n}"),
                Presence {
                    last: now,
                    played: 0,
                },
            );
        }
        (w, accounts, seen)
    }

    #[test]
    fn abandoned_fresh_lives_give_way_and_active_ones_stay() {
        let now = 10 * DAY;
        let (mut w, mut accounts, mut seen) = full_valley(now);
        w.make_room(&mut accounts, &mut seen, now);
        assert!(w.full(), "quem está jogando não sai");
        seen.insert(
            "k7".into(),
            Presence {
                last: now - 3600,
                played: 30,
            },
        );
        seen.insert(
            "k8".into(),
            Presence {
                last: now - 3600,
                played: 3 * 3600,
            },
        );
        w.make_room(&mut accounts, &mut seen, now);
        assert!(!w.full() && !accounts.contains_key("k7") && accounts.contains_key("k8"));
        let count = w.people.len();
        assert_eq!(w.add("Nova", 0, 0), 7, "a vaga volta a ser usada");
        assert_eq!((w.people.len(), w.people[7].name.as_str()), (count, "Nova"));
    }

    #[test]
    fn the_lifetime_ceiling_recycles_the_dead() {
        let mut w = Land::new(518, false);
        for n in 0..crate::MAX_PEOPLE * 20 {
            let i = w.add(&format!("M{n}"), 0, 0);
            w.people[i].hp = 0;
        }
        assert!(w.full());
        w.make_room(&mut BTreeMap::new(), &mut BTreeMap::new(), 1);
        assert!(!w.full());
        w.add("Depois", 0, 0);
        assert_eq!(w.people.len(), crate::MAX_PEOPLE * 20);
    }

    #[test]
    fn only_present_veterans_may_be_drawn_into_war() {
        let now = 10 * DAY;
        let accounts: BTreeMap<String, usize> = [("v".into(), 0), ("novo".into(), 1), ("fora".into(), 2)].into();
        let seen: BTreeMap<String, Presence> = [
            ("v".into(), Presence { last: now - 10, played: DAY }),
            ("novo".into(), Presence { last: now, played: 600 }),
            ("fora".into(), Presence { last: now - 600, played: DAY }),
        ]
        .into();
        assert_eq!(at_play(&accounts, &seen, now), [0].into());
    }

    #[test]
    fn presence_counts_only_continuous_play() {
        let mut seen = BTreeMap::new();
        for now in [100, 130, 160, 5_000, 5_010] {
            touch(&mut seen, "k", now);
        }
        assert_eq!((seen["k"].played, seen["k"].last), (70, 5_010));
    }
}
