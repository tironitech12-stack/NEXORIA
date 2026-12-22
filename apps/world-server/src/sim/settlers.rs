use super::*;
use serde_json::{Value, json};

const NAMES: [&str; 50] = [
    "Ayla", "Bento", "Clara", "Davi", "Eva", "Félix", "Gaia", "Hugo", "Íris", "Jonas", "Kiara",
    "Levi", "Maia", "Noé", "Olívia", "Pedro", "Rosa", "Saulo", "Tainá", "Vicente", "Yara", "Zeca",
    "Alba", "Bruno", "Cecília", "Dante", "Elisa", "Fábio", "Gabi", "Heitor", "Isa", "Júlio",
    "Lara", "Mateus", "Nina", "Otávio", "Pilar", "Ravi", "Sara", "Teo", "Valéria", "Will", "Zara",
    "Ari", "Dora", "Caio", "Flora", "Inácio", "Luísa", "Mauro",
];
const TEMPER: [&str; 10] = [
    "Sou paciente e ensino quem pede ajuda",
    "Desconfio de promessas e prefiro trocas justas",
    "Aceito riscos para aprender coisas novas",
    "Cuido primeiro de quem está em perigo",
    "Gosto de liderar e dividir tarefas",
    "Prefiro trabalhar em silêncio e observar",
    "Busco amigos e resolvo conflitos com conversa",
    "Planejo reservas antes de sair de casa",
    "Quero superar meus rivais sem depender deles",
    "Valorizo liberdade e ajudo viajantes",
];
const DREAM: [&str; 5] = [
    "cultivar um pomar e repartir frutas",
    "explorar cavernas e aprender a minerar",
    "construir pontes e ligar aldeias",
    "pescar e negociar alimentos",
    "fabricar ferramentas e abrir uma oficina",
];

fn free(a: &Person, t: usize) -> bool {
    a.hp > 0
        && a.manual.is_empty()
        && !a.life.explicit_stop
        && a.walk.is_none()
        && a.hail_who.is_none()
        && a.dismantle.is_none()
        && !(a.focus == "conversa" && a.until > t)
}

impl Land {
    pub(crate) fn settle_fifty(&mut self) {
        if self.village.settled {
            return;
        }
        let mut sites: Vec<_> = (0..AREA)
            .filter(|&p| {
                self.tiles[p] == 0
                    && adjacent(p).any(|q| self.tiles[q] == 1)
                    && adjacent(p).any(|q| self.tiles[q] == 0)
                    && self.people.iter().all(|a| a.pos != p)
            })
            .collect();
        for (k, duo) in NAMES.chunks(2).enumerate() {
            let center = index(32 + k % 5 * 64, 64 + k / 5 * 128);
            let valid = |p: usize| self.tiles[p] == 0 && self.people.iter().all(|a| a.pos != p);
            let pair = |p| adjacent(p).find(|&q| valid(q)).map(|q| (p, q));
            let (p, q) = sites
                .iter()
                .copied()
                .filter(|&p| valid(p))
                .filter_map(pair)
                .min_by_key(|&(p, _)| distance(p, center))
                .or_else(|| {
                    (0..AREA)
                        .filter(|&p| valid(p))
                        .filter_map(pair)
                        .min_by_key(|&(p, _)| distance(p, center))
                })
                .expect("habitable valley");
            sites.retain(|&r| distance(r, p) > 20);
            for (j, base) in duo.iter().enumerate() {
                let i = k * 2 + j;
                let mut name = base.to_string();
                while self
                    .people
                    .iter()
                    .any(|a| a.name.eq_ignore_ascii_case(&name))
                {
                    name.push_str(" Sol")
                }
                self.add(&name, i % 3, i % 4);
                let a = self.people.last_mut().unwrap();
                a.pos = if j == 0 { p } else { q };
                a.sex = (1 - j) as u8;
                a.hunger = 12;
                a.thirst = 10;
                a.traits = std::array::from_fn(|n| ((i >> n) % 4) as u8);
                a.prompt = format!("{}. Quero {}.", TEMPER[i % 10], DREAM[(i / 10 + i) % 5]);
                a.life.ambition = DREAM[(i / 10 + i) % 5].into();
                if i % 10 == [1, 4, 7, 2, 9][i / 10] {
                    a.life.intrigue = true;
                    a.life.ambition = [
                        "controlar o comércio clandestino de madeira e cobrar favores",
                        "dominar as minas e esconder as melhores jazidas dos rivais",
                        "formar uma rede de informantes e vender segredos do vale",
                        "acumular alimentos e explorar a dependência dos vizinhos",
                        "tomar o comando do submundo dividindo alianças rivais",
                    ][i / 10]
                        .into();
                    a.prompt = format!(
                        "Sou mesquinho e manipulador. Finjo amizade por interesse. Quero {}.",
                        a.life.ambition
                    );
                }
                a.life.identity.goal = (i % 4) as u8;
                a.life.identity.value = ((i / 4) % 4) as u8;
                a.life.short_plan = a.life.ambition.clone();
                a.life.strategy = a.prompt.chars().take(120).collect();
                a.bag[0] = 3;
            }
        }
        self.village.settled = true;
        println!(
            "Vale: 50 novos moradores, {} personagens",
            self.people.len()
        );
    }

    pub(crate) fn round(&self, cursor: &mut usize) -> Vec<Value> {
        let n = self.people.len();
        let mut group = vec![];
        let mut turns: Vec<_> = self
            .people
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let d = a.life.dialogue.as_ref()?;
                (d.listener == i).then_some((d.at, i))
            })
            .collect();
        turns.sort_unstable();
        let start = *cursor;
        for (priority, i) in turns
            .into_iter()
            .take(5)
            .map(|(_, i)| (true, i))
            .chain((0..n).map(|k| (false, (start + k) % n)))
        {
            if !priority {
                *cursor = (i + 1) % n;
            }
            if self.people[i].life.dialogue.is_some() && !priority {
                continue;
            }
            let a = &self.people[i];
            if !free(a, self.tick) || (a.player && !a.model.is_empty()) {
                continue;
            }
            let near = self
                .people
                .iter()
                .enumerate()
                .filter(|(j, b)| {
                    *j != i
                        && free(b, self.tick)
                        && b.life.dialogue.is_none()
                        && b.life.pact.is_none()
                        && self.can_hear(i, *j)
                })
                .min_by_key(|(_, b)| distance(a.pos, b.pos))
                .map(|(j, b)| json!([j, b.name, a.ties.get(&b.name), a.trust.get(&b.name)]));
            group.push(json!({
                "id":i,"born":a.born,"nome":a.name,"perfil":a.prompt.chars().take(180).collect::<String>(),
                "traços":a.traits,"vida_fome_sede_energia":[a.hp,a.hunger,a.thirst,a.energy],
                "atividade":a.action,"bolsa":a.bag,"abrigo":a.home.is_some(),"ferramentas":a.tools,
                "dialogo":a.life.dialogue,"vizinho":near,"setor":atlas::pos_name(a.pos),"meta":a.focus,
                "ambicao":a.life.ambition,"medo_alegria_estresse":[a.life.fear,a.life.joy,a.life.stress],
                "lembrancas":a.log.iter().take(2).map(|s|s.chars().take(100).collect::<String>()).collect::<Vec<_>>(),
                "ultima_decisao":a.life.decisions.front(),"traido_por":a.life.betrayed,
                "talento":a.life.specialty,"moedas":a.coins,"acordo":a.life.pact.as_ref().map(|p|&p.with)
            }));
            if group.len() == 16 {
                break;
            }
        }
        group
    }
    pub(crate) fn enact(&mut self, task: &Value, result: &Value) -> usize {
        let Some(rows) = result["decisoes"].as_array() else {
            return 0;
        };
        let mut accepted = BTreeMap::new();
        let mut speech = vec![];
        for row in rows {
            let Some(i) = row["id"].as_u64().map(|i| i as usize) else {
                continue;
            };
            let Some(a) = self.people.get(i) else {
                continue;
            };
            if !free(a, self.tick) || accepted.contains_key(&i) {
                continue;
            }
            let Some(orig) = task["grupo"].as_array().and_then(|g| {
                g.iter()
                    .find(|v| v["id"] == i && v["nome"] == a.name && v["born"] == a.born)
            }) else {
                continue;
            };
            let goal = row["acao"].as_str().unwrap_or("");
            if !matches!(
                goal,
                "explorar"
                    | "madeira"
                    | "construir"
                    | "minerar"
                    | "pescar"
                    | "descansar"
                    | "caçar"
                    | "ficar"
                    | "caverna"
            ) {
                continue;
            }
            let why: String = row["motivo"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(110)
                .collect();
            if orig["dialogo"] != json!(a.life.dialogue) {
                continue;
            }
            let partner = row["aliado"]
                .as_u64()
                .filter(|j| orig["vizinho"][0] == *j)
                .map(|j| j as usize);
            if orig["acordo"] != json!(a.life.pact.as_ref().map(|p| &p.with)) {
                continue;
            }
            if a.life.pact.is_some() {
                if a.life.intrigue && row["trair"] == true {
                    self.break_pact(i);
                } else {
                    let mind = task["model"].as_str().unwrap_or("GPT").to_string();
                    let pact = self.people[i]
                        .life
                        .pact
                        .as_ref()
                        .map(|p| p.task.clone())
                        .unwrap_or_default();
                    self.people[i].life.mind = mind;
                    self.people[i].life.short_plan = why.clone();
                    if !pact.is_empty() {
                        self.people[i].life.strategy = pact;
                    }
                    self.people[i].trace(self.tick, &format!("Decidi honrar o acordo · {why}"));
                    accepted.insert(i, goal);
                    continue;
                }
            }
            let a = &mut self.people[i];
            if let Some(aim) = row["ambicao"].as_str().filter(|s| !s.trim().is_empty()) {
                a.life.ambition = aim.chars().take(100).collect();
            }
            a.life.mind = task["model"].as_str().unwrap_or("GPT").into();
            a.life.short_plan = row["plano_curto"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(why.as_str())
                .chars()
                .take(140)
                .collect();
            a.life.strategy = row["estrategia"]
                .as_str()
                .or_else(|| row["plano_longo"].as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(a.life.ambition.as_str())
                .chars()
                .take(160)
                .collect();
            if let Some(long) = row["plano_longo"].as_str().filter(|s| !s.trim().is_empty()) {
                a.life.ambition = long.chars().take(100).collect();
            }
            a.focus = goal.into();
            a.until = self.tick + 180;
            a.target = None;
            a.life.ai_goal = goal.into();
            a.life.ai_until = a.until;
            if goal == "construir" {
                a.grow(self.tick);
            }
            let msg = format!(
                "{} · Decidi {goal} · {why}",
                task["model"].as_str().unwrap_or("GPT")
            );
            a.trace(self.tick, &msg);
            a.note(self.tick, &msg);
            if let Some(j) = a.life.dialogue.as_ref().map(|d| d.speaker).or(partner) {
                speech.push((i, j, row, goal));
            }
            accepted.insert(i, goal);
        }
        let mut spoken = std::collections::BTreeSet::new();
        for (i, j, row, goal) in speech {
            if spoken.contains(&i) || spoken.contains(&j) {
                continue;
            }
            self.turn(i, j, row, goal);
            spoken.insert(i);
            spoken.insert(j);
        }
        accepted.len()
    }

    fn break_pact(&mut self, i: usize) {
        let a = &self.people[i];
        let Some(pact) = &a.life.pact else { return };
        let Some(j) = self.people.iter().position(|b| {
            b.name == pact.with
                && b.hp > 0
                && b.life.pact.as_ref().is_some_and(|p| p.with == a.name)
        }) else {
            return;
        };
        let name = a.name.clone();
        let other = pact.with.clone();
        self.people[i].note(
            self.tick,
            &format!("Usei a confiança de {other}. Agora sigo meu próprio plano."),
        );
        let b = &mut self.people[j];
        b.life.betrayed = Some(name.clone());
        b.trust.insert(name.clone(), 0);
        b.note(
            self.tick,
            &format!("{name} me abandonou no meio do acordo. Vou lembrar disso."),
        );
        for x in [i, j] {
            let p = &mut self.people[x];
            p.life.pact = None;
            p.seek.clear();
            p.seek_cell = None;
            if p.manual.is_empty() && p.walk.is_none() {
                p.until = self.tick;
                p.focus.clear();
            }
        }
    }
}
