//! Monopólio: juntar um recurso até o preço subir para os outros, e o que derruba isso.
use super::goods::*;
use super::*;

/// Recurso, itens contados e palavras de ambição que puxam para ele.
type Trade = (&'static str, &'static [&'static str], &'static [&'static str]);
const TRADES: [Trade; 3] = [
    ("madeira", &["Tábua", "Tora"], &["madeira", "tora"]),
    ("comida", &FOOD, &["aliment", "comida", "peixe"]),
    ("minério", &["Metal", "Ferro", "Cobre", "Minério"], &["mina", "minerio", "jazida", "metal"]),
];
/// Vizinhança em que um domínio faz sentido: ninguém controla o vale inteiro a pé.
const REGION: usize = 50;
/// Vontade mínima: vizinho comum e só um pouco ganancioso não sai comprando tudo.
const DRIVE: i32 = 18;
/// Menos que isto na mão do bando não é domínio.
const FLOOR: u32 = 16;

fn items(res: &str) -> &'static [&'static str] {
    TRADES.iter().find(|t| t.0 == res).map_or(&[], |t| t.1)
}
/// Quanto a pessoa segura, em valor. Pilha enorme conta até 40 para não distorcer a vizinhança.
fn held(a: &Person, res: &str) -> u32 {
    items(res)
        .iter()
        .map(|k| count(a, k) * worth(k))
        .sum::<u32>()
        .min(40)
}
fn region(w: &Land, center: usize) -> Vec<usize> {
    let pos = w.people[center].pos;
    (0..w.people.len())
        .filter(|&k| w.schemer(k) && distance(pos, w.people[k].pos) <= REGION)
        .collect()
}
/// (na mão do grupo de `i`, total da vizinhança, vizinhos de fora)
fn share(w: &Land, i: usize, res: &str) -> (u32, u32, usize) {
    let (mut ours, mut all, mut out) = (0, 0, 0);
    for k in region(w, i) {
        let n = held(&w.people[k], res);
        all += n;
        if k == i || allies(w, i, k) {
            ours += n;
        } else {
            out += 1;
        }
    }
    if let Some(g) = w.plots.gangs.get(&w.people[i].life.shade.gang) {
        let n: u32 = items(res)
            .iter()
            .map(|k| g.stash.get(*k).copied().unwrap_or(0) * worth(k))
            .sum();
        ours += n;
        all += n;
    }
    (ours, all, out)
}
fn grip(w: &Land, i: usize) -> &str {
    w.plots
        .gangs
        .get(&w.people[i].life.shade.gang)
        .map_or("", |g| g.grip.as_str())
}
fn sellable(a: &Person, res: &str) -> u32 {
    let n: u32 = items(res).iter().map(|k| spare(a, k) * worth(k)).sum();
    if res == "comida" {
        n.min(2 * food(a).saturating_sub(if a.hunger >= 45 { 5 } else { 3 }))
    } else {
        n
    }
}

pub(super) fn chances(w: &Land, i: usize, temper: &Temper, near: &[usize]) -> Vec<Draft> {
    let a = &w.people[i];
    let base = (temper.greed as i32 + temper.cunning as i32) / 3 - temper.honor as i32 / 4;
    let mut out = vec![];
    if near.is_empty() || base + 20 < DRIVE {
        return out;
    }
    let busy = grip(w, i);
    for (res, _, words) in TRADES {
        let pull = base + lean(a, words);
        if pull < DRIVE || (!busy.is_empty() && busy != res) || means(a, items(res)) < 2 {
            continue;
        }
        let (ours, all, _) = share(w, i, res);
        for &j in near {
            let b = &w.people[j];
            let can = sellable(b, res);
            if can < 2
                || allies(w, i, j)
                || grudge(w, j, i) >= 40
                || recent(w, "monopolizar", &a.name, j, REST * 2)
            {
                continue;
            }
            let part = (ours * 100 / all.max(1)) as i32;
            let why = say(w, i, j, "", res, if busy == res {
                &[
                    "{j} ainda guarda {x}. Se eu comprar, o preço continua sendo meu",
                    "Enquanto {j} tiver {x}, alguém pode me furar o preço",
                ]
            } else if part >= 40 {
                &[
                    "Já tenho {muita} {x}. Com a parte de {j}, quem precisar vai ter de falar comigo",
                    "Falta pouco para {a} {x} desta banda ser {minha}, e {j} tem sobra",
                ]
            } else {
                &[
                    "{j} tem {x} sobrando. Quem junta primeiro põe o preço depois",
                    "Posso comprar a sobra de {x} de {j} antes que os outros sintam falta",
                    "Se {a} {x} de {j} vier para mim, os vizinhos vão depender do que eu decidir",
                ]
            });
            out.push(Draft {
                act: "monopolizar",
                target: j,
                weight: pull - 6 + part / 6 + (can as i32).min(12) / 3,
                why: tune(why, res),
            });
        }
    }
    out
}
/// `i` compra a sobra de `j`. Vale moeda ou troca; `j` pode recusar.
pub(super) fn corner(w: &mut Land, i: usize, j: usize, why: &str) {
    let busy = grip(w, i).to_string();
    // O recurso do motivo, se ainda existir; senão, o que mais sobra em `j`.
    let Some((res, _, _)) = TRADES
        .into_iter()
        .filter(|t| busy.is_empty() || busy == t.0)
        .filter(|t| sellable(&w.people[j], t.0) >= 2 && means(&w.people[i], t.1) >= 2)
        .max_by_key(|t| {
            (why.contains(t.0), sellable(&w.people[j], t.0) + held(&w.people[i], t.0))
        })
    else {
        note(w, i, &format!("Queria comprar de {}, mas não havia sobra ou eu não tinha com que pagar.", w.people[j].name));
        return;
    };
    let price = 1 + w.people[j].life.shade.squeeze.min(1) as u32;
    let mood = 70 + trust(w, j, i) * 3 + dread(w, j, i) / 3
        - grudge(w, j, i)
        - if Temper::of(&w.people[j]).greed > 65 { 20 } else { 0 };
    let except = items(res);
    let budget = means(&w.people[i], except) / price;
    let want = sellable(&w.people[j], res).min(budget).min(16);
    if luck(w, i, j, 0xc0, 100) >= mood || want < 2 {
        add_trust(w, j, i, -1);
        let text = say(w, i, j, "", res, &[
            "{i} quis levar {toda} {a} {x} que sobrava de {j}. Ouviu um não.",
            "{j} desconfiou da pressa de {i} em comprar {x} e fechou a mão.",
            "{i} ofereceu troca {pela} {x} de {j}, que preferiu guardar para os vizinhos.",
        ]);
        note(w, i, &format!("{} não quis me vender.", w.people[j].name));
        note(w, j, &format!("{} queria toda a minha sobra. Achei estranho e recusei.", w.people[i].name));
        w.tell("monopolizar", i, j, false, true, tune(text, res));
        return;
    }
    // Separa o que `j` entrega, do mais valioso ao menos, sem tocar na reserva dele.
    let (mut left, mut lot) = (want, vec![]);
    let mut edible = sellable(&w.people[j], "comida") / 2;
    for k in except {
        let mut n = spare(&w.people[j], k).min(left / worth(k));
        if res == "comida" {
            n = n.min(edible);
            edible -= n;
        }
        let room = if matches!(*k, "Fruta" | "Tora") { 255 - count(&w.people[i], k) } else { n };
        let n = n.min(room);
        if n > 0 {
            left -= n * worth(k);
            lot.push((k.to_string(), n));
        }
    }
    let value: u32 = lot.iter().map(|(k, n)| worth(k) * n).sum();
    let paid = if value == 0 { None } else { pay(w, i, j, value * price, except) };
    let Some(paid) = paid else {
        note(w, i, "O negócio não fechou: faltou com que pagar.");
        return;
    };
    for (k, n) in &lot {
        pass(w, j, i, k, *n);
    }
    let got = list(&lot);
    add_trust(w, j, i, 1);
    note(w, i, &format!("Comprei {got} de {} por {paid}. Vou segurar.", w.people[j].name));
    note(w, j, &format!("Vendi {got} a {} por {paid}.", w.people[i].name));
    let text = say(w, i, j, &paid, &got, &[
        "{i} comprou {x} de {j} por {k} e guardou tudo.",
        "{i} levou {x} de {j}. Pagou {k} e não disse para quê.",
        "{i} juntou mais {x}. {j} recebeu {k}.",
    ]);
    w.tell("monopolizar", i, j, true, true, text);
    settle(w, i, j, res);
}
/// Concorda artigo e adjetivo com o recurso.
fn tune(mut text: String, res: &str) -> String {
    let male = res == "minério";
    for (mark, f, m) in [
        ("{a}", "a", "o"),
        ("{A}", "A", "O"),
        ("{pela}", "pela", "pelo"),
        ("{toda}", "toda", "todo"),
        ("{muita}", "muita", "muito"),
        ("{minha}", "minha", "meu"),
        ("{cara}", "cara", "caro"),
    ] {
        text = text.replace(mark, if male { m } else { f });
    }
    text
}
/// O domínio só existe quando o grupo segura mesmo a maior parte da vizinhança.
fn settle(w: &mut Land, i: usize, j: usize, res: &str) {
    let (ours, all, out) = share(w, i, res);
    if !grip(w, i).is_empty() || ours < FLOOR || out == 0 || ours * 100 < all * 45 {
        return;
    }
    // Quem age sozinho abre uma casa de um só; o nome dela aparece quando o preço muda.
    let name = gang::ensure(w, i);
    w.plots.gangs.get_mut(&name).unwrap().grip = res.into();
    let text = say(w, i, j, &name, res, &[
        "Agora {a} {x} desta banda passa por {i}. O preço subiu.",
        "O bando {k} segura {a} {x} por aqui. Quem precisar vai pagar o que {i} pedir.",
        "Os vizinhos perceberam: {a} {x} está quase {toda} com {i}, e ficou mais {cara}.",
    ]);
    w.tell("monopolizar", i, j, true, true, tune(text, res));
    apply(w);
}
fn squeeze(ours: u32, all: u32) -> u8 {
    match ours * 100 / all.max(1) {
        0..60 => 1,
        60..80 => 2,
        _ => 3,
    }
}
/// Recalcula o aperto de cada pessoa a partir dos domínios vivos.
fn apply(w: &mut Land) {
    let mut next = vec![(String::new(), 0u8); w.people.len()];
    for (name, g) in &w.plots.gangs {
        let Some(boss) = find(w, &g.boss).filter(|_| !g.grip.is_empty()) else {
            continue;
        };
        let (ours, all, _) = share(w, boss, &g.grip);
        let up = squeeze(ours, all);
        for k in 0..w.people.len() {
            if w.people[k].life.shade.gang == *name {
                next[k] = (g.grip.clone(), up);
            }
        }
        if g.grip == "madeira" && up >= 2 {
            // Escassez: até a loja concorrente da vizinhança sente e cobra um pouco mais.
            for k in region(w, boss) {
                if next[k].1 == 0 {
                    next[k].1 = 1;
                }
            }
        }
    }
    for (p, (hold, up)) in w.people.iter_mut().zip(next) {
        let s = &mut p.life.shade;
        if s.squeeze != up || s.hold != hold {
            s.squeeze = up;
            s.hold = hold;
            // Quem tem loja repensa o preço da tábua na próxima vez que passar por ela.
            p.business.reprice |= p.business.price > 0;
        }
    }
}
/// Preço unitário de quem domina, em valor de troca.
pub(super) fn price(a: &Person, item: &str) -> u32 {
    worth(item) * (1 + a.life.shade.squeeze as u32)
}

pub(super) fn upkeep(w: &mut Land) {
    let names: Vec<String> = w
        .plots
        .gangs
        .iter()
        .filter(|(_, g)| !g.grip.is_empty())
        .map(|(n, _)| n.clone())
        .collect();
    for name in &names {
        check(w, name);
    }
    if !names.is_empty() || w.people.iter().any(|p| p.life.shade.squeeze > 0) {
        apply(w);
    }
    if !names.is_empty() {
        counter(w);
    }
}
/// Freios: estoque que acaba, concorrente que cresce e vizinhança que se revolta.
fn check(w: &mut Land, name: &str) {
    let g = w.plots.gangs[name].clone();
    let Some(boss) = find(w, &g.boss).filter(|&b| w.schemer(b)) else {
        return;
    };
    let around = region(w, boss);
    let out: Vec<usize> = around
        .iter()
        .copied()
        .filter(|&k| k != boss && !allies(w, boss, k))
        .collect();
    let rebels: Vec<usize> = out
        .iter()
        .copied()
        .filter(|&k| grudge(w, k, boss) >= 45 && grudge(w, k, boss) > dread(w, k, boss))
        .collect();
    let (ours, all, _) = share(w, boss, &g.grip);
    if rebels.len() >= out.len().clamp(1, 2) && rebels.len() * 3 >= out.len() {
        revolt(w, name, boss, &rebels, &g.grip);
    } else if ours < FLOOR / 2 || ours * 100 < all * 35 {
        let rival = out
            .iter()
            .copied()
            .max_by_key(|&k| held(&w.people[k], &g.grip));
        w.plots.gangs.get_mut(name).unwrap().grip.clear();
        let x = g.grip.as_str();
        let Some(r) = rival else { return };
        let text = if ours < FLOOR / 2 {
            say(w, boss, r, name, x, &[
                "O estoque de {i} acabou, e com ele o poder sobre {a} {x}.",
                "{i} vendeu o que segurava. {A} {x} voltou ao preço de antes.",
            ])
        } else {
            say(w, boss, r, name, x, &[
                "{j} juntou por conta própria e quebrou o preço de {i} sobre {a} {x}.",
                "Com {j} trabalhando, {a} {x} deixou de depender de {i}.",
            ])
        };
        w.tell("monopolizar", boss, r, false, true, tune(text, x));
    }
}
fn revolt(w: &mut Land, name: &str, boss: usize, rebels: &[usize], res: &str) {
    w.plots.gangs.get_mut(name).unwrap().grip.clear();
    let mut taken = vec![];
    for &k in rebels {
        // Só quem está perto põe a mão no estoque; os outros param de comprar.
        if distance(w.people[k].pos, w.people[boss].pos) <= 12 {
            for item in items(res) {
                let n = pass(w, boss, k, item, spare(&w.people[boss], item).min(3));
                if n > 0 {
                    taken.push((item.to_string(), n));
                    break;
                }
            }
        }
        add_grudge(w, k, boss, -20);
        add_dread(w, k, boss, -20);
        let who = w.people[boss].name.clone();
        note(w, k, &format!("Cansamos do preço de {who}. Ninguém compra mais ali."));
    }
    let leader = rebels[0];
    let shade = &mut w.people[boss].life.shade;
    shade.notoriety = shade.notoriety.saturating_add(8).min(100);
    add_grudge(w, boss, leader, 25);
    let text = say(w, boss, leader, name, res, &[
        "{j} e os vizinhos se juntaram contra {i}. Acabou o domínio sobre {a} {x}.",
        "Ninguém mais aceita o preço de {i}. {j} puxou o boicote.",
    ]);
    let mut text = tune(text, res);
    if !taken.is_empty() {
        text += &format!(" Levaram {} de volta.", list(&taken));
    }
    w.tell("monopolizar", boss, leader, false, true, text);
}
/// Balcão: quem domina vende caro a quem precisa e está ao lado.
fn counter(w: &mut Land) {
    let sellers: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.schemer(i) && !w.people[i].life.shade.hold.is_empty())
        .collect();
    for i in sellers {
        for j in 0..w.people.len() {
            if j == i || !w.people[j].adult || allies(w, i, j) || !w.can_hear(i, j) {
                continue;
            }
            let res = w.people[i].life.shade.hold.clone();
            let b = &w.people[j];
            let needs = match res.as_str() {
                "comida" => food(b) == 0 && b.hunger >= 30,
                "madeira" => b.boards() == 0 && b.bag[1] == 0,
                _ => b.has("Picareta") && held(b, &res) == 0,
            };
            let Some(item) = items(&res).iter().find(|k| spare(&w.people[i], k) > 0) else {
                continue;
            };
            if !needs {
                continue;
            }
            let cost = price(&w.people[i], item);
            let (seller, buyer) = (w.people[i].name.clone(), w.people[j].name.clone());
            let one = label(item, 1);
            if grudge(w, j, i) < 40
                && let Some(paid) = pay(w, j, i, cost, items(&res))
            {
                pass(w, i, j, item, 1);
                add_grudge(w, j, i, 4);
                note(w, j, &format!("Paguei {paid} por {one} a {seller}. Antes custava menos."));
                note(w, i, &format!("Vendi {one} a {buyer} por {paid}."));
            } else if res == "comida" && w.people[j].hunger >= 70 {
                // Ninguém passa fome ao lado do estoque: vira favor devido, não morte.
                pass(w, i, j, item, 1);
                add_dread(w, j, i, 8);
                note(w, j, &format!("{seller} me deu {one} fiado. Agora devo um favor."));
                note(w, i, &format!("Dei {one} a {buyer}. Um dia eu cobro."));
            } else if w.tick.is_multiple_of(120) {
                add_grudge(w, j, i, 5);
                note(w, j, &format!("O preço de {seller} não dá. Vou buscar por minha conta."));
            }
        }
    }
}
