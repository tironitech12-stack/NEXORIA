//! Bando: chamar gente, cobrar, dividir, tomar a chefia, sair e sobreviver à morte do chefe.
use super::goods::*;
use super::*;

/// Um bando nunca passa de um quinto dos adultos, nem de nove pessoas.
fn limit(w: &Land) -> usize {
    ((0..w.people.len()).filter(|&k| w.schemer(k)).count() / 5).clamp(3, 9)
}
fn gang<'a>(w: &'a Land, i: usize) -> Option<(&'a String, &'a Gang)> {
    w.plots
        .gangs
        .get_key_value(&w.people[i].life.shade.gang)
}
fn boss(w: &Land, i: usize) -> Option<usize> {
    gang(w, i).and_then(|(_, g)| find(w, &g.boss))
}
fn grouped(w: &Land, i: usize) -> bool {
    gang(w, i).is_some_and(|(_, g)| g.members.len() > 1)
}
/// Cobrança recente de que `i` sabe: a dele, a de um companheiro ou a que correu o vale.
fn charged(w: &Land, i: usize, j: usize) -> bool {
    w.plots.events.iter().take_while(|e| w.tick < e.at + REST).any(|e| {
        e.act == "cobrar"
            && e.target == w.people[j].name
            && (e.known || find(w, &e.who).is_some_and(|k| k == i || allies(w, i, k)))
    })
}
/// Alguém de quem `i` tem rancor e que, pelo que o vale sabe, também fez mal a `j`.
fn common(w: &Land, i: usize, j: usize) -> Option<&str> {
    let b = &w.people[j].name;
    w.people[i]
        .life
        .shade
        .grudge
        .iter()
        .filter(|(n, v)| {
            **v >= 20
                && *n != b
                && w.plots.events.iter().any(|e| {
                    e.known
                        && e.who == **n
                        && e.target == *b
                        && !matches!(e.act.as_str(), "proteger" | "reconciliar" | "recrutar" | "romper")
                })
        })
        .max_by_key(|(_, v)| **v)
        .map(|(n, _)| n.as_str())
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper, near: &[usize]) -> Vec<Draft> {
    let a = &w.people[i];
    let (greed, cunning, honor) = (
        temper.greed as i32,
        temper.cunning as i32,
        temper.honor as i32,
    );
    let mine = gang(w, i);
    let chief = boss(w, i);
    let size = mine.map_or(0, |(_, g)| g.members.len());
    let mut out = vec![];

    // Chamar alguém. Quem não tem bando precisa de vontade própria forte ou de um inimigo comum.
    let base = (greed + cunning) / 3 - honor / 3
        + lean(a, &["submundo", "comando", "informante", "clandestin"]) / 2;
    if size < limit(w) {
        for &j in near {
            let b = &w.people[j];
            if grouped(w, j) || recent(w, "recrutar", &a.name, j, REST * 3) || grudge(w, i, j) >= 50 {
                continue;
            }
            let shared = common(w, i, j);
            let (pull, why): (i32, &[&str]) = if shared.is_some() {
                (28, &[
                    "{j} também não suporta {k}. Juntos somos mais fortes",
                    "{k} fez mal a nós dois. {j} vai entender o meu convite",
                ])
            } else if cowed(w, i, j) > 0 {
                (18, &["{j} já cedeu a mim uma vez. Quem cede obedece"])
            } else if b.life.shade.notoriety >= 20 && greed > honor {
                (16, &["{j} já tem fama ruim. Melhor do meu lado do que contra mim"])
            } else if partners(w, i, j) || trust(w, i, j) >= 4 {
                (12, &[
                    "{j} é meu parceiro de confiança. Posso contar com isso para algo maior",
                    "Eu e {j} já trabalhamos juntos. Falta só dar um nome a isso",
                ])
            } else if b.has_shop() || b.business.sales > 0 {
                (12, &["{j} vive de negócio e pode gostar de ganhar mais"])
            } else if food(b) <= 1 || b.home.is_none() {
                (8, &["{j} tem pouco. Quem recebe ajuda na hora certa fica devendo"])
            } else {
                (-100, &["Conheço {j} de vista. Com mais gente comigo, eu teria voz por aqui"])
            };
            let weight = base + pull + if size > 1 { 10 } else { 0 };
            let weight = if weight >= 24 { weight } else { 1 };
            let why = say(w, i, j, shared.unwrap_or(""), "", why);
            out.push(Draft { act: "recrutar", target: j, weight, why });
        }
    }
    // Cobrar: só em nome de um bando de verdade.
    if size > 1 {
        let (name, g) = mine.unwrap();
        let base = (greed + temper.violence as i32) / 3 - honor / 4
            + size as i32 * 2
            + lean(a, &["favor", "dependencia", "submundo"]) / 2;
        for &j in near {
            let b = &w.people[j];
            let can = means(b, &[]);
            if allies(w, i, j) || kin(w, i, j) || can < 2 || b.hunger >= 60 || charged(w, i, j) {
                continue;
            }
            let weight = base + cowed(w, i, j) * 8 + (can as i32).min(20) / 4;
            let weight = if weight >= 10 { weight } else { 1 };
            let lines: &[&str] = if g.vault == 0 && g.stash.values().all(|n| *n == 0) {
                &[
                    "O cofre de {k} está vazio, e {j} tem mais do que precisa",
                    "{j} vive na nossa banda e nunca ajudou {k}",
                ]
            } else {
                &[
                    "{j} tem de sobra. Que pague {k} para ficar em paz",
                    "Se {j} não pagar, os outros também param de pagar",
                ]
            };
            out.push(Draft { act: "cobrar", target: j, weight, why: say(w, i, j, name, "", lines) });
        }
    }
    // Contra o próprio chefe: tomar o lugar ou ir embora.
    if let (Some((name, g)), Some(b)) = (mine, chief)
        && b != i
        && size > 1
        && near.contains(&b)
    {
        let young = w.tick < g.since + REST;
        let hate = grudge(w, i, b);
        let hungry_for_it = greed >= 60 || a.life.intrigue;
        if !recent(w, "golpe", &a.name, b, REST * 2) {
            let weak = w.people[b].hp < 50;
            let weight = (greed + temper.courage as i32) / 4 + hate / 3 - honor / 4
                - dread(w, i, b) / 3
                - trust(w, i, b)
                + if weak { 12 } else { 0 }
                + lean(a, &["comando", "submundo"]) / 2;
            let weight = if young || (hate < 20 && !hungry_for_it) { 1 } else { weight };
            let lines: &[&str] = if weak {
                &["{j} mal se aguenta em pé. Não vai haver hora melhor para tomar {k}"]
            } else if hate >= 20 {
                &["{j} fica com a maior parte e nos trata mal. {k} merece outro chefe"]
            } else {
                &["Eu comandaria {k} melhor do que {j}", "{j} chefia {k}, mas quem faz o trabalho sou eu"]
            };
            out.push(Draft { act: "golpe", target: b, weight, why: say(w, i, b, name, "", lines) });
        }
        let weight = hate / 3 + honor / 3 + dread(w, i, b) / 6 - greed / 5 - trust(w, i, b);
        let moved = !young && (hate >= 15 || honor >= 45 || dread(w, i, b) >= 40);
        {
            let weight = if moved && weight >= 10 { weight } else { 1 };
            let lines: &[&str] = if hate >= 15 {
                &["Não aguento mais {j}. Prefiro seguir sem {k}"]
            } else if dread(w, i, b) >= 40 {
                &["Tenho medo do que {j} ainda vai me pedir. Quero sair de {k}"]
            } else {
                &[
                    "O que {k} faz com os vizinhos não combina comigo",
                    "Entrei em {k} por necessidade. Quero viver do meu trabalho",
                ]
            };
            out.push(Draft { act: "romper", target: b, weight, why: say(w, i, b, name, "", lines) });
        }
    }
    out
}

const HEADS: [&str; 16] = [
    "Os Corvos", "As Víboras", "Os Lobos", "A Irmandade", "A Mão", "A Companhia", "O Punho", "A Sombra",
    "Os Filhos", "O Círculo", "As Garras", "Os Herdeiros", "A Lâmina", "Os Vigias", "O Nó", "As Raposas",
];
const TAILS: [&str; 16] = [
    "do Rio Fundo", "da Pedra Rachada", "da Névoa", "do Tronco Oco", "da Cinza", "do Barranco",
    "da Lua Baixa", "do Vau", "da Brasa", "do Espinheiro", "da Margem Leste", "do Poço Seco",
    "da Trilha Velha", "do Musgo", "da Meia-Noite", "do Ferro Frio",
];
fn christen(w: &Land, i: usize) -> String {
    let n = chaos(w.seed ^ 0xba2d, w.tick, i);
    let free = |s: &String| !w.plots.gangs.contains_key(s);
    let who = &w.people[i].name;
    let own = [format!("Família {who}"), format!("Gente de {who}")];
    if n.is_multiple_of(5)
        && let Some(s) = own.iter().find(|s| free(s))
    {
        return s.clone();
    }
    (0..256)
        .map(|k| (n / 5 + k * 37) % 256)
        .map(|k| format!("{} {}", HEADS[k / 16], TAILS[k % 16]))
        .find(free)
        // 256 nomes tomados ao mesmo tempo é impossível com 96 pessoas, mas o save pode mentir.
        .unwrap_or_else(|| format!("Gente de {who} · {}", w.tick))
}
/// Bando de `i`, criado agora se ele não tiver nenhum.
pub(super) fn ensure(w: &mut Land, i: usize) -> String {
    if let Some((name, _)) = gang(w, i) {
        return name.clone();
    }
    let (name, who) = (christen(w, i), w.people[i].name.clone());
    w.plots.gangs.insert(name.clone(), Gang {
        boss: who.clone(),
        members: vec![who],
        since: w.tick,
        ..Default::default()
    });
    w.people[i].life.shade.gang = name.clone();
    name
}
fn enroll(w: &mut Land, j: usize, name: &str) {
    remove(w, j);
    let who = w.people[j].name.clone();
    w.plots.gangs.get_mut(name).unwrap().members.push(who);
    w.people[j].life.shade.gang = name.into();
}
/// Muda de lado: sai de um bando e entra em outro.
pub(super) fn defect(w: &mut Land, j: usize, name: &str) {
    if let Some(old) = boss(w, j).filter(|&b| b != j) {
        add_grudge(w, old, j, 35);
    }
    enroll(w, j, name);
}
pub(super) fn open(w: &Land, i: usize) -> bool {
    gang(w, i).is_some_and(|(_, g)| g.members.len() < limit(w))
}
/// Tira alguém do bando atual. Bando que fica vazio devolve o cofre a quem saiu.
fn remove(w: &mut Land, i: usize) {
    let name = std::mem::take(&mut w.people[i].life.shade.gang);
    w.people[i].life.shade.hold.clear();
    let who = w.people[i].name.clone();
    let Some(g) = w.plots.gangs.get_mut(&name) else {
        return;
    };
    g.members.retain(|m| *m != who);
    if g.members.is_empty() {
        let g = w.plots.gangs.remove(&name).unwrap();
        refund(w, g, &[i]);
    }
}
pub(super) fn members(w: &Land, i: usize) -> Vec<usize> {
    gang(w, i).map_or(vec![], |(_, g)| {
        g.members.iter().filter_map(|m| find(w, m)).collect()
    })
}

pub(super) fn recruit(w: &mut Land, i: usize, j: usize) {
    if grouped(w, j) || gang(w, i).is_some_and(|(_, g)| g.members.len() >= limit(w)) {
        hide(w, i, &format!("{} já tem lado, ou o bando não comporta mais ninguém.", w.people[j].name));
        return;
    }
    let other = Temper::of(&w.people[j]);
    let shared = common(w, i, j).is_some()
        || w.people[i].life.shade.grudge.iter().any(|(n, v)| *v >= 20 && feel(&w.people[j].life.shade.grudge, n) >= 20);
    let b = &w.people[j];
    let score = 34 + dread(w, j, i) / 2
        + other.greed as i32 / 3
        + trust(w, j, i) * 3
        + if shared { 25 } else { 0 }
        + if partners(w, j, i) { 12 } else { 0 }
        + if food(b) <= 1 { 8 } else { 0 }
        - grudge(w, j, i)
        - other.honor as i32 / 2;
    let (a, b) = (w.people[i].name.clone(), w.people[j].name.clone());
    if luck(w, i, j, 0x2ec, 100) < score {
        let fresh = !grouped(w, i);
        let name = ensure(w, i);
        enroll(w, j, &name);
        add_trust(w, j, i, 2);
        add_trust(w, i, j, 2);
        let known = leak(w, i, j, "recrutar");
        hide(w, i, &format!("{b} entrou para {name}."));
        hide(w, j, &format!("Aceitei o convite de {a}. Agora faço parte de {name}."));
        let lines: &[&str] = if fresh {
            &[
                "{i} e {j} fizeram um pacto. Nasceu o bando {k}.",
                "Com um aperto de mão, {i} e {j} fundaram {k}.",
                "{j} disse sim a {i}. O bando se chama {k}.",
            ]
        } else {
            &[
                "{j} entrou para {k} a convite de {i}.",
                "O bando {k} cresceu: {j} agora anda com {i}.",
            ]
        };
        let text = say(w, i, j, &name, "", lines);
        w.tell("recrutar", i, j, true, known, text);
        return;
    }
    add_trust(w, j, i, -2);
    // Gente honrada não guarda o convite para si.
    let known = other.honor >= 50 && dread(w, j, i) < 40;
    if known {
        let s = &mut w.people[i].life.shade;
        s.notoriety = s.notoriety.saturating_add(3).min(100);
    } else {
        let at = w.tick;
        learn(&mut w.people[j], &a, "recrutar", &b, at);
    }
    hide(w, i, &format!("{b} recusou o meu convite."));
    let told = format!("{a} me chamou para um bando. Recusei.");
    if known { note(w, j, &told) } else { hide(w, j, &told) }
    let text = say(w, i, j, "", "", if known {
        &[
            "{j} recusou o convite de {i} e contou para quem quis ouvir.",
            "{i} chamou {j} para um bando. {j} virou as costas e espalhou a conversa.",
        ]
    } else {
        &[
            "{j} ouviu o convite de {i} e disse que não queria problema.",
            "{i} tentou atrair {j}. Não conseguiu.",
        ]
    });
    w.tell("recrutar", i, j, false, known, text);
}

pub(super) fn collect(w: &mut Land, i: usize, j: usize) {
    let Some(name) = gang(w, i).map(|(n, _)| n.clone()).filter(|_| grouped(w, i) && !allies(w, i, j)) else {
        hide(w, i, "Sem um bando atrás de mim, ninguém paga.");
        return;
    };
    let size = w.plots.gangs[&name].members.len() as i32;
    let b = Temper::of(&w.people[j]);
    let ask = (2 + size as u32 / 2).min(6);
    let lot = bundle(&w.people[j], ask, &[]).or_else(|| bundle(&w.people[j], 1, &[]));
    let score = 42 + size * 6 + dread(w, j, i) / 2 + w.people[i].life.shade.notoriety as i32 / 4
        - b.courage as i32 / 2
        - grudge(w, j, i) / 4
        + (100 - w.people[j].hp).max(0) / 3;
    let gang_folk = members(w, i);
    let chief = boss(w, i).unwrap_or(i);
    let (a, victim) = (w.people[i].name.clone(), w.people[j].name.clone());
    leak(w, i, j, "cobrar");
    let paid = lot.filter(|_| luck(w, i, j, 0x7a8, 100) < score);
    if let Some(lot) = paid {
        for (item, n) in &lot {
            let n = take(&mut w.people[j], item, *n);
            let g = w.plots.gangs.get_mut(&name).unwrap();
            if item == COINS {
                g.vault += n;
            } else {
                *g.stash.entry(item.clone()).or_default() += n;
            }
        }
        let what = list(&lot);
        add_dread(w, j, i, 12);
        add_grudge(w, j, i, 10);
        if chief != i {
            add_dread(w, j, chief, 6);
            add_grudge(w, j, chief, 6);
        }
        hide(w, i, &format!("{victim} pagou {what} para {name}."));
        // Com medo de verdade, a vítima se cala e o vale não fica sabendo.
        let known = dread(w, j, i) < 40;
        let told = format!("{a} me cobrou em nome de {name}. Entreguei {what}.");
        if known { note(w, j, &told) } else { hide(w, j, &told) }
        let text = say(w, i, j, &name, &what, &[
            "{j} pagou {x} a {k}. {i} chamou aquilo de proteção.",
            "{i} passou na casa de {j} e saiu com {x} para {k}.",
            "Para ficar em paz, {j} entregou {x} a {i}, de {k}.",
        ]);
        w.tell("cobrar", i, j, true, known, text);
        return;
    }
    for &m in &gang_folk {
        add_grudge(w, m, j, if m == i || m == chief { 22 } else { 10 });
    }
    add_grudge(w, j, i, 12);
    add_dread(w, j, i, -5);
    hide(w, i, &format!("{victim} não pagou. O bando {name} vai lembrar disso."));
    note(w, j, &format!("{a} exigiu tributo para {name}. Não paguei."));
    let text = say(w, i, j, &name, "", &[
        "{j} se recusou a pagar {k}. {i} foi embora de mãos vazias, mas não esqueceu.",
        "\"Não devo nada a vocês.\" {j} fechou a porta para {i}, de {k}.",
        "{i} exigiu tributo e {j} disse não. O bando {k} guardou o nome.",
    ]);
    w.tell("cobrar", i, j, false, true, text);
}

pub(super) fn coup(w: &mut Land, i: usize, j: usize) {
    let Some(name) = gang(w, i)
        .filter(|(_, g)| g.boss == w.people[j].name && i != j)
        .map(|(n, _)| n.clone())
    else {
        hide(w, i, "Quem eu queria derrubar já não chefia o meu bando.");
        return;
    };
    let t = Temper::of(&w.people[i]);
    let (mut yes, mut no) = (0, 0);
    let folk = members(w, i);
    for &m in folk.iter().filter(|&&m| m != i && m != j) {
        let lean = trust(w, m, i) * 4 + grudge(w, m, j) - trust(w, m, j) * 4 - dread(w, m, j) / 2
            - grudge(w, m, i);
        if lean > 0 { yes += 1 } else { no += 1 }
    }
    let score = 25 + t.courage as i32 / 3 + t.cunning as i32 / 4 + yes * 14 - no * 10
        + if w.people[j].hp < 50 { 18 } else { 0 }
        - w.people[j].life.shade.notoriety as i32 / 4
        - dread(w, i, j) / 4;
    let (a, b) = (w.people[i].name.clone(), w.people[j].name.clone());
    leak(w, i, j, "golpe");
    if luck(w, i, j, 0x601, 100) < score {
        w.plots.gangs.get_mut(&name).unwrap().boss = a.clone();
        add_grudge(w, j, i, 50);
        add_trust(w, j, i, -10);
        split(w, i, j);
        hide(w, i, &format!("Tomei a chefia de {name}."));
        hide(w, j, &format!("{a} me traiu e tomou {name} de mim."));
        // Chefe orgulhoso não fica para obedecer.
        let gone = Temper::of(&w.people[j]).courage >= 40;
        if gone {
            remove(w, j);
        }
        let text = say(w, i, j, &name, "", if gone {
            &[
                "{i} derrubou {j} e agora comanda {k}. {j} saiu jurando troco.",
                "O bando {k} tem novo chefe: {i}. {j} foi posto para fora.",
            ]
        } else {
            &[
                "{i} tomou o lugar de {j} à frente de {k}. {j} ficou, calado.",
                "O bando {k} amanheceu com {i} no comando. {j} baixou a cabeça.",
            ]
        });
        w.tell("golpe", i, j, true, true, text);
        return;
    }
    remove(w, i);
    add_grudge(w, j, i, 45);
    add_dread(w, i, j, 20);
    for m in folk.into_iter().filter(|&m| m != i && m != j) {
        add_trust(w, m, i, -3);
    }
    hide(w, i, &format!("Tentei tomar {name} e falhei. Estou fora."));
    hide(w, j, &format!("{b} continua no comando. {a} tentou me derrubar e perdeu."));
    let text = say(w, i, j, &name, "", &[
        "{i} tentou tomar {k} de {j}. Ninguém seguiu, e {i} perdeu o lugar no bando.",
        "O golpe de {i} contra {j} falhou. O bando {k} fechou as portas para {i}.",
    ]);
    w.tell("golpe", i, j, false, true, text);
}

pub(super) fn leave(w: &mut Land, i: usize, j: usize) {
    let Some(name) = gang(w, i).map(|(n, _)| n.clone()).filter(|_| allies(w, i, j)) else {
        hide(w, i, "Eu já não devia nada a bando nenhum.");
        return;
    };
    let b = Temper::of(&w.people[j]);
    let bitter = luck(w, i, j, 0x0b, 100) < 35 + b.violence as i32 / 2 - trust(w, j, i) * 3;
    let who = w.people[i].name.clone();
    remove(w, i);
    if bitter {
        add_grudge(w, j, i, 30);
        add_trust(w, j, i, -4);
        add_dread(w, i, j, 10);
    }
    hide(w, i, &format!("Deixei {name}. {}", if bitter { "Não gostaram." } else { "Saí em paz." }));
    hide(w, j, &format!("{who} deixou {name}."));
    let known = leak(w, i, j, "romper") || !bitter;
    let text = say(w, i, j, &name, "", if bitter {
        &[
            "{i} largou {k}. {j} chamou aquilo de traição.",
            "{i} disse na cara de {j} que não volta mais para {k}. A conversa terminou mal.",
        ]
    } else {
        &[
            "{i} saiu de {k}. {j} deixou ir.",
            "{i} se despediu de {j} e de {k} para seguir por conta própria.",
        ]
    });
    w.tell("romper", i, j, true, known, text);
}

pub(super) fn absorb(w: &mut Land, lost: &str, won: &str, taken: &std::collections::BTreeSet<String>) {
    let Some(old) = w.plots.gangs.remove(lost) else {
        return;
    };
    for p in &mut w.people {
        if p.life.shade.gang == lost {
            p.life.shade.gang.clear();
            p.life.shade.hold.clear();
        }
    }
    let Some(g) = w.plots.gangs.get_mut(won) else {
        return;
    };
    g.vault += old.vault;
    for (item, n) in old.stash {
        *g.stash.entry(item).or_default() += n;
    }
    for who in taken {
        if !g.members.contains(who) {
            g.members.push(who.clone());
        }
        if let Some(p) = w.people.iter_mut().find(|p| p.name == *who && p.hp > 0) {
            p.life.shade.gang = won.into();
        }
    }
}
pub(super) fn dissolve(w: &mut Land, lost: &str, victor: &str) {
    let Some(old) = w.plots.gangs.remove(lost) else {
        return;
    };
    for p in &mut w.people {
        if p.life.shade.gang == lost {
            p.life.shade.gang.clear();
            p.life.shade.hold.clear();
        }
    }
    let heirs: Vec<usize> = find(w, victor).into_iter().collect();
    refund(w, old, &heirs);
}
pub(super) fn upkeep(w: &mut Land) {
    if w.plots.gangs.is_empty() && w.people.iter().all(|p| p.life.shade.gang.is_empty()) {
        return;
    }
    let names: Vec<String> = w.plots.gangs.keys().cloned().collect();
    // Quem diz ser de um bando que não existe mais volta a ser só um vizinho.
    for p in &mut w.people {
        let s = &mut p.life.shade;
        if !s.gang.is_empty() && !w.plots.gangs.contains_key(&s.gang) {
            s.gang.clear();
        }
    }
    for name in names {
        tidy(w, &name);
    }
}
fn tidy(w: &mut Land, name: &str) {
    let old = w.plots.gangs[name].clone();
    // A verdade está em cada pessoa: assim troca de nome não expulsa ninguém.
    let alive: Vec<usize> = (0..w.people.len())
        .filter(|&k| w.schemer(k) && w.people[k].life.shade.gang == name)
        .collect();
    let fallen: Vec<usize> = (0..w.people.len())
        .filter(|&k| w.people[k].hp <= 0 && w.people[k].life.shade.gang == name)
        .collect();
    for &k in &fallen {
        w.people[k].life.shade.gang.clear();
    }
    let lost = alive.iter().all(|&k| w.people[k].name != old.boss);
    if alive.is_empty() || (alive.len() == 1 && old.grip.is_empty()) {
        for &k in &alive {
            w.people[k].life.shade.gang.clear();
            hide(w, k, &format!("O bando {name} acabou. Sobrei só eu."));
        }
        let g = w.plots.gangs.remove(name).unwrap();
        let heirs = if alive.is_empty() { fallen } else { alive };
        refund(w, g, &heirs);
        return;
    }
    let mut next = old.boss.clone();
    if lost {
        // Rebatizado: um único nome novo, e o antigo não morreu.
        let renamed: Vec<_> = alive
            .iter()
            .copied()
            .filter(|&k| !old.members.contains(&w.people[k].name))
            .collect();
        if find(w, &old.boss).is_none() && renamed.len() == 1 {
            next = w.people[renamed[0]].name.clone();
        } else {
            let heir = alive
                .iter()
                .copied()
                .max_by_key(|&k| {
                    let t = Temper::of(&w.people[k]);
                    let votes: i32 = alive.iter().map(|&m| trust(w, m, k) - grudge(w, m, k) / 5).sum();
                    (votes * 4 + t.courage as i32 + t.greed as i32, std::cmp::Reverse(k))
                })
                .unwrap();
            next = w.people[heir].name.clone();
            hide(w, heir, &format!("Assumi {name} no lugar de {}.", old.boss));
            let dead = find(w, &old.boss).filter(|&d| d != heir);
            let j = dead.or_else(|| alive.iter().copied().find(|&k| k != heir));
            if let Some(j) = j {
                let text = say(w, heir, j, name, &old.boss, &[
                    "{x} se foi. {i} assumiu {k}.",
                    "Sem {x}, o bando {k} escolheu {i} para comandar.",
                ]);
                w.tell("golpe", heir, j, true, true, text);
            }
        }
    }
    let folk = alive.iter().map(|&k| w.people[k].name.clone()).collect();
    let g = w.plots.gangs.get_mut(name).unwrap();
    g.boss = next;
    g.members = folk;
    if w.tick.is_multiple_of(REST) {
        divide(w, name, &alive);
    }
}
/// Partilha do cofre. Chefe ganancioso segura mais, e isso azeda o bando.
fn divide(w: &mut Land, name: &str, folk: &[usize]) {
    let Some(chief) = find(w, &w.plots.gangs[name].boss) else {
        return;
    };
    let mut rest: Vec<usize> = folk.iter().copied().filter(|&k| k != chief).collect();
    if rest.is_empty() {
        return;
    }
    // Quem tem mais fome escolhe primeiro.
    rest.sort_by_key(|&k| (std::cmp::Reverse(w.people[k].hunger), k));
    let stingy = Temper::of(&w.people[chief]).greed >= 65;
    let g = w.plots.gangs.get_mut(name).unwrap();
    let mut pot: Vec<(String, u32)> = std::mem::take(&mut g.stash).into_iter().collect();
    pot.push((COINS.into(), std::mem::take(&mut g.vault)));
    pot.sort_by_key(|(k, _)| !FOOD.contains(&k.as_str()));
    let total: u32 = pot.iter().map(|(_, n)| n).sum();
    // O chefe mesquinho pega uma parte a cada parte dada; o justo divide por igual.
    let turns: Vec<usize> = if stingy {
        rest.iter().flat_map(|&k| [chief, k]).collect()
    } else {
        rest.iter().copied().chain([chief]).collect()
    };
    let (mut got, mut turn) = (vec![0u32; w.people.len()], 0);
    for (item, n) in pot {
        for _ in 0..n {
            let k = turns[turn % turns.len()];
            turn += 1;
            if put(&mut w.people[k], &item, 1) == 0 {
                let g = w.plots.gangs.get_mut(name).unwrap();
                *g.stash.entry(item.clone()).or_default() += 1;
            } else {
                got[k] += 1;
            }
        }
    }
    let who = w.people[chief].name.clone();
    for &k in &rest {
        if total == 0 {
            add_grudge(w, k, chief, 3);
        } else if stingy || got[k] == 0 {
            add_grudge(w, k, chief, 7);
            hide(w, k, &format!("{who} dividiu o cofre de {name}. Fiquei com {} e o chefe com {}.", got[k], got[chief]));
        } else {
            add_trust(w, k, chief, 1);
            add_grudge(w, k, chief, -4);
            hide(w, k, &format!("{who} dividiu o cofre de {name} por igual. Recebi {}.", got[k]));
        }
    }
    if total > 0 {
        hide(w, chief, &format!("Dividi o cofre de {name}. Fiquei com {}.", got[chief]));
    }
}
/// Devolve cofre e mercadoria de um bando que acabou. Sem herdeiro, vai para quem estiver mais perto.
fn refund(w: &mut Land, g: Gang, heirs: &[usize]) {
    let mut pot: Vec<(String, u32)> = g.stash.into_iter().filter(|(_, n)| *n > 0).collect();
    if g.vault > 0 {
        pot.push((COINS.into(), g.vault));
    }
    let mut heirs = heirs.to_vec();
    if heirs.is_empty() {
        heirs.extend((0..w.people.len()).find(|&k| w.schemer(k)).or((!w.people.is_empty()).then_some(0)));
    }
    if heirs.is_empty() {
        return;
    }
    let mut turn = 0;
    for (item, n) in pot {
        for _ in 0..n {
            let k = heirs[turn % heirs.len()];
            turn += 1;
            if put(&mut w.people[k], &item, 1) == 0 {
                // Mochila cheia: fica guardado como mercadoria comum.
                *w.people[k].goods.entry(item.clone()).or_default() += 1;
            }
        }
    }
}
