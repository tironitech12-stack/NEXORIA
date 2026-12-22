use super::{Person, atlas, conversation::fold};
use serde_json::{Value, json};

fn introduction(msg: &str) -> Option<String> {
    let line = msg.trim().split(['.', '!', ',', '\n']).next()?;
    let lower = line.to_lowercase();
    let prefix = [
        "meu nome é ",
        "meu nome e ",
        "me chamo ",
        "pode me chamar de ",
    ]
    .into_iter()
    .find(|p| lower.starts_with(p))?;
    let name = line.get(prefix.len()..)?.trim();
    (name.chars().count() <= 48
        && (1..=4).contains(&name.split_whitespace().count())
        && name.chars().all(|c| c.is_alphabetic() || " -'".contains(c))
        && name.chars().any(char::is_alphabetic))
    .then(|| name.to_owned())
}

impl Person {
    pub(super) fn recognize(&mut self, msg: &str) -> Option<String> {
        if let Some(name) = introduction(msg) {
            self.life.visitor_name = Some(name.clone());
            return Some(format!("Vou lembrar do seu nome, {name}."));
        }
        if self.life.visitor_name.is_none() {
            self.life.visitor_name = self
                .chat
                .iter()
                .find_map(|line| introduction(line.split_once("Você  ·  ")?.1.lines().next()?));
        }
        let q = fold(msg);
        if ["quem sou eu", "quem eu sou", "meu nome", "como me chamo"]
            .iter()
            .any(|s| q.contains(s))
        {
            return Some(match &self.life.visitor_name {
                Some(name) => format!("Lembro sim! Você se apresentou como {name}."),
                None => "Ainda não sei seu nome. Como posso te chamar?".into(),
            });
        }
        None
    }

    pub fn recall(&self, query: &str, skip: usize) -> Value {
        let q = fold(query).replace("agua", "rio");
        let words: Vec<_> = q
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| {
                w.len() >= 3
                    && ![
                        "voce", "que", "lembra", "onde", "para", "como", "uma", "tem",
                    ]
                    .contains(w)
            })
            .collect();
        let select = |mut entries: Vec<String>, n| {
            entries.sort_by_cached_key(|s| {
                let text = fold(s);
                std::cmp::Reverse(words.iter().filter(|w| text.contains(**w)).count())
            });
            entries.truncate(n);
            entries
        };
        let past = self
            .chat
            .iter()
            .skip(skip)
            .chain(&self.life.archive)
            .map(|line| line.chars().take(450).collect())
            .collect();
        let milestones = self
            .life
            .milestones
            .iter()
            .map(|(t, p, event)| {
                format!("Dia {} em {}: {event}", t / 1440 + 1, atlas::pos_name(*p))
            })
            .collect();
        let mut map: Vec<_> = self
            .atlas
            .iter()
            .enumerate()
            .filter(|(_, c)| c.seen)
            .collect();
        map.sort_by_key(|(_, c)| std::cmp::Reverse(c.last));
        let observations = map
            .into_iter()
            .map(|(i, c)| {
                format!(
                    "{} dia {}: {}",
                    atlas::cell_name(i),
                    c.last / 1440 + 1,
                    atlas::summary(c)
                )
            })
            .collect();
        json!({"nome_do_interlocutor":self.life.visitor_name,
            "conversas":select(past,3), "marcos":select(milestones,6),
            "mapa":select(observations,6),"habilidades":self.life.skills,
            "combinado":self.life.pact,
            "resultados_por_meta_pontos_e_minuto":self.life.outcomes})
    }
}

#[test]
fn recall_after_save() {
    let mut a = Person {
        adult: true,
        ..Default::default()
    };
    a.talk("Meu nome é André.", 0);
    a.talk("Gosto de jabuticaba", 1);
    for t in 2..32 {
        a.talk("Oi", t);
    }
    let mut a: Person = serde_json::from_value(serde_json::to_value(a).unwrap()).unwrap();
    a.talk("e vc sabe quem sou eu?", 35);
    assert!(a.chat[0].contains("André"));
    assert!(
        a.recall("jabuticaba", 1)["conversas"][0]
            .as_str()
            .unwrap()
            .contains("jabuticaba")
    );
    a.talk("Pode me chamar de Ana", 36);
    assert_eq!(a.life.visitor_name.as_deref(), Some("Ana"));
}
