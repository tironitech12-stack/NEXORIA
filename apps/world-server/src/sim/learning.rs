use super::*;

// Compare concrete results, not the number of times a decision was logged.
fn measure(a: &Person, goal: &str) -> Option<u64> {
    let skill = |key: &str| u64::from(*a.life.skills.get(key).unwrap_or(&0));
    Some(match goal {
        "explorar" => a.atlas.iter().filter(|c| c.visits > 0).count() as u64,
        "pescar" => skill("Pesca"),
        "caçar" => skill("Caça"),
        "minerar" => skill("Mineração") + u64::from(a.stone) + a.tools.len() as u64,
        "madeira" => u64::from(a.bag[1]) + skill("Carpintaria"),
        "construir" => {
            skill("Construção")
                + skill("Carpintaria")
                + skill("Artesanato")
                + skill("Coleta")
                + a.business.sites.len() as u64
                + a.business.creations.len() as u64
        }
        _ => return None,
    })
}

pub(super) fn adjustment(a: &Person, goal: &str, t: usize) -> i32 {
    a.life.outcomes.get(goal).map_or(0, |&(score, at)| {
        let remaining = 720usize.saturating_sub(t.saturating_sub(at));
        i32::from(score) * remaining as i32 / 720
    })
}

pub(super) fn review(a: &mut Person, t: usize) {
    if let Some((goal, end, baseline, active)) = a.life.trial.take() {
        if t >= end {
            if active >= 40
                && let Some(now) = measure(a, &goal)
            {
                let old = adjustment(a, &goal, t);
                let score = if now > baseline { 3 } else { old.min(0) - 6 };
                a.life.outcomes.insert(goal, (score.max(-12) as i8, t));
            }
        } else if goal == a.focus && end == a.until {
            let available = a.hunger < 50
                && a.thirst < 55
                && a.energy >= 18
                && a.life.sleep <= 85
                && a.life.hygiene >= 25
                && a.life.waste < 60
                && a.hp >= 40
                && a.action != "Fugindo do lobo";
            a.life.trial = Some((
                goal,
                end,
                baseline,
                active.saturating_add(u16::from(available)),
            ));
            return;
        }
    }
    if t < a.until
        && let Some(base) = measure(a, &a.focus)
    {
        a.life.trial = Some((a.focus.clone(), a.until, base, 0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn learns_from_results_and_retries_later() {
        let mut a = Person {
            hp: 90,
            energy: 80,
            focus: "pescar".into(),
            until: 70,
            ..Default::default()
        };
        a.life.hygiene = 90;
        for t in 0..=70 {
            review(&mut a, t);
        }
        assert!(adjustment(&a, "pescar", 70) < 0);
        assert_eq!(adjustment(&a, "pescar", 800), 0);
        a.until = 150;
        review(&mut a, 71);
        a.life.practice("Pescando", true);
        for t in 72..=150 {
            review(&mut a, t);
        }
        assert!(adjustment(&a, "pescar", 150) > 0);
        a.until = 230;
        a.thirst = 70;
        for t in 151..=230 {
            review(&mut a, t);
        }
        assert_eq!(a.life.outcomes["pescar"].1, 150);
    }

    #[test]
    fn hungry_person_uses_known_river_and_eats() {
        let mut a = Person {
            pos: 130,
            hp: 100,
            hunger: 65,
            energy: 90,
            ..Default::default()
        };
        a.life.hygiene = 90;
        let mut map = vec![0; crate::sim::AREA];
        map[133] = 1;
        a.mind(0, &mut map, &mut [4095]);
        assert_ne!(a.action, "Indo pescar");
        a.pos = 130;
        a.life.observed.insert(133, 1);
        for t in 1..=18 {
            a.mind(t, &mut map, &mut [4095]);
            if t == 1 {
                assert_eq!(a.action, "Indo pescar");
            }
            if a.hunger == 0 {
                break;
            }
        }
        assert_eq!(a.hunger, 0);
        assert_eq!(a.life.skills.get("Pesca"), Some(&1));
    }
}
