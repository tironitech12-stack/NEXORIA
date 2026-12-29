//! Poder: monopolizar, recrutar, cobrar, boato, chantagear, subornar, golpe, romper.
//!
//! - `goods`: contagem e transferência de bens. Tudo muda de mão; nada nasce nem some.
//! - `market`: monopólio, preço e os freios dele.
//! - `gang`: bando, tributo, cofre, golpe, saída e sucessão.
//! - `whisper`: boato, chantagem e suborno.
use super::*;

mod gang;
mod goods;
mod market;
#[cfg(test)]
mod tests;
mod whisper;

/// Até onde alguém conhecido ainda vale a caminhada.
const REACH: usize = 110;
/// Intervalo mínimo entre dois atos iguais contra a mesma pessoa.
const REST: usize = 720;

/// Uma possibilidade antes do corte: o peso ainda pode passar de 100.
struct Draft {
    act: &'static str,
    target: usize,
    weight: i32,
    why: String,
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper) -> Vec<Chance> {
    // Quem trama ou tem bando ouve falar da banda vizinha; os outros só sabem de quem já viram.
    let scout = w.people[i].life.intrigue || !w.people[i].life.shade.gang.is_empty();
    let near: Vec<usize> = (0..w.people.len())
        .filter(|&j| {
            let far = distance(w.people[i].pos, w.people[j].pos);
            j != i
                && w.schemer(j)
                && far <= REACH
                && (far <= 12
                    || (scout && far <= 80)
                    || w.people[i].ties.contains_key(&w.people[j].name))
        })
        .collect();
    let mut drafts = market::chances(w, i, temper, &near);
    drafts.extend(gang::chances(w, i, temper, &near));
    drafts.extend(whisper::chances(w, i, temper, &near));
    for d in &mut drafts {
        // Possibilidade real nunca some: com peso 1, só o conselho do jogador a faz crescer.
        d.weight -= distance(w.people[i].pos, w.people[d.target].pos) as i32 / 8;
        d.weight = d.weight.max(1);
    }
    drafts.sort_by_key(|d| std::cmp::Reverse(d.weight));
    // Dois alvos por ato bastam; o conselho do jogador mantém o alvo que ele citou.
    let tips = &w.people[i].life.shade.tips;
    let mut kept: Vec<Chance> = vec![];
    for d in drafts {
        let same = kept.iter().filter(|c| c.act == d.act).count();
        let tipped = tips
            .iter()
            .any(|tip| tip.target == w.people[d.target].name);
        if same < 2 || tipped {
            kept.push(Chance {
                act: d.act,
                target: d.target,
                weight: d.weight.min(100) as u8,
                why: d.why,
            });
        }
    }
    kept
}
/// Executa `s` com `i` ao lado de `j`. Devolve false se o ato não é deste módulo.
pub(super) fn act(w: &mut Land, i: usize, j: usize, s: &Scheme) -> bool {
    match s.act.as_str() {
        "monopolizar" => market::corner(w, i, j, &s.why),
        "recrutar" => gang::recruit(w, i, j),
        "cobrar" => gang::collect(w, i, j),
        "golpe" => gang::coup(w, i, j),
        "romper" => gang::leave(w, i, j),
        "boato" => whisper::rumor(w, i, j),
        "chantagear" => whisper::blackmail(w, i, j),
        "subornar" => whisper::bribe(w, i, j),
        _ => return false,
    }
    true
}
/// O bando vencido passa para o vencedor, com o cofre.
pub(super) fn absorb(w: &mut Land, lost: &str, won: &str, taken: &std::collections::BTreeSet<String>) {
    gang::absorb(w, lost, won, taken);
}
/// O bando vencido acaba e o cofre vai para quem venceu.
pub(super) fn dissolve(w: &mut Land, lost: &str, victor: &str) {
    gang::dissolve(w, lost, victor);
}
pub(super) fn upkeep(w: &mut Land) {
    if w.tick.is_multiple_of(20) {
        gang::upkeep(w);
    }
    if w.tick.is_multiple_of(30) {
        market::upkeep(w);
        whisper::upkeep(w);
    }
}

// ---- Leitura e escrita dos sentimentos, usadas pelos três submódulos. ----

fn feel(map: &BTreeMap<String, u8>, name: &str) -> i32 {
    map.get(name).copied().unwrap_or(0) as i32
}
fn grudge(w: &Land, a: usize, b: usize) -> i32 {
    feel(&w.people[a].life.shade.grudge, &w.people[b].name)
}
fn dread(w: &Land, a: usize, b: usize) -> i32 {
    feel(&w.people[a].life.shade.dread, &w.people[b].name)
}
fn trust(w: &Land, a: usize, b: usize) -> i32 {
    feel(&w.people[a].trust, &w.people[b].name).min(10)
}
fn shift(map: &mut BTreeMap<String, u8>, name: String, by: i32) {
    let v = (map.get(&name).copied().unwrap_or(0) as i32 + by).clamp(0, 100);
    if v == 0 {
        map.remove(&name);
    } else {
        map.insert(name, v as u8);
    }
}
fn add_grudge(w: &mut Land, a: usize, b: usize, by: i32) {
    let name = w.people[b].name.clone();
    if a != b {
        shift(&mut w.people[a].life.shade.grudge, name, by);
    }
}
fn add_dread(w: &mut Land, a: usize, b: usize, by: i32) {
    let name = w.people[b].name.clone();
    if a != b {
        shift(&mut w.people[a].life.shade.dread, name, by);
    }
}
fn add_trust(w: &mut Land, a: usize, b: usize, by: i32) {
    let name = w.people[b].name.clone();
    if a != b {
        shift(&mut w.people[a].trust, name, by);
    }
}
fn partners(w: &Land, a: usize, b: usize) -> bool {
    w.people[a].life.partners.contains(&w.people[b].name)
}
fn kin(w: &Land, a: usize, b: usize) -> bool {
    let (x, y) = (&w.people[a], &w.people[b]);
    x.parents.contains(&y.name) || y.parents.contains(&x.name)
}
fn allies(w: &Land, a: usize, b: usize) -> bool {
    let g = &w.people[a].life.shade.gang;
    !g.is_empty() && *g == w.people[b].life.shade.gang
}
fn find(w: &Land, name: &str) -> Option<usize> {
    w.people.iter().position(|p| p.name == name)
}
/// A mesma pessoa (ou qualquer uma, se `who` for vazio) já fez isso com `j` há pouco?
fn recent(w: &Land, act: &str, who: &str, j: usize, span: usize) -> bool {
    let name = &w.people[j].name;
    w.plots
        .events
        .iter()
        .take_while(|e| w.tick < e.at + span)
        .any(|e| e.act == act && e.target == *name && (who.is_empty() || e.who == who))
}
/// Ambição declarada empurra para o ato que combina com ela. Inclina, não obriga.
fn lean(a: &Person, words: &[&str]) -> i32 {
    let text = conversation::fold(&a.life.ambition);
    let dark = ["control", "domin", "acumul", "clandestin", "submundo", "segredo", "monopol"];
    if dark.iter().any(|k| text.contains(k)) && words.iter().any(|k| text.contains(k)) {
        20
    } else {
        0
    }
}
/// Sorteio 0..n próprio de cada cena.
fn luck(w: &Land, i: usize, j: usize, salt: u32, n: usize) -> i32 {
    (chaos(w.seed ^ salt, w.tick, i * 131 + j) % n) as i32
}
/// Escolhe uma versão da frase e troca {i} {j} {k} {x}.
fn say(w: &Land, i: usize, j: usize, k: &str, x: &str, lines: &[&str]) -> String {
    let text = lines[luck(w, i, j, 0x7a1e, lines.len()) as usize]
        .replace("{i}", &w.people[i].name)
        .replace("{j}", &w.people[j].name)
        .replace("{k}", k)
        .replace("{x}", x);
    fuse(text)
}
/// Nome de bando traz artigo: "de A Mão" vira "da Mão", "para Os Corvos" vira "para os Corvos".
fn fuse(mut text: String) -> String {
    for (art, de, a) in [("A", "da", "à"), ("O", "do", "ao"), ("As", "das", "às"), ("Os", "dos", "aos")] {
        text = text
            .replace(&format!(" de {art} "), &format!(" {de} "))
            .replace(&format!(" a {art} "), &format!(" {a} "));
        for link in ["para", "pagar", "e", "comanda", "tomar", "deixou", "largou", "fundaram"] {
            text = text.replace(&format!(" {link} {art} "), &format!(" {link} {} ", art.to_lowercase()));
        }
    }
    text
}
fn note(w: &mut Land, i: usize, text: &str) {
    let t = w.tick;
    w.people[i].note(t, &fuse(text.into()));
}
/// Nota que incrimina ou que a pessoa esconderia.
fn hide(w: &mut Land, i: usize, text: &str) {
    w.confide(i, &fuse(text.into()));
}
/// `i` já fez `j` ceder: é o que ele sabe do medo do outro, sem ler a cabeça de ninguém.
fn cowed(w: &Land, i: usize, j: usize) -> i32 {
    let (a, b) = (&w.people[i].name, &w.people[j].name);
    w.plots.events.iter().any(|e| {
        e.ok && e.who == *a
            && e.target == *b
            && matches!(e.act.as_str(), "ameacar" | "cobrar" | "brigar" | "chantagear")
    }) as i32
}
/// Quem viu guarda o segredo. O autor só percebe parte dos olhares (`seen_by`). Devolve se houve testemunha fora do próprio bando.
fn leak(w: &mut Land, i: usize, j: usize, act: &str) -> bool {
    let (who, victim, at) = (w.people[i].name.clone(), w.people[j].name.clone(), w.tick);
    let seen: Vec<_> = w
        .witnesses(i, j)
        .into_iter()
        .filter(|&k| !allies(w, i, k))
        .collect();
    for &k in &seen {
        learn(&mut w.people[k], &who, act, &victim, at);
        if luck(w, i, k, 0x3e3, 100) < 70 {
            let name = w.people[k].name.clone();
            w.people[i].life.shade.seen_by.insert(name, at);
        }
    }
    !seen.is_empty()
}
fn learn(a: &mut Person, who: &str, act: &str, victim: &str, at: usize) {
    let all = &mut a.life.shade.secrets;
    if all
        .iter()
        .any(|s| s.who == who && s.act == act && s.victim == victim)
    {
        return;
    }
    all.push_front(Secret {
        who: who.into(),
        act: act.into(),
        victim: victim.into(),
        at,
    });
    all.truncate(16);
}
/// Desfaz a parceria dos dois lados. O laço volta ao começo, então só trocas novas a refazem.
fn split(w: &mut Land, a: usize, b: usize) -> bool {
    if a == b || !(partners(w, a, b) || partners(w, b, a)) {
        return false;
    }
    for (x, y) in [(a, b), (b, a)] {
        let name = w.people[y].name.clone();
        let p = &mut w.people[x];
        p.life.partners.retain(|n| *n != name);
        if let Some(tie) = p.ties.get_mut(&name) {
            *tie = (*tie).min(1);
        }
        note(w, x, &format!("Minha parceria com {name} acabou. A confiança se perdeu."));
    }
    true
}
