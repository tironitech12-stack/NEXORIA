//! Sociedade civil: eleição, delegado e polícia, leis, casos, prisão e rede social.
//! Lei nunca impede um ato: o crime acontece e a consequência vem depois.
use super::*;
use std::collections::BTreeSet;
use super::province;

pub(crate) const KINDS: [&str; 5] = ["roubo", "violencia", "extorsao", "monopolio", "imposto"];
/// "propor_<lei>_<pena>", na ordem de `KINDS`.
const PROPOSE: [[&str; 2]; 5] = [
    ["propor_roubo_multa", "propor_roubo_prisao"],
    ["propor_violencia_multa", "propor_violencia_prisao"],
    ["propor_extorsao_multa", "propor_extorsao_prisao"],
    ["propor_monopolio_multa", "propor_monopolio_prisao"],
    ["propor_imposto_multa", "propor_imposto_prisao"],
];
const PENALTIES: [&str; 2] = ["multa", "prisao"];
/// Gente suficiente para uma eleição.
const CROWD: usize = 5;
const FIRST: usize = 360;
const TERM: usize = 4320;
const ELECTION: usize = 720;
const PROPOSAL: usize = 480;
const CUSTODY: usize = 720;
const SENTENCE: usize = 720;
const COLD: usize = 2880;
const FINE: u32 = 3;
const DEPUTIES: usize = 2;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Election {
    pub ends: usize,
    pub candidates: Vec<String>,
    /// Eleitor -> candidato.
    pub votes: BTreeMap<String, String>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Proposal {
    pub kind: String,
    pub penalty: String,
    pub by: String,
    pub ends: usize,
    pub yes: BTreeSet<String>,
    pub no: BTreeSet<String>,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Case {
    pub who: String,
    pub kind: String,
    pub at: usize,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Jail {
    pub until: usize,
    pub kind: String,
    pub judged: bool,
}
/// Fica em `Chronicle::civic`.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Civic {
    pub mayor: String,
    pub sheriff: String,
    pub deputies: Vec<String>,
    pub election: Option<Election>,
    pub next_election: usize,
    /// Lei -> pena.
    pub laws: BTreeMap<String, String>,
    pub proposal: Option<Proposal>,
    pub cases: Vec<Case>,
    pub jailed: BTreeMap<String, Jail>,
    pub treasury: u32,
    /// Último tique em que cada um publicou.
    pub posted: BTreeMap<String, usize>,
    pub provinces: BTreeMap<String, province::Province>,
    pub wishes: BTreeMap<String, province::Wish>,
    /// Último tique em que cada um tentou derrubar um líder.
    pub tried: BTreeMap<String, usize>,
}

pub(crate) fn is_civic(act: &str) -> bool {
    act.starts_with("propor")
        || province::is_province(act)
        || matches!(
            act,
            "candidatar"
                | "votar"
                | "apoiar"
                | "rejeitar"
                | "nomear"
                | "prender"
                | "julgar"
                | "publicar"
        )
}
/// Só a prisão exige ir até a pessoa.
pub(super) fn walks(act: &str) -> bool {
    act == "prender"
}
/// Um conselho sobre `mine` vale para o ato `act`? "propor_roubo" vale para qualquer pena.
pub(super) fn same_act(mine: &str, act: &str) -> bool {
    mine == act || (mine.starts_with("propor") || mine == "fundar") && act.starts_with(mine)
}
pub(super) fn meaning(act: &str) -> &'static str {
    match act {
        "candidatar" => "me candidatar a prefeito",
        "votar" => "votar nessa pessoa para prefeito",
        "apoiar" => "apoiar a lei proposta por essa pessoa",
        "rejeitar" => "rejeitar a lei proposta por essa pessoa",
        "nomear" => "nomear essa pessoa para a delegacia",
        "prender" => "prender essa pessoa pelo crime que tem em aberto",
        "julgar" => "julgar essa pessoa que está presa",
        "publicar" => "publicar na rede algo sobre essa pessoa (ou sobre mim), para todos lerem",
        "propor_roubo_multa" => "propor lei contra roubo, com multa",
        "propor_roubo_prisao" => "propor lei contra roubo, com prisão",
        "propor_violencia_multa" => "propor lei contra violência, com multa",
        "propor_violencia_prisao" => "propor lei contra violência, com prisão",
        "propor_extorsao_multa" => "propor lei contra extorsão, com multa",
        "propor_extorsao_prisao" => "propor lei contra extorsão, com prisão",
        "propor_monopolio_multa" => "propor lei contra monopólio, com multa",
        "propor_monopolio_prisao" => "propor lei contra monopólio, com prisão",
        "propor_imposto_multa" => "propor imposto que paga a delegacia, multa para quem sonegar",
        "propor_imposto_prisao" => "propor imposto que paga a delegacia, prisão para quem sonegar",
        _ => province::meaning(act),
    }
}
pub(super) fn deed(act: &str, who: &str) -> String {
    if province::is_province(act) {
        return province::deed(act, who);
    }
    match act {
        "candidatar" => "me candidatar".into(),
        "votar" => format!("votar em {who}"),
        "apoiar" => "apoiar a lei".into(),
        "rejeitar" => "rejeitar a lei".into(),
        "nomear" => format!("nomear {who}"),
        "prender" => format!("prender {who}"),
        "julgar" => format!("julgar {who}"),
        "publicar" => "publicar isso".into(),
        _ => "propor essa lei".into(),
    }
}
fn kind_of(act: &str) -> Option<&'static str> {
    match act {
        "roubar" => Some("roubo"),
        "brigar" | "matar" | "vingar" => Some("violencia"),
        "ameacar" | "cobrar" | "chantagear" => Some("extorsao"),
        "monopolizar" => Some("monopolio"),
        _ => None,
    }
}
fn find(w: &Land, name: &str) -> Option<usize> {
    w.people
        .iter()
        .position(|p| p.name == name && p.hp > 0 && p.adult)
}
fn adults(w: &Land) -> usize {
    (0..w.people.len()).filter(|&i| w.schemer(i)).count()
}
fn felt(map: &BTreeMap<String, u8>, name: &str) -> i32 {
    map.get(name).copied().unwrap_or(0) as i32
}

impl Land {
    pub(crate) fn jailed(&self, i: usize) -> bool {
        self.people
            .get(i)
            .is_some_and(|a| self.plots.civic.jailed.contains_key(&a.name))
    }
    /// Preso não age, mas o corpo segue: a cadeia dá água, comida e onde dormir.
    pub(crate) fn serve_time(a: &mut Person, t: usize) {
        crate::sim::life::physiology(a, t);
        if a.thirst >= 40 {
            a.thirst = 5;
        }
        if a.hunger >= 45 {
            a.hunger = 10;
        }
        a.energy = (a.energy + 1).min(100);
        a.walk = None;
        a.target = None;
        a.seek.clear();
        a.manual.clear();
        a.action = "Preso".into();
    }
    pub(super) fn civic_view(&self) -> Value {
        let c = &self.plots.civic;
        let id = |name: &str| self.people.iter().position(|p| p.name == name && p.hp > 0);
        let person = |name: &str| id(name).map(|i| json!({"id": i, "name": name}));
        // Um tique do servidor dura 400 ms.
        let secs = |end: usize| end.saturating_sub(self.tick) * 2 / 5;
        json!({
            "mayor": person(&c.mayor),
            "sheriff": person(&c.sheriff),
            "deputies": c.deputies.iter().filter_map(|n| person(n)).collect::<Vec<_>>(),
            "election": c.election.as_ref().map(|e| json!({
                "ends_in": secs(e.ends),
                "candidates": e.candidates.iter().filter_map(|n| Some(json!({
                    "id": id(n)?, "name": n,
                    "votes": e.votes.values().filter(|v| *v == n).count(),
                }))).collect::<Vec<_>>(),
            })),
            "laws": c.laws.iter().map(|(k, p)| json!({"kind": k, "penalty": p})).collect::<Vec<_>>(),
            "proposal": c.proposal.as_ref().map(|p| json!({
                "kind": p.kind, "by": person(&p.by), "yes": p.yes.len(), "no": p.no.len(),
            })),
            "provinces": province::view(self),
            "jailed": c.jailed.iter().filter_map(|(n, j)| Some(json!({
                "id": id(n)?, "name": n, "left": secs(j.until),
            }))).collect::<Vec<_>>(),
        })
    }
}

/// Tudo o que `i` pode fazer na vida pública agora. Peso 1: só com conselho ou modelo externo.
pub(super) fn chances(w: &Land, i: usize, temper: &Temper) -> Vec<Chance> {
    let crowd = adults(w);
    if crowd < 4 {
        return vec![];
    }
    let (c, a, t) = (&w.plots.civic, &w.people[i], w.tick);
    let me = a.name.as_str();
    let (greed, violence, cunning, honor, courage) = (
        temper.greed as i32,
        temper.violence as i32,
        temper.cunning as i32,
        temper.honor as i32,
        temper.courage as i32,
    );
    let mut out = vec![];
    let mut add = |act: &'static str, target: usize, weight: i32, why: String| {
        out.push(Chance {
            act,
            target,
            weight: weight.clamp(1, 100) as u8,
            why,
        });
    };
    province::chances(w, i, temper, &mut add);
    let others: Vec<usize> = (0..w.people.len())
        .filter(|&j| j != i && w.schemer(j))
        .collect();
    match &c.election {
        Some(e) => {
            if !e.candidates.iter().any(|n| n == me) {
                let empty = if e.candidates.len() < 2 { 20 } else { 0 };
                add(
                    "candidatar",
                    i,
                    8 + courage / 4 + greed / 5 + empty,
                    "O vale precisa de prefeito e eu posso ser".into(),
                );
            }
            if !e.votes.contains_key(me) {
                for j in e.candidates.iter().filter_map(|n| find(w, n)) {
                    let name = &w.people[j].name;
                    let weight = if i == j {
                        90
                    } else {
                        25 + felt(&a.trust, name) / 2 - felt(&a.life.shade.grudge, name) / 2
                            + if a.life.partners.contains(name) {
                                20
                            } else {
                                0
                            }
                    };
                    add("votar", j, weight, format!("{name} está concorrendo"));
                }
            }
        }
        None if c.mayor.is_empty() && crowd >= CROWD => {
            add(
                "candidatar",
                i,
                courage / 8,
                "Ninguém governa o vale".into(),
            );
        }
        None => {}
    }
    match &c.proposal {
        None => {
            for (k, kind) in KINDS.iter().enumerate() {
                let hurt = c.cases.iter().any(|x| x.kind == *kind && x.who != me)
                    || w.plots
                        .events
                        .iter()
                        .any(|e| e.target == me && kind_of(&e.act) == Some(*kind));
                let office = *kind == "imposto" && (c.mayor == me || c.sheriff == me);
                let weight = honor / 20 + if hurt { 15 } else { 0 } + if office { 10 } else { 0 };
                let harsh = usize::from(violence > 50);
                for (p, act) in PROPOSE[k].iter().enumerate() {
                    if c.laws.get(*kind).is_none_or(|old| old != PENALTIES[p]) {
                        let fit = p == harsh && !c.laws.contains_key(*kind);
                        add(
                            act,
                            i,
                            if fit { weight } else { 1 },
                            "O vale precisa de uma regra".into(),
                        );
                    }
                }
            }
        }
        Some(p) if !p.yes.contains(me) && !p.no.contains(me) => {
            if let Some(j) = find(w, &p.by) {
                let own = w
                    .plots
                    .events
                    .iter()
                    .any(|e| e.who == me && kind_of(&e.act) == Some(p.kind.as_str()));
                let trust = felt(&a.trust, &p.by) / 4;
                add(
                    "apoiar",
                    j,
                    25 + honor / 3 + trust - if own { 30 } else { 0 },
                    format!("Lei sobre {}", p.kind),
                );
                add(
                    "rejeitar",
                    j,
                    greed / 3 + violence / 4 + if own { 30 } else { 0 } - trust,
                    format!("Lei sobre {}", p.kind),
                );
            }
        }
        Some(_) => {}
    }
    let chief = c.sheriff == me;
    if c.mayor == me && c.sheriff.is_empty() || chief && c.deputies.len() < DEPUTIES {
        let mut pool: Vec<(i32, usize)> = others
            .iter()
            .filter(|&&j| {
                let n = &w.people[j].name;
                *n != c.mayor && *n != c.sheriff && !c.deputies.contains(n) && !w.jailed(j)
            })
            .map(|&j| {
                (
                    30 + felt(&a.trust, &w.people[j].name) / 2
                        - felt(&a.life.shade.grudge, &w.people[j].name) / 2,
                    j,
                )
            })
            .collect();
        pool.sort_by_key(|p| std::cmp::Reverse(p.0));
        for (weight, j) in pool.into_iter().take(3) {
            add("nomear", j, weight, "A delegacia precisa de gente".into());
        }
    }
    if chief || c.deputies.iter().any(|n| n == me) {
        for &j in &others {
            let name = &w.people[j].name;
            if c.cases.iter().any(|x| x.who == *name) && !w.jailed(j) {
                add(
                    "prender",
                    j,
                    90 - felt(&a.trust, name) / 3,
                    format!("{name} quebrou a lei"),
                );
            }
        }
    }
    if chief || c.mayor == me {
        for &j in &others {
            let name = &w.people[j].name;
            if c.jailed.get(name).is_some_and(|x| !x.judged) {
                add("julgar", j, 85, format!("{name} espera julgamento"));
            }
        }
    }
    let rested = c.posted.get(me).is_none_or(|&at| t >= at + 720);
    let mut posts: Vec<(i32, usize)> = others
        .iter()
        .map(|&j| {
            let n = &w.people[j].name;
            (felt(&a.life.shade.grudge, n).max(felt(&a.trust, n) / 2), j)
        })
        .filter(|p| p.0 >= 20)
        .collect();
    posts.sort_by_key(|p| std::cmp::Reverse(p.0));
    posts.truncate(2);
    let running = c
        .election
        .as_ref()
        .is_some_and(|e| e.candidates.iter().any(|n| n == me));
    posts.push((if running { 40 } else { 0 }, i));
    for (heat, j) in posts {
        add(
            "publicar",
            j,
            if rested { heat / 4 } else { 1 },
            "Quero que o vale leia o que eu penso".into(),
        );
    }
    // Quem deve à lei ou anda em bando pode tentar comprar o delegado, com o suborno de sempre.
    let wanted = c.cases.iter().any(|x| x.who == me);
    if (wanted || !a.life.shade.gang.is_empty())
        && c.sheriff != me
        && let Some(j) = find(w, &c.sheriff)
    {
        add(
            "subornar",
            j,
            cunning / 4 + if wanted { 25 } else { 0 } - honor / 5,
            "Um presente ao delegado resolve muita coisa".into(),
        );
    }
    out
}

/// Executa um ato público. Devolve false se o ato não é deste módulo.
pub(super) fn act(w: &mut Land, i: usize, j: usize, act: &str) -> bool {
    if !is_civic(act) {
        return false;
    }
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    if province::is_province(act) {
        province::act(w, i, j, act);
        return true;
    }
    match act {
        "candidatar" => {
            let c = &mut w.plots.civic;
            let e = c.election.get_or_insert_with(|| Election {
                ends: t + ELECTION,
                ..Default::default()
            });
            if !e.candidates.contains(&a) {
                e.candidates.push(a.clone());
                w.tell(
                    act,
                    i,
                    i,
                    true,
                    true,
                    format!("{a} se candidatou a prefeito."),
                );
            }
        }
        "votar" => {
            if let Some(e) = &mut w.plots.civic.election
                && e.candidates.contains(&b)
            {
                e.votes.insert(a, b);
            }
        }
        "apoiar" | "rejeitar" => {
            if let Some(p) = &mut w.plots.civic.proposal {
                p.yes.remove(&a);
                p.no.remove(&a);
                if act == "apoiar" {
                    p.yes.insert(a)
                } else {
                    p.no.insert(a)
                };
            }
        }
        "nomear" => {
            let c = &mut w.plots.civic;
            let office = if c.mayor == a && c.sheriff.is_empty() {
                c.sheriff = b.clone();
                "delegado"
            } else if c.sheriff == a && c.deputies.len() < DEPUTIES && !c.deputies.contains(&b) {
                c.deputies.push(b.clone());
                "policial"
            } else {
                return true;
            };
            w.tell(act, i, j, true, true, format!("{a} nomeou {b} {office}."));
        }
        "prender" => arrest(w, i, j),
        "julgar" => judge(w, i, j),
        "publicar" => publish(w, i, j),
        _ => {
            let Some((k, p)) = PROPOSE
                .iter()
                .enumerate()
                .find_map(|(k, row)| row.iter().position(|x| *x == act).map(|p| (k, p)))
            else {
                return true;
            };
            if w.plots.civic.proposal.is_some() {
                return true;
            }
            let (kind, penalty) = (KINDS[k], PENALTIES[p]);
            w.plots.civic.proposal = Some(Proposal {
                kind: kind.into(),
                penalty: penalty.into(),
                by: a.clone(),
                ends: t + PROPOSAL,
                yes: [a.clone()].into(),
                no: Default::default(),
            });
            w.tell(
                act,
                i,
                i,
                true,
                true,
                format!("{a} propôs uma lei sobre {kind}, com pena de {penalty}."),
            );
        }
    }
    true
}
fn arrest(w: &mut Land, i: usize, j: usize) {
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    let c = &mut w.plots.civic;
    let Some(kind) = c.cases.iter().find(|x| x.who == b).map(|x| x.kind.clone()) else {
        return;
    };
    if c.sheriff != a && !c.deputies.contains(&a) || c.jailed.contains_key(&b) {
        return;
    }
    c.cases.retain(|x| x.who != b);
    c.jailed.insert(
        b.clone(),
        Jail {
            until: t + CUSTODY,
            kind: kind.clone(),
            judged: false,
        },
    );
    let p = &mut w.people[j];
    p.life.shade.scheme = None;
    p.life.dialogue = None;
    p.walk = None;
    p.hail_who = None;
    p.dismantle = None;
    p.seek.clear();
    p.focus.clear();
    p.until = t;
    p.action = "Preso".into();
    let g = p.life.shade.grudge.entry(a.clone()).or_default();
    *g = g.saturating_add(20).min(100);
    p.note(t, &format!("{a} me prendeu por {kind}."));
    w.tell(
        "prender",
        i,
        j,
        true,
        true,
        format!("{a} prendeu {b} por {kind}."),
    );
}
fn judge(w: &mut Land, i: usize, j: usize) {
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    let c = &mut w.plots.civic;
    if c.sheriff != a && c.mayor != a {
        return;
    }
    let Some(jail) = c.jailed.get_mut(&b).filter(|x| !x.judged) else {
        return;
    };
    jail.judged = true;
    let coins = w.people[j].coins;
    let text = match c.laws.get(&jail.kind).map(String::as_str) {
        None => {
            jail.until = t;
            format!("{a} julgou {b}: não há mais lei sobre isso. Livre.")
        }
        Some("multa") if coins > 0 => {
            jail.until = t;
            let paid = coins.min(FINE);
            c.treasury += paid;
            w.people[j].coins -= paid;
            format!("{a} julgou {b}: multa de {paid} moeda(s).")
        }
        // Sem moeda para a multa, cumpre um tempo curto.
        Some(penalty) => {
            jail.until = t + if penalty == "multa" {
                SENTENCE / 3
            } else {
                SENTENCE
            };
            format!("{a} julgou {b}: fica preso.")
        }
    };
    w.tell("julgar", i, j, true, true, text);
}
/// Rede social: quem lê muda a confiança no assunto da publicação.
fn publish(w: &mut Land, i: usize, j: usize) {
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    let me = &w.people[i];
    let grudge = felt(&me.life.shade.grudge, &b);
    let against = i != j && grudge > 0 && grudge >= felt(&me.trust, &b) / 2;
    for k in 0..w.people.len() {
        if k == i || k == j || !w.schemer(k) {
            continue;
        }
        let reader = &mut w.people[k];
        let weight = if felt(&reader.trust, &a) >= 40 { 6 } else { 3 };
        let v = reader.trust.entry(b.clone()).or_default();
        *v = if against {
            v.saturating_sub(weight)
        } else {
            v.saturating_add(weight).min(100)
        };
    }
    w.plots.civic.posted.insert(a.clone(), t);
    if against {
        let g = w.people[j].life.shade.grudge.entry(a.clone()).or_default();
        *g = g.saturating_add(10).min(100);
    }
    let text = if i == j {
        format!("{a} publicou: \"Podem contar comigo.\"")
    } else if against {
        format!("{a} publicou: \"Cuidado com {b}.\"")
    } else {
        format!("{a} publicou: \"{b} é gente boa.\"")
    };
    w.tell("publicar", i, j, true, true, text);
}
/// Abre um caso se há lei contra esse tipo de ato.
fn charge(w: &mut Land, who: &str, kind: &str) {
    let t = w.tick;
    let c = &mut w.plots.civic;
    if c.laws.contains_key(kind)
        && !c.jailed.contains_key(who)
        && !c.cases.iter().any(|x| x.who == who && x.kind == kind)
    {
        c.cases.push(Case {
            who: who.into(),
            kind: kind.into(),
            at: t,
        });
    }
}
/// Todo acontecimento passa aqui: se alguém viu, a lei fica sabendo.
pub(super) fn witnessed(w: &mut Land, act: &str, i: usize, ok: bool, known: bool) {
    if let Some(kind) = kind_of(act).filter(|_| known && (ok || act != "monopolizar")) {
        let who = w.people[i].name.clone();
        charge(w, &who, kind);
    }
}
/// Denúncia em que o vale acreditou.
pub(super) fn accused(w: &mut Land, j: usize, act: &str) {
    if let Some(kind) = kind_of(act) {
        let who = w.people[j].name.clone();
        charge(w, &who, kind);
    }
}
/// Delegacia comprada: esquece os casos de quem pagou e do bando dele, e solta.
pub(super) fn bribed(w: &mut Land, i: usize, j: usize) {
    let (a, b) = (&w.people[i], &w.people[j].name);
    if w.plots.civic.sheriff != *b && !w.plots.civic.deputies.contains(b) {
        return;
    }
    let gang = &a.life.shade.gang;
    let friends: BTreeSet<String> = w
        .people
        .iter()
        .filter(|p| p.name == a.name || !gang.is_empty() && p.life.shade.gang == *gang)
        .map(|p| p.name.clone())
        .collect();
    let t = w.tick;
    w.plots.civic.cases.retain(|x| !friends.contains(&x.who));
    for (name, jail) in &mut w.plots.civic.jailed {
        if friends.contains(name) {
            jail.until = t;
        }
    }
}

pub(super) fn upkeep(w: &mut Land) {
    let t = w.tick;
    if !t.is_multiple_of(10) {
        return;
    }
    province::upkeep(w);
    let alive: BTreeSet<String> = (0..w.people.len())
        .filter(|&i| w.schemer(i))
        .map(|i| w.people[i].name.clone())
        .collect();
    let c = &mut w.plots.civic;
    if !c.mayor.is_empty() && !alive.contains(&c.mayor) {
        c.mayor.clear();
        c.next_election = t;
    }
    if !alive.contains(&c.sheriff) {
        c.sheriff.clear();
    }
    c.deputies.retain(|n| alive.contains(n));
    c.cases
        .retain(|x| alive.contains(&x.who) && t < x.at + COLD);
    // Soltura no prazo.
    let out: Vec<String> = c
        .jailed
        .iter()
        .filter(|(_, x)| t >= x.until)
        .map(|(n, _)| n.clone())
        .collect();
    for name in out {
        w.plots.civic.jailed.remove(&name);
        if let Some(j) = find(w, &name) {
            w.people[j].action = "Livre".into();
            w.people[j].until = t;
            w.tell(
                "soltar",
                j,
                j,
                true,
                true,
                format!("{name} saiu da prisão."),
            );
        }
    }
    let c = &mut w.plots.civic;
    if c.election.is_none() && t >= c.next_election.max(FIRST) && alive.len() >= CROWD {
        c.election = Some(Election {
            ends: t + ELECTION,
            ..Default::default()
        });
    }
    if let Some(e) = c.election.clone().filter(|e| t >= e.ends) {
        c.election = None;
        // Empate: vale quem se candidatou primeiro.
        let winner = e
            .candidates
            .iter()
            .filter(|n| alive.contains(*n))
            .rev()
            .max_by_key(|n| e.votes.values().filter(|v| v == n).count())
            .cloned();
        c.next_election = t + if winner.is_some() { TERM } else { ELECTION };
        if let Some(name) = winner {
            c.mayor = name.clone();
            if c.sheriff == name {
                c.sheriff.clear();
            }
            c.deputies.retain(|n| *n != name);
            if let Some(j) = find(w, &name) {
                w.tell(
                    "eleito",
                    j,
                    j,
                    true,
                    true,
                    format!("{name} venceu a eleição e é o novo prefeito."),
                );
            }
        }
    }
    let c = &mut w.plots.civic;
    if let Some(p) = c
        .proposal
        .clone()
        .filter(|p| t >= p.ends || p.yes.len() + p.no.len() >= alive.len())
    {
        c.proposal = None;
        let ok = p.yes.len() > p.no.len();
        if ok {
            c.laws.insert(p.kind.clone(), p.penalty.clone());
        }
        if let Some(j) = find(w, &p.by) {
            let verdict = if ok { "foi aprovada" } else { "foi rejeitada" };
            w.tell(
                "lei",
                j,
                j,
                ok,
                true,
                format!("A lei sobre {} {verdict}.", p.kind),
            );
        }
    }
    if t.is_multiple_of(1440) {
        taxes(w);
    }
}
/// Com a lei do imposto, cada um paga uma moeda por dia e a delegacia recebe.
fn taxes(w: &mut Land) {
    if !w.plots.civic.laws.contains_key("imposto") {
        return;
    }
    for i in 0..w.people.len() {
        let name = w.people[i].name.clone();
        let c = &w.plots.civic;
        if !w.schemer(i)
            || w.people[i].coins == 0
            || c.sheriff == name
            || c.deputies.contains(&name)
        {
            continue;
        }
        // Sonegar é possível; o cobrador vê e a lei cuida depois.
        if Temper::of(&w.people[i]).honor < 25 {
            charge(w, &name, "imposto");
        } else {
            w.people[i].coins -= 1;
            w.plots.civic.treasury += 1;
        }
    }
    let c = &w.plots.civic;
    let staff: Vec<(String, u32)> = std::iter::once((c.sheriff.clone(), 2))
        .chain(c.deputies.iter().map(|n| (n.clone(), 1)))
        .collect();
    for (name, wage) in staff {
        if let Some(j) = find(w, &name) {
            let paid = wage.min(w.plots.civic.treasury);
            w.plots.civic.treasury -= paid;
            w.people[j].coins += paid;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Land {
        let mut w = Land::new(518, false);
        for name in ["Ana", "Davi", "Cora", "Luan", "Bia"] {
            w.add(name, 0, 0);
        }
        w
    }
    fn run(w: &mut Land, ticks: usize) {
        for _ in 0..ticks {
            w.tick += 1;
            upkeep(w);
        }
    }
    #[test]
    fn election_elects() {
        let mut w = town();
        run(&mut w, FIRST);
        assert!(w.plots.civic.election.is_some());
        assert!(w.choose_chance(0, "candidatar:Ana", "teste"));
        assert!(w.choose_chance(1, "candidatar:Davi", "teste"));
        for (voter, id) in [(0, "votar:Ana"), (2, "votar:Davi"), (3, "votar:Davi")] {
            w.people[voter].until = 0;
            assert!(w.choose_chance(voter, id, "teste"), "{id}");
        }
        assert_eq!(w.civic_view()["election"]["candidates"][1]["votes"], 2);
        run(&mut w, ELECTION);
        assert_eq!(w.civic_view()["mayor"], json!({"id": 1, "name": "Davi"}));
    }
    #[test]
    fn witnessed_crime_leads_to_prison_and_release() {
        let mut w = town();
        w.plots.civic.laws.insert("roubo".into(), "prisao".into());
        w.plots.civic.sheriff = "Ana".into();
        w.tell("roubar", 1, 2, true, false, "às escondidas".into());
        assert!(w.plots.civic.cases.is_empty());
        w.tell("roubar", 1, 2, true, true, "com testemunha".into());
        assert_eq!(w.plots.civic.cases.len(), 1);
        w.people[1].pos = w.people[0].pos;
        assert!(w.choose_chance(0, "prender:Davi", "teste"));
        w.people[0].thirst = 10;
        w.pursue(0);
        assert!(w.jailed(1));
        assert!(w.chances(1).is_empty());
        assert!(w.choose_chance(0, "julgar:Davi", "teste"));
        w.people[1].hunger = 80;
        for _ in 0..30 {
            w.step();
        }
        assert_eq!(w.people[1].action, "Preso");
        assert!(w.people[1].hunger < 45);
        run(&mut w, SENTENCE);
        assert!(!w.jailed(1));
    }
    #[test]
    fn law_passes_and_old_save_loads() {
        let mut w = town();
        assert!(w.choose_chance(0, "propor_roubo_multa:Ana", "teste"));
        for i in 1..4 {
            assert!(w.choose_chance(i, "apoiar:Ana", "teste"));
        }
        run(&mut w, PROPOSAL);
        assert_eq!(w.plots.civic.laws["roubo"], "multa");
        let mut save = serde_json::to_value(&w).unwrap();
        save["plots"].as_object_mut().unwrap().remove("civic");
        let old: Land = serde_json::from_value(save).unwrap();
        assert!(old.plots.civic.laws.is_empty() && old.plots.civic.mayor.is_empty());
    }
    #[test]
    fn advice_understands_public_life() {
        let mut w = town();
        for (text, act, target) in [
            ("se candidate", "candidatar", ""),
            ("vote no Davi", "votar", "Davi"),
            ("crie uma lei contra roubo", "propor_roubo", ""),
            ("prenda a Davi", "prender", "Davi"),
            ("publique isso", "publicar", ""),
        ] {
            assert!(guide::hint(&mut w, 0, text), "{text}");
            let tip = &w.people[0].life.shade.tips[0];
            assert_eq!(
                (tip.act.as_str(), tip.target.as_str()),
                (act, target),
                "{text}"
            );
        }
    }
    #[test]
    fn the_valley_governs_itself() {
        let mut w = Land::new(519, true);
        let mut elected = false;
        for _ in 0..6000 {
            w.step();
            elected |= !w.plots.civic.mayor.is_empty();
        }
        assert!(elected);
        assert!(!w.plots.civic.provinces.is_empty(), "ninguém fundou província");
    }
}
