use super::*;
use serde_json::Value;
use std::{
    io::Write,
    process::{Command, Stdio},
};
pub struct Advisor {
    pub models: Vec<String>,
    pub status: String,
    owner: Option<String>,
    tx: mpsc::SyncSender<Value>,
    rx: mpsc::Receiver<(Value, Value)>,
    next: Instant,
    chat_pending: Option<(String, usize)>,
}
impl Advisor {
    pub fn new() -> Self {
        let owner = std::env::var("NEXORIA_OWNER")
            .ok()
            .filter(|_| std::env::var_os("OPENAI_API_KEY").is_some());
        Self::worker(owner, None)
    }
    pub fn can_connect(&self, key: &str) -> bool {
        self.owner.as_deref().is_none_or(|v| v == key)
    }
    pub fn adopt(&mut self, key: String) {
        if self.owner.is_none() {
            self.owner = Some(key);
        }
    }
    pub fn local_ready(&self) -> bool {
        !self.models.is_empty()
    }
    pub fn hosted(owner: String) -> Self {
        Self::worker(Some(owner), None)
    }
    pub fn session(owner: String, token: String) -> Self {
        Self::worker(Some(owner), Some(token))
    }
    fn worker(owner: Option<String>, token: Option<String>) -> Self {
        let (tx, jobs) = mpsc::sync_channel::<Value>(1);
        let (out, rx) = mpsc::channel();
        let mut status = "IA local".to_string();
        if owner.is_some() || ollama_up() {
            status = "Consultando modelos…".into();
            thread::spawn(move || {
                while let Ok(task) = jobs.recv() {
                    let answer = call(&task, token.as_deref()).unwrap_or(Value::Null);
                    if out.send((task, answer)).is_err() {
                        break;
                    }
                }
            });
            let _ = tx.send(json!({}));
        }
        Self {
            models: vec![],
            owner,
            tx,
            rx,
            next: Instant::now(),
            chat_pending: None,
            status,
        }
    }
    pub fn allowed(&self, key: &str) -> bool {
        self.owner.as_deref() == Some(key)
    }
    pub fn pending(&self) -> bool {
        self.chat_pending.is_some()
    }
    pub fn chat(&mut self, w: &Land, i: usize, text: &str) {
        let a = &w.people[i];
        if a.model.is_empty() || !self.models.contains(&a.model) {
            return;
        }
        if self.chat_pending.is_some() {
            self.status = "Consulta em andamento · resposta local".into();
            return;
        }
        let Some(entry) = a.chat.front() else { return };
        if entry
            .split_once('\n')
            .is_some_and(|(_, line)| line.contains("IA local  ·  Projeto livre"))
        {
            return;
        }
        let task = json!({"projeto_livre":a.business.idea,"criações":a.business.creations.iter().rev().take(6).collect::<Vec<_>>(),"pomar_em_crescimento":a.life.garden.is_some(),"ferido":a.life.wound>0,"clientes_presentes":a.customer,"chat":text,"model":a.model,"personalidade":a.prompt,"nome":a.name,"setor":atlas_name(a.pos),"atividade":a.action,"motivo":a.life.cause,"saúde":a.hp,"fome":a.hunger,"sede":a.thirst,"energia":a.energy,"saldo":a.coins,"preço":a.business.price,"frutas":a.bag[0],"madeira":a.bag[1],"fibras":a.bag[2],"pedras":a.stone,"itens":a.goods,"faca":a.knife,"machado":a.axe,"ferramentas":a.tools,"cabana":a.home.is_some(),"assoalho":a.floor,"eu":w.stance(i),"outros":w.company(i),"memórias":a.log.iter().take(8).collect::<Vec<_>>(),"lembranças":a.recall(text,1),"histórico":a.chat.iter().skip(1).take(5).collect::<Vec<_>>()});
        if self.tx.try_send(task).is_ok() {
            self.chat_pending = Some((entry.clone(), a.born));
            self.status = format!("{} respondendo…", a.model);
        } else {
            self.status = "Fila ocupada · resposta local".into()
        }
    }
    pub fn update(&mut self, w: &mut Land, accounts: &BTreeMap<String, usize>) {
        let id = self
            .owner
            .as_ref()
            .and_then(|key| accounts.get(key).copied());
        while let Ok((task, result)) = self.rx.try_recv() {
            if task.get("model").is_none() && task.get("chat").is_none() {
                if !result.is_array() {
                    self.status = if ollama_up() {
                        "IA do computador indisponível · IA local"
                    } else {
                        failure(&result)
                    }
                    .into();
                    continue;
                }
                self.models = serde_json::from_value(result).unwrap_or_default();
                self.status = if self.models.is_empty() {
                    "Sem modelos disponíveis · IA local"
                } else if self.owner.is_some() {
                    "Modelos disponíveis"
                } else {
                    "IA do computador disponível"
                }
                .into();
                continue;
            }
            if task.get("council").is_some() {
                let Some(i) = task.get("quem").and_then(Value::as_u64).map(|v| v as usize) else {
                    continue;
                };
                let Some(other) = task.get("outro").and_then(Value::as_str) else {
                    continue;
                };
                if let Some(answer) = result.as_object() {
                    let agreed = answer
                        .get("acordo")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let goal = answer.get("acao").and_then(Value::as_str).unwrap_or("");
                    let goal_other = answer
                        .get("acao_dele")
                        .and_then(Value::as_str)
                        .unwrap_or(goal);
                    let plan = answer.get("tarefa").and_then(Value::as_str).unwrap_or("");
                    let line = answer.get("fala").and_then(Value::as_str).unwrap_or("");
                    let reply = answer.get("resposta").and_then(Value::as_str).unwrap_or("");
                    if !line.is_empty() && !reply.is_empty() {
                        w.apply_council(i, other, agreed, plan, goal, goal_other, line, reply);
                        self.status = "Conversa entre habitantes".into();
                    }
                } else {
                    self.status = format!("{} · combinado local mantido", failure(&result));
                }
                continue;
            }
            if self.owner.is_none() {
                continue;
            }
            if task.get("chat").is_some() {
                let Some((entry, born)) = self.chat_pending.take() else {
                    continue;
                };
                let Some(i) = id else { continue };
                let a = &mut w.people[i];
                if a.hp <= 0
                    || a.born != born
                    || task["model"] != a.model
                    || task["personalidade"] != a.prompt
                {
                    self.status = "Resposta descartada · perfil alterado".into();
                    continue;
                }
                if a.dismantle.is_some() {
                    self.status = "Desmonte em andamento · resposta local".into();
                    continue;
                }
                if let Some(answer) = result.as_str().filter(|v| !v.trim().is_empty()) {
                    if let Some(line) = a.chat.iter_mut().find(|l| **l == entry) {
                        let question = entry.split_once('\n').map(|v| v.0).unwrap_or("");
                        *line = format!(
                            "{question}\n{}  ·  {}  ·  {}",
                            a.name,
                            a.model,
                            answer.chars().take(700).collect::<String>()
                        );
                        self.status = format!("{} respondeu", a.model);
                    }
                } else {
                    self.status = format!("{} · resposta local", failure(&result));
                }
                continue;
            }
            if task.get("model").is_none() {
                if !result.is_array() {
                    self.status = failure(&result).into();
                    continue;
                }
                self.models = serde_json::from_value(result).unwrap_or_default();
                self.status = if self.models.is_empty() {
                    "Sem modelos disponíveis · IA local"
                } else {
                    "Modelos disponíveis"
                }
                .into();
            } else if let Some(i) = id
                && task["model"] == w.people[i].model
                && task["personalidade"] == w.people[i].prompt
            {
                let goal = result
                    .as_str()
                    .or_else(|| result.get("acao").and_then(Value::as_str))
                    .map(str::to_string);
                let target = result
                    .get("alvo")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                let target_ok = target.as_ref().is_some_and(|name| {
                    w.people
                        .iter()
                        .enumerate()
                        .any(|(j, p)| j != i && p.hp > 0 && p.name.eq_ignore_ascii_case(name))
                });
                let tick = w.tick;
                let a = &mut w.people[i];
                if let Some(goal) = goal.as_deref().filter(|goal| {
                    matches!(
                        *goal,
                        "explorar"
                            | "minerar"
                            | "caçar"
                            | "madeira"
                            | "caverna"
                            | "construir"
                            | "encontrar"
                            | "ficar"
                            | "descansar"
                            | "pescar"
                    )
                }) {
                    if a.hp > 0 && tick >= a.until {
                        if goal == "construir" {
                            if let Some(design) = result.get("projeto") {
                                a.propose_creation(
                                    design["nome"].as_str().unwrap_or_default(),
                                    design["descricao"].as_str().unwrap_or_default(),
                                );
                            }
                            if a.business.idea.is_none() {
                                a.focus = "construir".into();
                                a.grow(tick);
                                if let Some(name) = a.business.wish.clone() {
                                    a.propose_creation(&name, &format!("Construir {name}"));
                                }
                            }
                        }
                        if goal == "encontrar" {
                            if target_ok && let Some(name) = target {
                                a.seek = name;
                                a.seek_cell = None;
                            } else {
                                self.status = "Decisão encontrar sem alvo válido".into();
                                continue;
                            }
                        }
                        a.focus = goal.into();
                        a.until = tick + 180;
                        if let Some(reason) = result.get("motivo").and_then(Value::as_str) {
                            a.note(
                                tick,
                                &format!(
                                    "Decidi {goal} · {}",
                                    reason.chars().take(140).collect::<String>()
                                ),
                            );
                        }
                        self.status = format!("Decisão GPT · {goal}");
                    } else {
                        self.status = "Decisão expirada · tarefa já mudou".into();
                    }
                } else {
                    self.status = format!("{} · IA local", failure(&result))
                }
            }
        }
        if self.chat_pending.is_none() && Instant::now() >= self.next {
            let pending = w.people.iter().enumerate().find_map(|(i, a)| {
                let pact = a.life.pact.as_ref()?;
                if pact.asked || a.hp <= 0 || a.model.is_empty() || !self.models.contains(&a.model)
                {
                    return None;
                }
                let j = w
                    .people
                    .iter()
                    .position(|p| p.name == pact.with && p.hp > 0)?;
                Some((i, j, pact.with.clone(), pact.task.clone()))
            });
            if let Some((i, j, other, plan)) = pending {
                let a = &w.people[i];
                let b = &w.people[j];
                let task = json!({
                    "council": true,
                    "quem": i,
                    "outro": other,
                    "model": a.model,
                    "nome": a.name,
                    "personalidade": a.prompt,
                    "plano_local": plan,
                    "eu": w.stance(i),
                    "ele": {
                        "nome": b.name,
                        "personalidade": b.prompt,
                        "atividade": b.action,
                        "abrigo": b.home.is_some(),
                        "madeira": b.bag[1],
                        "fome": b.hunger,
                        "sede": b.thirst
                    },
                    "outros": w.company(i),
                    "lembranças": a.recall(&plan, 0)
                });
                if self.tx.try_send(task).is_ok() {
                    if let Some(pact) = w.people[i].life.pact.as_mut() {
                        pact.asked = true;
                    }
                    if let Some(pact) = w.people[j].life.pact.as_mut() {
                        pact.asked = true;
                    }
                    self.next = Instant::now() + Duration::from_secs(20);
                    self.status = "Habitantes combinando estratégia…".into();
                }
                return;
            }
        }
        if let Some(i) = id
            && self.chat_pending.is_none()
            && Instant::now() >= self.next
        {
            let a = &w.people[i];
            if a.hp > 0 && self.models.contains(&a.model) && a.until <= w.tick {
                let task = json!({"projeto_livre":a.business.idea,"criações":a.business.creations.iter().rev().take(6).collect::<Vec<_>>(),"model":a.model,"personalidade":a.prompt,"nome":a.name,"setor":atlas_name(a.pos),"pomar_em_crescimento":a.life.garden.is_some(),"machado":a.axe,"ferido":a.life.wound>0,"dia":w.tick/1440+1,"hora":w.tick%1440/60,"saúde":a.hp,"atividade":a.action,"lembranças":a.recall(&a.action,0),"última_prioridade":a.focus,"memórias":a.log.iter().take(8).collect::<Vec<_>>(),"abrigo":a.home.is_some(),"fornalha":a.furnace.is_some(),"combustível":a.furnace_fuel,"obras":a.business.sites.len(),"pedras":a.stone,"frutas":a.bag[0],"clientes_presentes":a.customer,"perfil":a.profile,"curiosidade":a.traits[3],"cautela":a.traits[4],"estoque":a.traits[5],"fome":a.hunger,"sede":a.thirst,"energia":a.energy,"madeira":a.bag[1],"itens":a.goods,"ferramentas":a.tools,"eu":w.stance(i),"outros":w.company(i)});
                let _ = self.tx.try_send(task);
                self.next = Instant::now() + Duration::from_secs(60);
            }
        }
    }
}
fn atlas_name(pos: usize) -> String {
    crate::sim::atlas::pos_name(pos)
}
fn ollama_up() -> bool {
    std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], 11434)),
        std::time::Duration::from_millis(200),
    )
    .is_ok()
}
fn call(task: &Value, token: Option<&str>) -> Option<Value> {
    let mut cmd = Command::new(if cfg!(windows) { "python" } else { "python3" });
    if let Some(t) = token {
        cmd.env("OPENAI_API_KEY", t);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .arg("scripts/advisor.py")
        .env_remove("NEXORIA_AI_CODE")
        .env_remove("NEXORIA_OWNER")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child
        .stdin
        .take()?
        .write_all(task.to_string().as_bytes())
        .ok()?;
    serde_json::from_slice(&child.wait_with_output().ok()?.stdout).ok()
}

fn failure(v: &Value) -> &'static str {
    match v["http"].as_u64() {
        Some(401) => "Chave recusada (401)",
        Some(403) => "Acesso negado (403)",
        Some(429) => "Limite ou saldo da API (429)",
        Some(400 | 404) => "Modelo incompatível ou indisponível",
        _ => "Falha de conexão ou de resposta",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_chat_and_fallback() {
        let mut world = Land::new(518, false);
        world.add("Ana", 0, 0);
        world.people[0].model = "gpt-4.1".into();
        let accounts = BTreeMap::from([("owner".into(), 0)]);
        let (tx, jobs) = mpsc::sync_channel(1);
        let (out, rx) = mpsc::channel();
        let mut advisor = Advisor {
            models: vec!["gpt-4.1".into()],
            status: String::new(),
            owner: Some("owner".into()),
            tx,
            rx,
            next: Instant::now() + Duration::from_secs(90),
            chat_pending: None,
        };
        for (result, source) in [
            (json!("Resposta de teste"), "gpt-4.1"),
            (json!({"http":429}), "IA local"),
        ] {
            world.people[0].talk("Como está?", 1);
            advisor.chat(&world, 0, "Como está?");
            let task = jobs.try_recv().unwrap();
            assert_eq!(task["model"], "gpt-4.1");
            assert!(task["outros"].as_array().is_some());
            world.step();
            out.send((task, result)).unwrap();
            advisor.update(&mut world, &accounts);
            assert!(world.people[0].chat[0].contains(source));
            assert!(!advisor.pending());
        }
        assert!(advisor.status.contains("429"));
    }

    #[test]
    fn json_decision_sets_focus_and_reason() {
        let mut world = Land::new(518, false);
        world.add("Ana", 0, 0);
        world.people[0].model = "gpt-4.1".into();
        let accounts = BTreeMap::from([("owner".into(), 0)]);
        let (tx, jobs) = mpsc::sync_channel(1);
        let (out, rx) = mpsc::channel();
        let mut advisor = Advisor {
            models: vec!["gpt-4.1".into()],
            status: String::new(),
            owner: Some("owner".into()),
            tx,
            rx,
            next: Instant::now(),
            chat_pending: None,
        };
        advisor.update(&mut world, &accounts);
        let task = jobs.try_recv().unwrap();
        assert!(task["outros"].as_array().is_some());
        out.send((
            task,
            json!({"acao":"construir","motivo":"quero terminar a bancada"}),
        ))
        .unwrap();
        advisor.update(&mut world, &accounts);
        assert_eq!(world.people[0].focus, "construir");
        assert!(
            world.people[0]
                .log
                .iter()
                .any(|line| line.contains("quero terminar a bancada")),
            "{:?}",
            world.people[0].log
        );
    }
}
