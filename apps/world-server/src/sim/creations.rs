use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Design {
    name: String,
    description: String,
    shape: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Creation {
    pub pos: usize,
    builder: String,
    design: Design,
    tick: usize,
    logs: u8,
    #[serde(default)]
    effect: Option<String>,
}

impl Person {
    pub fn propose_creation(&mut self, name: &str, description: &str) -> bool {
        let clean = |s: &str, n| {
            s.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(n)
                .collect::<String>()
        };
        let name = clean(name, 36);
        let key = conversation::fold(&name);
        if !name.chars().any(char::is_alphabetic)
            || self.business.idea.is_some()
            || self
                .business
                .creations
                .iter()
                .any(|c| conversation::fold(&c.design.name) == key)
        {
            return false;
        }
        let shape = if ["cerca", "muralha", "muro", "paliçada"]
            .iter()
            .any(|s| key.contains(&conversation::fold(s)))
        {
            "fence"
        } else if key.contains("torre") {
            "tower"
        } else {
            "blocks"
        };
        self.business.idea = Some(Design {
            name,
            description: clean(description, 140),
            shape: shape.into(),
        });
        true
    }

    pub(super) fn creation_request(&mut self, msg: &str) -> Option<String> {
        let lower = msg.to_lowercase();
        let (name, detail) = if let Some(rest) = lower
            .strip_prefix("construa ")
            .or_else(|| lower.strip_prefix("construir "))
        {
            let original = msg.split_once(' ')?.1;
            if let Some(pair) = original.split_once('|') {
                pair
            } else {
                let name = original.trim_end_matches(['.', '!', '?']);
                if [
                    "casa",
                    "cabana",
                    "abrigo",
                    "loja",
                    "serraria",
                    "bancada",
                    "depósito",
                    "fornalha",
                    "assoalho",
                    "oficina",
                ]
                .iter()
                .any(|w| {
                    rest.trim_start_matches("uma ")
                        .trim_start_matches("um ")
                        .starts_with(w)
                }) {
                    return None;
                }
                if let Some((title, purpose)) = name.split_once(" para ") {
                    return self.creation_request(&format!("construa {title} | Para {purpose}"));
                }
                (name, "Estrutura experimental de madeira.")
            }
        } else if [
            "construa",
            "construi",
            "constrói",
            "constroi",
            "construir",
            "construísse",
            "construisse",
        ]
        .iter()
        .any(|w| lower.split_whitespace().any(|word| word == *w))
            && (lower.contains("uma cerca") || lower.contains("uma muralha"))
            && (!lower.contains("não ") && !lower.contains("nao ")
                || lower.starts_with("pq ")
                || lower.starts_with("por que "))
        {
            (
                if lower.contains("uma cerca") {
                    "Cerca"
                } else {
                    "Muralha"
                },
                "Trecho de madeira para delimitar o acampamento e proteger a casa.",
            )
        } else {
            return None;
        };
        let status = if self.propose_creation(name, detail) {
            format!(
                "planejei {}. Vou usar 3 toras perto do abrigo. Por enquanto será só visual.",
                self.business.idea.as_ref()?.name
            )
        } else if let Some(idea) = &self.business.idea {
            format!("já tenho {} em andamento.", idea.name)
        } else {
            "use um nome novo em construa Nome | descrição.".into()
        };
        Some(format!("Projeto livre · {status}"))
    }

    pub(super) fn creation_work(&mut self, t: usize, m: &[u8]) -> bool {
        let Some(home) = self.home else { return false };
        if self.business.idea.is_none() || !self.axe {
            return false;
        }
        if self.bag[1] < 3 {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            return true;
        }
        let occupied = projects::spots(m, &self.claims);
        let steps = navigation::walk_steps(self.pos, m);
        let Some(q) = (0..4096)
            .filter(|&q| {
                m[q] == 0
                    && steps[q] != u16::MAX
                    && distance(home, q) <= 10
                    && occupied
                        .iter()
                        .all(|&(p, k)| !projects::sprites_overlap(q, 21, p, k))
            })
            .min_by_key(|&q| (distance(home, q), q))
        else {
            return false;
        };
        if self.pos == q {
            self.start("Construindo em blocos", 18);
            true
        } else {
            self.go_to(m, q, "Levando toras para a obra")
        }
    }

    pub(super) fn finish_creation(&mut self, t: usize, m: &[u8]) {
        if self.bag[1] < 3
            || m[self.pos] != 0
            || self.business.creations.iter().any(|c| c.pos == self.pos)
        {
            return;
        }
        if let Some(design) = self.business.idea.take() {
            self.bag[1] -= 3;
            self.note(
                t,
                &format!(
                    "Construí {} em blocos. Ainda sem efeito funcional.",
                    design.name
                ),
            );
            self.business.creations.push(Creation {
                pos: self.pos,
                builder: self.name.clone(),
                design,
                tick: t,
                logs: 3,
                effect: None,
            });
        }
    }
}

#[test]
fn free_build_roundtrip() {
    let mut a = Person {
        home: Some(130),
        pos: 130,
        axe: true,
        hp: 100,
        ..Default::default()
    };
    let mut m = vec![0; 4096];
    m[130] = 9;
    a.bag[1] = 3;
    a.talk(
        "pq nao construi uma cerca em volta do seu acampamento, tipo uma muralha?",
        1,
    );
    for t in 2..50 {
        if a.wait > 0 {
            a.progress(t, &mut m, &mut []);
        } else if a.business.idea.is_some() {
            assert!(a.creation_work(t, &m));
        }
    }
    assert_eq!(a.bag[1], 0);
    let b: projects::Enterprise =
        serde_json::from_str(&serde_json::to_string(&a.business).unwrap()).unwrap();
    assert_eq!(b.creations[0].design.shape, "fence");
    assert!(b.creations[0].effect.is_none());
    assert!(
        a.creation_request("construa Observatório | Para ver estrelas")
            .is_some()
    );
    assert_eq!(a.business.idea.unwrap().description, "Para ver estrelas");
}
