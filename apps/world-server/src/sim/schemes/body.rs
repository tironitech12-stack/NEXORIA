//! O que o corpo de cada um mostra: briga, abraço, mãos dadas, raiva, medo, fofoca e segredo.
//! A tela de todos recebe o mesmo: ato escondido não aparece no corpo, nem contra quem é o rancor.
use super::*;

/// Por quantos tiques um acontecimento ainda aparece no corpo (~8 s).
const LINGER: usize = 20;
const NEAR: usize = 3;

impl Land {
    pub(crate) fn gesture(&self, i: usize) -> Option<(&'static str, Option<usize>)> {
        let a = &self.people[i];
        if a.hp <= 0 || self.jailed(i) {
            return None;
        }
        let close = |j: usize, far: usize| {
            j != i && self.people[j].hp > 0 && distance(a.pos, self.people[j].pos) <= far
        };
        let named = |name: &str| self.people.iter().position(|p| p.name == name && p.hp > 0);
        for e in self.plots.events.iter().take_while(|e| self.tick.saturating_sub(e.at) <= LINGER) {
            let mine = e.who == a.name;
            // O que o vale não sabe quem fez não pode apontar ninguém.
            if !e.known || !mine && e.target != a.name {
                continue;
            }
            let other = named(if mine { &e.target } else { &e.who }).filter(|&j| close(j, NEAR));
            let kind = match e.act.as_str() {
                "brigar" | "vingar" | "destronar" if other.is_some() => "fight",
                "matar" | "brigar" | "vingar" if mine => "angry",
                "ameacar" | "cobrar" => {
                    if mine { "angry" } else { "afraid" }
                }
                "reconciliar" if e.ok && other.is_some() => "hug",
                "proteger" if other.is_some() => "hug",
                "boato" if other.is_some() => "gossip",
                "chantagear" | "subornar" | "recrutar" if other.is_some() => "secret",
                _ => continue,
            };
            return Some((kind, other));
        }
        if a.life.fear > 60 {
            return Some(("afraid", None));
        }
        let free = a.adult && a.focus != "fugir" && !a.action.starts_with("Construindo");
        // A raiva aparece; de quem é o rancor continua guardado.
        if (0..self.people.len()).any(|j| {
            close(j, 2) && a.life.shade.grudge.get(&self.people[j].name).is_some_and(|&g| g >= 60)
        }) {
            return Some(("angry", None));
        }
        let kin = (0..self.people.len()).find(|&j| {
            let b = &self.people[j];
            close(j, 2)
                && (a.life.partners.contains(&b.name) && a.adult && b.adult
                    || !b.adult && b.parents.contains(&a.name)
                    || !a.adult && a.parents.contains(&b.name))
        });
        if let Some(j) = kin {
            // De vez em quando as mãos dadas viram um abraço.
            let hug = (self.tick / 30 + i.min(j) * 5 + i.max(j)) % 9 == 0;
            return Some((if hug { "hug" } else { "hands" }, Some(j)));
        }
        if free && let Some(name) = a.action.strip_prefix("Conversando com ") {
            let j = named(name).filter(|&j| close(j, NEAR) && self.people[j].adult)?;
            return match (self.tick / 25 + i.min(j) + i.max(j)) % 5 {
                0 => Some(("gossip", Some(j))),
                1 if !a.life.shade.gang.is_empty() && a.life.shade.gang == self.people[j].life.shade.gang => {
                    Some(("secret", Some(j)))
                }
                _ => None,
            };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bodies_show_what_neighbors_would_see() {
        let mut w = Land::new(521, false);
        for name in ["Ana", "Davi"] {
            w.add(name, 0, 0);
        }
        w.people[1].pos = w.people[0].pos + 1;
        for a in &mut w.people {
            a.adult = true;
            a.life.fear = 0;
        }
        assert_eq!(w.gesture(0), None);
        w.people[0].life.partners.push("Davi".into());
        w.tick = 40;
        assert!(matches!(w.gesture(0), Some(("hands" | "hug", Some(1)))));
        w.tell("brigar", 0, 1, true, true, "briga".into());
        assert_eq!(w.gesture(0), Some(("fight", Some(1))));
        assert_eq!(w.gesture(1), Some(("fight", Some(0))));
        w.plots.events.clear();
        w.tell("ameacar", 0, 1, true, true, "ameaça".into());
        assert_eq!(w.gesture(1).unwrap().0, "afraid");
        w.plots.events.clear();
        w.people[0].life.partners.clear();
        w.tell("chantagear", 0, 1, true, false, "segredo".into());
        assert_eq!(w.gesture(0), None, "ato escondido não pode apontar ninguém");
        w.people[0].life.shade.grudge.insert("Davi".into(), 90);
        assert_eq!(w.gesture(0), Some(("angry", None)));
    }
}
