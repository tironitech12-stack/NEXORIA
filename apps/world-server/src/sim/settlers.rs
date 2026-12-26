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
            let center = index(160 + k % 5 * 64, 64 + k / 5 * 128);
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
        // Anchor each call to the next free resident, even when other models have pending replies.
        let anchor = (0..n).map(|k| (start + k) % n).find(|&i| {
            let a = &self.people[i];
            free(a, self.tick) && a.life.dialogue.as_ref().is_none_or(|d| d.listener == i)
        });
        let Some(anchor) = anchor else { return group };
        let model = &self.people[anchor].model;
        for (priority, i) in turns
            .into_iter()
            .take(5)
            .map(|(_, i)| (true, i))
            .chain((0..n).map(|k| (false, (start + k) % n)))
        {
            if !priority {
                *cursor = (i + 1) % n;
            }
            if self.people[i].life.dialogue.is_some() && !priority && i != anchor {
                continue;
            }
            if !free(&self.people[i], self.tick) || group.iter().any(|row: &Value| row["id"] == i) {
                continue;
            }
            // Conversa privada com jogador nunca divide o pedido com outra pessoa.
            let private = |k: usize| {
                let life = &self.people[k].life;
                !life.player_chat.is_empty() || !life.shade.tips.is_empty()
            };
            if i != anchor && (private(i) || private(anchor)) {
                if !priority {
                    *cursor = i;
                    break;
                }
                continue;
            }
            if &self.people[i].model != model {
                if !priority {
                    *cursor = i;
                    break;
                }
                continue;
            }
            let near = {
                let a = &self.people[i];
                self.people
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
                    .map(|(j, b)| json!([j, b.name, a.ties.get(&b.name), a.trust.get(&b.name)]))
            };
            let born = self.people[i].born;
            let dialogue = self.people[i].life.dialogue.clone();
            let acordo = self.people[i].life.pact.as_ref().map(|p| p.with.clone());
            // O grupo inteiro vai na mesma consulta e dela saem falas entre moradores.
            let mut row = self.mind_context(i);
            schemes::guide::hush(&mut row);
            if let Some(obj) = row.as_object_mut() {
                if let Value::Object(plot) = self.plot_context(i) {
                    obj.extend(plot);
                }
                obj.insert("id".into(), json!(i));
                obj.insert("born".into(), json!(born));
                obj.insert("dialogo".into(), json!(dialogue));
                obj.insert("vizinho".into(), json!(near));
                obj.insert("acordo".into(), json!(acordo));
            }
            // Quem guarda conversa de jogador ou decide em particular (sem ninguém para ouvir),
            // ou conversa sem levar os segredos ao pedido. Alterna para fazer as duas coisas.
            if private(i) && let Some(obj) = row.as_object_mut() {
                let talking = !obj["dialogo"].is_null();
                if talking || (!obj["vizinho"].is_null() && (self.tick / 360).is_multiple_of(2)) {
                    for k in ["conversas_com_jogador", "conselhos_sobre_tramas", "possibilidades"] {
                        obj.remove(k);
                    }
                } else {
                    obj.insert("vizinho".into(), Value::Null);
                }
            }
            group.push(row);
            if group.len() == 16 {
                break;
            }
        }
        group
    }

    pub(crate) fn mind_context(&self, i: usize) -> Value {
        let a = &self.people[i];
        let (rain, air) = life::weather(self.tick);
        let (rain_before, air_before) = life::weather(self.tick.saturating_sub(60));
        let hour = self.tick % 1440 / 60;
        let clip = |s: &str, n: usize| s.chars().take(n).collect::<String>();
        let mut known: Vec<_> = a
            .ties
            .iter()
            .map(|(name, meetings)| {
                json!({
                    "nome": name,
                    "encontros": meetings,
                    "confianca": a.trust.get(name).copied().unwrap_or(0),
                    "parceiro": a.life.partners.iter().any(|p| p == name),
                })
            })
            .collect();
        known.sort_by_key(|v| std::cmp::Reverse(v["encontros"].as_u64().unwrap_or(0)));
        known.truncate(24);
        let mut seen: Vec<_> = a
            .atlas
            .iter()
            .enumerate()
            .filter(|(_, cell)| cell.seen)
            .collect();
        seen.sort_by_key(|(_, cell)| std::cmp::Reverse(cell.last));
        let mapa: Vec<_> = seen
            .into_iter()
            .take(16)
            .map(|(id, cell)| {
                format!(
                    "{} dia {}: {}",
                    atlas::cell_name(id),
                    cell.last / 1440 + 1,
                    atlas::summary(cell)
                )
            })
            .collect();
        let resultados: Vec<_> = a
            .life
            .outcomes
            .iter()
            .take(12)
            .map(|(name, (score, at))| json!({"com": name, "saldo": score, "quando": at}))
            .collect();
        json!({
            "nome": a.name,
            "perfil": clip(&a.prompt, 700),
            "traços": a.traits,
            "vida_fome_sede_energia": [a.hp, a.hunger, a.thirst, a.energy],
            "atividade": a.action,
            "bolsa": a.bag,
            "pedras": a.stone,
            "abrigo": a.home.is_some(),
            "ferramentas": a.tools,
            "faca": a.knife,
            "machado": a.axe,
            "fornalha": a.furnace.is_some(),
            "pomar": a.life.garden.is_some(),
            "roupa": a.clothes,
            "fogo": a.fire,
            "setor": atlas::pos_name(a.pos),
            "meta": a.focus,
            "objetivo": a.focus,
            "motivo": a.life.cause,
            "plano_curto": a.life.short_plan,
            "plano_longo": a.life.ambition,
            "estrategia": a.life.strategy,
            "ambicao": a.life.ambition,
            "medo_alegria_estresse": [a.life.fear, a.life.joy, a.life.stress],
            "frustracao": a.life.frustration,
            "confianca_propria": a.life.confidence,
            "sentimento": a.life.feeling(),
            "parcerias": a.life.partners,
            "combinado": a.life.pact.as_ref().map(|p| json!({"com": p.with, "tarefa": p.task, "meta": p.goal})),
            "seguindo": a.lead,
            "professor": a.life.teacher,
            "traido_por": a.life.betrayed,
            "conhecidos": known,
            "outros": self.company(i),
            "habilidades": a.life.skills,
            "talentos": a.life.specialty,
            "talento": a.life.specialty,
            "marcos": a.life.milestones.iter().take(20).map(|(t, p, event)| {
                format!("Dia {} em {}: {}", t / 1440 + 1, atlas::pos_name(*p), clip(event, 140))
            }).collect::<Vec<_>>(),
            "memorias": a.log.iter().take(32).map(|s| clip(s, 180)).collect::<Vec<_>>(),
            "arquivo": ({
                let mut past = a.life.archive.iter().take(100).collect::<Vec<_>>();
                past.sort_by_cached_key(|line| {
                    let lower = line.to_lowercase();
                    let emotional = ["trai", "perdi", "ajud", "promet", "medo", "morreu"].iter().any(|w| lower.contains(w));
                    let relevant = a.life.pact.as_ref().is_some_and(|p| line.contains(&p.with))
                        || a.life.partners.iter().any(|name| line.contains(name));
                    std::cmp::Reverse(2 * relevant as u8 + emotional as u8)
                });
                past.into_iter().take(8).map(|s| clip(s, 160)).collect::<Vec<_>>()
            }),
            "decisoes": a.life.decisions.iter().take(24).map(|s| clip(s, 180)).collect::<Vec<_>>(),
            "ultima_decisao": a.life.decisions.front(),
            "conversas": a.chat.iter().take(12).map(|s| clip(s, 220)).collect::<Vec<_>>(),
            "conversas_com_jogador": a.life.player_chat.iter().take(8).map(|s| clip(s, 220)).collect::<Vec<_>>(),
            "ultima_fala": a.life.last_line,
            "resultados": resultados,
            "mapa": mapa,
            "descobertas": a.journal.learned,
            "itens": a.goods,
            "obras": a.business.creations.iter().rev().take(8).map(|c| c.design.name.clone()).collect::<Vec<_>>(),
            "projeto": a.business.idea.as_ref().map(|d| d.name.clone()),
            "projetos_esperando_peças": a.business.pending(),
            "já_testei_e_não_funciona": a.business.refuted,
            "moedas": a.coins,
            "ferido": a.life.wound > 0,
            "doente": a.sick,
            "sono": a.life.sleep,
            "dor": a.life.pain,
            "perigo": a.life.danger,
            "caverna": a.in_cave(&self.tiles),
            "dia": self.tick / 1440 + 1,
            "hora": hour,
            "noite": !(6..20).contains(&hour),
            "chuva": rain,
            "chuva_antes": rain_before,
            "temperatura_ar": air,
            "temperatura_antes": air_before,
            "clima_mudou": rain != rain_before || air != air_before,
            "temperatura_corpo": a.life.temperature,
            "familia": {"pais": a.parents, "fase": a.stage},
            "gostos": a.tastes,
        })
    }

    pub(crate) fn vale_context(&self) -> Value {
        let (rain, air) = life::weather(self.tick);
        let (rain_before, air_before) = life::weather(self.tick.saturating_sub(60));
        let hour = self.tick % 1440 / 60;
        let civ = self.civilization();
        json!({
            "dia": self.tick / 1440 + 1,
            "hora": hour,
            "noite": !(6..20).contains(&hour),
            "chuva": rain,
            "chuva_antes": rain_before,
            "temperatura": air,
            "temperatura_antes": air_before,
            "clima_mudou": rain != rain_before || air != air_before,
            "vivos": self.people.iter().filter(|p| p.hp > 0).count(),
            "historia": civ["history"],
            "estado_do_vale": civ["status"],
            "era": civ["era"],
            "obras": self.buildings.iter().rev().take(16).map(|b| json!({
                "obra": b.work,
                "quem": b.builder,
                "dono": b.owner,
            })).collect::<Vec<_>>(),
        })
    }
    pub(crate) fn enact(&mut self, task: &Value, result: &Value) -> usize {
        let Some(rows) = result["decisoes"].as_array() else {
            return 0;
        };
        let mut accepted = std::collections::BTreeSet::new();
        let mut speech = vec![];
        for row in rows {
            let Some(i) = row["id"].as_u64().map(|i| i as usize) else {
                continue;
            };
            let Some(a) = self.people.get(i) else {
                continue;
            };
            if !free(a, self.tick) || accepted.contains(&i) {
                continue;
            }
            let Some(orig) = task["grupo"].as_array().and_then(|g| {
                g.iter()
                    .find(|v| v["id"] == i && v["nome"] == a.name && v["born"] == a.born)
            }) else {
                continue;
            };
            let mut goal = row["acao"].as_str().unwrap_or("").to_string();
            if !matches!(
                goal.as_str(),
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
            if goal == "pescar" && !cognition::keep_fishing(a) {
                goal = if a.home.is_some() && a.axe {
                    "construir".into()
                } else {
                    "madeira".into()
                };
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
                    accepted.insert(i);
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
            a.focus = goal.clone();
            a.until = self.tick + 180;
            a.target = None;
            a.life.ai_goal = goal.clone();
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
                speech.push((i, j, row, goal.clone()));
            }
            // A trama anda à parte: se for escolhida, `pursue` conduz; se não, vale a ação acima.
            self.heed(i, orig, row, task["model"].as_str().unwrap_or("GPT"));
            accepted.insert(i);
        }
        let mut spoken = std::collections::BTreeSet::new();
        for (i, j, row, goal) in speech {
            if spoken.contains(&i) || spoken.contains(&j) {
                continue;
            }
            self.turn(i, j, row, &goal);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_chat_is_consulted_alone() {
        let mut w = Land::new(518, false);
        for n in ["Ana", "Davi", "Lia", "Noa"] {
            w.add(n, 0, 0);
        }
        w.people[1].life.player_chat.push_front("Você  ·  guarde este segredo".into());
        let (mut cursor, mut seen) = (0, std::collections::BTreeSet::new());
        for _ in 0..6 {
            let group = w.round(&mut cursor);
            let alone = group.iter().any(|r| r["id"] == 1);
            assert!(!alone || group.len() == 1);
            let speaks = alone && !(group[0]["vizinho"].is_null() && group[0]["dialogo"].is_null());
            assert!(!speaks || !json!(group).to_string().contains("guarde este segredo"));
            w.tick += 360;
            assert!(alone || !json!(group).to_string().contains("guarde este segredo"));
            seen.extend(group.iter().map(|r| r["id"].as_u64().unwrap()));
        }
        assert_eq!(seen.len(), 4);
    }
    #[test]
    fn decision_context_keeps_memory_and_partnerships() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w.people[0].life.partners.push("Bia".into());
        w.people[0].life.short_plan = "Pescar para guardar comida".into();
        w.people[0].life.ambition = "Ter reserva para o inverno".into();
        w.people[0]
            .log
            .push_front("Fiz parceria com Bia depois de uma troca.".into());
        w.people[0]
            .life
            .decisions
            .push_front("Decidi pescar · preciso de comida".into());
        w.people[0].ties.insert("Bia".into(), 3);
        w.people[0]
            .life
            .archive
            .push_front("Bia pediu ajuda para o abrigo.".into());
        for i in 0..12 {
            w.people[0]
                .life
                .archive
                .push_front(format!("Dia {i} no vale"));
        }
        let ctx = w.mind_context(0);
        assert!(ctx.get("lembrancas").is_none());
        assert_eq!(ctx["arquivo"].as_array().unwrap().len(), 8);
        assert_eq!(ctx["parcerias"][0], "Bia");
        assert_eq!(ctx["plano_curto"], "Pescar para guardar comida");
        assert_eq!(ctx["plano_longo"], "Ter reserva para o inverno");
        assert!(ctx["memorias"][0].as_str().unwrap().contains("Bia"));
        assert!(ctx["decisoes"][0].as_str().unwrap().contains("pescar"));
        assert!(ctx["arquivo"][0].as_str().unwrap().contains("abrigo"));
        assert!(ctx["conhecidos"][0]["parceiro"] == true);
        assert!(ctx["outros"].is_array());
        let mut cursor = 0;
        let group = w.round(&mut cursor);
        assert_eq!(group[0]["parcerias"][0], "Bia");
        assert!(group[0]["vale"].is_null());
        let vale = w.vale_context();
        assert_eq!(vale["chuva"], json!(life::weather(w.tick).0));
        assert!(vale["historia"].is_array());
        assert!(vale["clima_mudou"].is_boolean());
    }
    #[test]
    fn group_answer_may_carry_a_plot_without_changing_the_action() {
        let mut w = Land::new(518, false);
        w.add("Iara", 0, 0);
        w.tick = 50;
        let row = w.round(&mut 0).remove(0);
        assert!(row["possibilidades"].is_array() && row["temperamento"]["honra"].is_u64());
        let task = json!({"model": "teste", "grupo": [row]});
        let result =
            json!({"decisoes":[{"id":0,"acao":"explorar","motivo":"x","trama":"matar:Ninguém"}]});
        assert_eq!(w.enact(&task, &result), 1);
        assert_eq!(w.people[0].focus, "explorar");
        assert!(w.people[0].life.shade.scheme.is_none());
        assert_eq!(w.people[0].life.shade.minded, 50);
    }
    #[test]
    fn full_pantry_stops_repeat_fishing() {
        let mut w = Land::new(518, false);
        w.add("Iara", 0, 0);
        w.people[0].hp = 100;
        w.people[0].home = Some(10);
        w.people[0].axe = true;
        w.people[0].knife = true;
        w.people[0].hunger = 10;
        w.people[0].goods.insert("Peixe".into(), 8);
        let task = json!({
            "model": "teste",
            "grupo": [{
                "id": 0,
                "nome": w.people[0].name,
                "born": w.people[0].born,
                "dialogo": w.people[0].life.dialogue,
                "acordo": w.people[0].life.pact.as_ref().map(|p| &p.with),
            }]
        });
        let result = json!({"decisoes":[{"id":0,"acao":"pescar","motivo":"quero mais peixe"}]});
        assert_eq!(w.enact(&task, &result), 1);
        assert_eq!(w.people[0].focus, "construir");
    }
}
