//! Manipulação: boato que corre de boca em boca, chantagem com segredo e suborno.
//!
//! Boato em circulação é um `Secret { who: autor, act: "boato", victim: alvo }` na memória de quem
//! ouviu. Guardar o autor é o que permite a mentira sair pela culatra.
use super::goods::*;
use super::*;

/// Tempo em que um boato ainda é assunto.
const FRESH: usize = 2880;

/// De quem `i` falaria mal para `j`: o maior rancor, ou, para quem trama, a amizade que atrapalha.
fn victim(w: &Land, i: usize, j: usize) -> Option<(usize, bool)> {
    let ok = |k: usize| k != i && k != j && w.schemer(k) && !kin(w, i, k) && !allies(w, i, k);
    let hated = w.people[i]
        .life
        .shade
        .grudge
        .iter()
        .filter(|(_, v)| **v >= 20)
        .filter_map(|(n, v)| find(w, n).map(|k| (k, *v)))
        .filter(|(k, _)| ok(*k))
        .max_by_key(|(k, v)| (*v, std::cmp::Reverse(*k)))
        .map(|(k, _)| (k, true));
    hated.or_else(|| {
        // Parceria é pública no vale; além dela, só gente que `i` também conhece.
        let liked = w.people[j]
            .life
            .partners
            .iter()
            .chain(w.people[i].ties.keys().filter(|n| w.people[j].ties.contains_key(*n)));
        liked
            .filter_map(|n| find(w, n))
            .find(|&k| ok(k))
            .map(|k| (k, false))
    })
}
fn severity(act: &str) -> i32 {
    match act {
        "matar" => 34,
        "roubar" | "golpe" => 22,
        "ameacar" | "brigar" | "vingar" | "chantagear" | "cobrar" => 16,
        "subornar" | "recrutar" => 12,
        _ => 0,
    }
}
/// O pior segredo que `i` guarda sobre `j`.
fn secret(w: &Land, i: usize, j: usize) -> Option<&Secret> {
    let name = &w.people[j].name;
    w.people[i]
        .life
        .shade
        .secrets
        .iter()
        .filter(|s| s.who == *name && severity(&s.act) > 0)
        .max_by_key(|s| severity(&s.act))
}
fn deed(s: &Secret) -> String {
    match s.act.as_str() {
        "matar" => format!("a morte de {}", s.victim),
        "roubar" => format!("o roubo contra {}", s.victim),
        "golpe" => format!("a traição a {}", s.victim),
        "recrutar" => format!("o convite a {} para um bando", s.victim),
        "subornar" => format!("o suborno a {}", s.victim),
        "cobrar" => format!("a cobrança feita a {}", s.victim),
        _ => format!("o que aconteceu com {}", s.victim),
    }
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper, near: &[usize]) -> Vec<Draft> {
    let a = &w.people[i];
    let (greed, cunning, honor) = (
        temper.greed as i32,
        temper.cunning as i32,
        temper.honor as i32,
    );
    let mut out = vec![];
    let sly = lean(a, &["informante", "segredo", "dividindo", "alianca"]);
    let schemer = a.life.intrigue || cunning + greed > honor + 60;
    for &j in near {
        if let Some((k, hated)) = victim(w, i, j)
            && !allies(w, i, j)
            && !recent(w, "boato", &a.name, j, REST)
        {
            let hate = grudge(w, i, k);
            let bond = partners(w, j, k);
            let weight = cunning / 2 + hate / 3 - honor / 4 + sly / 2 + if bond { 4 } else { 0 }
                - if hated { 0 } else { 8 };
            let weight = if hated || schemer { weight } else { 1 };
            let lines: &[&str] = if hated {
                &[
                    "{k} me fez mal. Se {j} ouvir a minha versão, {k} fica sem apoio",
                    "Ninguém devia confiar em {k}. Vou começar por {j}",
                ]
            } else if bond {
                &[
                    "{j} e {k} andam juntos demais. Separados, os dois precisam de mim",
                    "A parceria de {j} com {k} atrapalha o que eu quero",
                ]
            } else {
                &["Uma dúvida sobre {k} plantada em {j} pode me render muito"]
            };
            let name = w.people[k].name.clone();
            out.push(Draft { act: "boato", target: j, weight, why: say(w, i, j, &name, "", lines) });
        }
        if let Some(s) = secret(w, i, j)
            && !kin(w, i, j)
            && !recent(w, "chantagear", &a.name, j, REST)
            && means(&w.people[j], &[]) >= 2
        {
            let weight = severity(&s.act) + cunning / 2 + greed / 4 - honor / 2 + sly / 2
                - dread(w, i, j) / 4;
            let x = deed(s);
            let why = say(w, i, j, "", &x, &[
                "Sei sobre {x}. {j} pagaria para isso não correr o vale",
                "{j} dorme mal por causa de {x}, e eu sei de tudo",
            ]);
            out.push(Draft { act: "chantagear", target: j, weight, why });
        }
        if recent(w, "subornar", &a.name, j, REST) || means(a, &[]) < 3 {
            continue;
        }
        // Só o que `i` percebeu: quem olhava quando ele agiu. O que `j` guardou, ele não sabe.
        if a.life.shade.seen_by.contains_key(&w.people[j].name) {
            let weight = 24 + cunning / 4 + sly / 2 - honor / 4;
            let why = say(w, i, j, "", "", &[
                "{j} estava olhando quando eu agi. Melhor pagar agora do que me explicar depois",
                "Acho que {j} me viu. Se abrir a boca, perco muito. Um presente resolve",
            ]);
            out.push(Draft { act: "subornar", target: j, weight, why });
        } else if let Some(g) = w.plots.gangs.get(&a.life.shade.gang) {
            let theirs = &w.people[j].life.shade.gang;
            let (weight, line): (i32, &str) = if allies(w, i, j) && greed >= 65 && g.boss == a.name {
                (18 + cunning / 4, "{j} recebe pouco na partilha. Um agrado segura a lealdade")
            } else if !theirs.is_empty() && !allies(w, i, j) {
                (cunning / 3 + greed / 5 - honor / 4 + sly / 2, "{j} é de {k}. Todo mundo tem um preço, e {k} ficaria menor")
            } else {
                continue;
            };
            out.push(Draft { act: "subornar", target: j, weight, why: say(w, i, j, theirs, "", &[line]) });
        }
    }
    out
}

const TALES: [&str; 8] = [
    "esconde comida enquanto os outros passam aperto",
    "mexe nas coisas dos vizinhos à noite",
    "promete ajuda e some na hora do trabalho",
    "fala mal de todo mundo pelas costas",
    "combina uma coisa e cobra outra",
    "já deixou gente para trás na mata",
    "ri de quem confia nas suas trocas",
    "anda vendendo o que não é seu",
];
/// `m` acredita no que ouviu de `from` sobre `k`?
fn believes(w: &Land, m: usize, from: usize, k: usize) -> bool {
    let score = 50 + trust(w, m, from) * 4 + dread(w, m, from) / 5 + grudge(w, m, k) / 2
        + if partners(w, m, from) { 10 } else { 0 }
        - grudge(w, m, from) / 2
        - trust(w, m, k) * 4
        - if partners(w, m, k) { 14 } else { 0 }
        - if kin(w, m, k) { 60 } else { 0 }
        - w.people[m].life.identity.points[3] as i32 * 4;
    luck(w, m, k, 0xb0a7, 100) < score
}
/// O boato pega em `m`: a imagem de `k` cai e uma parceria pode acabar.
fn smear(w: &mut Land, m: usize, k: usize) -> bool {
    add_trust(w, m, k, -3);
    add_grudge(w, m, k, 9);
    luck(w, m, k, 0x5b, 100) < 45 && split(w, m, k)
}
pub(super) fn rumor(w: &mut Land, i: usize, j: usize) {
    let Some((k, _)) = victim(w, i, j) else {
        hide(w, i, "Pensei em espalhar uma história, mas já não havia motivo.");
        return;
    };
    let (author, target) = (w.people[i].name.clone(), w.people[k].name.clone());
    let tale = TALES[luck(w, i, k, 0x7a1, TALES.len()) as usize];
    if believes(w, j, i, k) {
        let at = w.tick;
        learn(&mut w.people[j], &author, "boato", &target, at);
        let cut = smear(w, j, k);
        hide(w, i, &format!("Contei a {} que {target} {tale}. Colou.", w.people[j].name));
        note(w, j, &format!("Ouvi de {author} que {target} {tale}."));
        let mut text = say(w, i, j, &target, tale, &[
            "{i} contou a {j} que {k} {x}.",
            "Corre na boca do vale que {k} {x}. {i} soprou primeiro no ouvido de {j}.",
            "{j} passou a olhar {k} de lado. {i} disse que {k} {x}.",
        ]);
        if cut {
            text += &format!(" A parceria entre {} e {target} acabou ali.", w.people[j].name);
        }
        w.tell("boato", i, j, true, false, text);
        return;
    }
    add_trust(w, j, i, -4);
    add_grudge(w, j, i, 5);
    hide(w, i, &format!("{} não acreditou no que eu disse sobre {target}.", w.people[j].name));
    note(w, j, &format!("{author} tentou me jogar contra {target}. Não caí."));
    // Amigo de verdade conta a quem foi atacado.
    let warned = partners(w, j, k) || trust(w, j, k) >= 3 || Temper::of(&w.people[j]).honor >= 60;
    if warned {
        add_grudge(w, k, i, 20);
        add_trust(w, k, i, -4);
        note(w, k, &format!("Soube que {author} anda inventando histórias sobre mim."));
    }
    let text = say(w, i, j, &target, tale, if warned {
        &[
            "{i} disse a {j} que {k} {x}. {j} não acreditou e avisou {k}.",
            "A mentira de {i} sobre {k} morreu em {j}, que contou tudo a {k}.",
        ]
    } else {
        &["{i} falou mal de {k} para {j}. {j} deu de ombros."]
    });
    w.tell("boato", i, j, false, warned, text);
}
/// O boato anda sozinho entre quem se encontra, e pode topar com a própria vítima.
pub(super) fn upkeep(w: &mut Land) {
    let t = w.tick;
    let mut news = vec![];
    for c in 0..w.people.len() {
        if !w.schemer(c) {
            continue;
        }
        for s in &w.people[c].life.shade.secrets {
            if s.act == "boato" && t < s.at + FRESH && t > s.at {
                news.push((c, s.who.clone(), s.victim.clone(), s.at));
            }
        }
    }
    for (c, author, target, at) in news {
        let (Some(i), Some(k)) = (find(w, &author), find(w, &target)) else {
            continue;
        };
        if !knows(w, c, &author, &target) || w.people[k].hp <= 0 {
            continue;
        }
        for m in 0..w.people.len() {
            if m == c || m == i || !w.schemer(m) || !w.can_hear(c, m) {
                continue;
            }
            if m == k {
                if luck(w, c, k, 0xfa, 100) < 25 {
                    confront(w, i, k, c);
                    break;
                }
            } else if !knows(w, m, &author, &target) && luck(w, c, m, 0x3e, 100) < 30 {
                if believes(w, m, c, k) {
                    learn(&mut w.people[m], &author, "boato", &target, at);
                    smear(w, m, k);
                    let from = w.people[c].name.clone();
                    note(w, m, &format!("{from} me contou uma história feia sobre {target}."));
                } else {
                    note(w, m, &format!("Ouvi falarem mal de {target}. Não acreditei."));
                    add_trust(w, m, k, 1);
                }
            }
        }
    }
}
fn knows(w: &Land, m: usize, author: &str, target: &str) -> bool {
    w.people[m]
        .life
        .shade
        .secrets
        .iter()
        .any(|s| s.act == "boato" && s.who == author && s.victim == target)
}
/// `k` descobre o que dizem dela por `c`. Se convencer, a mentira volta contra o autor `i`.
fn confront(w: &mut Land, i: usize, k: usize, c: usize) {
    let (author, target) = (w.people[i].name.clone(), w.people[k].name.clone());
    let t = Temper::of(&w.people[k]);
    let score = 35 + t.honor as i32 / 3 + t.courage as i32 / 4
        - w.people[k].life.shade.notoriety as i32
        - grudge(w, c, k) / 4;
    add_grudge(w, k, i, 15);
    if luck(w, k, c, 0xde, 100) >= score {
        note(w, k, &format!("Descobri um boato sobre mim. Sei que começou com {author}."));
        let at = w.tick;
        learn(&mut w.people[k], &author, "boato", &target, at);
        return;
    }
    for m in 0..w.people.len() {
        if !knows(w, m, &author, &target) {
            continue;
        }
        w.people[m]
            .life
            .shade
            .secrets
            .retain(|s| !(s.act == "boato" && s.who == author && s.victim == target));
        if m != k && m != i {
            add_trust(w, m, k, 3);
            add_grudge(w, m, k, -9);
            add_trust(w, m, i, -5);
            add_grudge(w, m, i, 8);
            note(w, m, &format!("O que diziam de {target} era mentira de {author}."));
        }
    }
    add_grudge(w, k, i, 15);
    let s = &mut w.people[i].life.shade;
    s.notoriety = s.notoriety.saturating_add(6).min(100);
    hide(w, i, &format!("{target} desmentiu a minha história. Agora desconfiam de mim."));
    let text = say(w, i, k, "", "", &[
        "{j} desmentiu o boato na frente de todos. A mentira voltou contra {i}.",
        "O boato sobre {j} caiu, e o vale descobriu que saiu da boca de {i}.",
        "{j} foi atrás da história até o começo dela: {i}. Ninguém mais acreditou.",
    ]);
    w.tell("boato", i, k, false, true, text);
}

pub(super) fn blackmail(w: &mut Land, i: usize, j: usize) {
    let Some(s) = secret(w, i, j).cloned() else {
        hide(w, i, "O segredo que eu tinha já não vale nada.");
        return;
    };
    let x = deed(&s);
    let b = Temper::of(&w.people[j]);
    let (a, name) = (w.people[i].name.clone(), w.people[j].name.clone());
    let score = 45 + severity(&s.act) + dread(w, j, i) / 4 - b.courage as i32 / 2 - b.violence as i32 / 4;
    let ask = 3 + severity(&s.act) as u32 / 8;
    if luck(w, i, j, 0xb1ac, 100) < score
        && let Some(paid) = pay(w, j, i, ask, &[]).or_else(|| pay(w, j, i, 2, &[]))
    {
        add_grudge(w, j, i, 22);
        add_dread(w, j, i, 14);
        hide(w, i, &format!("{name} pagou {paid} pelo meu silêncio sobre {x}."));
        hide(w, j, &format!("{a} sabe sobre {x}. Paguei {paid} para isso não correr."));
        let text = say(w, i, j, &x, &paid, &[
            "{i} lembrou {j} de um segredo e saiu com {x}.",
            "O silêncio de {i} sobre {k} custou {x} a {j}.",
        ]);
        leak(w, i, j, "chantagear");
        w.tell("chantagear", i, j, true, false, text);
        return;
    }
    // A vítima não cede: o segredo sai, e quem ameaçou também se expõe.
    add_grudge(w, j, i, 30);
    let cool = &mut w.people[j].life.shade.notoriety;
    *cool = cool.saturating_add(severity(&s.act) as u8 / 2).min(100);
    let own = &mut w.people[i].life.shade;
    own.notoriety = own.notoriety.saturating_add(4).min(100);
    own.secrets
        .retain(|q| !(q.who == s.who && q.act == s.act && q.victim == s.victim));
    if let Some(v) = find(w, &s.victim).filter(|&v| v != j && w.people[v].hp > 0) {
        add_grudge(w, v, j, severity(&s.act));
        note(w, v, &format!("{a} contou a todos sobre {name}: {x}."));
    }
    hide(w, i, &format!("{name} não cedeu. Contei tudo."));
    note(w, j, &format!("{a} tentou me chantagear. Não paguei, e agora todos sabem."));
    let text = say(w, i, j, &x, "", &[
        "{j} não cedeu à chantagem de {i}. Agora o vale inteiro sabe sobre {k}.",
        "{i} ameaçou revelar {k}. {j} mandou contar, e {i} contou.",
    ]);
    w.tell("chantagear", i, j, false, true, text);
}

pub(super) fn bribe(w: &mut Land, i: usize, j: usize) {
    let feared = w.people[i].life.shade.seen_by.contains_key(&w.people[j].name);
    let hush = secret(w, j, i).cloned();
    let b = Temper::of(&w.people[j]);
    let value = 3 + hush.as_ref().map_or(1, |s| severity(&s.act) as u32 / 8);
    let (a, name) = (w.people[i].name.clone(), w.people[j].name.clone());
    let mut score = 55 + b.greed as i32 / 2 + trust(w, j, i) * 2 + dread(w, j, i) / 4
        - b.honor as i32 / 2
        - grudge(w, j, i) / 3;
    let rival = grouped_apart(w, i, j);
    if rival {
        score -= 20;
    }
    if luck(w, i, j, 0x5ab, 100) < score {
        let Some(paid) = pay(w, i, j, value, &[]).or_else(|| pay(w, i, j, 2, &[])) else {
            hide(w, i, "Eu não tinha nada que valesse aquele silêncio.");
            return;
        };
        add_trust(w, j, i, 3);
        add_grudge(w, j, i, -25);
        let known = leak(w, i, j, "subornar");
        let lines: &[&str] = if hush.is_some() || feared {
            let known_by = w.people[j].name.clone();
            w.people[i].life.shade.seen_by.remove(&known_by);
            w.people[j].life.shade.secrets.retain(|s| s.who != a || s.act == "boato");
            hide(w, j, &format!("{a} me deu {paid} {}", if hush.is_some() { "para eu esquecer o que vi. Esqueci." } else { "e pediu silêncio. Nem sei do que falava." }));
            &[
                "{j} aceitou {x} de {i} e prometeu não falar de nada.",
                "{i} comprou o silêncio de {j} com {x}.",
            ]
        } else if rival {
            let ours = w.people[i].life.shade.gang.clone();
            gang::defect(w, j, &ours);
            hide(w, j, &format!("{a} me pagou {paid}. Agora ando com {ours}."));
            &[
                "{j} trocou de lado por {x}. {i} sorriu.",
                "Por {x}, {j} largou os antigos companheiros e seguiu {i}.",
            ]
        } else {
            hide(w, j, &format!("{a} me deu {paid}. Vou ficar do lado de {a}."));
            &["{i} deu {x} a {j}. A lealdade voltou.", "Um agrado de {i}, {x}, e {j} deixou a mágoa de lado."]
        };
        hide(w, i, &format!("{name} aceitou {paid}."));
        crate::sim::schemes::civic::bribed(w, i, j);
        let text = say(w, i, j, "", &paid, lines);
        w.tell("subornar", i, j, true, known, text);
        return;
    }
    add_trust(w, j, i, -4);
    let s = &mut w.people[i].life.shade;
    s.notoriety = s.notoriety.saturating_add(4).min(100);
    hide(w, i, &format!("{name} não aceitou o meu presente."));
    note(w, j, &format!("{a} tentou me comprar. Recusei e contei."));
    let text = say(w, i, j, "", "", &[
        "{i} tentou comprar {j}. {j} recusou e contou aos vizinhos.",
        "{j} empurrou de volta o presente de {i}: não estava à venda.",
    ]);
    w.tell("subornar", i, j, false, true, text);
}
/// Dois bandos diferentes, e o de `i` ainda aceita gente.
fn grouped_apart(w: &Land, i: usize, j: usize) -> bool {
    let (a, b) = (&w.people[i].life.shade.gang, &w.people[j].life.shade.gang);
    !a.is_empty() && !b.is_empty() && a != b && gang::open(w, i)
}
