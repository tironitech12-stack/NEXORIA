//! Conflito direto: roubar, ameaçar, brigar, matar, vingar, denunciar, proteger, reconciliar.
//!
//! - este arquivo: motivos e pesos (`chances`), despacho (`act`) e desgaste do tempo (`upkeep`).
//! - `deeds`: o que acontece em cada ato e o que fica depois dele.
//! - `loot`: posse que troca de mão sem criar nem sumir nada.
use super::*;

mod deeds;
mod loot;
#[cfg(test)]
mod tests;

/// Atos que põem outra pessoa em perigo ou em prejuízo.
const HOSTILE: [&str; 5] = ["roubar", "ameacar", "brigar", "matar", "vingar"];
/// Até onde alguém vai por fome ou inveja, e por contas antigas.
const NEAR: usize = 18;
const FAR: usize = 40;
/// Quem disputa o mesmo recurso a poucos passos.
const ELBOW: usize = 6;
/// Por quantos ticks um segredo ainda move alguém.
const FRESH: usize = 4 * 1440;
const EMPATHY: usize = 7;

fn known_of(map: &BTreeMap<String, u8>, name: &str) -> i32 {
    map.get(name).copied().unwrap_or(0) as i32
}
/// Rancor efetivo: traição de um acordo já vale rancor, mesmo antes de qualquer trama.
fn grudge(a: &Person, name: &str) -> i32 {
    let base = known_of(&a.life.shade.grudge, name);
    if a.life.betrayed.as_deref() == Some(name) {
        base.max(45)
    } else {
        base
    }
}
fn dread(a: &Person, name: &str) -> i32 {
    known_of(&a.life.shade.dread, name)
}
/// Parceria, casal, pais, filhos e irmãos.
fn close(a: &Person, b: &Person) -> bool {
    a.life.partners.contains(&b.name)
        || a.parents.contains(&b.name)
        || b.parents.contains(&a.name)
        || a.parents.iter().any(|p| !p.is_empty() && b.parents.contains(p))
}
fn night(t: usize) -> bool {
    !(6..20).contains(&(t / 60 % 24))
}
/// `i` fez mal a `j` e ainda não acertou isso? Só usa o que `i` mesmo fez e viveu.
fn owes(w: &Land, i: usize, j: usize) -> bool {
    let (me, him) = (&w.people[i].name, &w.people[j].name);
    w.plots
        .events
        .iter()
        .take_while(|e| w.tick < e.at + FRESH)
        .find_map(|e| {
            let peace = e.act == "reconciliar" && e.ok;
            if peace && ((e.who == *me && e.target == *him) || (e.who == *him && e.target == *me)) {
                return Some(false);
            }
            (e.who == *me
                && e.target == *him
                && HOSTILE.contains(&e.act.as_str())
                && (e.ok || e.known))
                .then_some(true)
        })
        .unwrap_or(false)
}
/// Quem parece ir atrás de `j` para o mal, aos olhos de `i`: vai na direção dele à vista de
/// todos, e `i` conhece o histórico ou a fama. Pode ser engano.
fn threat_seen(w: &Land, i: usize, j: usize) -> Option<usize> {
    let (me, him) = (&w.people[i], &w.people[j]);
    let walking = format!("Indo encontrar {}", him.name);
    (0..w.people.len()).find(|&k| {
        let foe = &w.people[k];
        k != i
            && k != j
            && w.schemer(k)
            && foe.action == walking
            && distance(foe.pos, him.pos) <= 12
            && (foe.life.shade.notoriety >= 10
                || dread(me, &foe.name) >= 10
                || me.life.shade.secrets.iter().any(|s| s.who == foe.name))
    })
}
/// Quem está de fato atrás de `j` agora. Só para o desfecho dos atos, nunca para motivos.
fn hunter(w: &Land, i: usize, j: usize) -> Option<usize> {
    let name = &w.people[j].name;
    (0..w.people.len()).find(|&k| {
        k != i
            && k != j
            && w.schemer(k)
            && w.people[k].life.shade.scheme.as_ref().is_some_and(|s| {
                s.target == *name && HOSTILE.contains(&s.act.as_str())
            })
            && distance(w.people[k].pos, w.people[j].pos) <= 12
    })
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper) -> Vec<Chance> {
    let mut out = vec![];
    let me = &w.people[i];
    let sight = 8 + me.life.identity.points[11] as usize;
    for j in 0..w.people.len() {
        if j == i || !w.schemer(j) {
            continue;
        }
        let far = distance(me.pos, w.people[j].pos);
        let him = &w.people[j];
        let known = me.ties.contains_key(&him.name);
        if far <= FAR && (known || far <= sight || grudge(me, &him.name) > 0) {
            weigh(w, i, j, far, temper, &mut out);
        }
    }
    out
}
/// Pesa tudo o que `i` poderia fazer com `j`. Sem motivo concreto, nada entra na lista.
fn weigh(w: &Land, i: usize, j: usize, far: usize, m: &Temper, out: &mut Vec<Chance>) {
    let (me, him) = (&w.people[i], &w.people[j]);
    let name = him.name.as_str();
    let (greed, violence, cunning, honor, courage) = (
        m.greed as i32,
        m.violence as i32,
        m.cunning as i32,
        m.honor as i32,
        m.courage as i32,
    );
    let empathy = me.life.identity.points[EMPATHY] as i32;
    let (rage, fear) = (grudge(me, name), dread(me, name));
    let ours = close(me, him);
    // Motivo real nunca some por peso baixo: o conselho do jogador soma depois, em `guide::sway`.
    let mut add = |act: &'static str, weight: i32, why: String| {
        out.push(Chance {
            act,
            target: j,
            weight: weight.clamp(1, 90) as u8,
            why,
        });
    };
    // Conselho recebido também é motivo, mas sozinho vale o mínimo.
    let told = |act: &str| {
        me.life.shade.tips.iter().any(|t| {
            !t.against && t.act == act && (t.target == name || (t.target.is_empty() && far <= NEAR))
        })
    };
    let wish = loot::wish(me, him);
    let recent = |s: &&Secret| w.tick < s.at + FRESH;
    // O que eu sei contra essa pessoa, e se percebi que ela me viu fazer algo errado.
    let proof = me
        .life
        .shade
        .secrets
        .iter()
        .filter(recent)
        .find(|s| s.who == name && HOSTILE.contains(&s.act.as_str()));
    let exposed = me
        .life
        .shade
        .seen_by
        .get(name)
        .is_some_and(|at| w.tick < at + FRESH);
    // Alguém querido que essa pessoa matou.
    let blood = me
        .life
        .shade
        .secrets
        .iter()
        .find(|s| s.who == name && s.act == "matar" && s.victim != me.name)
        .filter(|s| w.people.iter().any(|p| p.name == s.victim && p.hp <= 0))
        .map(|s| s.victim.as_str());

    if let Some(wish) = &wish {
        // Fome fala mais alto que a honra; inveja não.
        let brake = if wish.hunger { honor / 4 } else { honor * 2 / 5 };
        let bond = if ours && !me.life.intrigue { 8 } else { 0 };
        add(
            "roubar",
            wish.base + greed / 3 + cunning / 5 + rage / 5 - brake
                - empathy * 2
                - bond
                - fear / 3
                - far as i32 / 6,
            wish.why.clone(),
        );
    }
    if violence >= 25 || greed >= 50 || rage >= 30 || exposed {
        let weight = (violence + courage) / 3 + rage / 4 + if exposed { 15 } else { 0 }
            - honor * 2 / 5
            - empathy * 2
            - fear / 2;
        if exposed {
            add("ameacar", weight, format!("{name} viu o que eu fiz e pode falar"));
        } else if let Some(wish) = &wish {
            let why = format!("{name} tem {} e cede se eu apertar", wish.what());
            add("ameacar", weight + wish.base / 3, why);
        } else if rage >= 30 {
            add("ameacar", weight, format!("Quero que {name} aprenda a me respeitar"));
        } else if told("ameacar") {
            add("ameacar", 1, format!("Me disseram para dar um susto em {name}"));
        }
    } else if told("ameacar") {
        add("ameacar", 1, format!("Me disseram para dar um susto em {name}"));
    }
    // Atrito do dia: disputa pelo mesmo recurso ou cabeça quente com quem está perto.
    let rival = far <= ELBOW
        && me.action == him.action
        && ["Coletando", "Buscando", "Procurando", "Extraindo"]
            .iter()
            .any(|k| me.action.starts_with(k));
    let heated = far <= NEAR && (me.life.frustration > 22 || me.life.stress > 45);
    if rage >= 20 || (violence >= 15 && (rival || heated)) {
        let (spark, why) = if rage >= 20 {
            (rage / 3, format!("Ainda não engoli o que {name} fez comigo"))
        } else if rival {
            (12, format!("{name} quer pegar o que eu vi primeiro"))
        } else {
            (8, format!("Nada dá certo hoje e {name} ainda me provoca"))
        };
        add(
            "brigar",
            violence / 3 + spark + me.life.frustration as i32 / 6
                - honor / 5
                - empathy * 2
                - fear / 3
                - if ours { 4 } else { 0 },
            why,
        );
    } else if told("brigar") {
        add("brigar", 1, format!("Me disseram para enfrentar {name}"));
    }
    // Matar: rancor fundo, ou índole violenta com motivo forte. Honra e empatia derrubam.
    // Fora disso a ideia pode até passar pela cabeça, com o peso mínimo.
    let strong = rage >= 25
        || exposed
        || violence >= 80
        || wish.as_ref().is_some_and(|x| x.base >= 20);
    let driven = rage >= 75 || (violence >= 60 && strong);
    let advised = told("matar");
    if (driven || rage >= 25 || exposed || advised) && him.due.is_none() {
        let raw = (violence * 6 + rage * 4) / 10 + if blood.is_some() { 15 } else { 0 };
        let why = if let Some(dead) = blood {
            format!("{name} matou {dead} e continua andando por aí")
        } else if rage >= 25 {
            format!("Enquanto {name} viver, não vou ter paz")
        } else if exposed {
            format!("{name} viu demais e não posso deixar que conte")
        } else if advised {
            format!("Me disseram para acabar com {name} e a ideia não me larga")
        } else if let Some(wish) = &wish {
            format!("{name} tem {} e não quero deixar ninguém para reclamar", wish.what())
        } else {
            format!("Quero que o vale me tema, e {name} está ao meu alcance")
        };
        let weight = raw * (100 - honor) / 100 * (6 - empathy) / 6 - fear / 4;
        add("matar", if driven { weight } else { 1 }, why);
    }
    if rage >= 25 {
        let mine = proof.filter(|s| s.victim == me.name);
        let why = if let Some(dead) = blood {
            format!("Devo isso a {dead}: {name} tem de pagar")
        } else if let Some(s) = mine {
            format!("{name} {} e isso não vai ficar assim", deeds::did_to_me(&s.act))
        } else if me.life.betrayed.as_deref() == Some(name) {
            format!("{name} me abandonou no meio do nosso acordo")
        } else {
            format!("{name} fez mal a gente minha e vai ouvir de mim")
        };
        add(
            "vingar",
            rage / 2 + violence / 5 + courage / 6 - honor / 5 - empathy * 4 - fear / 3,
            why,
        );
    }
    if let Some(s) = proof {
        let own = s.victim == me.name;
        let dear = w.people.iter().any(|p| p.name == s.victim && close(me, p));
        let why = if own {
            format!("{name} {} e o vale precisa saber", deeds::did_to_me(&s.act))
        } else {
            format!("Vi {name} {} e não quero me calar", deeds::doing(&s.act, &s.victim))
        };
        add(
            "denunciar",
            honor / 3 + courage / 6 + empathy * 2 - cunning / 6 - fear / 2
                + if own || dear { 10 } else { 0 }
                + if s.act == "matar" { 12 } else { 0 }
                - if ours { 25 } else { 0 },
            why,
        );
    }
    if far <= NEAR && (ours || empathy >= 4) {
        let weight = 18 + empathy * 5 + courage / 4 + honor / 5 + if ours { 12 } else { 0 };
        if let Some(k) = threat_seen(w, i, j) {
            let foe = &w.people[k].name;
            add(
                "proteger",
                weight - dread(me, foe) / 3,
                format!("{foe} vai na direção de {name} e eu sei do que é capaz"),
            );
        } else if him.life.wound > 0 && w.tick < him.life.wound + 240 {
            let why = format!("{name} está com ferimentos e não pode ficar sem companhia");
            add("proteger", weight / 2, why);
        }
    }
    if rage >= 10 && blood.is_none() {
        add(
            "reconciliar",
            honor / 4 + empathy * 6 - violence / 5 - rage / 3 + if ours { 10 } else { 0 },
            format!("Cansei de guardar raiva de {name}"),
        );
    } else if owes(w, i, j) {
        add(
            "reconciliar",
            honor / 3 + empathy * 5 - cunning / 5 - violence / 6 + if ours { 10 } else { 0 },
            format!("Fiz mal a {name} e isso me pesa"),
        );
    }
}

/// Golpe de guerra, com as armas e proteções de cada um. Devolve a saúde que sobrou em `j`.
pub(super) fn battle(w: &mut Land, i: usize, j: usize, covered: bool) -> i32 {
    deeds::battle(w, i, j, covered)
}

/// Executa `s` com `i` ao lado de `j`. Devolve false se o ato não é deste módulo.
pub(super) fn act(w: &mut Land, i: usize, j: usize, s: &Scheme) -> bool {
    match s.act.as_str() {
        "roubar" => deeds::steal(w, i, j),
        "ameacar" => deeds::threaten(w, i, j),
        "brigar" => deeds::fight(w, i, j),
        "matar" => deeds::kill(w, i, j),
        "vingar" => deeds::avenge(w, i, j),
        "denunciar" => deeds::denounce(w, i, j),
        "proteger" => deeds::protect(w, i, j),
        "reconciliar" => deeds::reconcile(w, i, j),
        _ => return false,
    }
    true
}

/// O tempo desgasta rancor, medo e fama; e quem está perto percebe a perseguição de alguém seu.
pub(super) fn upkeep(w: &mut Land) {
    let t = w.tick;
    if t.is_multiple_of(10) {
        alert_friends(w);
    }
    if !t.is_multiple_of(60) {
        return;
    }
    deeds::warn_players(w);
    for a in w.people.iter_mut().filter(|a| a.hp > 0) {
        let shade = &mut a.life.shade;
        // Rancor fundo leva três vezes mais tempo para baixar.
        shade.grudge.retain(|_, g| {
            if *g < 70 || t.is_multiple_of(180) {
                *g = g.saturating_sub(1);
            }
            *g > 0
        });
        shade.seen_by.retain(|_, at| t < *at + FRESH);
        shade.dread.retain(|_, d| {
            *d = d.saturating_sub(1);
            *d > 0
        });
        if t.is_multiple_of(120) {
            shade.notoriety = shade.notoriety.saturating_sub(1);
        }
    }
}
/// Uma vez por perseguição, quem gosta do alvo reconsidera o que está fazendo.
fn alert_friends(w: &mut Land) {
    let t = w.tick;
    for k in 0..w.people.len() {
        let Some(s) = &w.people[k].life.shade.scheme else {
            continue;
        };
        if t - s.since >= 10 || !HOSTILE.contains(&s.act.as_str()) {
            continue;
        }
        let Some(j) = w.people.iter().position(|p| p.name == s.target && p.hp > 0) else {
            continue;
        };
        for i in 0..w.people.len() {
            if i != k
                && i != j
                && w.people[i].life.shade.next > t
                && distance(w.people[i].pos, w.people[j].pos) <= 8
                && close(&w.people[i], &w.people[j])
            {
                w.people[i].life.shade.next = t;
            }
        }
    }
}
