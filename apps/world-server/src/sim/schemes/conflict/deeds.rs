//! Os atos em si: disputa, desfecho, o que muda de mão e o que cada um passa a sentir.
use super::*;

/// Briga machuca, mas quem quer matar escolhe `matar`.
const BRAWL_FLOOR: i32 = 15;
/// Quem escapa de um ataque mortal escapa com pelo menos isto.
const ESCAPE_FLOOR: i32 = 8;
const SECRETS: usize = 12;

pub(super) fn did_to_me(act: &str) -> &'static str {
    match act {
        "roubar" => "me roubou",
        "ameacar" => "me ameaçou",
        "matar" => "tentou me matar",
        _ => "me bateu",
    }
}
pub(super) fn doing(act: &str, victim: &str) -> String {
    match act {
        "roubar" => format!("roubar {victim}"),
        "ameacar" => format!("ameaçar {victim}"),
        "matar" => format!("atacar {victim} para matar"),
        _ => format!("bater em {victim}"),
    }
}

// ---------- sorte, força e cena ----------

/// Sorte de 0 a 99, fixa para a mesma semente, tick, pessoa e pergunta.
fn luck(w: &Land, i: usize, salt: u32) -> i32 {
    (chaos(w.seed ^ salt.wrapping_mul(0x9E37), w.tick, i) % 100) as i32
}
/// Escolhe uma frase e preenche {a} autor, {b} alvo e {x} coisa ou terceiro.
fn say(w: &Land, i: usize, j: usize, x: &str, lines: &[&str]) -> String {
    let k = chaos(w.seed ^ 0x7a1e, w.tick, i * 64 + j) % lines.len();
    let last = w.plots.events.front().map(|e| e.text.as_str()).unwrap_or("");
    let fill = |s: &str| {
        s.replace("{a}", &w.people[i].name)
            .replace("{b}", &w.people[j].name)
            .replace("{x}", x)
    };
    let text = fill(lines[k]);
    // Dois casos seguidos não caem na mesma frase.
    if text == last {
        fill(lines[(k + 1) % lines.len()])
    } else {
        text
    }
}
/// A melhor arma à mão: ferramenta de sempre ou o que a própria pessoa construiu.
fn weapon(a: &Person) -> (i32, String) {
    let (power, tool) = if a.has("Lança") {
        (14, "uma lança")
    } else if a.axe {
        (11, "um machado")
    } else if a.has("Arco") {
        (10, "um arco")
    } else if a.knife {
        (8, "uma faca")
    } else {
        (0, "as próprias mãos")
    };
    match a.weapon_made() {
        Some((made, name)) if made > power => (made, loot::one(name)),
        _ => (power, tool.into()),
    }
}
/// Força do corpo: atributos, saúde e fôlego. Gente comum fica perto de 57.
fn body(a: &Person) -> i32 {
    let p = a.life.identity.points;
    p[0] as i32 * 5 + p[2] as i32 * 3 + p[6] as i32 * 3 + a.hp / 4 + a.energy.min(100) / 10
}
fn drowsy(a: &Person) -> bool {
    a.action == "Descansando"
}
fn bump(map: &mut BTreeMap<String, u8>, name: &str, n: u8) {
    let slot = map.entry(name.into()).or_default();
    *slot = slot.saturating_add(n).min(100);
}
fn drop_by(map: &mut BTreeMap<String, u8>, name: &str, n: u8) {
    if let Some(slot) = map.get_mut(name) {
        *slot = slot.saturating_sub(n);
        if *slot == 0 {
            map.remove(name);
        }
    }
}
/// Machuca sem matar. Quem já está abaixo do piso não perde mais nada.
fn hurt(w: &mut Land, k: usize, damage: i32, floor: i32) {
    let t = w.tick.max(1);
    let a = &mut w.people[k];
    a.hp = (a.hp - damage).max(a.hp.min(floor));
    a.energy = (a.energy - 6).max(0);
    a.life.wound = t;
    a.life.pain = a.life.pain.saturating_add(damage.clamp(0, 60) as u8).min(100);
}
/// Interrompe a tarefa do momento e desfaz o clima de conversa e acordo entre os dois.
fn disturb(w: &mut Land, i: usize, j: usize, fear: u8) {
    for (x, y) in [(i, j), (j, i)] {
        let other = w.people[y].name.clone();
        let a = &mut w.people[x];
        a.wait = 0;
        a.duration = 0;
        a.life.dialogue = None;
        if a.life.pact.as_ref().is_some_and(|p| p.with == other) {
            a.drop_pact();
        }
        if a.hail == other {
            a.hail.clear();
            if a.focus == "conversa" {
                a.focus.clear();
            }
        }
    }
    let courage = w.people[j].life.identity.points[6] * 6;
    let a = &mut w.people[j];
    a.life.fear = a.life.fear.max(fear.saturating_sub(courage)).min(100);
}
/// Um passo para longe e, se houver abrigo, o rumo de casa. Quem o jogador conduz só recua.
fn flee(w: &mut Land, k: usize, from: usize) {
    let danger = w.people[from].pos;
    let at = w.people[k].pos;
    let step = adjacent(at)
        .filter(|&q| !cave::blocked(w.tiles[q]))
        .max_by_key(|&q| distance(q, danger))
        .filter(|&q| distance(q, danger) > distance(at, danger));
    let t = w.tick;
    let a = &mut w.people[k];
    if let Some(q) = step {
        a.pos = q;
    }
    a.wait = 0;
    a.duration = 0;
    if !a.player
        && a.manual.is_empty()
        && a.walk.is_none()
        && let Some(home) = a.home.filter(|&h| distance(h, danger) > 2)
    {
        a.seek.clear();
        a.seek_cell = Some(atlas::cell_id(home));
        a.target = Some(home);
        a.focus = "encontrar".into();
        a.until = t + 40;
    }
}
fn learn(w: &mut Land, k: usize, i: usize, act: &str, victim: &str) {
    let who = w.people[i].name.clone();
    let at = w.tick;
    let known = &mut w.people[k].life.shade.secrets;
    known.retain(|s| !(s.who == who && s.act == act && s.victim == victim));
    known.push_front(Secret {
        who,
        act: act.into(),
        victim: victim.into(),
        at,
    });
    known.truncate(SECRETS);
}
/// Depois de um susto a pessoa volta a pensar no assunto mais cedo.
fn brood(w: &mut Land, k: usize) {
    let soon = w.tick + 60 + luck(w, k, 71) as usize;
    let next = &mut w.people[k].life.shade.next;
    *next = if *next == 0 { soon } else { soon.min(*next) };
}
struct Mark {
    /// Rancor da vítima e dos seus, confiança perdida, fama ganha e medo.
    victim: u8,
    kin: u8,
    trust: u8,
    fame: u8,
    fear: u8,
}
fn mark(act: &str) -> Mark {
    let (victim, kin, trust, fame, fear) = match act {
        "roubar" => (30, 10, 10, 6, 0),
        "ameacar" => (24, 10, 10, 6, 14),
        "matar" => (80, 45, 40, 22, 30),
        "morte" => (0, 90, 60, 40, 40),
        _ => (26, 14, 10, 6, 8),
    };
    Mark {
        victim,
        kin,
        trust,
        fame,
        fear,
    }
}
/// Espalha as consequências e devolve se o vale ficou sabendo quem foi.
fn aftermath(w: &mut Land, i: usize, j: usize, act: &str, felt: bool, seen: &[usize]) -> bool {
    let m = mark(act);
    let tag = if act == "morte" { "matar" } else { act };
    let (who, victim) = (w.people[i].name.clone(), w.people[j].name.clone());
    if felt {
        learn(w, j, i, tag, &victim);
        let b = &mut w.people[j];
        bump(&mut b.life.shade.grudge, &who, m.victim);
        bump(&mut b.life.shade.dread, &who, m.fear);
        drop_by(&mut b.trust, &who, m.trust.saturating_mul(2));
        brood(w, j);
    }
    let known = felt || !seen.is_empty();
    for &k in seen {
        let loyal = close(&w.people[k], &w.people[i]);
        learn(w, k, i, tag, &victim);
        let c = &mut w.people[k];
        c.life.fear = c.life.fear.max(m.fear);
        if !loyal {
            drop_by(&mut c.trust, &who, m.trust);
            bump(&mut c.life.shade.dread, &who, m.fear / 2);
        }
        // Num flagrante todos se veem; às escondidas, só quem é atento nota que foi visto.
        let alert = 25 + w.people[i].life.identity.points[11] as i32 * 10;
        if felt || act == "morte" || luck(w, k, 8) < alert {
            let (witness, t) = (w.people[k].name.clone(), w.tick);
            w.people[i].life.shade.seen_by.insert(witness, t);
        }
        brood(w, k);
    }
    if !known {
        return false;
    }
    for k in 0..w.people.len() {
        // Quem é próximo dos dois lados não herda a briga, salvo em caso de morte.
        if k == i
            || k == j
            || !w.schemer(k)
            || !close(&w.people[k], &w.people[j])
            || (act != "morte" && close(&w.people[k], &w.people[i]))
        {
            continue;
        }
        if act == "morte" {
            learn(w, k, i, tag, &victim);
            brood(w, k);
        }
        let c = &mut w.people[k];
        bump(&mut c.life.shade.grudge, &who, m.kin);
        drop_by(&mut c.trust, &who, m.trust);
    }
    let shade = &mut w.people[i].life.shade;
    shade.notoriety = shade.notoriety.saturating_add(m.fame).min(100);
    true
}
fn note(w: &mut Land, k: usize, text: String) {
    let t = w.tick;
    w.people[k].note(t, &text);
}
fn name(w: &Land, k: usize) -> String {
    w.people[k].name.clone()
}
fn hide(w: &mut Land, k: usize, text: String) {
    w.confide(k, &text);
}
/// O jogador percebe quem guarda rancor fundo e anda por perto, antes que vire tragédia.
pub(super) fn warn_players(w: &mut Land) {
    for j in 0..w.people.len() {
        if !w.people[j].player || !w.schemer(j) {
            continue;
        }
        let me = name(w, j);
        for k in 0..w.people.len() {
            let foe = name(w, k);
            if k != j
                && w.schemer(k)
                && grudge(&w.people[k], &me) >= 50
                && distance(w.people[k].pos, w.people[j].pos) <= 12
                && !w.people[j].life.shade.dread.contains_key(&foe)
            {
                bump(&mut w.people[j].life.shade.dread, &foe, 10);
                let text = match luck(w, k, 81) % 3 {
                    0 => format!("Cuidado · {foe} me encara com raiva. Melhor não ficar a sós."),
                    1 => format!("Cuidado · Ouvi que {foe} anda falando em me cobrar."),
                    _ => format!("Cuidado · {foe} me segue com os olhos e não esqueceu nada."),
                };
                note(w, j, text);
            }
        }
    }
}

// ---------- guerra ----------

/// Quanto um muro do próprio lado protege.
const COVER: i32 = 24;

pub(super) fn battle(w: &mut Land, i: usize, j: usize, covered: bool) -> i32 {
    let (sharp, arm) = weapon(&w.people[i]);
    let (a, b) = (name(w, i), name(w, j));
    let edge = body(&w.people[i]) + sharp + luck(w, i, j as u32) * 2 / 5
        - body(&w.people[j])
        - weapon(&w.people[j]).0 / 3
        - w.people[j].guard()
        - if covered { COVER } else { 0 }
        - 10;
    let fresh = w.people[j].life.wound == 0;
    // Como nas brigas, o personagem de um jogador escapa com vida.
    let floor = if w.people[j].player { ESCAPE_FLOOR } else { 0 };
    hurt(w, j, (12 + edge / 2).clamp(4, 40), floor);
    bump(&mut w.people[j].life.shade.grudge, &a, 10);
    if fresh {
        note(w, j, format!("{a} me atacou na guerra com {arm}."));
    }
    let hp = w.people[j].hp;
    if hp <= 0 {
        let t = w.tick;
        w.people[i].life.shade.kills += 1;
        let dead = &mut w.people[j];
        dead.life.shade.slain_by = a.clone();
        dead.life.shade.exposed = true;
        dead.action = "Morte em batalha".into();
        dead.life.cause = "Morte em batalha".into();
        dead.note(t, &format!("Fim da vida · Morte em batalha, por {a}."));
        note(w, i, format!("{b} morreu pela minha mão na guerra."));
        bury(w, j);
    } else if hp <= 25 {
        note(w, j, "Estou ferido demais e saí do combate.".into());
        flee(w, j, i);
    }
    hp
}

// ---------- roubo ----------

pub(super) fn steal(w: &mut Land, i: usize, j: usize) {
    let Some(wish) = loot::wish(&w.people[i], &w.people[j]) else {
        let b = name(w, j);
        hide(w, i, format!("Cheguei perto de {b} e já não havia o que levar."));
        return;
    };
    let near = w.witnesses(i, j);
    let (me, him) = (&w.people[i], &w.people[j]);
    let temper = Temper::of(me);
    let (p, q) = (me.life.identity.points, him.life.identity.points);
    let hidden = 45 + temper.cunning as i32 / 4 + p[2] as i32 * 5
        - q[11] as i32 * 5
        - near.len() as i32 * 8
        + if night(w.tick) { 18 } else { 0 }
        + if drowsy(him) { 22 } else { 0 };
    let caught = luck(w, i, 1) >= hidden.clamp(8, 92);
    // Mesmo sem a vítima notar, cada pessoa por perto pode ter visto.
    let seen: Vec<_> = near
        .into_iter()
        .filter(|&k| {
            let eyes = 30 + w.people[k].life.identity.points[11] as i32 * 9;
            luck(w, k, 2) < if caught { 85 } else { eyes }
        })
        .collect();
    let amount = loot::handful(&w.people[j], &wish.loot);
    // Flagrante: quem é ágil ainda foge com o que pegou.
    let grabbed = !caught || luck(w, i, 3) < 25 + (p[2] as i32 - q[0] as i32) * 7;
    let n = if grabbed {
        loot::shift(w, j, i, &wish.loot, amount)
    } else {
        0
    };
    let (a, b) = (name(w, i), name(w, j));
    if n > 0 {
        w.people[i].life.shade.thefts += 1;
    }
    if caught {
        disturb(w, i, j, 25);
    }
    let thing = loot::label(&wish.loot, n.max(1));
    if n == 0 && !caught {
        // Só acontece se não couber mais nada na bolsa de quem tentou. Não houve crime.
        hide(w, i, format!("Não tive onde guardar o que era de {b}. Desisti."));
        let text = say(w, i, j, "", &["{a} rondou as coisas de {b} e foi embora sem levar nada."]);
        w.tell("roubar", i, j, false, false, text);
        return;
    }
    let known = aftermath(w, i, j, "roubar", caught, &seen);
    if n > 0 && !caught {
        hide(w, i, format!("Peguei {thing} de {b} sem que notasse."));
        note(w, j, format!("Sumiu coisa minha: {thing}. Não sei quem levou."));
        if !known {
            suspect(w, i, j);
        }
        let text = say(w, i, j, &thing, &[
            "{a} levou {x} de {b} e saiu andando como se nada fosse.",
            "Quando {b} foi procurar, {x} já estava com {a}.",
            "{a} esperou {b} virar as costas e pegou {x}.",
            "Foi rápido: {a} passou perto de {b} e {x} mudou de bolsa.",
            "{b} ainda não deu falta, mas {a} saiu dali com {x}.",
        ]);
        w.tell("roubar", i, j, true, known, text);
    } else if n > 0 {
        hide(w, i, format!("Peguei {thing} de {b}, mas me viram e tive de correr."));
        note(w, j, format!("{a} arrancou de mim {thing} e correu."));
        flee(w, i, j);
        let text = say(w, i, j, &thing, &[
            "{b} gritou, mas {a} já corria com {x} nas mãos.",
            "{b} viu tudo, e mesmo assim {a} escapou levando {x}.",
            "Houve puxão, tropeço e correria: {a} ficou com {x} de {b}.",
            "{b} reconheceu {a} na fuga. Lá se foi {x}.",
        ]);
        w.tell("roubar", i, j, true, true, text);
    } else {
        hide(w, i, format!("{b} me pegou no ato. Saí de mãos vazias."));
        note(w, j, format!("Peguei {a} mexendo no que é meu."));
        let anger = Temper::of(&w.people[j]);
        let text = if luck(w, j, 4) < (anger.violence as i32 + anger.courage as i32) / 2 {
            hurt(w, i, 6 + luck(w, j, 5) / 12, BRAWL_FLOOR);
            bump(&mut w.people[i].life.shade.dread, &b, 12);
            say(w, i, j, &thing, &[
                "{b} pegou {a} com a mão na bolsa e revidou na hora.",
                "{a} tentou levar {x} de {b} e levou uma surra.",
                "Não deu certo: {b} segurou {a} pelo braço e a conversa foi aos empurrões.",
            ])
        } else {
            say(w, i, j, &thing, &[
                "{b} flagrou {a} tentando pegar {x}. Ninguém saiu bem daquilo.",
                "{a} ficou sem resposta quando {b} perguntou o que procurava ali.",
                "{b} percebeu a tempo e {a} largou {x} no chão, sem levar nada.",
                "No flagrante, {a} inventou uma desculpa. {b} não acreditou.",
            ])
        };
        w.tell("roubar", i, j, false, true, text);
    }
}

/// Sem prova, a vítima às vezes desconfia de alguém por perto. Fama ruim atrai a culpa, e o
/// palpite pode estar errado.
fn suspect(w: &mut Land, i: usize, j: usize) {
    if luck(w, j, 6) >= 40 {
        return;
    }
    let me = &w.people[j];
    let doubt = |k: usize| {
        let p = &w.people[k];
        p.life.shade.notoriety as i32 + grudge(me, &p.name) - 3 * distance(me.pos, p.pos) as i32
    };
    let Some(k) = (0..w.people.len())
        .filter(|&k| {
            k != j
                && w.schemer(k)
                && distance(me.pos, w.people[k].pos) <= NEAR
                && (k == i || !close(&w.people[k], me))
        })
        .max_by_key(|&k| (doubt(k), std::cmp::Reverse(k)))
    else {
        return;
    };
    let who = name(w, k);
    bump(&mut w.people[j].life.shade.grudge, &who, 26);
    let text = match luck(w, j, 7) % 3 {
        0 => format!("Não tenho prova, mas foi {who}. Só pode ter sido."),
        1 => format!("{who} rondava por aqui pouco antes de sumir. Desconfio."),
        _ => format!("Desconfio de {who}. Vou ficar de olho."),
    };
    note(w, j, text);
}

// ---------- ameaça ----------

pub(super) fn threaten(w: &mut Land, i: usize, j: usize) {
    let seen = w.witnesses(i, j);
    let (a, b) = (name(w, i), name(w, j));
    let (mine, his) = (Temper::of(&w.people[i]), Temper::of(&w.people[j]));
    let push = body(&w.people[i]) / 2
        + weapon(&w.people[i]).0
        + mine.violence as i32 / 4
        + mine.courage as i32 / 5
        + w.people[i].life.shade.notoriety as i32 / 4
        + dread(&w.people[j], &a) / 3
        + luck(w, i, 11) / 3;
    let hold = body(&w.people[j]) / 2
        + weapon(&w.people[j]).0
        + his.courage as i32 / 2
        + his.honor as i32 / 8
        + w.people[j].guard()
        + seen.len() as i32 * 5
        + luck(w, j, 12) / 3;
    disturb(w, i, j, 55);
    aftermath(w, i, j, "ameacar", true, &seen);
    if push > hold {
        bump(&mut w.people[j].life.shade.dread, &a, 25);
        // Quem cedeu engole o que viu; a mágoa continua.
        let secrets = &mut w.people[j].life.shade.secrets;
        let before = secrets.len();
        secrets.retain(|s| s.who != a || s.victim == b);
        let hushed = secrets.len() < before;
        w.people[i].life.shade.seen_by.remove(&b);
        let taken = loot::wish(&w.people[i], &w.people[j]).and_then(|x| {
            let n = loot::handful(&w.people[j], &x.loot);
            let n = loot::shift(w, j, i, &x.loot, n);
            (n > 0).then(|| loot::label(&x.loot, n))
        });
        let text = if let Some(x) = &taken {
            hide(w, i, format!("Apertei {b} e recebi {x}."));
            note(w, j, format!("{a} me ameaçou. Entreguei {x} para não apanhar."));
            say(w, i, j, x, &[
                "{a} falou baixo e perto demais. {b} entregou {x}.",
                "{b} olhou para os lados, não viu ajuda e deu {x} a {a}.",
                "\"Ou me dá, ou eu tomo.\" {b} deu {x} a {a}.",
                "{a} nem precisou encostar em {b} para sair com {x}.",
            ])
        } else if hushed {
            hide(w, i, format!("{b} entendeu o recado e vai se calar."));
            hide(w, j, format!("{a} me mandou esquecer o que vi. Vou me calar."));
            say(w, i, j, "", &[
                "{a} lembrou a {b} que certas coisas é melhor não ter visto.",
                "{b} prometeu silêncio. {a} fez questão de ouvir duas vezes.",
                "Depois da visita de {a}, {b} já não se lembra de nada.",
            ])
        } else {
            note(w, i, format!("{b} baixou a cabeça para mim."));
            note(w, j, format!("{a} me ameaçou e eu não respondi."));
            say(w, i, j, "", &[
                "{b} baixou os olhos enquanto {a} falava.",
                "{a} deixou claro quem manda. {b} não discutiu.",
                "{a} cercou {b} e só saiu depois de ouvir um \"está bem\".",
            ])
        };
        flee(w, j, i);
        w.tell("ameacar", i, j, true, true, text);
        return;
    }
    drop_by(&mut w.people[j].life.shade.dread, &a, 10);
    bump(&mut w.people[i].life.shade.grudge, &b, 8);
    if luck(w, j, 13) < his.violence as i32 {
        let text = say(w, i, j, "", &[
            "{b} respondeu à ameaça de {a} com o primeiro soco.",
            "{a} quis meter medo e {b} partiu para cima.",
        ]);
        note(w, j, format!("{a} me ameaçou e eu não esperei a segunda frase."));
        w.tell("ameacar", i, j, false, true, text);
        // As testemunhas já foram contadas na ameaça.
        brawl(w, j, i, &[]);
        return;
    }
    note(w, i, format!("{b} não teve medo de mim."));
    note(w, j, format!("{a} tentou me ameaçar. Não cedi."));
    let text = say(w, i, j, "", &[
        "{b} ouviu a ameaça de {a} até o fim e continuou o que fazia.",
        "{a} levantou a voz. {b} levantou mais.",
        "\"Então tenta.\" {a} não tentou, e {b} ficou onde estava.",
        "A ameaça de {a} não colou: {b} riu e virou as costas.",
    ]);
    w.tell("ameacar", i, j, false, true, text);
}

// ---------- briga e vingança ----------

/// Troca de golpes sem intenção de matar. Devolve se quem começou levou a melhor;
/// `None` se a outra pessoa fugiu antes.
fn clash(w: &mut Land, i: usize, j: usize, heat: i32) -> Option<bool> {
    let courage = Temper::of(&w.people[j]).courage as i32;
    let fear = dread(&w.people[j], &w.people[i].name);
    disturb(w, i, j, 45);
    if luck(w, j, 21) < (45 - courage + fear / 2).clamp(4, 70) {
        flee(w, j, i);
        return None;
    }
    let edge = body(&w.people[i]) - body(&w.people[j]) + heat + luck(w, i, 22) * 2 / 5 - 20;
    let won = edge >= 0;
    let (loser, winner) = if won { (j, i) } else { (i, j) };
    let hard = 8 + edge.abs().min(30) / 4 + luck(w, loser, 23) / 14;
    let light = 2 + luck(w, winner, 24) / 16;
    // Armadura e escudo amortecem, mas todo golpe deixa marca.
    let soften = |k: usize, damage: i32| (damage - w.people[k].guard() / 2).max(1);
    let (hard, light) = (soften(loser, hard), soften(winner, light));
    hurt(w, loser, hard, BRAWL_FLOOR);
    hurt(w, winner, light, BRAWL_FLOOR);
    Some(won)
}
pub(super) fn fight(w: &mut Land, i: usize, j: usize) {
    let seen = w.witnesses(i, j);
    brawl(w, i, j, &seen);
}
fn brawl(w: &mut Land, i: usize, j: usize, seen: &[usize]) {
    let (a, b) = (name(w, i), name(w, j));
    let result = clash(w, i, j, 0);
    aftermath(w, i, j, "brigar", true, seen);
    // Pôr para fora alivia um pouco; perder só aumenta a raiva.
    match result {
        Some(false) => bump(&mut w.people[i].life.shade.grudge, &b, 6),
        _ => drop_by(&mut w.people[i].life.shade.grudge, &b, 14),
    }
    w.people[i].life.frustration = w.people[i].life.frustration.saturating_sub(15);
    let text = match result {
        None => {
            note(w, i, format!("Fui para cima de {b}, que correu."));
            note(w, j, format!("{a} veio para brigar e eu corri."));
            say(w, i, j, "", &[
                "{a} avançou e {b} não ficou para ver o resto.",
                "{b} largou o que fazia e correu quando viu {a} de punho fechado.",
                "{a} queria briga. {b} queria distância, e conseguiu.",
            ])
        }
        Some(true) => {
            note(w, i, format!("Briguei com {b} e levei a melhor."));
            note(w, j, format!("Apanhei de {a}. Não vou esquecer."));
            say(w, i, j, "", &[
                "{a} e {b} se pegaram na terra. {b} demorou a levantar.",
                "Ninguém separou a tempo: {a} derrubou {b} e foi embora.",
                "{b} revidou como pôde, mas {a} bateu mais forte.",
                "Começou com um empurrão e acabou com {b} no chão, diante de {a}.",
                "A discussão entre {a} e {b} virou soco. {b} levou a pior.",
            ])
        }
        Some(false) => {
            note(w, i, format!("Briguei com {b} e apanhei."));
            note(w, j, format!("{a} veio brigar. Saiu pior do que chegou."));
            flee(w, i, j);
            say(w, i, j, "", &[
                "{a} procurou briga e {b} deu mais do que {a} queria.",
                "{b} aguentou firme e {a} saiu mancando.",
                "{a} começou, {b} terminou.",
                "Quem apostou em {a} perdeu: {b} ficou de pé.",
            ])
        }
    };
    w.tell("brigar", i, j, result != Some(false), true, text);
}
pub(super) fn avenge(w: &mut Land, i: usize, j: usize) {
    let seen = w.witnesses(i, j);
    let (a, b) = (name(w, i), name(w, j));
    let robbed = w.people[i]
        .life
        .shade
        .secrets
        .iter()
        .any(|s| s.who == b && s.act == "roubar" && s.victim == a);
    let result = clash(w, i, j, 8);
    let mut back = None;
    if result == Some(true)
        && robbed
        && let Some(x) = loot::wish(&w.people[i], &w.people[j])
    {
        let n = loot::handful(&w.people[j], &x.loot);
        let n = loot::shift(w, j, i, &x.loot, n);
        back = (n > 0).then(|| loot::label(&x.loot, n));
    }
    aftermath(w, i, j, "vingar", true, &seen);
    if result == Some(true) {
        // Conta acertada: resta mágoa, não mais urgência.
        let rage = known_of(&w.people[i].life.shade.grudge, &b) as u8;
        let life = &mut w.people[i].life;
        drop_by(&mut life.shade.grudge, &b, rage / 2 + 10);
        if life.betrayed.as_deref() == Some(b.as_str()) {
            life.betrayed = None;
        }
        life.shade.secrets.retain(|s| s.who != b || s.victim != a);
    } else {
        drop_by(&mut w.people[i].life.shade.grudge, &b, 8);
    }
    let text = match (result, &back) {
        (Some(true), Some(x)) => {
            note(w, i, format!("Cobrei de {b} o que me devia. Voltei com {x}."));
            note(w, j, format!("{a} veio cobrar e levou {x}."));
            say(w, i, j, x, &[
                "{a} cobrou o roubo de {b} e voltou para casa com {x}.",
                "{b} achou que ninguém lembrava. {a} bateu e tomou {x} como paga.",
                "Conta paga: {a} deixou {b} no chão e levou {x}.",
            ])
        }
        (Some(true), None) => {
            note(w, i, format!("Acertei as contas com {b}."));
            note(w, j, format!("{a} se vingou de mim."));
            say(w, i, j, "", &[
                "{a} guardou a mágoa até hoje. Hoje {b} pagou.",
                "\"Você sabe por quê.\" {b} sabia, e {a} não parou por isso.",
                "{a} fez {b} lembrar de cada coisa, golpe por golpe.",
                "{b} pediu para conversar. {a} já tinha passado dessa fase.",
            ])
        }
        (Some(false), _) => {
            note(w, i, format!("Fui me vingar de {b} e voltei pior."));
            note(w, j, format!("{a} tentou se vingar. Eu me defendi."));
            flee(w, i, j);
            say(w, i, j, "", &[
                "{a} foi cobrar {b} e saiu devendo mais.",
                "A vingança de {a} durou pouco: {b} bateu mais forte.",
                "{b} esperava por {a} e não se deixou surpreender.",
            ])
        }
        (None, _) => {
            note(w, i, format!("{b} fugiu de mim. Ainda não acabou."));
            note(w, j, format!("{a} veio se vingar. Escapei."));
            say(w, i, j, "", &[
                "{b} viu nos olhos de {a} o que vinha e correu.",
                "{a} chegou para acertar contas e encontrou {b} já em fuga.",
                "Desta vez {b} escapou de {a}. Desta vez.",
            ])
        }
    };
    w.tell("vingar", i, j, result == Some(true), true, text);
}

// ---------- morte ----------

pub(super) fn kill(w: &mut Land, i: usize, j: usize) {
    let seen = w.witnesses(i, j);
    let (a, b) = (name(w, i), name(w, j));
    let mine = Temper::of(&w.people[i]);
    // Plateia desarma quem ainda tem algo a perder.
    if seen.len() >= 2 && luck(w, i, 31) < 70 - mine.violence as i32 / 2 - mine.courage as i32 / 4 {
        hide(w, i, format!("Havia gente demais perto de {b}. Recuei."));
        note(w, j, "Senti que alguém me rondava com má intenção.".into());
        let text = say(w, i, j, "", &[
            "{a} rondou {b} com má intenção, mas havia olhos demais.",
            "{a} chegou armando algo contra {b} e desistiu ao ver plateia.",
        ]);
        // Só quem planejou sabe o que era aquilo.
        w.tell("matar", i, j, false, false, text);
        return;
    }
    let (sharp, arm) = weapon(&w.people[i]);
    let surprise = 14
        + if night(w.tick) { 8 } else { 0 }
        + if drowsy(&w.people[j]) { 14 } else { 0 }
        + mine.cunning as i32 / 8;
    let edge = body(&w.people[i]) + sharp + surprise + mine.violence as i32 / 8
        - body(&w.people[j])
        - weapon(&w.people[j]).0 * 2 / 3
        - w.people[j].guard()
        - w.people[j].life.identity.points[11] as i32 * 2
        - seen.len() as i32 * 6
        + luck(w, i, 32) * 3 / 5
        - 30;
    // Quem o jogador conduz costuma receber um sinal antes: ameaça, briga, aviso de rancor ou
    // este primeiro ataque. Assassino de verdade não avisa.
    let warned = {
        let life = &w.people[j].life.shade;
        dread(&w.people[j], &a) > 0 || life.secrets.iter().any(|s| s.who == a && s.victim == b)
    };
    let fair = !w.people[j].player || warned || mine.violence >= 70;
    disturb(w, i, j, 100);
    if edge >= 22 && fair {
        slay(w, i, j, &arm, &seen);
        return;
    }
    aftermath(w, i, j, "matar", true, &seen);
    if edge >= 0 {
        hurt(w, j, 24 + edge, ESCAPE_FLOOR);
        hide(w, i, format!("Tentei matar {b}. Escapou com vida."));
        note(w, j, format!("{a} tentou me matar com {arm}. Escapei por pouco."));
        flee(w, j, i);
        let text = say(w, i, j, &arm, &[
            "{a} atacou {b} com {x}. {b} fugiu com ferimentos graves, mas vive.",
            "{b} sobreviveu ao ataque de {a} por um passo de distância.",
            "{a} foi para matar. {b} caiu, levantou e conseguiu escapar.",
            "Faltou pouco: {a} usou {x}, e {b} vai carregar a marca disso.",
        ]);
        w.tell("matar", i, j, false, true, text);
        return;
    }
    hurt(w, i, 12 + (-edge).min(24) / 2, ESCAPE_FLOOR);
    bump(&mut w.people[i].life.shade.dread, &b, 20);
    hide(w, i, format!("Ataquei {b} e fui eu quem quase não voltou."));
    note(w, j, format!("{a} veio me matar com {arm}. Eu me defendi."));
    flee(w, i, j);
    let text = say(w, i, j, &arm, &[
        "{a} atacou {b} com {x} e acabou recuando.",
        "{b} percebeu o ataque a tempo e {a} fugiu com ferimentos.",
        "{a} subestimou {b}. Voltou de lá com ferimentos e sem o que queria.",
    ]);
    w.tell("matar", i, j, false, true, text);
}
fn slay(w: &mut Land, i: usize, j: usize, arm: &str, seen: &[usize]) {
    let (a, b) = (name(w, i), name(w, j));
    let t = w.tick;
    let known = aftermath(w, i, j, "morte", false, seen);
    // O corpo fica com tudo; sem ninguém olhando, quem matou pode levar o que lhe serve.
    let greedy = Temper::of(&w.people[i]).greed >= 30 || loot::food(&w.people[i]) == 0;
    let taken = if seen.is_empty() && greedy {
        loot::strip(w, j, i)
    } else {
        vec![]
    };
    let me = &mut w.people[i];
    me.life.shade.kills += 1;
    me.life.stress = me.life.stress.saturating_add(30).min(100);
    hide(w, i, format!("Matei {b}. Não há volta."));
    if !taken.is_empty() {
        hide(w, i, format!("Levei do corpo de {b}: {}.", taken.join(", ")));
    }
    let cause = if known {
        format!("por {a}")
    } else {
        "ninguém viu quem foi".into()
    };
    let dead = &mut w.people[j];
    dead.hp = 0;
    dead.life.shade.slain_by = a.clone();
    dead.life.shade.exposed = known;
    dead.action = "Morte violenta".into();
    dead.life.cause = "Morte violenta".into();
    dead.note(t, &format!("Fim da vida · Morte violenta, {cause}."));
    bury(w, j);
    for k in 0..w.people.len() {
        if k != i && k != j && w.schemer(k) && close(&w.people[k], &w.people[j]) {
            let line = if known {
                format!("{a} matou {b}. Isso não se perdoa.")
            } else {
                format!("Encontraram {b} sem vida. Ninguém sabe quem foi.")
            };
            let c = &mut w.people[k];
            c.life.joy = 0;
            c.life.stress = c.life.stress.saturating_add(25).min(100);
            c.note(t, &line);
        } else if seen.contains(&k) {
            hide(w, k, format!("Vi {a} matar {b}. Não consigo tirar isso da cabeça."));
        }
    }
    if !seen.is_empty() {
        flee(w, i, j);
    }
    let text = say(w, i, j, &arm, &[
        "{a} matou {b} com {x}.",
        "{b} não vai voltar para casa. Foi {a}, com {x}.",
        "O vale perdeu {b}. Quem fez isso foi {a}.",
        "{a} esperou o momento certo e tirou a vida de {b}.",
        "{b} morreu pelas mãos de {a}.",
    ]);
    w.tell("matar", i, j, true, known, text);
}
/// Tira a pessoa morta dos planos dela e dos outros.
fn bury(w: &mut Land, j: usize) {
    let t = w.tick;
    let b = w.people[j].name.clone();
    let dead = &mut w.people[j];
    dead.seek.clear();
    dead.seek_cell = None;
    dead.target = None;
    dead.walk = None;
    dead.manual.clear();
    dead.hail.clear();
    dead.hail_who = None;
    dead.lead.clear();
    dead.lead_at = None;
    dead.dismantle = None;
    dead.focus.clear();
    dead.wait = 0;
    dead.duration = 0;
    dead.drop_pact();
    dead.life.dialogue = None;
    dead.life.shade.scheme = None;
    dead.life.shade.tips.clear();
    for (k, p) in w.people.iter_mut().enumerate() {
        if k == j {
            continue;
        }
        let mut idle = false;
        if p.life.shade.scheme.as_ref().is_some_and(|s| s.target == b) {
            p.life.shade.scheme = None;
            idle = true;
        }
        if p.seek == b {
            p.seek.clear();
            p.seek_cell = None;
            p.target = None;
            idle = true;
        }
        if p.life.pact.as_ref().is_some_and(|x| x.with == b) {
            p.drop_pact();
            idle = true;
        }
        if p.hail == b {
            p.hail.clear();
            idle = true;
        }
        if p.hail_who == Some(j) {
            p.hail_who = None;
            p.walk = None;
        }
        if p.lead == b {
            p.lead.clear();
            p.lead_at = None;
            idle = true;
        }
        if p.life
            .dialogue
            .as_ref()
            .is_some_and(|d| d.speaker == j || d.listener == j)
        {
            p.life.dialogue = None;
        }
        if p.life.betrayed.as_deref() == Some(b.as_str()) {
            p.life.betrayed = None;
        }
        p.life.shade.grudge.remove(&b);
        p.life.shade.dread.remove(&b);
        p.life.shade.seen_by.remove(&b);
        p.life.shade.tips.retain(|x| x.target != b);
        // O que essa pessoa fez morre com ela; o que fizeram com ela continua valendo.
        p.life.shade.secrets.retain(|s| s.who != b);
        if idle && p.manual.is_empty() {
            p.focus.clear();
            p.until = t;
        }
    }
}

// ---------- denúncia ----------

pub(super) fn denounce(w: &mut Land, i: usize, j: usize) {
    let (a, b) = (name(w, i), name(w, j));
    let Some(s) = w.people[i]
        .life
        .shade
        .secrets
        .iter()
        .find(|s| s.who == b && HOSTILE.contains(&s.act.as_str()))
        .cloned()
    else {
        note(w, i, format!("Já não tinha o que provar contra {b}."));
        return;
    };
    let same = |x: &Secret| x.who == s.who && x.act == s.act && x.victim == s.victim;
    let mine = Temper::of(&w.people[i]);
    let his = Temper::of(&w.people[j]);
    // Pesa a palavra de cada um e quem mais viu a mesma coisa.
    let others = w
        .people
        .iter()
        .enumerate()
        .filter(|(k, p)| *k != i && p.hp > 0 && p.life.shade.secrets.iter().any(same))
        .count() as i32;
    let believed = 35 + mine.honor as i32 / 3
        + w.people[j].life.shade.notoriety as i32 / 2
        + others * 12
        - his.cunning as i32 / 4
        - w.people[i].life.shade.notoriety as i32 / 3;
    let ok = luck(w, i, 41) < believed.clamp(10, 95);
    disturb(w, i, j, 0);
    // Contou, contou: não repete a mesma denúncia todo dia.
    w.people[i].life.shade.secrets.retain(|x| !same(x));
    bump(&mut w.people[j].life.shade.grudge, &a, if ok { 22 } else { 12 });
    drop_by(&mut w.people[j].trust, &a, 15);
    // Já falou: calar essa pessoa não adianta mais.
    w.people[j].life.shade.seen_by.remove(&a);
    brood(w, j);
    let victim = if s.victim == a { "quem fala" } else { &s.victim };
    let what = match s.act.as_str() {
        "roubar" => format!("o roubo contra {victim}"),
        "ameacar" => format!("as ameaças contra {victim}"),
        "matar" => format!("o ataque contra {victim}"),
        _ => format!("a agressão contra {victim}"),
    };
    if !ok {
        note(w, i, format!("Denunciei {b} e me olharam como se eu mentisse."));
        note(w, j, format!("{a} me acusou. Neguei e acreditaram em mim."));
        let text = say(w, i, j, &what, &[
            "{a} acusou {b} e contou sobre {x}. Pouca gente acreditou.",
            "{b} negou tudo com calma, e {a} ficou falando para ninguém.",
            "Palavra contra palavra: {a} não convenceu o vale sobre {x}.",
        ]);
        w.tell("denunciar", i, j, false, true, text);
        return;
    }
    crate::sim::schemes::civic::accused(w, j, &s.act);
    let (fame, fear) = match s.act.as_str() {
        "matar" => (30, 15),
        "roubar" => (14, 0),
        _ => (12, 5),
    };
    let shade = &mut w.people[j].life.shade;
    shade.notoriety = shade.notoriety.saturating_add(fame).min(100);
    let slain = s.act == "matar"
        && w.people
            .iter()
            .any(|p| p.name == s.victim && p.hp <= 0 && p.life.shade.slain_by == b);
    let prey = w.people.iter().position(|p| p.name == s.victim);
    if let (true, Some(v)) = (slain, prey) {
        w.people[v].life.shade.exposed = true;
    }
    for k in 0..w.people.len() {
        if k == i || k == j || !w.schemer(k) || close(&w.people[k], &w.people[j]) {
            continue;
        }
        let hurt = prey == Some(k);
        let dear = !hurt && prey.is_some_and(|v| close(&w.people[k], &w.people[v]));
        if hurt || dear {
            // Quem não sabia quem tinha sido passa a saber.
            learn(w, k, j, &s.act, &s.victim);
            brood(w, k);
        }
        let c = &mut w.people[k];
        drop_by(&mut c.trust, &b, fame);
        if fear > 0 {
            bump(&mut c.life.shade.dread, &b, fear);
        }
        if hurt || dear {
            let m = mark(if slain { "morte" } else { &s.act });
            let level = if hurt { m.victim } else { m.kin };
            let slot = c.life.shade.grudge.entry(b.clone()).or_default();
            *slot = (*slot).max(level);
        }
        if hurt {
            bump(&mut c.trust, &a, 10);
        }
    }
    for e in &mut w.plots.events {
        if e.who == b && e.act == s.act && e.target == s.victim {
            e.known = true;
        }
    }
    let told = if s.victim == a {
        format!("Contei ao vale que {b} {}.", did_to_me(&s.act))
    } else {
        format!("Contei ao vale que vi {b} {}.", doing(&s.act, &s.victim))
    };
    note(w, i, told);
    note(w, j, format!("{a} me denunciou. Agora me olham diferente."));
    let text = say(w, i, j, &what, &[
        "{a} contou ao vale {x}. O nome de {b} já não vale o mesmo.",
        "\"Foi {b}.\" {a} disse em voz alta, e muita gente acreditou.",
        "{a} apontou {b} na frente de todos e contou {x}.",
        "Depois do que {a} revelou, portas se fecham para {b}.",
        "{b} tentou sair de perto, mas {a} contou {x} até o fim.",
    ]);
    w.tell("denunciar", i, j, true, true, text);
}

// ---------- proteção ----------

pub(super) fn protect(w: &mut Land, i: usize, j: usize) {
    let (a, b) = (name(w, i), name(w, j));
    let Some(k) = hunter(w, i, j) else {
        let him = &mut w.people[j];
        him.life.fear = him.life.fear.saturating_sub(30);
        for d in him.life.shade.dread.values_mut() {
            *d = d.saturating_sub(10);
        }
        bump(&mut him.trust, &a, 8);
        note(w, i, format!("Fiquei ao lado de {b} até o medo passar."));
        note(w, j, format!("{a} ficou comigo quando precisei."));
        let text = say(w, i, j, "", &[
            "{a} sentou perto de {b} e não saiu até o medo passar.",
            "{b} não ficou só: {a} montou guarda por perto.",
            "{a} cuidou de {b} depois do que houve.",
        ]);
        w.tell("proteger", i, j, true, true, text);
        return;
    };
    let foe = name(w, k);
    let (mine, his) = (Temper::of(&w.people[i]), Temper::of(&w.people[k]));
    let edge = body(&w.people[i]) + weapon(&w.people[i]).0 + mine.courage as i32 / 3 + 12
        - body(&w.people[k])
        - weapon(&w.people[k]).0
        - his.violence as i32 / 3
        + luck(w, i, 51) / 2
        - 25;
    bump(&mut w.people[j].trust, &a, 12);
    bump(&mut w.people[k].life.shade.grudge, &a, 10);
    if edge >= 0 {
        let t = w.tick;
        let c = &mut w.people[k];
        c.life.shade.scheme = None;
        if c.seek == b {
            c.seek.clear();
            c.seek_cell = None;
            c.focus.clear();
            c.until = t;
        }
        bump(&mut c.life.shade.dread, &a, 18);
        note(w, i, format!("Fiquei entre {foe} e {b}. {foe} recuou."));
        note(w, j, format!("{a} me defendeu de {foe}."));
        note(w, k, format!("{a} se meteu e me fez recuar."));
        let text = say(w, i, j, &foe, &[
            "{a} ficou entre {x} e {b}. {x} preferiu ir embora.",
            "{x} vinha atrás de {b} e encontrou {a} no caminho.",
            "\"Vai ter de passar por mim.\" {x} não passou, e {b} pôde respirar.",
            "{a} chamou {x} pelo nome antes que chegasse a {b}. Bastou.",
        ]);
        w.tell("proteger", i, j, true, true, text);
    } else {
        hurt(w, i, 5 + (-edge).min(30) / 4, BRAWL_FLOOR);
        bump(&mut w.people[i].life.shade.grudge, &foe, 20);
        note(w, i, format!("Tentei parar {foe} e apanhei por {b}."));
        note(w, j, format!("{a} apanhou para me defender de {foe}."));
        let text = say(w, i, j, &foe, &[
            "{a} tentou segurar {x} para salvar {b} e levou a pior.",
            "{x} empurrou {a} e seguiu atrás de {b}.",
            "{a} se pôs na frente de {b}, mas {x} passou assim mesmo.",
        ]);
        w.tell("proteger", i, j, false, true, text);
    }
}

// ---------- reconciliação ----------

pub(super) fn reconcile(w: &mut Land, i: usize, j: usize) {
    let (a, b) = (name(w, i), name(w, j));
    let him = &w.people[j];
    let rage = grudge(him, &a);
    let sorry = owes(w, i, j) && rage >= grudge(&w.people[i], &b);
    let open = 85 - rage
        + him.life.identity.points[EMPATHY] as i32 * 6
        + him.trust.get(&a).copied().unwrap_or(0) as i32 / 4
        + if close(&w.people[i], him) { 12 } else { 0 }
        - Temper::of(him).violence as i32 / 5;
    if luck(w, j, 61) >= open.clamp(5, 95) {
        // Rejeitar também esfria um pouco: a outra parte veio até aqui.
        drop_by(&mut w.people[j].life.shade.grudge, &a, 5);
        note(w, i, format!("Procurei {b} para fazer as pazes. Ainda não quis."));
        note(w, j, format!("{a} veio com conversa de paz. Ainda não consigo."));
        let text = say(w, i, j, "", &[
            "{a} estendeu a mão. {b} olhou para ela e foi embora.",
            "{b} ouviu {a} em silêncio e disse que era cedo demais.",
            "{a} pediu paz a {b}. A resposta foi não.",
        ]);
        w.tell("reconciliar", i, j, false, true, text);
        return;
    }
    // Quem fez o mal leva algo de comer, se tiver mais de um.
    let gift = if sorry && w.people[i].bag[0] > 1 {
        loot::shift(w, i, j, &loot::Loot::Bag(0), 1)
    } else {
        0
    };
    for (x, other) in [(i, &b), (j, &a)] {
        let p = &mut w.people[x];
        drop_by(&mut p.life.shade.dread, other, 30);
        let rage = known_of(&p.life.shade.grudge, other) as u8;
        drop_by(&mut p.life.shade.grudge, other, rage / 2 + 20);
        if p.life.betrayed.as_deref() == Some(other.as_str()) {
            p.life.betrayed = None;
        }
        // O que ficou perdoado deixa de ser motivo; a morte de alguém querido, não.
        let own = p.name.clone();
        p.life
            .shade
            .secrets
            .retain(|s| s.who != *other || s.victim != own);
        bump(&mut p.trust, other, 8);
        *p.ties.entry(other.clone()).or_default() += 1;
        p.life.stress = p.life.stress.saturating_sub(15);
        p.life.joy = p.life.joy.saturating_add(12).min(100);
    }
    let text = if gift > 0 {
        note(w, i, format!("Pedi desculpas a {b} e levei uma fruta."));
        note(w, j, format!("{a} pediu desculpas e me trouxe uma fruta. Aceitei."));
        say(w, i, j, "", &[
            "{a} levou uma fruta e um pedido de desculpas. {b} aceitou os dois.",
            "{a} e {b} dividiram fruta e palavras difíceis. Terminou em paz.",
            "\"Eu errei.\" {b} aceitou a fruta de {a} e o assunto morreu ali.",
        ])
    } else if sorry {
        note(w, i, format!("Pedi desculpas a {b}. Tirei um peso das costas."));
        note(w, j, format!("{a} me pediu desculpas. Resolvi aceitar."));
        say(w, i, j, "", &[
            "{a} pediu desculpas sem rodeios, e {b} aceitou.",
            "{b} demorou a responder, mas apertou a mão de {a}.",
            "{a} admitiu o que fez. {b} disse que basta de briga.",
        ])
    } else {
        note(w, i, format!("Perdoei {b}. Não quero mais viver com isso."));
        note(w, j, format!("{a} disse que não guarda mais raiva de mim."));
        say(w, i, j, "", &[
            "{a} procurou {b} e disse que não guarda mais raiva.",
            "{a} perdoou {b}. O vale ficou um pouco mais leve.",
            "Sem plateia nem cobrança, {a} fez as pazes com {b}.",
        ])
    };
    w.tell("reconciliar", i, j, true, true, text);
}
