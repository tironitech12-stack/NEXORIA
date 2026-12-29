//! Conversa do jogador: conselho vira sugestão (`Tip`), que pesa na decisão sem mandar nela.
use super::super::conversation::fold;
use super::*;

/// Conselho vale inteiro por algumas horas do vale e depois se apaga.
const FRESH: usize = 360;
const STALE: usize = 2160;
const TIPS: usize = 6;
/// Confiança de quem é guiado pelo próprio jogador.
const OWN: i32 = 70;

/// Formas que valem como conselho. Passado e terceira pessoa narrada ficam de fora.
const VERBS: &[(&str, &[&str])] = &[
    (
        "roubar",
        &[
            "rouba", "roube", "roubar", "roubem", "furta", "furte", "furtar", "assalta", "assalte",
            "assaltar", "afana", "afane", "afanar", "saqueie", "saquear",
        ],
    ),
    (
        "ameacar",
        &[
            "ameaca",
            "ameace",
            "ameacar",
            "intimida",
            "intimide",
            "intimidar",
            "amedronta",
            "amedronte",
            "amedrontar",
        ],
    ),
    (
        "brigar",
        &[
            "briga",
            "brigue",
            "brigar",
            "brigues",
            "bata",
            "bate",
            "bater",
            "ataca",
            "ataque",
            "atacar",
            "soca",
            "soque",
            "socar",
            "surra",
            "surre",
            "surrar",
            "enfrenta",
            "enfrente",
            "enfrentar",
            "agrida",
            "agredir",
            "porrada",
        ],
    ),
    (
        "matar",
        &[
            "mata",
            "mate",
            "matar",
            "mates",
            "matem",
            "assassina",
            "assassine",
            "assassinar",
            "elimina",
            "elimine",
            "eliminar",
            "executa",
            "execute",
            "executar",
        ],
    ),
    (
        "vingar",
        &[
            "vinga", "vingue", "vingar", "vinganca", "revida", "revide", "revidar",
        ],
    ),
    (
        "denunciar",
        &[
            "denuncia",
            "denuncie",
            "denunciar",
            "delata",
            "delate",
            "delatar",
            "dedura",
            "dedure",
            "dedurar",
            "desmascara",
            "desmascare",
            "desmascarar",
            "exponha",
        ],
    ),
    (
        "proteger",
        &[
            "protege", "proteja", "proteger", "defende", "defenda", "defender",
        ],
    ),
    (
        "reconciliar",
        &[
            "reconcilie",
            "reconciliar",
            "reconcilia",
            "perdoa",
            "perdoe",
            "perdoar",
            "pazes",
            "desculpa",
            "desculpas",
            "desculpe",
        ],
    ),
    (
        "monopolizar",
        &["monopoliza", "monopolize", "monopolizar", "monopolio"],
    ),
    ("recrutar", &["recruta", "recrute", "recrutar"]),
    (
        "cobrar",
        &["extorque", "extorquir", "tributo", "pedagio", "extorsao"],
    ),
    (
        "boato",
        &[
            "boato", "boatos", "fofoca", "fofocas", "difame", "difamar", "calunie", "caluniar",
        ],
    ),
    (
        "chantagear",
        &["chantageia", "chantageie", "chantagear", "chantagem"],
    ),
    (
        "subornar",
        &["suborna", "suborne", "subornar", "suborno", "propina"],
    ),
    ("golpe", &["golpe", "derruba", "derrube", "derrubar"]),
    ("candidatar", &["candidate", "candidatar", "candidata", "concorra", "concorrer"]),
    ("votar", &["vota", "vote", "votar", "votem"]),
    ("apoiar", &["apoia", "apoie", "apoiar"]),
    ("rejeitar", &["rejeita", "rejeite", "rejeitar"]),
    ("nomear", &["nomeia", "nomeie", "nomear"]),
    ("prender", &["prende", "prenda", "prender", "prendam"]),
    ("julgar", &["julga", "julgue", "julgar"]),
    ("publicar", &["publica", "publique", "publicar", "poste", "postar"]),
    ("desconfiar", &["desconfia", "desconfie", "desconfiar"]),
];
const BAND: &[&str] = &["bando", "gangue", "quadrilha", "mafia", "faccao", "bonde"];
const LEAVE: &[&str] = &[
    "larga",
    "largue",
    "largar",
    "sai",
    "saia",
    "sair",
    "deixa",
    "deixe",
    "deixar",
    "abandona",
    "abandone",
    "abandonar",
    "rompa",
    "rompe",
    "romper",
];
const JOIN: &[&str] = &[
    "monta", "monte", "montar", "cria", "crie", "criar", "forma", "forme", "formar", "funde",
    "funda", "fundar", "chama", "chame", "chamar", "convida", "convide", "convidar", "junta",
    "junte", "juntar", "bote", "bota", "coloque", "coloca",
];
const GOODS: &[&str] = &[
    "madeira", "lenha", "comida", "peixe", "minerio", "pedra", "pedras", "ferro", "comercio",
    "mercado", "agua", "frutas", "minas", "caverna",
];
const HIM: &[&str] = &["ele", "ela", "dele", "dela", "nele", "nela", "lo", "la"];
const ANY: &[&str] = &[
    "alguem", "ninguem", "todos", "todo", "todas", "geral", "qualquer", "pessoas", "gente",
    "inimigo", "inimigos", "rival", "rivais", "vizinho", "vizinhos", "outros", "quem",
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Plan,
    Enemy,
    Boss,
    Gang,
    Past,
}
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Tip {
        act: &'static str,
        target: String,
        against: bool,
    },
    /// Conselho sobre "ele", sem ninguém a quem se referir.
    Whom,
    /// Nome que não existe no vale.
    Stranger(String),
    Child(String),
    Ask(Ask),
}

fn words(s: &str) -> Vec<&str> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}
fn spot(list: &[&str], name: &str) -> Option<(usize, usize)> {
    let name = fold(name);
    let name = words(&name);
    if name.is_empty() {
        return None;
    }
    list.windows(name.len())
        .position(|w| w == name)
        .map(|k| (k, name.len()))
}
fn question(s: &str) -> Option<Ask> {
    let has = |keys: &[&str]| keys.iter().any(|k| s.contains(k));
    let list = words(s);
    let you = s.contains("voce")
        || s.contains("seu")
        || s.contains("sua")
        || list
            .iter()
            .any(|w| matches!(*w, "vc" | "ta" | "tu" | "teu" | "esta" | "tem" | "ja"));
    let asks = s.contains('?')
        || [
            "o que",
            "oque",
            "oq",
            "que ",
            "quem",
            "qual",
            "quais",
            "de que",
            "voce ",
            "vc ",
            "tem ",
            "ta ",
            "esta ",
            "faz parte",
            "me conta",
            "me conte",
            "conta ",
            "conte ",
        ]
        .iter()
        .any(|k| s.trim_start().starts_with(k));
    if !asks {
        return None;
    }
    if has(&[
        "tramando",
        "aprontando",
        "armando",
        "maquinando",
        "conspirando",
        "seus planos secretos",
        "seu plano secreto",
        "alguma trama",
        "sua trama",
    ]) {
        return Some(Ask::Plan);
    }
    if has(&[
        "inimig",
        "rancor",
        "odeia",
        "raiva de quem",
        "raiva de alguem",
        "quem te persegue",
        "medo de quem",
        "medo de alguem",
        "quem voce teme",
    ]) {
        return Some(Ask::Enemy);
    }
    if has(&[
        "quem manda",
        "quem e o chefe",
        "quem e a chefe",
        "quem comanda",
        "quem domina",
        "quem controla",
        "quem e o lider do vale",
    ]) {
        return Some(Ask::Boss);
    }
    if list.iter().any(|w| BAND.contains(w))
        && you
        && !list.iter().any(|w| JOIN.contains(w) || LEAVE.contains(w))
    {
        return Some(Ask::Gang);
    }
    (you && has(&[
        "ja matou",
        "ja roubou",
        "ja furtou",
        "matou alguem",
        "roubou alguem",
        "roubou algo",
        "quem voce matou",
        "seus crimes",
    ]))
    .then_some(Ask::Past)
}

/// Lê uma mensagem inteira. Vazio quando não é assunto de trama.
fn parse(w: &Land, i: usize, text: &str) -> Vec<Said> {
    let folded = fold(text);
    if let Some(q) = question(&folded) {
        return vec![Said::Ask(q)];
    }
    let coax = [
        "que tal",
        "por que nao",
        "porque nao",
        "pq nao",
        "bora",
        "vamos",
        "e se ",
        "deveria",
        "podia",
        "devia",
    ]
    .iter()
    .any(|k| folded.contains(k));
    if folded.contains('?') && !coax {
        return vec![];
    }
    let mut out: Vec<Said> = vec![];
    let mut last = String::new(); // nome citado antes nesta mesma mensagem
    // `fold` troca letra por letra, mas minúsculas podem mudar o tamanho em bytes: corta igual.
    let cut = |s: &str| -> Vec<String> {
        s.replace(" mas ", ".")
            .replace(" Mas ", ".")
            .replace(" e ", ".")
            .replace(" E ", ".")
            .replace(" nem ", ".nem ")
            .split(['.', ',', ';', '!', '?', '\n'])
            .map(str::to_string)
            .collect()
    };
    let raw = cut(text);
    for (n, clause) in raw.iter().enumerate() {
        let f = fold(clause);
        let list = words(&f);
        if list.is_empty() {
            continue;
        }
        let person = w
            .people
            .iter()
            .enumerate()
            .filter(|(j, p)| *j != i && p.hp > 0)
            .filter_map(|(_, p)| spot(&list, &p.name).map(|at| (at, p)))
            .max_by_key(|((k, len), _)| (*len, *k));
        let named = person.map(|(_, p)| p.name.clone());
        let Some((act, at, against)) = verb(&list, person.map(|(at, _)| at)) else {
            if let Some(name) = named {
                last = name;
            }
            continue;
        };
        if let Some((_, p)) = person
            && !p.adult
        {
            out.push(Said::Child(p.name.clone()));
            continue;
        }
        let me = list.iter().any(|v| matches!(*v, "me" | "mim" | "comigo"));
        let him = list.iter().any(|v| HIM.contains(v));
        let any = list.iter().any(|v| ANY.contains(v));
        let speaker = if w.people[i].player {
            ""
        } else {
            w.people[i].hail.as_str()
        };
        // "Invada a província de Aurora": o alvo é quem comanda o lugar.
        let named = named.or_else(|| {
            (act == "guerrear").then(|| ruler(w, &list)).flatten()
        });
        let target = if act == "fundar" {
            String::new() // o nome citado é o da província, não de uma pessoa
        } else if let Some(name) = named {
            name
        } else if me && !speaker.is_empty() {
            speaker.to_string()
        } else if let Some(name) = stranger(clause, n == 0 && at == 0, &w.people[i].name) {
            out.push(Said::Stranger(name));
            continue;
        } else if him {
            let found = if last.is_empty() {
                recent(w, i, speaker)
            } else {
                last.clone()
            };
            if found.is_empty() {
                out.push(Said::Whom);
                continue;
            }
            found
        } else if act == "matar" && !any {
            // "Mate a curiosidade", "vá até a mata": sem pessoa, não é disso que se fala.
            continue;
        } else if act == "desconfiar" && !any {
            continue;
        } else {
            String::new()
        };
        if !target.is_empty() {
            last = target.clone();
        }
        let said = Said::Tip {
            act,
            target,
            against,
        };
        if !out.contains(&said) && out.len() < 3 {
            out.push(said);
        }
    }
    out
}
/// Quem comanda a província ou o bando citado.
fn ruler(w: &Land, list: &[&str]) -> Option<String> {
    let provinces = w.plots.civic.provinces.iter().map(|(n, p)| (n, &p.leader));
    let gangs = w.plots.gangs.iter().map(|(n, g)| (n, &g.boss));
    provinces
        .chain(gangs)
        .find(|(name, _)| spot(list, name).is_some())
        .map(|(_, leader)| leader.clone())
}
/// Ato, posição e se é para NÃO fazer.
fn verb(list: &[&str], name: Option<(usize, usize)>) -> Option<(&'static str, usize, bool)> {
    let has = |set: &[&str]| list.iter().position(|w| set.contains(w));
    let pair = |a: &[&str], b: &[&str]| {
        list.windows(2)
            .position(|p| a.contains(&p[0]) && b.contains(&p[1]))
    };
    let life = has(&["vida", "crime", "crimes", "bandidagem", "malandragem"]);
    // Sair dessa vida: desaconselho de tudo.
    if has(LEAVE).is_some() && life.is_some()
        || pair(&["seja", "vira", "vire"], &["honesto", "honesta", "gente"]).is_some()
        || has(&["deixa", "deixe"]).is_some() && pair(&["em"], &["paz"]).is_some()
        || pair(&["pare", "para"], &["com"]).is_some()
            && has(&["isso", "crime", "crimes", "maldade", "maldades"]).is_some()
    {
        return Some(("", 0, true));
    }
    let nay = |k: usize| {
        let near = &list[k.saturating_sub(5)..k];
        let n = near
            .iter()
            .filter(|w| {
                matches!(
                    **w,
                    "nao"
                        | "nunca"
                        | "jamais"
                        | "nem"
                        | "evite"
                        | "evita"
                        | "sem"
                        | "desista"
                        | "desiste"
                        | "esqueca"
                        | "deixe"
                )
            })
            .count()
            + near
                .windows(2)
                .filter(|p| matches!(p[0], "pare" | "para") && p[1] == "de")
                .count();
        n % 2 == 1
    };
    let bond = list.iter().position(|w| BAND.contains(w));
    if let Some(b) = bond {
        if let Some(k) = has(LEAVE)
            && !(list[k] == "deixe" && k > 0 && list[k - 1] == "nao")
        {
            return Some(("romper", k, nay(k)));
        }
        if has(&["toma", "tome", "tomar", "assuma", "assumir"]).is_some() {
            return Some(("golpe", b, nay(b)));
        }
        if let Some(k) = has(JOIN) {
            return Some(("recrutar", k, nay(k)));
        }
        if nay(b) || has(&["longe"]).is_some() {
            return Some(("recrutar", b, true));
        }
    }
    // Guerra entre domínios.
    let war = has(&["guerra", "guerrear"]);
    if let Some(k) = war.filter(|_| has(&["paz"]).is_some()).or_else(|| pair(&["a", "propor", "proponha", "negocie", "faca", "aceite"], &["paz"])) {
        return Some(("pazear", k, nay(k)));
    }
    if let Some(k) = war.and(has(&["renda", "rende", "render"]))
        .or_else(|| pair(&["se"], &["renda", "rende", "render"]))
        .or_else(|| pair(&["renda", "rende"], &["se"])) {
        return Some(("render", k, nay(k)));
    }
    if let Some(k) = has(&["recue", "recuar"]).or_else(|| war.and(has(&["desista", "desiste", "desistir"]))) {
        return Some(("recuar", k, nay(k)));
    }
    if let Some(k) = has(&["deserte", "desertar"]).or_else(|| war.and(has(&["saia", "sair", "largue", "largar", "abandone"]))) {
        return Some(("desertar", k, nay(k)));
    }
    if let Some(k) = has(&["aliste", "alistar", "alista"])
        .or_else(|| war.and(has(&["lute", "lutar", "luta", "entre", "junte", "defenda", "participe"])))
    {
        return Some(("alistar", k, nay(k)));
    }
    if let Some(k) = war.or_else(|| has(&["invada", "invadir", "invade", "conquiste", "conquistar"])) {
        return Some(("guerrear", k, nay(k)));
    }
    // Províncias: fundar, entrar, sair, derrubar ou mudar de título.
    let place = has(&["provincia", "provincias", "reino", "imperio"]);
    let throne = has(&["rei", "rainha", "presidente", "governador", "lider", "imperador", "cacique"]);
    if let Some(k) = has(&["destrone", "destronar", "deponha", "depor"])
        .or_else(|| throne.and(has(&["derrube", "derruba", "derrubar"])))
    {
        return Some(("destronar", k, nay(k)));
    }
    if place.is_some() {
        if let Some(k) = has(&["entre", "entra", "entrar", "junte", "junta", "apoie"]) {
            return Some(("aderir", k, nay(k)));
        }
        if let Some(k) = has(LEAVE) {
            return Some(("deixar", k, nay(k)));
        }
        if let Some(k) = has(&["crie", "cria", "criar", "funde", "fundar", "monte", "montar", "forme", "formar"]) {
            return Some(("fundar", k, nay(k)));
        }
    }
    if let (Some(k), Some(_)) = (has(&["seja", "vire", "declare", "proclame", "torne"]), throne) {
        return Some(("fundar", k, nay(k)));
    }
    // "Crie uma lei contra roubo": o assunto da lei não é um conselho para roubar.
    let making = has(&["crie", "cria", "criar", "proponha", "propoe", "propor", "faca", "fazer", "aprove", "aprovar"]);
    if let Some(k) = making
        && has(&["lei", "imposto"]).is_some()
    {
        let prison = has(&["prisao", "cadeia"]).is_some();
        let fine = has(&["multa"]).is_some();
        let of = |words: &[&str], any, fined, jailed| {
            has(words).map(|_| if prison { jailed } else if fine { fined } else { any })
        };
        let law = of(&["roubo", "roubos", "roubar", "furto"], "propor_roubo", "propor_roubo_multa", "propor_roubo_prisao")
            .or_else(|| of(&["violencia", "briga", "brigas", "agressao", "matar", "morte"], "propor_violencia", "propor_violencia_multa", "propor_violencia_prisao"))
            .or_else(|| of(&["extorsao", "ameaca", "ameacas", "chantagem"], "propor_extorsao", "propor_extorsao_multa", "propor_extorsao_prisao"))
            .or_else(|| of(&["monopolio", "monopolios"], "propor_monopolio", "propor_monopolio_multa", "propor_monopolio_prisao"))
            .or_else(|| of(&["imposto", "impostos"], "propor_imposto", "propor_imposto_multa", "propor_imposto_prisao"))
            .unwrap_or("propor");
        return Some((law, k, nay(k)));
    }
    // Expressões de mais de uma palavra.
    let phrases: [(&'static str, Option<usize>); 11] = [
        ("matar", pair(&["acaba", "acabe", "acabar"], &["com"])),
        (
            "matar",
            list.windows(3)
                .position(|p| matches!(p[0], "da" | "de" | "dar") && p[1] == "um" && p[2] == "fim"),
        ),
        (
            "roubar",
            list.windows(3).position(|p| {
                matches!(p[0], "passa" | "passe") && matches!(p[1], "a") && p[2] == "mao"
            }),
        ),
        (
            "vingar",
            list.windows(3).position(|p| {
                matches!(p[0], "da" | "de" | "dar") && p[1] == "o" && p[2] == "troco"
            }),
        ),
        (
            "ameacar",
            pair(&["bota", "bote", "poe", "ponha"], &["medo"]),
        ),
        ("boato", pair(&["fale", "fala", "falar"], &["mal"])),
        (
            "golpe",
            list.windows(3).position(|p| {
                matches!(p[0], "toma" | "tome" | "tomar" | "assuma")
                    && p[1] == "o"
                    && matches!(p[2], "lugar" | "poder" | "comando")
            }),
        ),
        (
            "subornar",
            has(&["silencio"]).filter(|_| has(&["compra", "compre", "comprar"]).is_some()),
        ),
        (
            "proteger",
            pair(&["cuida", "cuide", "cuidar"], &["de", "do", "da"]).filter(|_| name.is_some()),
        ),
        (
            "monopolizar",
            has(&[
                "domina",
                "domine",
                "dominar",
                "controla",
                "controle",
                "controlar",
                "tome",
                "toma",
            ])
            .filter(|_| has(GOODS).is_some() || life.is_none() && has(&["vale", "tudo"]).is_some()),
        ),
        (
            "cobrar",
            has(&["cobra", "cobre", "cobrar", "exija", "exige"]).filter(|_| {
                name.is_some()
                    || has(&["protecao", "taxa", "imposto", "vizinhos", "todos"]).is_some()
            }),
        ),
    ];
    let trust = has(&["confie", "confia", "confiar"]).filter(|&k| nay(k));
    if let Some(k) = trust {
        return Some(("desconfiar", k, false));
    }
    if pair(&["cuidado", "olho"], &["com", "no", "na", "em"]).is_some() && name.is_some() {
        return Some(("desconfiar", 0, false));
    }
    let mut found = phrases
        .iter()
        .filter_map(|(act, k)| k.map(|k| (*act, k)))
        .chain(VERBS.iter().filter_map(|(act, forms)| {
            list.iter()
                .enumerate()
                .position(|(k, w)| {
                    forms.contains(w)
                        // Um nome próprio nunca é verbo; "a mata" é floresta, "a briga" é assunto.
                        && !name.is_some_and(|(n, len)| (n..n + len).contains(&k))
                        && !(matches!(*w, "mata" | "surra" | "briga" | "denuncia")
                            && k > 0
                            && matches!(list[k - 1], "a" | "na" | "da" | "uma" | "essa"))
                })
                .map(|k| (*act, k))
        }))
        .collect::<Vec<_>>();
    found.sort_by_key(|f| f.1);
    let &(act, k) = found.first()?;
    // "O Davi rouba madeira" informa, não aconselha. Infinitivo e subjuntivo aconselham.
    if name.is_some_and(|(n, _)| n < k)
        && list[k].ends_with('a')
        && !nay(k)
        && list[k] != "vinganca"
    {
        return None;
    }
    Some((act, k, nay(k)))
}
/// Nome próprio citado que não é de ninguém vivo no vale.
fn stranger(clause: &str, first: bool, own: &str) -> Option<String> {
    let list = words(clause);
    list.iter()
        .enumerate()
        .skip(1 + first as usize)
        .find(|(k, w)| {
            w.chars().next().is_some_and(char::is_uppercase)
                && w.chars().skip(1).any(char::is_lowercase)
                && w.chars().count() >= 3
                && !fold(own).contains(&fold(w))
                && matches!(
                    fold(list[k - 1]).as_str(),
                    "o" | "a"
                        | "do"
                        | "da"
                        | "de"
                        | "com"
                        | "no"
                        | "na"
                        | "ao"
                        | "mate"
                        | "roube"
                        | "ameace"
                        | "proteja"
                        | "perdoe"
                )
        })
        .map(|(_, w)| w.to_string())
}
/// De quem se falava: últimas conversas e, por fim, o último conselho.
fn recent(w: &Land, i: usize, speaker: &str) -> String {
    let a = &w.people[i];
    for line in a.chat.iter().take(4) {
        let list = words(line);
        let hit = w
            .people
            .iter()
            .filter(|p| p.hp > 0 && p.adult && p.name != a.name && p.name != speaker)
            .find(|p| {
                let name = words(&p.name);
                list.windows(name.len()).any(|v| v == name)
            });
        if let Some(p) = hit {
            return p.name.clone();
        }
    }
    a.life
        .shade
        .tips
        .iter()
        .map(|t| &t.target)
        .find(|t| w.people.iter().any(|p| p.hp > 0 && &p.name == *t))
        .cloned()
        .unwrap_or_default()
}

/// Quanto esta pessoa quer isto por si só. Negativo é repulsa.
fn will(t: &Temper, act: &str) -> i32 {
    let (g, v, c, h, b) = (
        t.greed as i32,
        t.violence as i32,
        t.cunning as i32,
        t.honor as i32,
        t.courage as i32,
    );
    match act {
        "roubar" => g + c / 2 - h,
        "ameacar" => v + b / 2 - h,
        "brigar" => v + b / 2 - h / 2 - 20,
        "matar" => v * 3 / 2 - h - 30,
        "vingar" => v + b / 2 - h / 2 - 10,
        "denunciar" => h + b / 2 - c / 2 - 20,
        "proteger" => h + b - 40,
        "reconciliar" => h + 40 - v,
        "monopolizar" => g + c / 2 - h / 2 - 30,
        "recrutar" => (g + c + b) / 2 - 20,
        "cobrar" => g + v / 2 - h,
        "boato" => c * 3 / 2 - h,
        "chantagear" => c + g / 2 - h,
        "subornar" => c + g / 4 - h / 2 - 10,
        "golpe" => (g + c + b) / 2 - h,
        "romper" => b / 2,
        "desconfiar" => 20,
        // Guerra custa caro: só quem tem índole para isso topa.
        "guerrear" => v + b / 2 - h - 40,
        "alistar" => (v + b) / 2 - 20,
        "desertar" => 20,
        "render" | "recuar" => 40 - b / 4,
        "pazear" => h + 30 - v / 2,
        "candidatar" => b - 10,
        "votar" | "apoiar" | "rejeitar" | "nomear" | "publicar" => 30,
        "julgar" | "prender" => (h + b) / 2,
        _ if act.starts_with("propor") => h / 2 + 10,
        _ if super::province::is_province(act) => super::province::will(t, act),
        _ => (will(t, "roubar") + will(t, "ameacar") + will(t, "cobrar")) / 3,
    }
}
/// Quanto a mais o habitante escuta quem o criou nas ideias que não ferem ninguém.
const EAR: i32 = 22;
/// Ideia que não fere nem toma nada de ninguém: liderar, juntar gente, proteger, criar.
fn peaceful(act: &str) -> bool {
    civic::is_civic(act) && !matches!(act, "julgar" | "prender")
        || super::province::is_province(act) && act != "destronar"
        || matches!(act, "proteger" | "reconciliar" | "recrutar" | "monopolizar" | "")
        || matches!(act, "desertar" | "render" | "recuar" | "pazear")
}
fn hostile(act: &str) -> bool {
    !civic::is_civic(act)
        && !matches!(
            act,
            "proteger" | "reconciliar" | "recrutar" | "romper" | "monopolizar" | ""
                | "desertar" | "render" | "recuar" | "pazear"
        )
}
/// O que nem um conselho muda: quem é da paz não fere, quem é íntegro não vira bandido.
fn never(a: &Person, t: &Temper, act: &str) -> bool {
    match act {
        "matar" => t.violence <= 5 || temper::read(&a.prompt).spare,
        "brigar" | "ameacar" | "vingar" => t.violence <= 5,
        "guerrear" | "alistar" => t.violence <= 5 || temper::read(&a.prompt).spare,
        "roubar" | "cobrar" | "chantagear" | "boato" => t.honor >= 95,
        _ => false,
    }
}
fn trust(a: &Person, from: &str) -> i32 {
    if from.is_empty() {
        OWN
    } else {
        a.trust.get(from).copied().unwrap_or(0) as i32
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    Agrees,
    Wavers,
    Refuses,
}
fn mood(a: &Person, t: &Temper, tip: &Tip, act: &str, target: &str) -> Mood {
    let faith = (trust(a, &tip.from) - 30) / 2;
    let score = if tip.against {
        faith + 30 - will(t, act) / 2
    } else {
        if never(a, t, act) {
            return Mood::Refuses;
        }
        let s = &a.life.shade;
        let of = |m: &BTreeMap<String, u8>| m.get(target).copied().unwrap_or(0) as i32;
        // Quem tem pouca coragem se deixa levar, menos quando há risco para a própria pele.
        let risky = matches!(
            act,
            "matar" | "brigar" | "ameacar" | "golpe" | "denunciar" | "vingar" | "guerrear" | "alistar"
        );
        let weak = (40 - t.courage as i32).max(0) / 2 * if risky { -1 } else { 1 };
        let bond = if hostile(act)
            && (a
                .life
                .partners
                .iter()
                .chain(&a.parents)
                .any(|n| n == target))
        {
            -35
        } else {
            0
        };
        let past = if hostile(act) {
            of(&s.grudge) / 3 - of(&s.dread) / 4
        } else if matches!(act, "proteger" | "reconciliar" | "recrutar") {
            -of(&s.grudge) / 3
        } else {
            0
        };
        // A palavra do próprio jogador pesa mais que a de um estranho.
        let heard = if tip.from.is_empty() && peaceful(act) { EAR } else { 0 };
        will(t, act) + faith + weak + bond + past + heard
    };
    match score {
        20.. => Mood::Agrees,
        -14..=19 => Mood::Wavers,
        _ => Mood::Refuses,
    }
}
/// Força do conselho, 0..=100: some com o tempo e depois de cumprido.
fn strength(w: &Land, i: usize, tip: &Tip, act: &str, target: &str) -> i32 {
    let age = w.tick.saturating_sub(tip.at);
    if age >= STALE
        || !tip.against
            && w.plots
                .events
                .iter()
                .take_while(|e| e.at > tip.at)
                .any(|e| e.act == act && e.target == target && e.who == w.people[i].name)
    {
        return 0;
    }
    if age <= FRESH {
        100
    } else {
        ((STALE - age) * 100 / (STALE - FRESH)) as i32
    }
}
pub(super) fn covers(tip: &Tip, act: &str, target: &str) -> bool {
    if !tip.target.is_empty() && tip.target != target {
        return false;
    }
    match tip.act.as_str() {
        "" => hostile(act) && act != "denunciar" || act == "monopolizar",
        "desconfiar" => matches!(act, "recrutar" | "reconciliar" | "proteger" | "subornar"),
        // Quem pede para não matar também não quer ver a vingança acabar em morte.
        "matar" if tip.against => matches!(act, "matar" | "vingar"),
        mine => civic::same_act(mine, act),
    }
}
/// Peso final de uma possibilidade depois dos conselhos recentes do jogador.
pub(super) fn sway(w: &Land, i: usize, c: &Chance, temper: &Temper) -> u8 {
    let a = &w.people[i];
    if never(a, temper, c.act) {
        return 0;
    }
    let mut weight = c.weight as i32;
    let target = w.people[c.target].name.as_str();
    for tip in a
        .life
        .shade
        .tips
        .iter()
        .filter(|t| covers(t, c.act, target))
    {
        let force = strength(w, i, tip, c.act, target);
        if force == 0 {
            continue;
        }
        if tip.against || tip.act == "desconfiar" {
            let cut = match mood(a, temper, tip, c.act, target) {
                _ if tip.act == "desconfiar" => 60,
                Mood::Agrees => 90,
                Mood::Wavers => 50,
                Mood::Refuses => 10,
            };
            weight -= weight * cut * force / 10_000;
        } else {
            weight += match mood(a, temper, tip, c.act, target) {
                // Em guerra, hesitar é não ir.
                Mood::Wavers if c.act == war::DECLARE => 0,
                Mood::Agrees if peaceful(c.act) => 70,
                Mood::Wavers if peaceful(c.act) => 30,
                Mood::Agrees => 55,
                Mood::Wavers => 12,
                Mood::Refuses => 0,
            } * force
                / 100;
        }
    }
    weight.clamp(0, 100) as u8
}
/// Conselho do próprio jogador, aceito e ainda por cumprir, que esta chance atende.
pub(super) fn vowed(w: &Land, i: usize, c: &Chance) -> bool {
    let a = &w.people[i];
    let t = Temper::of(a);
    let target = w.people[c.target].name.as_str();
    !never(a, &t, c.act)
        && a.life.shade.tips.iter().any(|tip| {
            (tip.from.is_empty() || c.act == war::DECLARE)
                // Sem dizer contra quem, ninguém vai à guerra.
                && (c.act != war::DECLARE || !tip.target.is_empty())
                && !tip.against
                && !tip.tried
                && !tip.act.is_empty()
                && tip.act != "desconfiar"
                && covers(tip, c.act, target)
                && strength(w, i, tip, c.act, target) > 0
                && mood(a, &t, tip, c.act, target) == Mood::Agrees
        })
}
/// A decisão local seguiu um conselho aceito?
pub(super) fn urged(w: &Land, i: usize, c: &Chance) -> bool {
    let a = &w.people[i];
    let t = Temper::of(a);
    let target = w.people[c.target].name.as_str();
    a.life.shade.tips.iter().any(|tip| {
        !tip.against
            && civic::same_act(&tip.act, c.act)
            && covers(tip, c.act, target)
            && strength(w, i, tip, c.act, target) > 0
            && mood(a, &t, tip, c.act, target) == Mood::Agrees
    })
}

/// A mensagem fala de tramas (conselho ou pergunta)?
pub(crate) fn concerns(w: &Land, i: usize, text: &str) -> bool {
    w.people.get(i).is_some_and(|a| a.adult) && !parse(w, i, text).is_empty()
}
/// Lê a mensagem, guarda os conselhos e responde no chat. Devolve false se o assunto é outro.
pub(crate) fn hint(w: &mut Land, i: usize, text: &str) -> bool {
    if !w.schemer(i) {
        return false;
    }
    let said = parse(w, i, text);
    if said.is_empty() {
        return false;
    }
    let from = match &w.people[i] {
        a if a.player => String::new(),
        a if a.hail.is_empty() => "?".into(),
        a => a.hail.clone(),
    };
    let t = w.tick;
    let salt = chaos(w.seed ^ 0x7a1c, t, i) + w.people[i].chat.len();
    let mut lines = vec![];
    let mut eager = false;
    for (k, s) in said.into_iter().enumerate() {
        lines.push(match s {
            Said::Ask(q) => tell_all(w, i, q, &from, salt),
            Said::Whom => pick(
                salt,
                &[
                    "De quem você está falando? Me diga o nome.",
                    "Ele quem? Preciso de um nome antes de pensar nisso.",
                    "Não sei a quem você se refere. Quem?",
                ],
            )
            .into(),
            Said::Stranger(name) => format!("Não conheço ninguém chamado {name} no vale."),
            Said::Child(name) => format!("{name} é uma criança. Nisso ninguém mexe."),
            Said::Tip {
                act,
                target,
                against,
            } => {
                let tip = Tip {
                    act: act.into(),
                    target,
                    at: t,
                    against,
                    from: from.clone(),
                    ..Default::default()
                };
                if act == "fundar" && !against {
                    let name = w.people[i].name.clone();
                    w.plots.civic.wishes.insert(name, super::province::wish(text));
                }
                let temper = Temper::of(&w.people[i]);
                let mood = mood(&w.people[i], &temper, &tip, act, &tip.target);
                let tips = &mut w.people[i].life.shade.tips;
                tips.retain(|o| (&o.act, &o.target, &o.from) != (&tip.act, &tip.target, &tip.from));
                tips.push_front(tip.clone());
                tips.truncate(TIPS);
                if act == "desconfiar"
                    && mood != Mood::Refuses
                    && !tip.target.is_empty()
                    && let Some(v) = w.people[i].trust.get_mut(&tip.target)
                {
                    *v = v.saturating_sub(10);
                }
                let ready = !against
                    && mood != Mood::Refuses
                    && w.chances(i).iter().any(|c| {
                        civic::same_act(act, c.act)
                            && (tip.target.is_empty() || w.people[c.target].name == tip.target)
                    });
                eager |= ready && mood == Mood::Agrees;
                answer(&w.people[i], &temper, &tip, mood, ready, salt + k)
            }
        });
    }
    let a = &mut w.people[i];
    if eager {
        // Topou e há como: não precisa esperar o ciclo inteiro para pesar de novo.
        a.life.shade.next = a.life.shade.next.clamp(1, t + 40);
    }
    let line = format!(
        "{:02}:{:02}  Você  ·  {text}\n{}  ·  IA local  ·  {}",
        t / 60 % 24,
        t % 60,
        a.name,
        lines.join(" ")
    );
    a.hear(line);
    a.note(t, "Recebi um conselho.");
    true
}
fn pick<'a>(salt: usize, list: &[&'a str]) -> &'a str {
    list[salt % list.len()]
}
fn deed(act: &str, target: &str) -> String {
    let who = if target.is_empty() { "alguém" } else { target };
    if civic::is_civic(act) {
        return civic::deed(act, who);
    }
    if war::is_war(act) {
        return war::deed(act, who);
    }
    match act {
        "roubar" => format!("roubar {who}"),
        "ameacar" => format!("ameaçar {who}"),
        "brigar" => format!("brigar com {who}"),
        "matar" => format!("matar {who}"),
        "vingar" if target.is_empty() => "me vingar".into(),
        "vingar" => format!("me vingar de {who}"),
        "denunciar" => format!("denunciar {who}"),
        "proteger" => format!("proteger {who}"),
        "reconciliar" => format!("fazer as pazes com {who}"),
        "monopolizar" => "dominar o comércio".into(),
        "recrutar" if target.is_empty() => "montar um bando".into(),
        "recrutar" => format!("chamar {who} para um bando"),
        "cobrar" => format!("cobrar tributo de {who}"),
        "boato" if target.is_empty() => "espalhar boatos".into(),
        "boato" => format!("espalhar boatos com {who}"),
        "chantagear" => format!("chantagear {who}"),
        "subornar" => format!("subornar {who}"),
        "golpe" => "tomar o comando do bando".into(),
        "romper" => "largar o bando".into(),
        "desconfiar" => format!("desconfiar de {who}"),
        _ => "seguir nesse caminho".into(),
    }
}
/// Motivo de verdade, na voz da pessoa: a inclinação que mais pesou.
fn reason(a: &Person, t: &Temper, tip: &Tip, mood: Mood, salt: usize) -> String {
    let act = tip.act.as_str();
    let who = tip.target.as_str();
    let held = |m: &BTreeMap<String, u8>| m.get(who).copied().unwrap_or(0) >= 30;
    let harm = matches!(act, "matar" | "brigar" | "ameacar" | "vingar");
    let good = matches!(act, "proteger" | "reconciliar" | "denunciar");
    if mood == Mood::Agrees {
        return if hostile(act) && held(&a.life.shade.grudge) {
            format!("Ainda não engoli o que {who} me fez.")
        } else if good {
            pick(
                salt,
                &[
                    "É o certo a fazer.",
                    "Isso me deixa em paz comigo.",
                    "Prefiro o vale assim.",
                ],
            )
            .into()
        } else if harm && t.violence >= 50 {
            pick(
                salt,
                &[
                    "Comigo se resolve na força.",
                    "Sangue-frio eu tenho.",
                    "Não sou de levar desaforo.",
                ],
            )
            .into()
        } else if act == "romper" {
            "Ninguém manda em mim.".into()
        } else if act == "desconfiar" {
            pick(salt, &["Já andava com um pé atrás.", "Melhor prevenir."]).into()
        } else if t.greed >= 60 {
            pick(
                salt,
                &[
                    "Quero mais do que tenho.",
                    "Isso pode render bastante.",
                    "O vale é de quem pega primeiro.",
                ],
            )
            .into()
        } else if t.cunning >= 50 {
            pick(
                salt,
                &["Com jeito, ninguém percebe.", "Sei mexer essas peças."],
            )
            .into()
        } else if t.courage < 35 {
            pick(
                salt,
                &[
                    "Se você diz, eu vou na sua.",
                    "Sozinho eu não teria pensado nisso.",
                ],
            )
            .into()
        } else {
            pick(salt, &["Faz sentido para mim.", "Pode me fazer bem."]).into()
        };
    }
    if !tip.from.is_empty() && trust(a, &tip.from) < 25 && mood == Mood::Wavers {
        return pick(
            salt,
            &[
                "Ainda mal te conheço.",
                "Não sei se confio em você para isso.",
            ],
        )
        .into();
    }
    if hostile(act) && a.life.partners.iter().chain(&a.parents).any(|n| n == who) {
        return format!("{who} é dos meus.");
    }
    if hostile(act) && held(&a.life.shade.dread) {
        return format!("Tenho medo do que {who} pode fazer.");
    }
    if !hostile(act) && held(&a.life.shade.grudge) {
        return format!("Não esqueci o que {who} me fez.");
    }
    if harm && t.violence < 45 {
        return pick(
            salt,
            &[
                "Não sou de levantar a mão contra ninguém.",
                "Violência não é comigo.",
                "Não carrego isso em mim.",
            ],
        )
        .into();
    }
    if hostile(act) && t.honor >= 50 {
        return pick(
            salt,
            &[
                "Isso vai contra o que eu acredito.",
                "Não conseguiria me olhar no rio depois.",
                "Prefiro dormir em paz.",
            ],
        )
        .into();
    }
    if t.courage < 35 {
        return pick(
            salt,
            &["Tenho medo do que vem depois.", "Falta coragem, admito."],
        )
        .into();
    }
    if act == "reconciliar" {
        return "Não sou de baixar a cabeça.".into();
    }
    pick(
        salt,
        &[
            "Não vejo o que eu ganho com isso.",
            "Tenho outras prioridades agora.",
        ],
    )
    .into()
}
fn answer(a: &Person, t: &Temper, tip: &Tip, mood: Mood, ready: bool, salt: usize) -> String {
    let deed = deed(&tip.act, &tip.target);
    if tip.against {
        let keen = will(t, &tip.act) > 20;
        return match mood {
            Mood::Agrees if keen => format!(
                "{} Vou tirar da cabeça a ideia de {deed}.",
                pick(
                    salt,
                    &[
                        "Você tem razão.",
                        "Está bem, vou te ouvir.",
                        "Difícil, mas te escuto."
                    ]
                )
            ),
            Mood::Agrees => pick(
                salt,
                &[
                    "Pode ficar tranquilo, nem pensava nisso.",
                    "Concordo. Não é o meu caminho.",
                    "Nisso a gente pensa igual.",
                ],
            )
            .into(),
            Mood::Wavers => format!(
                "{} Não prometo, mas vou pensar duas vezes antes de {deed}.",
                pick(
                    salt,
                    &["Hum.", "Entendo o que diz.", "Sei que você quer meu bem."]
                )
            ),
            Mood::Refuses => format!(
                "{} Se a hora chegar, quem decide sou eu.",
                pick(
                    salt,
                    &[
                        "Não me peça isso.",
                        "Você não me conhece direito.",
                        "Essa parte de mim não muda com conversa."
                    ]
                )
            ),
        };
    }
    if tip.act == "desconfiar" {
        let why = reason(a, t, tip, mood, salt);
        return match mood {
            Mood::Refuses => format!("Prefiro julgar por mim. {why}"),
            Mood::Wavers => format!("Vou prestar mais atenção. {why}"),
            Mood::Agrees => format!(
                "{why} Vou ficar de olho em {}.",
                if tip.target.is_empty() {
                    "todo mundo"
                } else {
                    &tip.target
                }
            ),
        };
    }
    let why = reason(a, t, tip, mood, salt);
    match (mood, ready) {
        (Mood::Agrees, true) => {
            let head = pick(
                salt / 3,
                &[
                    "Gostei da ideia.",
                    "Estou dentro.",
                    "Era o que eu queria ouvir.",
                ],
            );
            format!("{head} {why} Vou tratar de {deed} agora.")
        }
        (Mood::Agrees, false) => {
            let head = pick(
                salt / 3,
                &[
                    "A ideia me agrada.",
                    "Por mim, sim.",
                    "Topo, mas com calma.",
                ],
            );
            format!(
                "{head} {why} Agora ainda não dá para {deed}. Assim que der, eu faço."
            )
        }
        (Mood::Wavers, _) => {
            let head = pick(
                salt / 3,
                &["Não sei...", "Fico dividido.", "Você me pegou de surpresa."],
            );
            format!("{head} {why} Não prometo {deed}, mas vou pensar.")
        }
        (Mood::Refuses, _) => {
            let head = pick(
                salt / 3,
                &["Não.", "Não conte comigo para isso.", "De jeito nenhum."],
            );
            format!("{head} {why} Não vou {deed}.")
        }
    }
}

/// Responde a uma pergunta. O próprio jogador ouve a verdade; os outros, depende.
fn tell_all(w: &Land, i: usize, ask: Ask, from: &str, salt: usize) -> String {
    let a = &w.people[i];
    if ask == Ask::Boss {
        return bosses(w, i);
    }
    if !from.is_empty() {
        let t = Temper::of(a);
        let s = &a.life.shade;
        let about = match ask {
            Ask::Plan => s.scheme.as_ref().is_some_and(|x| x.target == from),
            Ask::Enemy => s.grudge.get(from).is_some_and(|&v| v > 0),
            _ => false,
        };
        let open = trust(a, from) >= 40 + t.cunning as i32 / 2 && !about;
        if !open {
            // Quem não esconde nada não precisa de mentira; quem esconde, mente se for esperto.
            let lie = t.cunning >= 50 && t.honor < 80;
            return match (ask, lie) {
                (Ask::Plan, true) => pick(
                    salt,
                    &[
                        "Eu? Nada. Só cuidando da minha vida.",
                        "Estou pensando no jantar, mais nada.",
                        "Que ideia. Aqui é só trabalho.",
                    ],
                ),
                (Ask::Enemy, true) => pick(
                    salt,
                    &[
                        "Inimigo? Me dou bem com todo mundo.",
                        "Não guardo mágoa de ninguém.",
                    ],
                ),
                (Ask::Gang, true) => pick(
                    salt,
                    &["Bando? Ando sozinho.", "Não me meto com essas coisas."],
                ),
                (_, true) => pick(
                    salt,
                    &["Minhas mãos estão limpas.", "Nunca fiz mal a ninguém."],
                ),
                _ => pick(
                    salt,
                    &[
                        "Prefiro não falar disso com você.",
                        "Isso é assunto meu.",
                        "Quando eu confiar mais em você, a gente conversa.",
                    ],
                ),
            }
            .into();
        }
    }
    confess(w, i, ask)
}
fn bosses(w: &Land, i: usize) -> String {
    let mut gangs: Vec<_> = w
        .plots
        .gangs
        .iter()
        .filter(|(_, g)| !g.boss.is_empty())
        .collect();
    gangs.sort_by_key(|(_, g)| std::cmp::Reverse(g.members.len()));
    let Some((name, g)) = gangs.first() else {
        return "Ninguém manda no vale. Cada um cuida do seu.".into();
    };
    let boss = if g.boss == w.people[i].name {
        "Sou eu".into()
    } else {
        format!("Quem mais manda é {}", g.boss)
    };
    let grip = if g.grip.is_empty() {
        String::new()
    } else {
        format!(" e controla {}", g.grip)
    };
    let more = match gangs.len() {
        1 => String::new(),
        _ => format!(
            " Também há {}.",
            gangs[1..]
                .iter()
                .take(3)
                .map(|(n, g)| format!("{n}, de {}", g.boss))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    };
    format!(
        "{boss}. O bando {name} tem {} gente{grip}.{more}",
        g.members.len()
    )
    .replace(" 1 gente", " uma pessoa")
    .replace(" gente", " pessoas")
}
/// A verdade, direto do estado.
fn confess(w: &Land, i: usize, ask: Ask) -> String {
    let a = &w.people[i];
    let s = &a.life.shade;
    let top = |m: &BTreeMap<String, u8>| {
        m.iter()
            .filter(|(_, v)| **v >= 10)
            .max_by_key(|(_, v)| **v)
            .map(|(n, _)| n.clone())
    };
    match ask {
        Ask::Plan => {
            if let Some(x) = &s.scheme {
                return format!(
                    "Estou decidido a {}. {}",
                    deed(&x.act, &x.target),
                    stop(&x.why)
                );
            }
            let all = w.chances(i);
            match all.first().filter(|c| c.weight >= 25) {
                Some(c) => format!(
                    "Nada decidido, mas penso em {}. {}",
                    deed(c.act, &w.people[c.target].name),
                    stop(&c.why)
                ),
                None => "Nada. Estou só vivendo a minha vida.".into(),
            }
        }
        Ask::Enemy => match (top(&s.grudge), top(&s.dread)) {
            (Some(n), Some(d)) if n == d => format!("{n}. Guardo rancor e também tenho medo."),
            (Some(n), Some(d)) => format!("Guardo rancor de {n}. E tenho medo de {d}."),
            (Some(n), None) => format!("Guardo rancor de {n}."),
            (None, Some(d)) => format!("Inimigo não, mas tenho medo de {d}."),
            _ => "Não tenho inimigos.".into(),
        },
        Ask::Gang => match w.plots.gangs.get(&s.gang).filter(|_| !s.gang.is_empty()) {
            Some(g) if g.boss == a.name => format!("Eu chefio o bando {}.", s.gang),
            Some(g) => format!("Sou do bando {}. Quem manda é {}.", s.gang, g.boss),
            None => "Não sou de bando nenhum.".into(),
        },
        Ask::Past => match (s.kills, s.thefts) {
            (0, 0) => "Nunca roubei nem matei ninguém.".into(),
            (0, n) => format!("Já roubei. Foram {n} vezes. Matar, nunca.")
                .replace("Foram 1 vezes", "Foi uma vez"),
            (n, 0) => format!("Já tirei {n} vidas. Roubar, nunca.").replace("1 vidas", "uma vida"),
            (k, n) => format!("Já roubei e já matei. Roubos: {n}. Mortes: {k}."),
        },
        Ask::Boss => bosses(w, i),
    }
}
fn stop(s: &str) -> String {
    let s = s.trim();
    if s.is_empty() || s.ends_with(['.', '!', '?']) {
        s.into()
    } else {
        format!("{s}.")
    }
}

impl Land {
    /// O que a IA externa recebe para decidir a trama desta pessoa. Só entra na decisão dela:
    /// nunca em conversa com terceiros.
    pub(crate) fn plot_context(&self, i: usize) -> Value {
        let a = &self.people[i];
        let t = Temper::of(a);
        let tips: Vec<_> = a.life.shade.tips.iter().filter_map(|tip| {
            let force = strength(self, i, tip, &tip.act, &tip.target);
            (force > 0).then(|| json!({
                "conselho": format!("{}{}", if tip.against { "não " } else { "" }, deed(&tip.act, &tip.target)),
                "de": if tip.from.is_empty() { "jogador" } else { tip.from.as_str() },
                "confianca": trust(a, &tip.from), "forca": force,
            }))
        }).collect();
        json!({
            "possibilidades": self.chances_view(i),
            "temperamento": {"ganancia": t.greed, "violencia": t.violence, "astucia": t.cunning,
                "honra": t.honor, "coragem": t.courage},
            "conselhos_sobre_tramas": tips,
        })
    }
    /// Tudo o que a pessoa conta ao próprio jogador.
    pub(crate) fn confession(&self, i: usize) -> Vec<String> {
        [Ask::Plan, Ask::Enemy, Ask::Gang, Ask::Past, Ask::Boss]
            .map(|q| confess(self, i, q))
            .to_vec()
    }
    /// Aplica a trama escolhida pelo modelo externo, se foi mesmo oferecida nesta consulta.
    pub(crate) fn heed(&mut self, i: usize, asked: &Value, answer: &Value, by: &str) -> bool {
        let Some(offered) = asked["possibilidades"].as_array() else {
            return false;
        };
        // Sem opções não havia o que perguntar; com opções, silêncio devolve a vez à IA local.
        let id = match answer["trama"].as_str().map(str::trim) {
            Some(id) => id,
            None if offered.is_empty() => "nada",
            None => return false,
        };
        let id = if offered.iter().any(|o| o["id"] == id) {
            id
        } else {
            "nada"
        };
        self.choose_chance(i, id, by)
    }
}
/// Linha de memória que comprometeria a pessoa diante de outra. Queixa de vítima pode sair.
pub(crate) fn private(line: &str) -> bool {
    // A marca decide sozinha; as palavras abaixo só cobrem o que foi escrito sem ela.
    if line.contains(SECRET) {
        return true;
    }
    let s = fold(line);
    let dark = [
        "tramei", "roub", "furt", "ameac", "chantag", "suborn", "extor", "tributo", "monopol",
        "segredo", "vinga", "matar", "matei", "mate ", "golpe", "denunci", "boato", "bando",
        "recrut",
    ]
    .iter()
    .any(|k| s.contains(k));
    dark && (s.contains("voce  ·") || !(s.contains(" me ") || s.contains("fui ")))
}
/// Tira de um contexto o que a pessoa não contaria a terceiros.
pub(crate) fn discreet(v: &mut Value) {
    strip(v, &private);
}
/// Tira só o que está marcado como segredo; o resto da mente continua inteiro.
pub(crate) fn hush(v: &mut Value) {
    strip(v, &|line| line.contains(SECRET));
}
fn strip(v: &mut Value, hidden: &dyn Fn(&str) -> bool) {
    match v {
        Value::Array(list) => {
            list.retain(|x| !x.as_str().is_some_and(hidden));
            list.iter_mut().for_each(|x| strip(x, hidden));
        }
        Value::Object(map) => map.values_mut().for_each(|x| {
            if x.as_str().is_some_and(hidden) {
                *x = Value::Null
            } else {
                strip(x, hidden)
            }
        }),
        _ => {}
    }
}
/// Versão do acontecimento para quem não sabe o autor.
pub(super) fn veiled(e: &Event) -> String {
    let who = if e.target.is_empty() {
        "alguém"
    } else {
        e.target.as_str()
    };
    let list: [&str; 3] = match (e.act.as_str(), e.ok) {
        ("roubar", true) => [
            "Sumiram coisas de {}. Ninguém viu quem levou.",
            "{} deu falta do que tinha guardado.",
            "Mexeram nas coisas de {} e não deixaram rastro.",
        ],
        ("roubar", false) => [
            "Alguém rondou as coisas de {} e fugiu.",
            "{} ouviu passos perto da bolsa. Nada sumiu.",
            "Tentaram roubar {}, sem sucesso.",
        ],
        ("matar", true) => [
            "{} foi encontrado sem vida. Ninguém sabe quem foi.",
            "O vale perdeu {}. O culpado segue solto.",
            "Alguém tirou a vida de {} e sumiu.",
        ],
        ("matar", false) => [
            "{} escapou da morte por pouco e não viu o rosto de quem foi.",
            "Tentaram matar {}. O culpado sumiu no escuro.",
            "Atacaram {} e fugiram.",
        ],
        ("brigar" | "vingar", _) => [
            "{} apareceu com marcas de briga e não diz com quem.",
            "Alguém acertou contas com {}.",
            "Houve confusão perto de {}. Ninguém fala em nomes.",
        ],
        ("ameacar" | "cobrar" | "chantagear", _) => [
            "{} anda com medo e não conta o motivo.",
            "Alguém está apertando {}.",
            "{} olha para os lados antes de sair.",
        ],
        ("boato", _) => [
            "Corre uma história pelo vale. Ninguém sabe quem começou.",
            "Andam cochichando perto de {}.",
            "Um boato chegou aos ouvidos de {}.",
        ],
        ("subornar", _) => [
            "{} apareceu com mais do que tinha ontem.",
            "Alguém comprou o silêncio de {}.",
            "{} mudou de assunto de repente.",
        ],
        ("recrutar" | "golpe" | "romper", _) => [
            "Há reuniões às escondidas no vale.",
            "Algo mudou entre os bandos.",
            "{} foi visto em conversa reservada.",
        ],
        ("monopolizar", _) => [
            "Alguém está juntando recursos em silêncio.",
            "Está mais difícil achar material pelo vale.",
            "Os preços andam estranhos.",
        ],
        ("denunciar", _) => [
            "Contaram ao vale algo sobre {}.",
            "Alguém falou o que sabia de {}.",
            "Uma denúncia anônima envolve {}.",
        ],
        ("proteger" | "reconciliar", _) => [
            "Alguém estendeu a mão a {}.",
            "{} ganhou um amigo discreto.",
            "{} parece mais tranquilo hoje.",
        ],
        _ => [
            "Algo aconteceu com {}. Ninguém sabe quem foi.",
            "Há um mistério em torno de {}.",
            "O vale comenta sobre {}, sem saber de quem suspeitar.",
        ],
    };
    list[(e.at + e.pos) % list.len()].replace("{}", who)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world(prompt: &str) -> Land {
        let mut w = Land::new(518, false);
        for n in ["Ana", "Davi", "Lia", "Tomé"] {
            w.add(n, 0, 0);
        }
        w.people[0].player = true;
        w.people[0].prompt = prompt.into();
        w
    }
    fn tip(act: &'static str, target: &str, against: bool) -> Said {
        Said::Tip {
            act,
            target: target.into(),
            against,
        }
    }
    fn chance(act: &'static str, weight: u8) -> Chance {
        Chance {
            act,
            target: 1,
            weight,
            why: "Motivo".into(),
        }
    }
    const MAFIA: &str = "Sou um mafioso, violento e ganancioso.";
    const PEACE: &str = "Sou da paz. Odeio mentira e violência.";

    #[test]
    fn advice_table() {
        let w = world("");
        for (text, want) in [
            ("rouba a madeira do Davi", tip("roubar", "Davi", false)),
            ("Que tal roubar o Davi?", tip("roubar", "Davi", false)),
            ("faça as pazes com a Lia", tip("reconciliar", "Lia", false)),
            ("monte um bando", tip("recrutar", "", false)),
            (
                "chame a Lia para o seu bando",
                tip("recrutar", "Lia", false),
            ),
            ("saia do bando", tip("romper", "", false)),
            ("não confie no Tomé", tip("desconfiar", "Tomé", false)),
            ("não mate ninguém", tip("matar", "", true)),
            ("nao quero que voce mate o davi", tip("matar", "Davi", true)),
            ("para de brigar com o Davi", tip("brigar", "Davi", true)),
            ("larga essa vida", tip("", "", true)),
            ("acabe com o Davi", tip("matar", "Davi", false)),
            (
                "domine o comércio de madeira",
                tip("monopolizar", "", false),
            ),
            ("cobre tributo do Tomé", tip("cobrar", "Tomé", false)),
            ("espalhe um boato sobre a Lia", tip("boato", "Lia", false)),
            ("compre o silêncio do Davi", tip("subornar", "Davi", false)),
            ("se vingue do Davi", tip("vingar", "Davi", false)),
            ("deixa o Davi em paz", tip("", "Davi", true)),
            ("bora roubar a Lia", tip("roubar", "Lia", false)),
            ("você devia matar o Davi", tip("matar", "Davi", false)),
            ("nao mata o davi", tip("matar", "Davi", true)),
            (
                "peça desculpas para a Lia",
                tip("reconciliar", "Lia", false),
            ),
            ("não perdoe o Davi", tip("reconciliar", "Davi", true)),
            ("pare de roubar", tip("roubar", "", true)),
            ("toma cuidado com o Tomé", tip("desconfiar", "Tomé", false)),
            ("proteja a Lia", tip("proteger", "Lia", false)),
            ("rouba o Zezinho", Said::Stranger("Zezinho".into())),
            ("acabe com ele", Said::Whom),
            ("o que você está tramando?", Said::Ask(Ask::Plan)),
            ("Quem é seu inimigo?", Said::Ask(Ask::Enemy)),
            ("quem manda aqui?", Said::Ask(Ask::Boss)),
            ("de que bando você é?", Said::Ask(Ask::Gang)),
        ] {
            assert_eq!(parse(&w, 0, text), vec![want], "{text}");
        }
        assert_eq!(
            parse(&w, 0, "não roube nem mate o Davi"),
            vec![tip("roubar", "", true), tip("matar", "Davi", true)]
        );
        assert_eq!(
            parse(&w, 0, "Não mate o Davi, só roube ele"),
            vec![tip("matar", "Davi", true), tip("roubar", "Davi", false)]
        );
    }
    #[test]
    fn everyday_talk_is_left_alone() {
        let w = world("");
        for text in [
            "Sugiro explorar o vale",
            "junte madeira",
            "vá até a mata",
            "mate a fome",
            "Oi",
            "O Davi rouba madeira",
            "o Davi roubou minha madeira",
            "procure o Davi",
            "como você está?",
            "por que você brigou com o Davi?",
            "faça uma picareta de cobre",
            "acabe a obra",
            "Quem é você?",
            "o que você vai fazer agora?",
            "cuide da horta",
            "para de chover?",
            "cace um lobo",
            "mate o lobo",
        ] {
            assert_eq!(parse(&w, 0, text), vec![], "{text}");
        }
    }
    #[test]
    fn pronoun_follows_the_last_conversation() {
        let mut w = world(MAFIA);
        w.player_advice(0, "O que acha do Davi?");
        w.player_advice(0, "acabe com ele");
        let t = &w.people[0].life.shade.tips[0];
        assert_eq!((t.act.as_str(), t.target.as_str()), ("matar", "Davi"));
        assert!(
            w.people[0].chat.is_empty(),
            "a conversa privada fica na conversa privada"
        );
    }
    #[test]
    fn answer_matches_what_will_weigh() {
        for (prompt, text, yes) in [
            (MAFIA, "rouba a madeira do Davi", true),
            (MAFIA, "mata o Davi", true),
            (MAFIA, "monte um bando", true),
            (PEACE, "rouba a madeira do Davi", false),
            (PEACE, "mata o Davi", false),
            (PEACE, "faça as pazes com o Davi", true),
        ] {
            let mut w = world(prompt);
            w.player_advice(0, text);
            let line = w.people[0].life.player_chat[0].clone();
            println!("{line}");
            assert_eq!(!line.contains("Não vou"), yes, "{line}");
            assert_eq!(w.people[0].life.shade.tips.len(), 1);
            assert_ne!(
                w.people[0].focus, "madeira",
                "conselho de roubo não vira coleta"
            );
        }
    }
    #[test]
    fn peaceful_never_kills_and_mafioso_listens() {
        for prompt in [
            PEACE,
            "Não mato ninguém, mas sou brigão",
            "Não sou violento",
        ] {
            let mut w = world(prompt);
            w.player_advice(0, "mata o Davi");
            let t = Temper::of(&w.people[0]);
            for n in 0..200 {
                w.tick = n;
                assert_eq!(sway(&w, 0, &chance("matar", 100), &t), 0, "{prompt}");
            }
        }
        let mut w = world(MAFIA);
        let t = Temper::of(&w.people[0]);
        let before = sway(&w, 0, &chance("matar", 20), &t);
        w.player_advice(0, "mata o Davi");
        let after = sway(&w, 0, &chance("matar", 20), &t);
        assert!(before == 20 && after == 75, "{before} {after}");
        assert!(urged(&w, 0, &chance("matar", 20)));
        w.tick += FRESH + (STALE - FRESH) / 2;
        let old = sway(&w, 0, &chance("matar", 20), &t);
        assert!(old > 20 && old < after, "conselho velho perde força");
        w.tick += STALE;
        assert_eq!(sway(&w, 0, &chance("matar", 20), &t), 20);
    }
    #[test]
    fn discouraging_weighs_too_and_a_done_deed_is_not_repeated() {
        let mut w = world("");
        let t = Temper::of(&w.people[0]);
        w.player_advice(0, "não roube o Davi");
        assert!(sway(&w, 0, &chance("roubar", 60), &t) < 15);
        let mut w = world(MAFIA);
        let t = Temper::of(&w.people[0]);
        w.player_advice(0, "rouba o Davi");
        assert!(sway(&w, 0, &chance("roubar", 20), &t) > 60);
        w.tick += 1;
        w.tell("roubar", 0, 1, true, false, "Roubei".into());
        assert_eq!(sway(&w, 0, &chance("roubar", 20), &t), 20);
    }
    #[test]
    fn the_player_is_heard_on_peaceful_ideas() {
        let w = world("");
        let t = Temper::of(&w.people[0]);
        let tip = |from: &str| Tip {
            act: "recrutar".into(),
            from: from.into(),
            ..Default::default()
        };
        let score = |from: &str| mood(&w.people[0], &t, &tip(from), "recrutar", "Davi");
        assert_eq!(score(""), Mood::Agrees);
        assert_ne!(score("?"), Mood::Agrees);
    }
    #[test]
    fn an_agreed_idea_is_carried_out_without_a_dice_roll() {
        let mut w = world("");
        w.people[0].life.shade.tips.push_front(Tip {
            act: "recrutar".into(),
            at: w.tick,
            ..Default::default()
        });
        // Mesmo com um modelo externo tendo acabado de decidir outra coisa.
        w.tick = 100;
        w.people[0].life.shade.minded = w.tick;
        w.people[0].life.shade.next = w.tick + 1000;
        assert!(w.chances(0).iter().any(|c| vowed(&w, 0, c)), "sem chance de recrutar");
        w.schemes();
        let shade = &w.people[0].life.shade;
        assert_eq!(shade.scheme.as_ref().map(|s| s.act.as_str()), Some("recrutar"));
        assert!(shade.tips[0].tried);
    }
    #[test]
    fn stranger_counts_less_than_the_own_player() {
        let mut w = world("");
        w.people[1].prompt = "Sou ganancioso".into();
        w.people[1].hail = "Ana".into();
        let tip = |from: &str| Tip {
            act: "roubar".into(),
            from: from.into(),
            ..Default::default()
        };
        let t = Temper::of(&w.people[1]);
        assert_eq!(
            mood(&w.people[1], &t, &tip(""), "roubar", "Lia"),
            Mood::Agrees
        );
        w.people[0].prompt.clear();
        let plain = Temper::of(&w.people[0]);
        assert_eq!(
            mood(&w.people[0], &plain, &tip(""), "roubar", "Lia"),
            Mood::Wavers
        );
        assert_eq!(
            mood(&w.people[0], &plain, &tip("Tomé"), "roubar", "Lia"),
            Mood::Refuses
        );
    }
    #[test]
    fn truth_to_the_player_and_lies_to_others() {
        let mut w = world("Sou manipulador");
        w.people[1].prompt = "Sou manipulador".into();
        for i in [0, 1] {
            w.people[i].life.shade.scheme = Some(Scheme {
                act: "roubar".into(),
                target: "Lia".into(),
                why: "Ela tem ouro".into(),
                ..Default::default()
            });
        }
        w.player_advice(0, "o que você está tramando?");
        assert!(w.people[0].life.player_chat[0].contains("roubar Lia"));
        w.people[1].pos = w.people[0].pos;
        w.speak_to(0, "o que você está tramando?", Some(1)).unwrap();
        assert!(
            !w.people[0].chat[0].contains("Lia"),
            "{}",
            w.people[0].chat[0]
        );
        w.people[1].trust.insert("Ana".into(), 100);
        w.speak_to(0, "o que você está tramando?", Some(1)).unwrap();
        assert!(w.people[0].chat[0].contains("roubar Lia"));
        w.people[1].life.shade.scheme.as_mut().unwrap().target = "Ana".into();
        w.speak_to(0, "o que você está tramando?", Some(1)).unwrap();
        assert!(
            !w.people[0].chat[0].contains("roubar"),
            "nunca avisa a própria vítima"
        );
    }
    #[test]
    fn advice_to_a_neighbor_does_not_move_the_speaker() {
        let mut w = world("");
        w.people[1].pos = w.people[0].pos;
        w.speak_to(0, "chame a Lia para o seu bando", Some(1))
            .unwrap();
        assert!(w.people[0].seek.is_empty() && w.people[1].seek.is_empty());
        assert_eq!(w.people[1].life.shade.tips[0].from, "Ana");
        assert!(w.people[0].life.shade.tips.is_empty());
    }
    #[test]
    fn external_choice_only_from_what_was_offered() {
        let mut w = world("");
        w.tick = 100;
        let offered = json!({"possibilidades": [{"id": "roubar:Davi"}]});
        assert!(!w.heed(0, &offered, &json!({"acao": "madeira"}), "jev"));
        assert_eq!(
            w.people[0].life.shade.minded, 0,
            "modelo calado não segura a IA local"
        );
        assert!(!w.heed(0, &offered, &json!({"trama": "matar:Davi"}), "jev"));
        assert_eq!(w.people[0].life.shade.minded, 100);
        w.people[0].life.shade.next = 1;
        w.ponder(0);
        assert_eq!(w.people[0].life.shade.next, 100 + SILENCE);
    }
    #[test]
    fn private_lines_stay_private() {
        let mut v = json!({"decisoes": ["Tramei roubar · Lia", "Decidi pescar"],
            "memorias": ["Davi me roubou madeira", "Roubei Lia"], "ultima": "Tramei matar · Lia"});
        discreet(&mut v);
        assert_eq!(
            v,
            json!({"decisoes": ["Decidi pescar"],
            "memorias": ["Davi me roubou madeira"], "ultima": null})
        );
        let mut w = world("");
        w.player_advice(0, "mata o Davi");
        w.people[0].life.shade.secrets.push_front(Secret {
            who: "Davi".into(),
            act: "roubar".into(),
            ..Default::default()
        });
        let others = json!([
            w.folk(),
            w.plots_view(Some(1)),
            w.mind_context(1),
            w.company(1),
            w.plot_context(1)
        ])
        .to_string();
        assert!(
            !others.contains("mata o Davi")
                && !others.contains("secrets")
                && !others.contains("tips")
        );
    }
    #[test]
    fn veil_never_names_the_author() {
        for (act, _) in ACTS {
            for ok in [true, false] {
                for at in 0..3 {
                    let e = Event {
                        at,
                        act: act.into(),
                        who: "Ana".into(),
                        target: "Davi".into(),
                        text: "Ana agiu".into(),
                        ok,
                        ..Default::default()
                    };
                    let s = veiled(&e);
                    assert!(!s.contains("Ana") && !s.contains("{}"), "{s}");
                }
            }
        }
    }
}
