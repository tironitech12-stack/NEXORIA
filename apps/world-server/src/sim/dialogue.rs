use super::*;
use serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn automatic_players_share_rounds_without_mixing_models() {
        let mut w = Land::new(518, false);
        for (name, model) in [("Iara", "a"), ("Ana", "b"), ("Bento", "a")] {
            w.add(name, 0, 0);
            w.people.last_mut().unwrap().model = model.into();
        }
        w.people[1].player = true;
        let mut cursor = 0;
        assert_eq!(w.round(&mut cursor).len(), 1);
        assert_eq!(w.round(&mut cursor)[0]["id"], 1);
        w.people[1].manual = "parar".into();
        assert!(w.round(&mut cursor).iter().all(|v| v["id"] != 1));
    }
    #[test]
    fn population_and_turns() {
        let mut w = Land::new(518, false);
        w.settle_fifty();
        w.settle_fifty();
        assert_eq!(w.people.len(), 50);
        assert_eq!(w.people.iter().filter(|a| a.life.intrigue).count(), 5);
        for group in w.people.chunks(10) {
            assert_eq!(group.iter().filter(|p| p.life.intrigue).count(), 1);
        }
        assert_eq!(
            w.people
                .iter()
                .map(|a| &a.prompt)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            50
        );
        let mut cursor = 0;
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..8 {
            for v in w.round(&mut cursor) {
                seen.insert(v["id"].as_u64().unwrap());
            }
        }
        assert_eq!(seen.len(), 50);
        let mut proposed = false;
        for _ in 0..8 {
            let group = w.round(&mut cursor);
            if group.iter().any(|v| v["id"] == 0) && group.iter().any(|v| v["id"] == 1) {
                let task = json!({"grupo": group});
                w.enact(&task,&json!({"decisoes":[{"id":0,"acao":"madeira","aliado":1,"ato":"propor","fala":"Eu corto madeira. Você explora?"},{"id":1,"acao":"explorar","aliado":0,"ato":"aceitar","fala":"Sim."}]}));
                proposed = w.people[1].life.dialogue.is_some();
                if proposed {
                    break;
                }
            }
        }
        assert!(proposed);
        assert!(w.people[0].life.pact.is_none());
        let mut w: Land = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        w.settle_fifty();
        assert_eq!(w.people.len(), 50);
        let mut next = json!({"grupo": []});
        for _ in 0..8 {
            next = json!({"grupo": w.round(&mut cursor)});
            if next["grupo"].as_array().unwrap().iter().any(|p| {
                p["id"] == 1
                    && p["dialogo"]["lines"]
                        .as_array()
                        .is_some_and(|lines| lines.len() == 1)
            }) {
                break;
            }
        }
        let turn = next["grupo"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == 1)
            .unwrap();
        assert_eq!(turn["dialogo"]["lines"].as_array().unwrap().len(), 1);
        w.enact(&next,&json!({"decisoes":[{"id":1,"acao":"explorar","ato":"aceitar","fala":"Vou explorar."}]}));
        assert_eq!(w.people[0].life.pact.as_ref().unwrap().goal, "madeira");
        assert_eq!(w.people[1].life.pact.as_ref().unwrap().goal, "explorar");
        w.turn(2, 3, &json!({"ato":"falar","fala":"Olá"}), "explorar");
        assert!(w.people[3].life.dialogue.is_some());
        w.people[2].pos = w.people[0].pos;
        w.end_distant_talks();
        assert!(w.people[3].life.dialogue.is_none());
        w.tiles[101] = 14;
        assert!(!audible(&w.tiles, 100, 102));
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Dialogue {
    pub speaker: usize,
    pub listener: usize,
    pub at: usize,
    pub lines: VecDeque<String>,
    pub proposal: String,
    pub role: String,
}

pub(super) fn audible(m: &[u8], p: usize, q: usize) -> bool {
    if p >= m.len() || q >= m.len() {
        return false;
    }
    match distance(p, q) {
        0 | 1 => true,
        2 => adjacent(p).any(|r| distance(r, q) == 1 && !cave::blocked(m[r])),
        _ => false,
    }
}
fn ready(a: &Person) -> bool {
    a.hp > 0
        && a.hunger < 50
        && a.thirst < 55
        && a.energy >= 18
        && a.walk.is_none()
        && a.manual.is_empty()
        && a.hail_who.is_none()
        && !a.life.explicit_stop
        && a.life.pact.is_none()
        && !a.action.starts_with("Fugindo")
}
impl Land {
    pub(crate) fn can_hear(&self, i: usize, j: usize) -> bool {
        i != j
            && self
                .people
                .get(i)
                .zip(self.people.get(j))
                .is_some_and(|(a, b)| a.hp > 0 && b.hp > 0 && audible(&self.tiles, a.pos, b.pos))
    }
    pub(super) fn end_distant_talks(&mut self) {
        for i in 0..self.people.len() {
            let Some(d) = &self.people[i].life.dialogue else {
                continue;
            };
            let (s, l) = (d.speaker, d.listener);
            if self.tick >= d.at + 420
                || !self.can_hear(s, l)
                || ![s, l].iter().all(|&x| {
                    ready(&self.people[x])
                        && self.people[x]
                            .life
                            .dialogue
                            .as_ref()
                            .is_some_and(|v| v.at == d.at && v.speaker == s && v.listener == l)
                })
            {
                self.people[i].life.dialogue = None;
            }
        }
    }
    pub(super) fn turn(&mut self, i: usize, j: usize, row: &Value, goal: &str) {
        if !self.can_hear(i, j) || !ready(&self.people[i]) || !ready(&self.people[j]) {
            return;
        }
        let mut d = match self.people[i].life.dialogue.clone() {
            Some(d) if d.listener == i && d.speaker == j => d,
            None if self.people[j].life.dialogue.is_none() => Dialogue {
                speaker: i,
                listener: j,
                at: self.tick,
                lines: VecDeque::new(),
                proposal: String::new(),
                role: String::new(),
            },
            _ => return,
        };
        let act = row["ato"].as_str().unwrap_or("");
        let line: String = row["fala"]
            .as_str()
            .unwrap_or("")
            .trim()
            .chars()
            .take(140)
            .collect();
        if line.is_empty()
            || !matches!(act, "falar" | "propor" | "aceitar" | "recusar" | "encerrar")
        {
            return;
        }
        let plan = |s: &str| {
            matches!(
                s,
                "explorar" | "madeira" | "construir" | "minerar" | "caçar"
            )
        };
        if act == "aceitar" && (d.proposal.is_empty() || !plan(goal)) {
            return;
        }
        let msg = format!("{} · {}", self.people[i].name, line);
        // A plateia se mede de quem falou, não de quem ouviu.
        let heard: Vec<usize> = (0..self.people.len())
            .filter(|&k| k == i || self.can_hear(k, i))
            .collect();
        for x in [i, j] {
            self.people[x].hear_from(Some(if x == i { j } else { i }), msg.clone());
            self.people[x].life.last_line = msg.clone();
            self.people[x].life.heard = heard.clone();
            self.people[x].life.dialogue = None;
        }
        d.lines.push_back(msg);
        if d.lines.len() > 6 {
            d.lines.pop_front();
        }
        if act == "aceitar" {
            for (x, y, g) in [(i, j, goal), (j, i, d.role.as_str())] {
                let partner = self.people[y].name.clone();
                let a = &mut self.people[x];
                a.life.pact = Some(life::Pact {
                    with: partner.clone(),
                    goal: g.into(),
                    task: d.proposal.clone(),
                    until: self.tick + 360,
                    asked: true,
                });
                a.focus = g.into();
                a.until = self.tick + 360;
                a.note(
                    self.tick,
                    &format!("Acordo com {partner}: {}. Minha parte: {g}.", d.proposal),
                );
                *a.ties.entry(partner).or_default() += 1;
            }
            println!("Diálogo: acordo presencial confirmado");
            return;
        }
        if matches!(act, "recusar" | "encerrar") {
            return;
        }
        if act == "propor" && plan(goal) {
            d.proposal = line;
            d.role = goal.into();
        }
        d.speaker = i;
        d.listener = j;
        d.at = self.tick;
        for x in [i, j] {
            self.people[x].life.dialogue = Some(d.clone());
        }
        println!("Diálogo: turno presencial registrado");
    }
}
