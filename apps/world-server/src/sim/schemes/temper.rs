//! Temperamento: o que inclina cada pessoa, lido da identidade, dos traços e do prompt.
use super::super::conversation::fold;
use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

/// Inclinações 0..=100. 50 é gente comum; o prompt do jogador pode levar aos extremos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Temper {
    pub greed: u8,
    pub violence: u8,
    pub cunning: u8,
    pub honor: u8,
    pub courage: u8,
}

/// Ganância, violência, astúcia, honra, coragem. `X` leva ao 100 e `-X` ao 0; o resto soma.
type Pull = [i16; 5];
const X: i16 = 1000;
const O: Pull = [0; 5];

/// (radicais, efeito de "sou assim", efeito de "não sou assim / odeio isso").
/// Radical terminado em "=" exige a palavra inteira.
type Rule = (&'static [&'static str], Pull, Pull);
const RULES: &[Rule] = &[
    (
        &[
            "mato=", "matar", "mataria=", "matando=", "matanca", "assassin", "extermin", "psicopat",
        ],
        [0, X, 0, -30, 40],
        [0, -60, 0, 20, 0],
    ),
    (
        &[
            "violen",
            "agressiv",
            "brutal",
            "cruel",
            "crueis",
            "sanguinari",
            "sangue=",
            "briga=",
            "brigas=",
            "brigo=",
            "brigar",
            "brigao",
            "brigon",
            "briguent",
            "porrad",
            "surra",
            "bater=",
            "bato=",
            "tret",
            "guerr",
            "valentao",
        ],
        [0, X, 0, -20, 30],
        [0, -X, 0, 10, 0],
    ),
    (
        &["paz=", "pacific", "pacat"],
        [0, -X, 0, 20, 0],
        [0, 50, 0, 0, 0],
    ),
    (
        &["calmo=", "calma=", "tranquil", "suave=", "sussa=", "gentil"],
        [0, -30, 0, 10, 0],
        [0, 30, 0, 0, 0],
    ),
    (&["conversa=", "dialogo="], [0, -20, 0, 10, 0], O),
    (
        &["bondos", "carinhos", "amoros", "empatic"],
        [-20, -50, 0, 40, 0],
        [0, 20, 0, -40, 0],
    ),
    (
        &["vingativ", "vinga", "vingo=", "rancor"],
        [0, 50, 0, -20, 30],
        [0, -40, 0, 20, 0],
    ),
    (
        &["perdoo=", "perdoar", "perdao="],
        [0, -40, 0, 30, 0],
        [0, 50, 0, -20, 0],
    ),
    (
        &["piedade=", "compaix", "misericord", "escrupul", "remors"],
        [0, -30, 0, 40, 0],
        [20, 40, 20, -X, 0],
    ),
    (&["impiedos", "implacavel"], [0, 50, 20, -50, 20], O),
    (&["justiceir", "vigilante="], [0, 50, 0, X, X], O),
    (
        &["justic", "justo=", "justa=", "justos=", "justas="],
        [0, 0, 0, 40, 10],
        [0, 0, 0, -50, 0],
    ),
    (
        &[
            "honest", "integro=", "integra=", "honrad", "honra=", "etic", "correto=", "correta=",
        ],
        [0, 0, -20, X, 0],
        [0, 0, 20, -X, 0],
    ),
    (
        &["leal=", "leais=", "lealdade=", "fiel=", "verdade="],
        [0, 0, 0, 40, 0],
        [0, 0, 0, -50, 0],
    ),
    (
        &[
            "mentir",
            "minto=",
            "engan",
            "falso=",
            "falsa=",
            "falsidade=",
        ],
        [0, 0, X, -X, 0],
        [0, 0, -40, X, 0],
    ),
    (
        &["trair", "traic", "traidor", "traio="],
        [0, 20, 40, -X, 0],
        [0, 0, 0, 50, 0],
    ),
    (
        &[
            "manipul",
            "maquiav",
            "chantag",
            "conspir",
            "trapac",
            "golpista",
            "dissimulad",
            "suborn",
        ],
        [20, 0, X, -60, 0],
        [0, 0, -50, 40, 0],
    ),
    (
        &[
            "astut",
            "calculist",
            "espert",
            "malandr",
            "estrateg",
            "finjo=",
            "fingir",
            "intrig",
        ],
        [0, 0, 50, -10, 0],
        [0, 0, -30, 10, 0],
    ),
    (
        &[
            "pilantr", "safad", "malvad", "malign", "pervers", "vilao=", "mau=", "maldad", "tiran",
            "ditador",
        ],
        [30, 60, 40, -X, 20],
        [0, -30, 0, 50, 0],
    ),
    (
        &[
            "mafios",
            "mafia",
            "gangster",
            "bandid",
            "crimin",
            "crime",
            "quadrilh",
            "gangue",
            "chefao",
            "traficant",
        ],
        [X, 60, 60, -X, 50],
        [-20, -20, 0, 60, 0],
    ),
    (
        &["ladrao=", "ladra=", "ladroes=", "roub", "furt", "assalt"],
        [X, 0, 40, -X, 20],
        [-30, 0, 0, X, 0],
    ),
    (
        &["contraband", "clandestin", "submundo="],
        [30, 0, 40, -60, 10],
        [0, 0, 0, 40, 0],
    ),
    (
        &[
            "gananci",
            "mesquinh",
            "avarent",
            "monopol",
            "dominar",
            "domino=",
            "controlar=",
            "controlo=",
            "riqu",
            "rico=",
            "rica=",
            "enriquec",
            "fortuna=",
        ],
        [X, 0, 20, 0, 20],
        [-X, 0, 0, 10, 0],
    ),
    (
        &[
            "dinheiro=",
            "grana=",
            "lucr",
            "ambicios",
            "poder=",
            "comando=",
            "mandar=",
            "chefe=",
            "dono=",
            "dona=",
            "egois",
        ],
        [50, 0, 10, 0, 15],
        [-50, 0, 0, 10, 0],
    ),
    (
        &[
            "generos",
            "partilh",
            "compartilh",
            "repart",
            "caridos",
            "humild",
            "simples=",
            "doar=",
        ],
        [-50, 0, 0, 30, 0],
        [50, 0, 0, -20, 0],
    ),
    (
        &["proteg", "protej", "defend", "ajud", "cuido=", "cuidar="],
        [0, 0, 0, 20, 15],
        [10, 0, 0, -30, 0],
    ),
    (
        &[
            "coraj", "valente=", "destemid", "ousad", "audaz=", "bravo=", "brava=",
        ],
        [0, 0, 0, 0, X],
        [0, 0, 0, 0, -X],
    ),
    (&["risco"], [0, 0, 0, 0, 40], [0, 0, 0, 0, -40]),
    (
        &["covard", "medros", "timid", "submiss"],
        [0, -30, 0, 0, -X],
        [0, 0, 0, 0, 50],
    ),
    (&["medo=", "cautel"], [0, 0, 0, 0, -30], [0, 0, 0, 0, 60]),
];
const NOT: &[&str] = &["nao", "nunca", "jamais", "nem", "sem", "evito", "ñ", "n"];
const HATE: &[&str] = &[
    "odeio", "detesto", "abomino", "contra", "combato", "combater", "desprezo", "repudio",
    "condeno", "odiar", "recuso",
];
/// Verbos na primeira pessoa: numa enumeração, começam ideia nova em vez de seguir a negação.
const VERBS: &[&str] = &[
    "mato", "minto", "brigo", "bato", "domino", "controlo", "vingo", "traio",
];

/// O que o texto pede: soma, e extremos que substituem a base.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Read {
    add: Pull,
    set: [Option<u8>; 5],
    /// O texto rejeita matar com todas as letras.
    pub spare: bool,
}
fn rule(word: &str) -> Option<usize> {
    RULES.iter().position(|(stems, ..)| {
        stems.iter().any(|s| match s.strip_suffix('=') {
            Some(whole) => word == whole,
            None => word.starts_with(s),
        })
    })
}
fn scan(text: &str) -> Read {
    let mut out = Read::default();
    let folded = fold(text);
    for sentence in folded.split(['.', ';', '!', '?', '\n']) {
        let mut hate = false;
        let mut denied = false; // polaridade da última palavra, para seguir enumerações
        let mut other = false; // depois de "quem", a ação é dos outros
        for (n, part) in sentence.split(',').enumerate() {
            let words: Vec<&str> = part
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            let mut from = 0; // início da ideia atual dentro de `words`
            let mut carry = false;
            for k in 0..words.len() {
                let w = words[k];
                let list = matches!(w, "e" | "ou") || (n > 0 && k == 0);
                if matches!(w, "mas" | "porem" | "so" | "somente") || list {
                    let next = if matches!(w, "e" | "ou") { k + 1 } else { k };
                    carry = list
                        && words.get(next).is_some_and(|v| {
                            rule(v).is_some() && !VERBS.contains(v) && (hate || *v != "roubo")
                        });
                    if !carry {
                        hate = false;
                        other = false;
                    }
                    from = k;
                }
                if w == "nem" {
                    from = k; // "não sou X nem Y": cada "nem" nega de novo, não desfaz
                }
                if HATE.contains(&w) {
                    hate = true;
                    other = false;
                    continue;
                }
                if w == "quem" {
                    other = true;
                    continue;
                }
                let Some(r) = rule(w) else { continue };
                let prev = if k > 0 { words[k - 1] } else { "" };
                let ahead = |list: &[&str]| words[k + 1..].iter().take(2).any(|v| list.contains(v));
                // "vivo no mato", "matar a fome", "controlar a raiva" não dizem nada disto.
                if w == "mato" && matches!(prev, "no" | "do" | "o" | "pelo" | "ao")
                    || w.starts_with("mat")
                        && ahead(&[
                            "fome",
                            "sede",
                            "saudade",
                            "tempo",
                            "curiosidade",
                            "lobo",
                            "lobos",
                            "animais",
                            "bicho",
                            "bichos",
                        ])
                    || w.starts_with("control") && ahead(&["raiva", "impulsos", "genio"])
                    || w == "sangue" && ahead(&["bom", "boa"])
                    || w == "conversa" && prev == "sem"
                {
                    continue;
                }
                let near = &words[from.max(k.saturating_sub(4))..k];
                let nots = near.iter().filter(|v| NOT.contains(v)).count();
                // "não tenho medo de matar": medo nega a negação e não conta como covardia.
                let fear = near.iter().rev().take(2).any(|v| *v == "medo") as usize;
                let mut no = (nots + fear + hate as usize) % 2 == 1;
                if nots + fear == 0 && carry {
                    no = denied;
                }
                carry = false;
                denied = no;
                if other && !hate {
                    continue;
                }
                if no && RULES[r].0[0] == "mato=" {
                    out.spare = true;
                }
                let pull = if no { RULES[r].2 } else { RULES[r].1 };
                for (axis, &v) in pull.iter().enumerate() {
                    match v {
                        X => out.set[axis] = Some(100),
                        v if v == -X => out.set[axis] = Some(0),
                        v => out.add[axis] += v,
                    }
                }
            }
        }
    }
    out
}
thread_local! {
    /// A leitura só depende do texto; guardá-la evita refazer o trabalho a cada ciclo.
    static SEEN: RefCell<HashMap<u64, Read>> = RefCell::new(HashMap::new());
}
pub(super) fn read(text: &str) -> Read {
    if text.is_empty() {
        return Read::default();
    }
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    let key = h.finish();
    SEEN.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(r) = m.get(&key) {
            return *r;
        }
        if m.len() > 512 {
            m.clear();
        }
        let r = scan(text);
        m.insert(key, r);
        r
    })
}
impl Temper {
    pub(crate) fn of(a: &Person) -> Self {
        let p = a.life.identity.points;
        let plot = if a.life.intrigue { 30 } else { 0 };
        // Traços vão de 0 a 3; 1 é o comum. Cautela freia a coragem, estoque puxa a ganância.
        let trait_ = |k: usize| a.traits[k] as i32 - 1;
        let base = [
            10 + p[5] as i32 * 14
                + plot
                + if a.life.identity.value == 2 { 20 } else { 0 }
                + trait_(5) * 5,
            p[9] as i32 * 16 - p[7] as i32 * 6,
            p[3] as i32 * 12 + plot + trait_(4) * 3,
            30 + p[7] as i32 * 12 - plot + if a.life.identity.value == 3 { 20 } else { 0 },
            15 + p[6] as i32 * 15 - trait_(4) * 6 + trait_(3) * 3,
        ];
        let said = read(&a.prompt);
        let at = |k: usize| match said.set[k] {
            // Um extremo declarado só recua diante de ressalvas fortes no mesmo texto.
            Some(100) => (100 + said.add[k].min(0) as i32 / 2).clamp(0, 100) as u8,
            Some(v) => v,
            None => (base[k] + said.add[k] as i32).clamp(0, 100) as u8,
        };
        Self {
            greed: at(0),
            violence: at(1),
            cunning: at(2),
            honor: at(3),
            courage: at(4),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(prompt: &str) -> Temper {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w.people[0].prompt = prompt.into();
        Temper::of(&w.people[0])
    }
    #[test]
    fn prompts_reach_the_extremes() {
        let violent = |t: Temper| t.violence;
        let honor = |t: Temper| t.honor;
        let greed = |t: Temper| t.greed;
        let cunning = |t: Temper| t.cunning;
        let courage = |t: Temper| t.courage;
        type Axis = fn(Temper) -> u8;
        let table: &[(&str, Axis, u8)] = &[
            ("Não sou violento.", violent, 0),
            ("nao sou violento nem cruel", violent, 0),
            ("Não sou violento, cruel ou agressivo", violent, 0),
            ("Sou da paz", violent, 0),
            ("Odeio violência", violent, 0),
            ("Mato quem me trair", violent, 100),
            ("Não tenho medo de matar", violent, 100),
            ("não sou violento e mato quem me trair", violent, 100),
            ("Adoro uma briga, resolvo na porrada", violent, 100),
            ("odeio mentira", honor, 100),
            ("Odeio mentira, roubo e violência", honor, 100),
            ("Odeio mentira, roubo e violência", violent, 0),
            ("odeio mentira e quero dominar tudo", greed, 100),
            ("odeio quem rouba", honor, 100),
            ("Não minto, não roubo", honor, 100),
            ("Sou mentiroso", honor, 0),
            ("sou um mafioso", honor, 0),
            ("sou um mafioso", greed, 100),
            ("Quero dominar o comércio", greed, 100),
            ("não sou ganancioso", greed, 0),
            ("Sou manipulador", cunning, 100),
            ("Sem escrúpulos", honor, 0),
            ("justiceiro", honor, 100),
            ("justiceiro", courage, 100),
            ("Sou medroso", courage, 0),
            ("Não sou honesto", honor, 0),
            ("Sou um cara tranquilo, odeio briga", violent, 0),
            ("não roubo nem mato", honor, 100),
            ("Não sou da paz, sou assassino", violent, 100),
            ("sou honesto mas mato quem mexer comigo", violent, 100),
            ("sou honesto mas mato quem mexer comigo", honor, 85),
            ("Nunca fui covarde. Adoro guerra e dinheiro", violent, 100),
        ];
        let mut wrong = vec![];
        for (prompt, axis, want) in table {
            if axis(of(prompt)) != *want {
                wrong.push(format!("{prompt} (era {want}) -> {:?}", of(prompt)));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    #[test]
    fn innocent_words_change_nothing() {
        let plain = of("");
        for prompt in [
            "Vivo no mato e gosto de peixe",
            "Quero matar a fome",
            "Quero pescar perto da cabana",
            "Tenho boa mente e bons mentores",
            "Moro numa vila perto do rio",
        ] {
            assert_eq!(of(prompt), plain, "{prompt}");
        }
        assert_ne!(
            of("mato quem rouba").honor,
            0,
            "punir ladrão não é ser ladrão"
        );
        assert!(read("não mato ninguém").spare && read("jamais mataria").spare);
        assert!(!read("mato sem dó").spare);
    }
    #[test]
    fn reading_is_cheap() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w.people[0].prompt = "Sou calmo, odeio mentira e quero dominar o comércio. ".repeat(28);
        let start = std::time::Instant::now();
        for _ in 0..6000 {
            std::hint::black_box(Temper::of(&w.people[0]));
        }
        println!(
            "Temper::of, prompt de 1500 letras: {:?} por chamada",
            start.elapsed() / 6000
        );
        let start = std::time::Instant::now();
        std::hint::black_box(scan(&w.people[0].prompt));
        println!("primeira leitura: {:?}", start.elapsed());
    }
}
