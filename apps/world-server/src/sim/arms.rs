//! O que foi construído e serve de arma ou de proteção.
//!
//! Nada aqui cria nada: só lê as obras que a pessoa de fato ergueu (ou tomou de um corpo). O nome
//! é livre; quando não é conhecido, a descrição diz o que a coisa faz. A força sai do formato e do
//! material que foi pago, nunca do que o texto promete.
use super::conversation::fold;
use super::creations::Design;
use super::*;

/// Teto de ataque. Uma lança comum vale 14.
pub(super) const MAX: i32 = 18;
/// Teto de armadura somada ao escudo.
pub(super) const GUARD_MAX: i32 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Pole,
    Sword,
    Axe,
    Knife,
    Club,
    Whip,
    Bow,
    Crossbow,
    Sling,
    Armor,
    Shield,
    /// Arma sem formato reconhecível.
    Odd,
}

impl Form {
    fn guards(self) -> bool {
        matches!(self, Form::Armor | Form::Shield)
    }
    fn shoots(self) -> bool {
        matches!(self, Form::Bow | Form::Crossbow | Form::Sling)
    }
    /// Força quando feito do material ideal.
    fn base(self) -> i32 {
        match self {
            Form::Pole => 16,
            Form::Sword | Form::Crossbow => 15,
            Form::Axe => 13,
            Form::Club => 12,
            Form::Bow => 11,
            Form::Knife => 9,
            Form::Armor => 8,
            Form::Odd => 8,
            Form::Whip | Form::Sling => 6,
            Form::Shield => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Matter {
    Nothing,
    Soft,
    Wood,
    Stone,
    Metal,
    Steel,
}

const NAMED: &[(Form, &[&str])] = &[
    (Form::Shield, &["escudo", "escudos", "broquel"]),
    (Form::Armor, &["armadura", "couraca", "peitoral", "elmo", "capacete", "cota", "gibao", "manopla"]),
    (Form::Crossbow, &["besta", "balestra"]),
    (Form::Bow, &["arco"]),
    (Form::Sling, &["funda", "estilingue", "bodoque", "atiradeira"]),
    (Form::Pole, &["lanca", "lancas", "pique", "alabarda", "tridente", "azagaia", "dardo", "arpao"]),
    (
        Form::Sword,
        &["espada", "espadas", "sabre", "montante", "cimitarra", "katana", "florete", "gladio", "facao"],
    ),
    (Form::Knife, &["faca", "adaga", "punhal", "estilete"]),
    (Form::Axe, &["machado", "machadinha"]),
    (Form::Club, &["clava", "porrete", "tacape", "borduna", "mangual", "cajado", "bastao", "martelo"]),
    (Form::Whip, &["chicote"]),
];
/// Obras e representações que só citam uma arma.
const NOT_CARRIED: &[&str] = &[
    "casa", "muro", "muralha", "parede", "cerca", "torre", "portao", "porta", "ponte", "chao",
    "teto", "castelo", "forte", "fortaleza", "museu", "loja", "oficina", "forja", "ferraria",
    "armaria", "arsenal", "deposito", "suporte", "estante", "escola", "praca", "jardim",
    "estatua", "escultura", "maquete", "miniatura", "brinquedo", "desenho", "quadro", "pintura",
    "monumento", "memorial", "poema", "livro", "cartaz", "placa", "enfeite", "enxada", "serra",
    "serrote", "tesoura", "arado", "rastelo",
];

fn words(text: &str) -> Vec<String> {
    fold(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}
fn any(list: &[String], stems: &[&str]) -> bool {
    list.iter().any(|w| stems.iter().any(|s| w.starts_with(s)))
}

fn form(name: &str, detail: &str) -> Option<Form> {
    let title = words(name);
    let said = words(detail);
    let known = title
        .iter()
        .enumerate()
        .find_map(|(k, w)| NAMED.iter().find(|(_, l)| l.contains(&w.as_str())).map(|(f, _)| (k, *f)));
    // "Muro de lanças" é muro; "Espada do castelo" é espada: vale o que vem antes da arma.
    let before = known.map_or(title.len(), |(k, _)| k);
    if title[..before].iter().any(|w| NOT_CARRIED.contains(&w.as_str()))
        || title.iter().any(|w| matches!(w.as_str(), "brinquedo" | "enfeite" | "decorativo" | "decorativa"))
        || any(&title, &["triunfo", "flor", "iris"])
    {
        return None;
    }
    // "maça" vira "maca" sem a cedilha: só a grafia certa é arma.
    if name.to_lowercase().split_whitespace().any(|w| w == "maça") {
        return Some(Form::Club);
    }
    if let Some((_, f)) = known {
        return Some(f);
    }
    // Nome inventado: precisa dizer que é para lutar, caçar ou se proteger, ou ter gume e cabo.
    let all: Vec<String> = title.iter().chain(&said).cloned().collect();
    let intent = all.iter().any(|w| {
        matches!(
            w.as_str(),
            "arma" | "armas" | "lutar" | "luta" | "combate" | "guerra" | "batalha" | "guerreiro"
                | "cacar" | "caca" | "atacar" | "empunhar"
        )
    });
    let blade = any(&all, &["lamina", "gume"]);
    let edge = blade || any(&all, &["corta", "afiad"]);
    if !intent && !(blade && any(&all, &["cabo", "empunh"])) {
        return None;
    }
    Some(if any(&all, &["virote", "gatilho"]) {
        Form::Crossbow
    } else if any(&all, &["dispar", "atira", "flecha", "arremess"]) {
        Form::Bow
    } else if any(&all, &["vestir", "vestid", "peito", "veste"]) {
        Form::Armor
    } else if any(&all, &["apara", "braco"]) && any(&all, &["proteg", "defend", "apara"]) {
        Form::Shield
    } else if edge {
        if any(&all, &["curta", "pequen"]) { Form::Knife } else { Form::Sword }
    } else if any(&all, &["ponta", "perfur", "espet"]) {
        if any(&all, &["long", "haste", "comprid"]) { Form::Pole } else { Form::Knife }
    } else if any(&all, &["esmag", "golpe", "bater", "pesad", "porrada"]) {
        Form::Club
    } else if any(&all, &["empunh"]) || all.iter().any(|w| w == "arma" || w == "armas") {
        Form::Odd
    } else {
        // "Tambor de guerra" fala de guerra, mas não fere ninguém.
        return None;
    })
}

fn matter_of(word: &str) -> Option<Matter> {
    Some(match word {
        "aco" | "liga" | "titanio" => Matter::Steel,
        "ferro" | "metal" | "metalica" | "metalico" | "bronze" | "cobre" | "aluminio" => Matter::Metal,
        "pedra" | "obsidiana" | "silex" | "rocha" => Matter::Stone,
        "madeira" | "bambu" | "pau" | "tabua" | "osso" => Matter::Wood,
        "couro" | "pano" | "tecido" | "fibra" | "papel" | "palha" | "gelo" => Matter::Soft,
        "luz" | "fumaca" | "agua" | "ar" | "vento" | "fogo" | "neblina" | "nuvem" | "sombra" => Matter::Nothing,
        _ => return None,
    })
}
/// Material que o texto declara. Na descrição só vale "de/em/com X", para "que corta madeira" não
/// transformar a lâmina em pau.
fn stated(name: &str, detail: &str) -> Option<Matter> {
    let strongest = |found: Vec<Matter>| {
        found.into_iter().reduce(|a, b| if b > a { b } else { a })
    };
    let title = words(name);
    if let Some(m) = strongest(title.iter().filter_map(|w| matter_of(w)).collect()) {
        return Some(m);
    }
    let said = words(detail);
    strongest(
        said.windows(2)
            .filter(|p| matches!(p[0].as_str(), "de" | "em"))
            .filter_map(|p| matter_of(&p[1]))
            .collect(),
    )
}
/// Material que a obra realmente levou.
fn paid(d: &Design) -> Matter {
    let part = |names: &[&str]| names.iter().any(|k| d.parts.contains_key(*k));
    if part(&["Aço", "Liga"]) {
        Matter::Steel
    } else if d.metal > 0 || part(&["Ferro", "Metal", "Cobre", "Alumínio"]) {
        Matter::Metal
    } else if d.stone > 0 || part(&["Pedra"]) {
        Matter::Stone
    } else if d.boards > 0 || d.logs > 0 || d.handles > 0 {
        Matter::Wood
    } else if d.fiber > 0 {
        Matter::Soft
    } else {
        Matter::Nothing
    }
}
/// Quanto do ideal aquele material entrega naquele formato, em porcentagem.
fn worth(form: Form, matter: Matter) -> i32 {
    use Matter::*;
    match (form, matter) {
        (_, Nothing) => 0,
        // Arco e funda precisam ceder: pedra não enverga.
        (Form::Bow | Form::Crossbow, Stone | Soft) => 0,
        (Form::Bow, _) => 100,
        (Form::Crossbow, Wood) => 85,
        (Form::Sling | Form::Whip, Wood | Soft) => 100,
        (Form::Sling | Form::Whip, _) => 100,
        (Form::Club, Wood) => 75,
        (Form::Club, Stone) => 90,
        (Form::Club, Soft) => 15,
        (_, Steel) => 115,
        (_, Metal) => 100,
        (Form::Armor, Soft) => 35,
        (_, Stone) => 70,
        (_, Wood) => 50,
        (_, Soft) => 15,
    }
}
/// Grande demais para uma pessoa manejar.
fn handy(name: &str, detail: &str) -> i32 {
    let all = words(&format!("{name} {detail}"));
    let metres = all
        .windows(2)
        .filter(|p| p[1] == "m" || p[1].starts_with("metro"))
        .filter_map(|p| p[0].parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    if metres >= 5 {
        0
    } else if any(&all, &["gigant", "enorme", "colossal", "descomunal"]) {
        50
    } else {
        100
    }
}

/// Forma e força de uma obra concluída, se ela serve de arma ou proteção.
fn rate(d: &Design) -> Option<(Form, i32)> {
    // Obra por peças é chão e parede, não coisa de carregar.
    if !d.pieces.is_empty() {
        return None;
    }
    let form = form(&d.name, &d.description)?;
    let real = paid(d);
    let matter = match stated(&d.name, &d.description) {
        Some(said) if said < real => said,
        _ => real,
    };
    let power = form.base() * worth(form, matter) / 100 * handy(&d.name, &d.description) / 100;
    (power > 0).then(|| (form, power.min(MAX)))
}

/// Cobra o material de verdade: espada de ferro leva metal, arco leva corda.
pub(super) fn charge(d: &mut Design) {
    let Some(form) = form(&d.name, &d.description) else {
        return;
    };
    // Planta de chão e parede não vira arma na mão.
    d.pieces.clear();
    match stated(&d.name, &d.description) {
        Some(Matter::Steel | Matter::Metal) if paid(d) < Matter::Metal => d.metal = 2,
        Some(Matter::Stone) if d.stone == 0 => d.stone = 3,
        _ => {}
    }
    if form.shoots() {
        d.fiber = d.fiber.max(1);
    }
}

/// Se o nome é de algo que se carrega para lutar ou se proteger.
pub(super) fn carried(d: &Design) -> bool {
    rate(d).is_some()
}

impl Person {
    fn rated(&self) -> impl Iterator<Item = (Form, i32, &str)> {
        self.business
            .creations
            .iter()
            .filter_map(|c| rate(&c.design).map(|(f, p)| (f, p, c.design.name.as_str())))
    }
    /// A melhor arma que construí ou tomei: força e nome.
    pub(super) fn weapon_made(&self) -> Option<(i32, &str)> {
        self.rated()
            .filter(|r| !r.0.guards())
            .map(|r| (r.1, r.2))
            .max_by_key(|r| r.0)
    }
    /// Proteção: a melhor armadura mais o melhor escudo.
    pub(super) fn guard(&self) -> i32 {
        let best = |f: Form| self.rated().filter(|r| r.0 == f).map(|r| r.1).max().unwrap_or(0);
        (best(Form::Armor) + best(Form::Shield)).min(GUARD_MAX)
    }
    /// Alcance de caça com o que construí: lança de perto, arco e besta de longe.
    pub(super) fn hunting_reach(&self) -> Option<usize> {
        self.rated()
            .filter_map(|r| match r.0 {
                Form::Bow | Form::Crossbow => Some(5),
                Form::Pole => Some(1),
                _ => None,
            })
            .max()
    }
}

#[cfg(test)]
mod tests;
