use super::*;

const VALE_CAP: usize = 24;
const ROMANCE_NEED: u16 = 6;
const PREGNANCY: usize = 160;
const STAGE_AT: [usize; 4] = [40, 110, 230, 400];
const GIRL: &[&str] = &[
    "Nina", "Lara", "Eva", "Luz", "Maya", "Rita", "Dora", "Elisa",
];
const BOY: &[&str] = &["Davi", "Caio", "Enzo", "Leo", "Ivo", "Nuno", "Teo", "Rui"];

fn stage_of(lived: usize) -> u8 {
    if lived >= STAGE_AT[3] {
        4
    } else if lived >= STAGE_AT[2] {
        3
    } else if lived >= STAGE_AT[1] {
        2
    } else if lived >= STAGE_AT[0] {
        1
    } else {
        0
    }
}

fn stage_age(stage: u8) -> usize {
    match stage {
        0 => 0,
        1 => 1,
        2 => 6,
        3 => 13,
        _ => 18,
    }
}

fn stage_name(stage: u8) -> &'static str {
    match stage {
        0 => "recém-nascido",
        1 => "bebê",
        2 => "criança",
        3 => "jovem",
        _ => "adulto",
    }
}

impl Land {
    pub fn family_life(&mut self) {
        self.court();
        self.deliver_births();
        self.raise();
    }
    fn court(&mut self) {
        if !self.tick.is_multiple_of(15) {
            return;
        }
        let snapshot: Vec<_> = self
            .people
            .iter()
            .map(|p| {
                (
                    p.name.clone(),
                    p.pos,
                    p.hp > 0,
                    p.adult,
                    p.sex,
                    p.life.partners.clone(),
                )
            })
            .collect();
        for i in 0..self.people.len() {
            if !self.people[i].adult || self.people[i].hp <= 0 || self.people[i].sex != 1 {
                continue;
            }
            if self.people[i].due.is_some() || self.tick < self.people[i].next_child {
                continue;
            }
            let woman = self.people[i].name.clone();
            let pos = self.people[i].pos;
            let partners = self.people[i].life.partners.clone();
            let Some((father, _, _, _, _, _)) =
                snapshot
                    .iter()
                    .find(|(name, other_pos, alive, adult, sex, their_partners)| {
                        *alive
                            && *adult
                            && *sex == 0
                            && partners.iter().any(|p| p == name)
                            && their_partners.iter().any(|p| p == &woman)
                            && distance(pos, *other_pos) <= 2
                    })
            else {
                continue;
            };
            let father = father.clone();
            let romance = self.people[i].romance.entry(father.clone()).or_insert(0);
            *romance = romance.saturating_add(1);
            let ready = *romance >= ROMANCE_NEED;
            if !ready {
                continue;
            }
            if self.people.len() >= VALE_CAP {
                continue;
            }
            let tick = self.tick;
            self.people[i].due = Some(tick + PREGNANCY);
            self.people[i].other_parent = father.clone();
            self.people[i].note(
                tick,
                &format!("Família · estou esperando um bebê com {father}."),
            );
            if let Some(man) = self.people.iter_mut().find(|p| p.name == father) {
                man.note(
                    tick,
                    &format!("Família · {woman} está esperando nosso bebê."),
                );
            }
        }
    }
    fn deliver_births(&mut self) {
        let due: Vec<_> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, p)| p.hp > 0 && p.due.is_some_and(|due| due <= self.tick))
            .map(|(i, _)| i)
            .collect();
        for i in due {
            if self.people.len() >= VALE_CAP {
                self.people[i].due = Some(self.tick + 40);
                continue;
            }
            self.birth(i);
        }
    }
    fn birth(&mut self, mother: usize) {
        let tick = self.tick;
        let mother_name = self.people[mother].name.clone();
        let father_name = self.people[mother].other_parent.clone();
        let pos = self.people[mother].pos;
        let sex = ((tick + self.seed as usize + mother_name.len() + father_name.len()) % 2) as u8;
        let pool = if sex == 1 { GIRL } else { BOY };
        let Some(name) = pool.iter().find(|name| {
            !self
                .people
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(name))
        }) else {
            self.people[mother].due = Some(tick + 80);
            return;
        };
        let mother_look = self.people[mother].look;
        let mother_traits = self.people[mother].traits;
        let father = self
            .people
            .iter()
            .find(|p| p.name == father_name)
            .map(|p| (p.look, p.traits, p.profile));
        self.add(
            name,
            father.map(|f| f.2).unwrap_or(0),
            if sex == 1 {
                mother_look
            } else {
                father.map(|f| f.0).unwrap_or(mother_look)
            },
        );
        let child = self.people.last_mut().unwrap();
        child.adult = false;
        child.player = false;
        child.sex = sex;
        child.pos = pos;
        child.born = tick;
        child.parents = vec![mother_name.clone(), father_name.clone()];
        child.stage = 0;
        child.hunger = 20;
        child.thirst = 20;
        child.energy = 80;
        child.life.age = 0;
        child.life.height = 52;
        child.traits = [
            ((mother_traits[0] as u16 + father.map(|f| f.1[0] as u16).unwrap_or(0)) / 2) as u8,
            ((mother_traits[1] as u16 + father.map(|f| f.1[1] as u16).unwrap_or(0)) / 2) as u8,
            if sex == 1 { 1 } else { 0 },
            1,
            1,
            1,
        ];
        child.action = format!("No colo de {mother_name}");
        let child_name = child.name.clone();
        child.note(
            tick,
            &format!("Nasci. Minha mãe é {mother_name} e meu pai é {father_name}."),
        );
        self.people[mother].due = None;
        self.people[mother].next_child = tick + 500;
        self.people[mother].romance.insert(father_name.clone(), 0);
        self.people[mother].note(tick, &format!("Família · nasceu {child_name}."));
        if let Some(father) = self.people.iter_mut().find(|p| p.name == father_name) {
            father.note(tick, &format!("Família · nasceu {child_name}."));
        }
    }
    fn raise(&mut self) {
        let tick = self.tick;
        let tiles = self.tiles.clone();
        let parents: Vec<_> = self
            .people
            .iter()
            .map(|p| {
                (
                    p.name.clone(),
                    p.pos,
                    p.hp > 0,
                    p.life.identity.clone(),
                    p.prompt.clone(),
                    p.traits,
                    p.bag[0],
                )
            })
            .collect();
        for i in 0..self.people.len() {
            if self.people[i].adult || self.people[i].hp <= 0 {
                continue;
            }
            let lived = tick.saturating_sub(self.people[i].born);
            let stage = stage_of(lived);
            if stage != self.people[i].stage {
                self.people[i].stage = stage;
                self.mark_growth(i, &parents, &tiles);
            }
            self.people[i].life.age = stage_age(self.people[i].stage);
            if stage >= 4 {
                self.become_adult(i, &parents);
            }
        }
    }
    fn mark_growth(
        &mut self,
        i: usize,
        parents: &[(String, usize, bool, life::Identity, String, [u8; 6], u8)],
        tiles: &[u8],
    ) {
        let tick = self.tick;
        let stage = self.people[i].stage;
        let name = self.people[i].name.clone();
        let pos = self.people[i].pos;
        let mother = self.people[i].parents.first().cloned().unwrap_or_default();
        let father = self.people[i].parents.get(1).cloned().unwrap_or_default();
        let taste = taste_near(pos, tiles, self.people[i].sex);
        if !self.people[i].tastes.iter().any(|t| t == &taste) {
            self.people[i].tastes.push(taste.clone());
            self.people[i].tastes.truncate(6);
        }
        if let Some(parent) = parents.iter().find(|p| p.0 == mother && p.2) {
            if parent.6 > 0 {
                self.people[i].hunger = self.people[i].hunger.saturating_sub(8);
            }
            if parent.4.to_lowercase().contains("não caç")
                || parent.4.to_lowercase().contains("nao cac")
            {
                let avoid = "comida sem caça".to_string();
                if !self.people[i].tastes.contains(&avoid) {
                    self.people[i].tastes.push(avoid);
                }
            }
            self.people[i].traits[3] = self.people[i].traits[3].max(parent.5[3].saturating_sub(1));
            self.people[i].traits[4] =
                ((self.people[i].traits[4] as u16 + parent.5[4] as u16) / 2) as u8;
        }
        let line = match stage {
            1 => format!("Cresci e virei bebê. Gostei de {taste}, perto de {mother}."),
            2 => format!(
                "Cresci e virei criança. Passei a gostar de {taste} e a copiar o jeito de {father}."
            ),
            3 => format!(
                "Cresci e virei jovem. Minha história já tem gostos: {}.",
                self.people[i].tastes.join(", ")
            ),
            _ => format!("Cresci. Agora sou {}.", stage_name(stage)),
        };
        self.people[i].note(tick, &line);
        self.people[i].life.height = match stage {
            1 => 74,
            2 => 112,
            3 => 148,
            _ => self.people[i].life.height,
        };
        for parent_name in [mother, father] {
            if let Some(parent) = self.people.iter_mut().find(|p| p.name == parent_name) {
                parent.note(
                    tick,
                    &format!("Família · {name} cresceu e agora é {}.", stage_name(stage)),
                );
            }
        }
    }
    fn become_adult(
        &mut self,
        i: usize,
        parents: &[(String, usize, bool, life::Identity, String, [u8; 6], u8)],
    ) {
        if self.people[i].adult {
            return;
        }
        let mother = self.people[i].parents.first().cloned().unwrap_or_default();
        let father = self.people[i].parents.get(1).cloned().unwrap_or_default();
        let mother_id = parents
            .iter()
            .find(|p| p.0 == mother)
            .map(|p| p.3.clone())
            .unwrap_or_default();
        let father_id = parents
            .iter()
            .find(|p| p.0 == father)
            .map(|p| p.3.clone())
            .unwrap_or_default();
        let seed = self.people[i].name.bytes().fold(self.tick, |a, b| {
            a.wrapping_mul(33).wrapping_add(b as usize)
        });
        let mut points = [0u8; 12];
        for (slot, point) in points.iter_mut().enumerate() {
            let mix = (mother_id.points[slot] as usize
                + father_id.points[slot] as usize
                + (seed >> slot) % 2)
                / 2;
            *point = mix.min(5) as u8;
        }
        while points.iter().map(|p| *p as u16).sum::<u16>() > 30 {
            if let Some(high) = points.iter_mut().max() {
                *high = high.saturating_sub(1);
            }
        }
        let tastes = self.people[i].tastes.clone();
        let goal = if tastes
            .iter()
            .any(|t| t.contains("minério") || t.contains("pedra"))
        {
            2
        } else if tastes.iter().any(|t| t.contains("caça"))
            && !tastes.iter().any(|t| t.contains("sem caça"))
        {
            3
        } else if tastes
            .iter()
            .any(|t| t.contains("rio") || t.contains("vale"))
        {
            1
        } else {
            mother_id.goal
        };
        let value = if tastes
            .iter()
            .any(|t| t.contains("família") || t.contains("fruta"))
        {
            3
        } else {
            father_id.value
        };
        let belief = format!(
            "Cresci com {mother} e {father}. Gosto de {}.",
            if tastes.is_empty() {
                "aprender com o vale".into()
            } else {
                tastes.join(", ")
            }
        );
        let child_word = if self.people[i].sex == 1 {
            "filha"
        } else {
            "filho"
        };
        let prompt = format!(
            "Sou {child_word} de {mother} e {father}. Na infância {}. Hoje quero seguir meu próprio caminho no vale.",
            if tastes.is_empty() {
                "observei meus pais".into()
            } else {
                format!("gostei de {}", tastes.join(" e "))
            }
        );
        let tick = self.tick;
        let person = &mut self.people[i];
        person.adult = true;
        person.stage = 4;
        person.life.age = 18;
        person.life.height = person.life.height.max(152);
        person.life.identity.points = points;
        person.life.identity.goal = goal;
        person.life.identity.value = value;
        person.life.identity.belief = belief.chars().take(120).collect();
        person.prompt = prompt.chars().take(1500).collect();
        person.born = tick;
        person.note(
            tick,
            &format!(
                "Adulto · formei minha personalidade. {}",
                person.life.identity.belief
            ),
        );
    }
}

fn taste_near(pos: usize, tiles: &[u8], sex: u8) -> String {
    let tile = tiles.get(pos).copied().unwrap_or(0);
    match tile {
        1 => "a água do rio".into(),
        2 | 8 => "fruta doce".into(),
        3 => "a sombra das árvores".into(),
        4 => "pedras e o chão duro".into(),
        6 | 9 => "o abrigo da família".into(),
        _ if sex == 1 => "explorar o vale".into(),
        _ => "andar pelo vale".into(),
    }
}

impl Person {
    pub fn act_child(&mut self, t: usize, m: &mut [u8], mother_pos: Option<usize>) {
        life::physiology(self, t);
        self.life.age = stage_age(self.stage);
        if self.hp <= 0 {
            self.action = "Fim da infância".into();
            self.note(t, "Fim da vida · a infância não resistiu.");
            return;
        }
        self.touch_visit();
        self.mark_cell(t);
        if self.hunger > 35 {
            self.hunger = (self.hunger - 2).max(18);
        }
        if self.thirst > 35 {
            self.thirst = (self.thirst - 2).max(18);
        }
        if self.energy < 30 {
            self.energy = (self.energy + 2).min(70);
        }
        let Some(home) = mother_pos else {
            self.action = format!("Crescendo · {}", stage_name(self.stage));
            return;
        };
        if self.stage == 0 {
            self.pos = home;
            self.action = "No colo da mãe".into();
            return;
        }
        if distance(self.pos, home) > if self.stage == 1 { 1 } else { 3 }
            && let Some(q) = route(self.pos, m, |q| distance(q, home) <= 1)
        {
            self.pos = q;
            self.action = if self.stage == 1 {
                "Seguindo a mãe".into()
            } else {
                "Voltando para a família".into()
            };
            return;
        }
        self.action = match self.stage {
            1 => "Brincando perto da mãe".into(),
            2 => "Aprendendo com a família".into(),
            _ => "Formando meu jeito".into(),
        };
    }
}
