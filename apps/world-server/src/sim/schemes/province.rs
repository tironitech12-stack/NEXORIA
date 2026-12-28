//! Províncias: qualquer adulto funda uma, escolhe como quer ser chamado, e os outros
//! entram, saem ou derrubam o líder. Nada aqui prende ninguém.
use super::super::conversation::fold;
use super::*;
use std::collections::BTreeSet;

/// (id, masculino, feminino). Um título pedido em conselho pode fugir desta lista.
const TITLES: [(&str, &str, &str); 10] = [
    ("lider", "líder", "líder"),
    ("chefe", "chefe", "chefe"),
    ("cacique", "cacique", "cacica"),
    ("anciao", "ancião", "anciã"),
    ("guardiao", "guardião", "guardiã"),
    ("prefeito", "prefeito", "prefeita"),
    ("governador", "governador", "governadora"),
    ("presidente", "presidente", "presidenta"),
    ("rei", "rei", "rainha"),
    ("imperador", "imperador", "imperatriz"),
];
const FOUND: [&str; 10] = [
    "fundar_lider", "fundar_chefe", "fundar_cacique", "fundar_anciao", "fundar_guardiao",
    "fundar_prefeito", "fundar_governador", "fundar_presidente", "fundar_rei", "fundar_imperador",
];
const CLAIM: [&str; 10] = [
    "proclamar_lider", "proclamar_chefe", "proclamar_cacique", "proclamar_anciao",
    "proclamar_guardiao", "proclamar_prefeito", "proclamar_governador", "proclamar_presidente",
    "proclamar_rei", "proclamar_imperador",
];
const NAMES: [&str; 12] = [
    "Aurora", "Serra Alta", "Rio Claro", "Pedra Branca", "Mata Verde", "Vale do Sol",
    "Porto Novo", "Campo Largo", "Boa Esperança", "Lua Cheia", "Ribeirão", "Três Pedras",
];
const CROWD: usize = 5;
const TERM: usize = 4320;
const REST: usize = 1440;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Province {
    pub leader: String,
    pub title: String,
    pub members: BTreeSet<String>,
    pub since: usize,
}
/// Nome e título que o jogador sugeriu a alguém; valem se a pessoa resolver fundar.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Wish {
    pub name: String,
    pub title: String,
}

pub(crate) fn is_province(act: &str) -> bool {
    act.starts_with("fundar") || act.starts_with("proclamar") || matches!(act, "aderir" | "deixar" | "destronar")
}
fn title_id(act: &str) -> &str {
    act.split_once('_').map_or("", |p| p.1)
}
fn shown(title: &str, female: bool) -> &str {
    TITLES
        .iter()
        .find(|t| t.0 == title)
        .map_or(title, |t| if female { t.2 } else { t.1 })
}
pub(super) fn meaning(act: &str) -> &'static str {
    macro_rules! both {
        ($id:literal, $word:literal) => {
            if act == concat!("fundar_", $id) {
                return concat!("fundar uma província minha e me declarar ", $word);
            }
            if act == concat!("proclamar_", $id) {
                return concat!("passar a me chamar ", $word, " da minha província");
            }
        };
    }
    both!("lider", "líder");
    both!("chefe", "chefe");
    both!("cacique", "cacique");
    both!("anciao", "ancião");
    both!("guardiao", "guardião");
    both!("prefeito", "prefeito");
    both!("governador", "governador");
    both!("presidente", "presidente");
    both!("rei", "rei");
    both!("imperador", "imperador");
    match act {
        "aderir" => "entrar na província liderada por essa pessoa",
        "deixar" => "sair da minha província",
        "destronar" => "tentar tomar o lugar dessa pessoa como líder da província",
        _ => "",
    }
}
pub(super) fn deed(act: &str, who: &str) -> String {
    match act {
        "aderir" => format!("entrar na província de {who}"),
        "deixar" => "sair da província".into(),
        "destronar" => format!("derrubar {who}"),
        _ if act.starts_with("fundar") => "fundar uma província".into(),
        _ => "mudar meu título".into(),
    }
}
/// Quanto o temperamento puxa para isto.
pub(super) fn will(t: &Temper, act: &str) -> i32 {
    let (g, c, h, b) = (t.greed as i32, t.cunning as i32, t.honor as i32, t.courage as i32);
    match act {
        "aderir" => 30,
        "deixar" => 20,
        "destronar" => (g + b + c) / 2 - h,
        _ => b / 2 + g / 4,
    }
}
/// O título que a pessoa escolheria sozinha.
fn taste(t: &Temper) -> &'static str {
    if t.violence > 65 {
        if t.greed > 60 { "imperador" } else { "chefe" }
    } else if t.greed > 65 {
        "rei"
    } else if t.cunning > 60 {
        "governador"
    } else if t.honor > 60 {
        "presidente"
    } else if t.courage > 50 {
        "cacique"
    } else {
        "lider"
    }
}
fn home<'a>(w: &'a Land, name: &str) -> Option<(&'a String, &'a Province)> {
    w.plots.civic.provinces.iter().find(|(_, p)| p.members.contains(name))
}
pub(super) fn leads(w: &Land, name: &str) -> bool {
    w.plots.civic.provinces.values().any(|p| p.leader == name)
}
/// Apoio de alguém entre os membros: confiança menos rancor.
fn support(w: &Land, members: &BTreeSet<String>, who: &str) -> i32 {
    w.people
        .iter()
        .filter(|p| p.name != who && members.contains(&p.name))
        .map(|p| {
            p.trust.get(who).copied().unwrap_or(0) as i32
                - p.life.shade.grudge.get(who).copied().unwrap_or(0) as i32
        })
        .sum()
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper, add: &mut impl FnMut(&'static str, usize, i32, String)) {
    let a = &w.people[i];
    let me = a.name.as_str();
    let mine = home(w, me);
    let leader = mine.is_some_and(|(_, p)| p.leader == me);
    let crowd = (0..w.people.len()).filter(|&j| w.schemer(j)).count();
    if !leader && crowd >= CROWD {
        let fit = taste(temper);
        // Quem já pertence a uma província pensa duas vezes antes de se separar.
        let urge = temper.courage as i32 / 6 + temper.greed as i32 / 8 - if mine.is_some() { 12 } else { 0 };
        for (k, act) in FOUND.iter().enumerate() {
            add(act, i, if TITLES[k].0 == fit { urge } else { 1 }, "Quero um lugar com as nossas regras".into());
        }
    }
    for (name, p) in &w.plots.civic.provinces {
        let Some(j) = w.people.iter().position(|x| x.name == p.leader && x.hp > 0) else {
            continue;
        };
        if j != i && !p.members.contains(me) && !leader {
            let trust = a.trust.get(&p.leader).copied().unwrap_or(0) as i32;
            let kin = a.life.partners.contains(&p.leader) || a.parents.contains(&p.leader);
            let weight = trust / 2 + if kin { 30 } else { 0 } + if mine.is_none() { 8 } else { -10 };
            add("aderir", j, weight, format!("A província de {name} pode ser boa para mim"));
        }
    }
    let Some((name, p)) = mine else { return };
    if leader {
        for (k, act) in CLAIM.iter().enumerate() {
            if TITLES[k].0 != p.title {
                add(act, i, 1, "Posso ser chamado de outro jeito".into());
            }
        }
    } else if let Some(j) = w.people.iter().position(|x| x.name == p.leader && x.hp > 0) {
        let grudge = a.life.shade.grudge.get(&p.leader).copied().unwrap_or(0) as i32;
        add("deixar", i, grudge / 2, format!("Não me sinto em casa em {name}"));
        let rested = w.plots.civic.tried.get(me).is_none_or(|&t| w.tick >= t + REST);
        if rested {
            let weight = grudge / 2 + (temper.greed as i32 - temper.honor as i32) / 4;
            add("destronar", j, weight, format!("{name} merece líder melhor"));
        }
    }
}

fn leave(w: &mut Land, name: &str) {
    for p in w.plots.civic.provinces.values_mut() {
        p.members.remove(name);
        if p.leader == name {
            p.leader.clear();
        }
    }
}
fn fresh_name(w: &Land, i: usize, wish: &str) -> String {
    let used = &w.plots.civic.provinces;
    if !wish.is_empty() && !used.contains_key(wish) {
        return wish.into();
    }
    let start = (w.seed as usize).wrapping_add(w.tick).wrapping_add(i * 7);
    (0..NAMES.len())
        .map(|k| NAMES[start.wrapping_add(k) % NAMES.len()].to_string())
        .find(|n| !used.contains_key(n))
        .unwrap_or_else(|| format!("Terra de {}", w.people[i].name))
}

pub(super) fn act(w: &mut Land, i: usize, j: usize, act: &str) {
    let (t, a, b) = (w.tick, w.people[i].name.clone(), w.people[j].name.clone());
    let female = w.people[i].sex == 1;
    if act.starts_with("fundar") {
        if leads(w, &a) {
            return;
        }
        let wish = w.plots.civic.wishes.remove(&a).unwrap_or_default();
        let name = fresh_name(w, i, &wish.name);
        let title = if wish.title.is_empty() { title_id(act).to_string() } else { wish.title };
        leave(w, &a);
        let text = format!("{a} fundou a província de {name} e se declarou {}.", shown(&title, female));
        w.plots.civic.provinces.insert(
            name,
            Province { leader: a.clone(), title, members: [a].into(), since: t },
        );
        w.tell("fundar", i, i, true, true, text);
    } else if act.starts_with("proclamar") {
        let title = title_id(act).to_string();
        let Some((name, p)) = w.plots.civic.provinces.iter_mut().find(|(_, p)| p.leader == a) else {
            return;
        };
        let text = format!("{a} agora se diz {} de {name}.", shown(&title, female));
        p.title = title;
        w.tell("proclamar", i, i, true, true, text);
    } else if act == "aderir" {
        if leads(w, &a) {
            return;
        }
        let Some(name) = w.plots.civic.provinces.iter().find(|(_, p)| p.leader == b).map(|p| p.0.clone()) else {
            return;
        };
        leave(w, &a);
        if let Some(p) = w.plots.civic.provinces.get_mut(&name) {
            p.members.insert(a.clone());
        }
        w.tell("aderir", i, j, true, true, format!("{a} passou a viver em {name}."));
    } else if act == "deixar" {
        let Some(name) = home(w, &a).filter(|(_, p)| p.leader != a).map(|p| p.0.clone()) else {
            return;
        };
        leave(w, &a);
        w.tell("deixar", i, i, true, true, format!("{a} deixou {name}."));
    } else if act == "destronar" {
        let Some((name, p)) = home(w, &a).filter(|(_, p)| p.leader == b).map(|(n, p)| (n.clone(), p.clone())) else {
            return;
        };
        w.plots.civic.tried.insert(a.clone(), t);
        // Coroa que passa de pai para filho é mais difícil de tomar.
        let guard = if matches!(p.title.as_str(), "rei" | "imperador") { 20 } else { 0 };
        let won = support(w, &p.members, &a) > support(w, &p.members, &b) + guard;
        let text = if won {
            if let Some(p) = w.plots.civic.provinces.get_mut(&name) {
                p.leader = a.clone();
                p.since = t;
            }
            format!("{a} tirou {b} do comando de {name}.")
        } else {
            let g = w.people[j].life.shade.grudge.entry(a.clone()).or_default();
            *g = g.saturating_add(25).min(100);
            format!("{a} tentou derrubar {b} em {name} e não teve apoio.")
        };
        w.tell("destronar", i, j, won, true, text);
    }
}

/// Mortos saem, o comando passa adiante e os cargos eletivos voltam ao voto.
pub(super) fn upkeep(w: &mut Land) {
    let t = w.tick;
    let alive: BTreeSet<String> = (0..w.people.len())
        .filter(|&i| w.schemer(i))
        .map(|i| w.people[i].name.clone())
        .collect();
    w.plots.civic.wishes.retain(|n, _| alive.contains(n));
    let names: Vec<String> = w.plots.civic.provinces.keys().cloned().collect();
    for name in names {
        let Some(mut p) = w.plots.civic.provinces.get(&name).cloned() else {
            continue;
        };
        p.members.retain(|n| alive.contains(n));
        if p.members.is_empty() {
            w.plots.civic.provinces.remove(&name);
            continue;
        }
        let gone = !p.members.contains(&p.leader);
        let elected = matches!(p.title.as_str(), "prefeito" | "governador" | "presidente");
        if gone || elected && t >= p.since + TERM {
            let child = (matches!(p.title.as_str(), "rei" | "imperador" | "cacique") && gone)
                .then(|| {
                    w.people
                        .iter()
                        .find(|x| p.members.contains(&x.name) && x.parents.contains(&p.leader))
                })
                .flatten()
                .map(|x| x.name.clone());
            let next = child.or_else(|| {
                // Empate fica com quem já manda.
                p.members
                    .iter()
                    .max_by_key(|n| (support(w, &p.members, n), **n == p.leader))
                    .cloned()
            });
            let Some(next) = next else { continue };
            let changed = next != p.leader;
            p.leader = next.clone();
            p.since = t;
            w.plots.civic.provinces.insert(name.clone(), p.clone());
            if changed && let Some(j) = w.people.iter().position(|x| x.name == next && x.hp > 0) {
                let title = shown(&p.title, w.people[j].sex == 1).to_string();
                w.tell("sucessao", j, j, true, true, format!("{next} é quem manda agora em {name}, como {title}."));
            }
        } else {
            w.plots.civic.provinces.insert(name, p);
        }
    }
}

/// Onde cada um mora (ou está): o cliente pinta o território em volta.
pub(super) fn spots<'a>(w: &Land, names: impl Iterator<Item = &'a String>) -> Vec<usize> {
    names
        .filter_map(|n| w.people.iter().find(|x| &x.name == n && x.hp > 0))
        .map(|x| x.home.unwrap_or(x.pos))
        .filter(|&p| p < crate::sim::AREA)
        .collect()
}

pub(super) fn view(w: &Land) -> Value {
    json!(w.plots.civic.provinces.iter().filter_map(|(name, p)| {
        let i = w.people.iter().position(|x| x.name == p.leader && x.hp > 0)?;
        Some(json!({
            "name": name, "title": shown(&p.title, w.people[i].sex == 1),
            "leader": {"id": i, "name": p.leader}, "members": p.members.len(),
            // Terra murada de um membro conta como terra da província.
            "spots": spots(w, p.members.iter().chain([&p.leader]))
                .into_iter()
                .chain(w.walls.walled.iter().filter(|a| p.members.contains(&a.owner)).flat_map(|a| a.spots.clone()))
                .collect::<Vec<_>>(),
        }))
    }).collect::<Vec<_>>())
}

/// Nome e título pedidos na frase do jogador: "funde o reino de Aurora e seja sultão".
pub(super) fn wish(text: &str) -> Wish {
    let list: Vec<&str> = text
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    let low = |k: usize| fold(list[k]);
    let mut out = Wish::default();
    for k in 0..list.len() {
        if matches!(low(k).as_str(), "provincia" | "reino" | "imperio" | "chamada" | "chamado") {
            let name: Vec<&str> = list[k + 1..]
                .iter()
                .skip_while(|w| matches!(fold(w).as_str(), "de" | "do" | "da" | "chamada" | "chamado"))
                .take_while(|w| w.chars().next().is_some_and(char::is_uppercase))
                .take(3)
                .copied()
                .collect();
            if !name.is_empty() {
                out.name = name.join(" ").chars().take(24).collect();
            }
        }
        if matches!(low(k).as_str(), "seja" | "vire" | "como") && k + 1 < list.len() {
            let next = if matches!(low(k + 1).as_str(), "o" | "a" | "um" | "uma") { k + 2 } else { k + 1 };
            if next < list.len() {
                let said = list[next].to_lowercase();
                out.title = TITLES
                    .iter()
                    .find(|t| fold(t.1) == fold(&said) || fold(t.2) == fold(&said))
                    .map_or_else(|| said.chars().take(24).collect(), |t| t.0.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Land {
        let mut w = Land::new(520, false);
        for name in ["Ana", "Davi", "Cora", "Luan", "Bia"] {
            w.add(name, 0, 0);
        }
        w
    }
    #[test]
    fn found_join_and_overthrow() {
        let mut w = town();
        assert!(w.choose_chance(0, "fundar_rei:Ana", "teste"));
        assert!(w.choose_chance(1, "aderir:Ana", "teste"));
        assert!(w.choose_chance(2, "aderir:Ana", "teste"));
        let (name, p) = w.plots.civic.provinces.iter().next().unwrap();
        assert_eq!((p.title.as_str(), p.members.len()), ("rei", 3));
        let name = name.clone();
        w.people[2].trust.insert("Davi".into(), 90);
        w.people[0].trust.insert("Davi".into(), 40);
        w.people[1].life.shade.grudge.insert("Ana".into(), 80);
        w.people[1].until = 0;
        assert!(w.choose_chance(1, "destronar:Ana", "teste"));
        assert_eq!(w.plots.civic.provinces[&name].leader, "Davi");
        w.people[1].hp = 0;
        upkeep(&mut w);
        assert_ne!(w.plots.civic.provinces[&name].leader, "Davi");
    }
    #[test]
    fn advice_names_the_province_and_the_title() {
        let mut w = town();
        assert!(guide::hint(&mut w, 0, "Funde o reino de Flor Azul e seja sultão"));
        assert!(w.choose_chance(0, "fundar_rei:Ana", "teste"));
        assert_eq!(w.plots.civic.provinces["Flor Azul"].title, "sultão");
    }
}
