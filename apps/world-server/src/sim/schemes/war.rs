//! Guerra entre domínios (províncias e bandos).
//!
//! Só começa quando quem lidera decide: um modelo externo escolhe entre as possibilidades dele, ou
//! ele aceita um conselho. O sorteio local nunca declara guerra, e nada aqui a começa por tempo ou
//! por proximidade. Ninguém é convocado: cada um resolve se entra, e sai quando quiser.
//! Personagem de jogador novo ou ausente não ataca, não é atacado e não muda de domínio à força.
use super::*;
use std::collections::BTreeSet;

pub(crate) const DECLARE: &str = "guerrear";
/// Entre a declaração e o primeiro golpe há tempo de se juntar, render-se ou propor paz.
const MUSTER: usize = 150;
/// Cada lado golpeia uma vez a cada tanto, alternados.
const STRIKE: usize = 12;
/// Campanha sem desfecho se desfaz.
const CAMPAIGN: usize = 4320;
/// Depois de uma guerra, os dois domínios ficam em paz obrigatória.
const TRUCE: usize = 4320;
const BREACH: usize = 40;
/// Até onde um combatente enxerga o inimigo.
const SIGHT: usize = 12;
/// Com esta saúde ou menos a pessoa sai do combate. Líder que sai perde a guerra.
const OUT: i32 = 25;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct War {
    /// "p:Nome" (província) ou "g:Nome" (bando).
    pub attacker: String,
    pub defender: String,
    /// Quem lidera cada lado desde a declaração.
    pub chief: String,
    pub foe: String,
    pub troops: BTreeSet<String>,
    pub guards: BTreeSet<String>,
    pub since: usize,
    /// Líder que ofereceu paz e espera resposta.
    pub peace: String,
}
/// Fica em `Chronicle::war`.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wars {
    pub active: Vec<War>,
    /// Domínio -> tique até o qual não guerreia.
    pub truce: BTreeMap<String, usize>,
}

pub(crate) fn is_war(act: &str) -> bool {
    matches!(act, "guerrear" | "alistar" | "desertar" | "render" | "recuar" | "pazear")
}
pub(super) fn meaning(act: &str) -> &'static str {
    match act {
        "guerrear" => "declarar guerra ao domínio dessa pessoa para tomá-lo (gente pode morrer)",
        "alistar" => "lutar ao lado de quem lidera o meu domínio nesta guerra",
        "desertar" => "sair da guerra",
        "render" => "render-me e entregar o meu domínio a essa pessoa, encerrando a guerra",
        "recuar" => "desistir do ataque e encerrar a guerra",
        "pazear" => "oferecer ou aceitar a paz com essa pessoa",
        _ => "",
    }
}
pub(super) fn deed(act: &str, who: &str) -> String {
    match act {
        "guerrear" => format!("declarar guerra a {who}"),
        "alistar" => "lutar na guerra".into(),
        "desertar" => "sair da guerra".into(),
        "render" => "me render".into(),
        "recuar" => "desistir do ataque".into(),
        _ => "fazer a paz".into(),
    }
}
fn person(w: &Land, name: &str) -> Option<usize> {
    w.people.iter().position(|p| p.name == name && p.hp > 0 && p.adult)
}
/// Domínio que `name` comanda: a província vem antes do bando.
fn led(w: &Land, name: &str) -> Option<String> {
    let province = w.plots.civic.provinces.iter().find(|(_, p)| p.leader == name);
    province.map(|p| format!("p:{}", p.0)).or_else(|| {
        let gang = w.plots.gangs.iter().find(|(_, g)| g.boss == name);
        gang.map(|g| format!("g:{}", g.0))
    })
}
fn chief_of<'a>(w: &'a Land, realm: &str) -> Option<&'a str> {
    let (kind, name) = realm.split_at_checked(2)?;
    match kind {
        "p:" => w.plots.civic.provinces.get(name).map(|p| p.leader.as_str()),
        _ => w.plots.gangs.get(name).map(|g| g.boss.as_str()),
    }
}
fn people_of(w: &Land, realm: &str) -> BTreeSet<String> {
    let Some((kind, name)) = realm.split_at_checked(2) else {
        return Default::default();
    };
    match kind {
        "p:" => w.plots.civic.provinces.get(name).map(|p| p.members.clone()).unwrap_or_default(),
        _ => w.plots.gangs.get(name).map_or_else(Default::default, |g| {
            g.members.iter().chain([&g.boss]).cloned().collect()
        }),
    }
}
fn called(realm: &str) -> String {
    match realm.split_at_checked(2) {
        Some(("p:", name)) => format!("a província de {name}"),
        Some((_, name)) => format!("o bando {name}"),
        None => realm.into(),
    }
}
fn engaged(w: &Land, realm: &str) -> bool {
    w.plots.war.active.iter().any(|x| x.attacker == realm || x.defender == realm)
}
fn resting(w: &Land, realm: &str) -> bool {
    w.plots.war.truce.get(realm).is_some_and(|&until| w.tick < until)
}
/// Guerra em que `name` está lutando: (qual, se ataca).
fn fighting(w: &Land, name: &str) -> Option<(usize, bool)> {
    w.plots.war.active.iter().enumerate().find_map(|(k, x)| {
        if x.troops.contains(name) {
            Some((k, true))
        } else if x.guards.contains(name) {
            Some((k, false))
        } else {
            None
        }
    })
}
/// Guerra do domínio de `name`, ainda que ele não tenha entrado nela.
fn concerned(w: &Land, name: &str) -> Option<(usize, bool)> {
    w.plots.war.active.iter().enumerate().find_map(|(k, x)| {
        if people_of(w, &x.attacker).contains(name) {
            Some((k, true))
        } else if people_of(w, &x.defender).contains(name) {
            Some((k, false))
        } else {
            None
        }
    })
}

impl Land {
    /// Personagem de jogador que acabou de chegar ou não está aqui: fica fora de toda guerra.
    pub(crate) fn shielded(&self, i: usize) -> bool {
        self.people.get(i).is_some_and(|p| p.player) && !self.present.contains(&i)
    }
    pub(crate) fn wars_view(&self) -> Value {
        json!(self.plots.war.active.iter().map(|x| {
            let name = |realm: &str| realm.split_at_checked(2).map_or("", |p| p.1).to_string();
            json!({"attacker": name(&x.attacker), "defender": name(&x.defender),
                "chief": x.chief, "foe": x.foe, "troops": x.troops.len(), "guards": x.guards.len()})
        }).collect::<Vec<_>>())
    }
}

/// O que `i` pode decidir sobre guerra agora. Peso 1: só com conselho aceito ou modelo externo.
pub(super) fn chances(w: &Land, i: usize, temper: &Temper) -> Vec<Chance> {
    let mut out = vec![];
    if w.shielded(i) {
        return out;
    }
    let a = &w.people[i];
    let me = a.name.as_str();
    let (honor, courage) = (temper.honor as i32, temper.courage as i32);
    // O sorteio local nunca decide a sorte do personagem de um jogador.
    let odds = |weight: i32| if a.player { 1 } else { weight };
    let mut add = |act: &'static str, target: usize, weight: i32, why: String| {
        out.push(Chance { act, target, weight: weight.clamp(1, 60) as u8, why });
    };
    if let Some((k, attacking)) = fighting(w, me) {
        let x = &w.plots.war.active[k];
        let (mine, theirs, boss, other) = if attacking {
            (&x.troops, &x.guards, &x.chief, &x.foe)
        } else {
            (&x.guards, &x.troops, &x.foe, &x.chief)
        };
        if boss == me {
            if let Some(j) = person(w, other) {
                let losing = a.hp < 50 || theirs.len() > mine.len() * 2;
                let offered = x.peace == *other;
                let peace = if offered { 20 + honor / 4 } else { 4 + honor / 10 };
                add("pazear", j, odds(peace), format!("{other} e eu podemos parar por aqui"));
                let quit = if attacking { "recuar" } else { "render" };
                add(quit, j, odds(if losing { 30 } else { 1 }), "Continuar pode custar vidas".into());
            }
        } else if let Some(j) = person(w, boss) {
            add("desertar", j, odds(if a.hp < 50 { 20 } else { 1 }), "Não preciso ficar nesta guerra".into());
        }
    } else if let Some((k, attacking)) = concerned(w, me) {
        let x = &w.plots.war.active[k];
        let boss = if attacking { &x.chief } else { &x.foe };
        if let Some(j) = person(w, boss).filter(|&j| j != i) {
            let trust = a.trust.get(boss).copied().unwrap_or(0) as i32;
            add("alistar", j, odds(2 + trust / 4 + courage / 8), format!("{boss} está em guerra; posso lutar ou ficar fora"));
        }
    }
    let Some(mine) = led(w, me) else {
        return out;
    };
    if engaged(w, &mine) || resting(w, &mine) || fighting(w, me).is_some() {
        return out;
    }
    for j in 0..w.people.len() {
        let other = &w.people[j].name;
        if j == i || !w.schemer(j) || w.shielded(j) || fighting(w, other).is_some() {
            continue;
        }
        let Some(realm) = led(w, other) else { continue };
        if realm == mine || engaged(w, &realm) || resting(w, &realm) || people_of(w, &mine).contains(other) {
            continue;
        }
        add(
            DECLARE,
            j,
            1,
            format!("Posso levar isso à guerra, se eu julgar que vale o preço; governar {} em paz também é escolha", called(&mine)),
        );
    }
    out
}

fn announce(w: &mut Land, x: &War, text: &str) {
    let t = w.tick;
    let names: BTreeSet<String> = people_of(w, &x.attacker)
        .into_iter()
        .chain(people_of(w, &x.defender))
        .chain([x.chief.clone(), x.foe.clone()])
        .collect();
    for a in w.people.iter_mut().filter(|a| a.hp > 0 && names.contains(&a.name)) {
        a.note(t, text);
        // Quem é do assunto volta a pensar logo.
        a.life.shade.next = a.life.shade.next.clamp(1, t + 40);
    }
}
fn report(w: &mut Land, act: &str, i: usize, j: usize, x: &War, text: String) {
    announce(w, x, &text);
    w.tell(act, i, j, true, true, text);
}

/// Executa uma decisão de guerra de `i` voltada a `j`.
pub(super) fn act(w: &mut Land, i: usize, j: usize, act: &str) -> bool {
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    if act == DECLARE {
        let (Some(attacker), Some(defender)) = (led(w, &a), led(w, &b)) else {
            return false;
        };
        if w.shielded(i) || w.shielded(j) || engaged(w, &attacker) || engaged(w, &defender) {
            return false;
        }
        let x = War {
            troops: [a.clone()].into(),
            guards: [b.clone()].into(),
            chief: a.clone(),
            foe: b.clone(),
            since: t,
            peace: String::new(),
            attacker,
            defender,
        };
        let text = format!("{a} declarou guerra a {b} e quer tomar {}.", called(&x.defender));
        w.plots.war.active.push(x.clone());
        report(w, act, i, j, &x, text);
        return true;
    }
    let Some((k, attacking)) = fighting(w, &a).or_else(|| concerned(w, &a)) else {
        return false;
    };
    let x = w.plots.war.active[k].clone();
    let lead = a == if attacking { x.chief.as_str() } else { x.foe.as_str() };
    match act {
        "alistar" => {
            let war = &mut w.plots.war.active[k];
            let side = if attacking { &mut war.troops } else { &mut war.guards };
            if side.insert(a.clone()) {
                report(w, act, i, j, &x, format!("{a} entrou na guerra ao lado de {b}."));
            }
        }
        "desertar" if !lead => {
            let war = &mut w.plots.war.active[k];
            war.troops.remove(&a);
            war.guards.remove(&a);
            report(w, act, i, j, &x, format!("{a} largou a guerra."));
        }
        "pazear" if lead => {
            let other = if attacking { &x.foe } else { &x.chief };
            if x.peace == *other {
                finish(w, k, None, &format!("{a} e {b} fizeram a paz. Cada um fica com o que era seu."));
            } else if x.peace != a {
                w.plots.war.active[k].peace = a.clone();
                report(w, act, i, j, &x, format!("{a} ofereceu paz a {b}."));
            }
        }
        "recuar" if lead && attacking => {
            finish(w, k, None, &format!("{a} desistiu do ataque contra {b}."));
        }
        "render" if lead && !attacking => {
            finish(w, k, Some(true), &format!("{a} se rendeu a {b}."));
        }
        _ => return false,
    }
    true
}

/// Encerra a guerra `k`. `Some(true)`: quem atacou leva o domínio.
fn finish(w: &mut Land, k: usize, attacker_won: Option<bool>, text: &str) {
    let x = w.plots.war.active.remove(k);
    let t = w.tick;
    for realm in [&x.attacker, &x.defender] {
        w.plots.war.truce.insert(realm.clone(), t + TRUCE);
    }
    let fighters: BTreeSet<&String> = x.troops.iter().chain(&x.guards).collect();
    for a in &mut w.people {
        // Quem marchava para o inimigo para onde está.
        if fighters.contains(&a.name) && fighters.contains(&a.seek) {
            a.seek.clear();
            a.seek_cell = None;
            a.target = None;
            a.focus.clear();
            a.until = t;
        }
    }
    announce(w, &x, text);
    let find = |name: &str| w.people.iter().position(|p| p.name == name);
    if let (Some(i), Some(j)) = (find(&x.chief), find(&x.foe)) {
        let act = if attacker_won == Some(true) { "conquista" } else { "paz" };
        w.tell(act, i, j, true, true, text.into());
    }
    if attacker_won == Some(true) {
        conquer(w, &x);
    }
}
/// Quem vence fica com o domínio e com quem vive nele. Jogador ausente ou novo fica livre.
fn conquer(w: &mut Land, x: &War) {
    let t = w.tick;
    let taken: BTreeSet<String> = people_of(w, &x.defender)
        .into_iter()
        .filter(|n| person(w, n).is_some_and(|i| !w.shielded(i)))
        .collect();
    let (Some((from, lost)), Some((into, won))) =
        (x.defender.split_at_checked(2), x.attacker.split_at_checked(2))
    else {
        return;
    };
    match (from, into) {
        ("p:", "p:") => {
            w.plots.civic.provinces.remove(lost);
            settle(w, won, &taken);
        }
        ("g:", "p:") => {
            power::dissolve(w, lost, &x.chief);
            settle(w, won, &taken);
        }
        ("g:", _) => power::absorb(w, lost, won, &taken),
        _ => {
            // Bando que toma província: a terra continua com o nome dela, sob o chefe vencedor.
            for p in w.plots.civic.provinces.values_mut() {
                p.members.remove(&x.chief);
                if p.leader == x.chief {
                    p.leader.clear();
                }
            }
            if let Some(p) = w.plots.civic.provinces.get_mut(lost) {
                p.members = taken;
                p.members.insert(x.chief.clone());
                p.leader = x.chief.clone();
                p.since = t;
            }
        }
    }
}
/// Cada pessoa vive numa província só.
fn settle(w: &mut Land, province: &str, names: &BTreeSet<String>) {
    for (name, p) in &mut w.plots.civic.provinces {
        if name != province {
            p.members.retain(|n| !names.contains(n));
        }
    }
    if let Some(p) = w.plots.civic.provinces.get_mut(province) {
        p.members.extend(names.iter().cloned());
    }
}

/// Um passo das guerras em andamento. Nunca começa nenhuma.
pub(super) fn upkeep(w: &mut Land) {
    let t = w.tick;
    w.plots.war.truce.retain(|_, until| t < *until);
    // De trás para frente: encerrar uma não desloca as que faltam.
    for k in (0..w.plots.war.active.len()).rev() {
        campaign(w, k);
    }
}
fn campaign(w: &mut Land, k: usize) {
    let t = w.tick;
    let x = w.plots.war.active[k].clone();
    let holds = |realm: &str, name: &str| chief_of(w, realm) == Some(name) && person(w, name).is_some();
    if !holds(&x.attacker, &x.chief) || !holds(&x.defender, &x.foe) {
        finish(w, k, None, &format!("A guerra entre {} e {} acabou: um dos lados ficou sem quem a comandava.", x.chief, x.foe));
        return;
    }
    if t >= x.since + CAMPAIGN {
        finish(w, k, None, &format!("A campanha de {} contra {} se desfez sem vencedor.", x.chief, x.foe));
        return;
    }
    let keep = |names: &BTreeSet<String>, realm: &str| -> BTreeSet<String> {
        let ours = people_of(w, realm);
        names
            .iter()
            .filter(|n| ours.contains(*n) && person(w, n).is_some_and(|i| !w.shielded(i)))
            .cloned()
            .collect()
    };
    let frozen = [&x.chief, &x.foe].iter().any(|n| person(w, n).is_some_and(|i| w.shielded(i)));
    if frozen {
        return;
    }
    let (troops, guards) = (keep(&x.troops, &x.attacker), keep(&x.guards, &x.defender));
    w.plots.war.active[k].troops = troops;
    w.plots.war.active[k].guards = guards;
    if t < x.since + MUSTER {
        return;
    }
    march(w, k);
    if t.is_multiple_of(BREACH) {
        breach(w, k);
    }
    if t.is_multiple_of(STRIKE / 2) {
        clash(w, k, t.is_multiple_of(STRIKE));
    }
}
/// Quem está em condição de lutar agora.
fn fit(w: &Land, name: &str) -> Option<usize> {
    person(w, name).filter(|&i| !w.jailed(i) && w.people[i].hp > OUT)
}
fn reach(a: &Person) -> usize {
    // Caminhar até alguém para a duas casas: é o alcance de perto.
    if a.hunting_reach() == Some(5) || a.has("Arco") { 5 } else { 2 }
}
fn nearest(w: &Land, i: usize, enemies: &BTreeSet<String>) -> Option<usize> {
    let at = w.people[i].pos;
    enemies
        .iter()
        .filter_map(|n| fit(w, n))
        .filter(|&j| distance(at, w.people[j].pos) <= SIGHT)
        .min_by_key(|&j| (distance(at, w.people[j].pos), j))
}
/// Atacantes vão até o inimigo à vista ou até quem comanda o outro lado; defensores só
/// saem ao encontro de quem chegou perto. O que o jogador mandou fazer vem antes.
fn march(w: &mut Land, k: usize) {
    let t = w.tick;
    let x = w.plots.war.active[k].clone();
    for (names, enemies, attacking) in [(&x.troops, &x.guards, true), (&x.guards, &x.troops, false)] {
        for name in names {
            let Some(i) = fit(w, name) else { continue };
            let goal = nearest(w, i, enemies).or_else(|| if attacking { person(w, &x.foe) } else { None });
            let Some(j) = goal else { continue };
            let (dest, who) = (w.people[j].pos, w.people[j].name.clone());
            let a = &mut w.people[i];
            if !a.manual.is_empty()
                || a.walk.is_some()
                || a.life.explicit_stop
                || a.life.shade.scheme.is_some()
                || a.action.starts_with("Fugindo")
                || !a.guide_ready()
                || distance(a.pos, dest) <= reach(a)
            {
                continue;
            }
            a.seek = who;
            a.seek_cell = None;
            a.target = Some(dest);
            a.focus = "encontrar".into();
            a.until = t + 40;
        }
    }
}
/// Atacante encostado num muro do outro lado, no caminho do alvo, abre um vão.
fn breach(w: &mut Land, k: usize) {
    let x = w.plots.war.active[k].clone();
    let Some(goal) = person(w, &x.foe).map(|j| w.people[j].pos) else { return };
    let defenders = people_of(w, &x.defender);
    for name in &x.troops {
        let Some(i) = fit(w, name) else { continue };
        let at = w.people[i].pos;
        let Some(q) = adjacent(at).find(|&q| w.walls.solid.has(q) && distance(q, goal) < distance(at, goal)) else {
            continue;
        };
        let mut opened = false;
        for p in w.people.iter_mut().filter(|p| defenders.contains(&p.name)) {
            let before = holes(p);
            building::open_hole(p, q);
            opened |= holes(p) > before;
        }
        if opened {
            w.refresh_walls();
            announce(w, &x, &format!("{name} arrombou um muro na guerra."));
            return;
        }
    }
}
fn holes(p: &Person) -> usize {
    p.business
        .creations
        .iter()
        .map(|c| c.design.holes.len())
        .chain(p.business.idea.iter().map(|d| d.holes.len()))
        .sum()
}
fn clash(w: &mut Land, k: usize, attackers: bool) {
    let x = w.plots.war.active[k].clone();
    let (names, enemies, their_realm) = if attackers {
        (&x.troops, &x.guards, &x.defender)
    } else {
        (&x.guards, &x.troops, &x.attacker)
    };
    let shelter = people_of(w, their_realm);
    for name in names {
        let Some(i) = fit(w, name) else { continue };
        let Some(j) = nearest(w, i, enemies) else { continue };
        let (at, there, range) = (w.people[i].pos, w.people[j].pos, reach(&w.people[i]));
        if distance(at, there) > range || range <= 2 && w.walls.between(at, there) {
            continue;
        }
        let covered = w.walls.shelters(&shelter, there, at);
        if conflict::battle(w, i, j, covered) > OUT {
            continue;
        }
        let fallen = w.people[j].name.clone();
        let war = &mut w.plots.war.active[k];
        war.troops.remove(&fallen);
        war.guards.remove(&fallen);
        if fallen == x.chief {
            finish(w, k, Some(false), &format!("{} caiu e o ataque contra {} fracassou.", x.chief, x.foe));
            return;
        }
        if fallen == x.foe {
            finish(w, k, Some(true), &format!("{} venceu {} em combate.", x.chief, x.foe));
            return;
        }
        report(w, "batalha", i, j, &x, format!("{fallen} caiu em combate diante de {name}."));
    }
}

#[cfg(test)]
mod tests;
