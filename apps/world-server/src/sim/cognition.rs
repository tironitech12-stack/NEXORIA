use super::*;
pub fn observe(a: &mut Person, m: &[u8]) {
    let x = xy(a.pos).0;
    let y = xy(a.pos).1;
    let r = 8 + a.life.identity.points[11] as usize;
    for row in y.saturating_sub(r)..=(y + r).min(639) {
        for col in x.saturating_sub(r)..=(x + r).min(WIDTH - 1) {
            let p = index(col, row);
            if m[p] != cave::MOUTH && cave::is_cave(m[p]) != a.in_cave(m) {
                continue;
            }
            if distance(a.pos, p) <= r {
                if m[p] > 0 {
                    a.life.observed.insert(p, m[p]);
                } else {
                    a.life.observed.remove(&p);
                }
            }
        }
    }
}
fn next_plan(a: &Person) -> Option<&'static projects::Plan> {
    let stage = a.business.sites.len();
    if a.business.goal > stage {
        projects::PLANS.get(stage)
    } else {
        None
    }
}
fn dest_title(a: &Person) -> Option<&'static str> {
    projects::PLANS
        .get(a.business.goal.saturating_sub(1))
        .filter(|_| a.business.goal >= 1)
        .map(|p| p.title)
}
fn handles(a: &Person) -> u32 {
    a.goods.get("Cabo").copied().unwrap_or(0)
}
fn project_stock(a: &Person, spec: &projects::Plan) -> String {
    let mut bits = Vec::new();
    if spec.boards > 0 {
        bits.push(format!("tábuas {}/{}", a.boards(), spec.boards));
    }
    if spec.logs > 0 {
        bits.push(format!("toras {}/{}", a.bag[1], spec.logs));
    }
    if spec.fiber > 0 {
        bits.push(format!("fibras {}/{}", a.bag[2], spec.fiber));
    }
    if spec.handles > 0 {
        bits.push(format!("cabos {}/{}", handles(a), spec.handles));
    }
    bits.join(", ")
}
fn toward(a: &Person, spec: &projects::Plan) -> String {
    match dest_title(a) {
        Some(dest) if dest != spec.title => format!("{} a caminho de {dest}", spec.title),
        _ => spec.title.into(),
    }
}
fn gathering_why(a: &Person) -> Option<String> {
    let spec = next_plan(a)?;
    let stock = project_stock(a, spec);
    let aim = toward(a, spec);
    let wood_short = a.boards() < spec.boards || a.bag[1] < spec.logs;
    let fiber_short = a.bag[2] < spec.fiber;
    let s = a.action.as_str();
    if s == "Talhando cabos" {
        return Some(format!("Talha cabos para {aim}. Estoque: {stock}."));
    }
    if s == "Desdobrando tora" {
        return Some(format!(
            "Desdobra toras em tábuas para {aim}. Estoque: {stock}."
        ));
    }
    if matches!(s, "Buscando madeira" | "Coletando") && wood_short && a.hunger < 50 {
        return Some(format!("Corta madeira para {aim}. Estoque: {stock}."));
    }
    if matches!(s, "Buscando fibras" | "Coletando") && fiber_short && a.hunger < 50 {
        return Some(format!("Colhe fibras para {aim}. Estoque: {stock}."));
    }
    if s.starts_with("Construindo") || s.starts_with("Levando materiais") {
        return Some(format!("Usa o estoque para erguer {aim}."));
    }
    Some(format!("O próximo passo é {aim}. Estoque: {stock}."))
}
pub fn motive(a: &Person) -> String {
    let s = a.action.as_str();
    match s {
        "Pescando" | "Indo pescar" if a.hunger >= 50 => {
            "Está com fome e encontrou uma margem para pescar".into()
        }
        "Fugindo do lobo" => "Perigo próximo".into(),
        "Bebendo água" | "Indo ao rio" => "Precisa se hidratar".into(),
        "Rachando lenha" => "Transforma toras em combustível sem derrubar outra árvore".into(),
        "Indo colher no pomar" => "Vai repor a reserva de frutas".into(),
        "Descansando" | "Voltando ao abrigo" if a.hp < 40 => {
            "Precisa recuperar a saúde no abrigo".into()
        }
        "Descansando" | "Voltando ao abrigo" => "Sono ou cansaço".into(),
        "Preparando caça" | "Preparando peixe" | "Comendo fruta" | "Procurando frutos" => {
            "Fome".into()
        }
        "Lavando-se" | "Indo se lavar" => "Higiene baixa ou ferimento".into(),
        "Buscando privacidade" => "Necessidade fisiológica".into(),
        "Testando amarras" => "Investiga como fixar os galhos".into(),
        "Plantando sementes" | "Levando sementes ao abrigo" => "Quer ter alimento por perto".into(),
        "Explorando o vale" => "Cartografa o vale célula a célula".into(),
        s if s.starts_with("Indo encontrar") || s.starts_with("Indo ao setor") => {
            "Segue o conselho de ir até outra pessoa ou setor".into()
        }
        s if s.starts_with("Perto de") || s.starts_with("No setor") => {
            "Chegou ao setor combinado e pode interagir".into()
        }
        "Explorando a caverna" | "Entrando na caverna" | "Indo à caverna" | "Saindo da caverna" => {
            "Explora a caverna, os veios e a água subterrânea".into()
        }
        "Indo ver a caverna" | "Procurando a caverna" => {
            "O conselho deixou curiosidade para conferir a caverna".into()
        }
        "Explorando veios da caverna"
        | "Buscando cogumelos"
        | "Indo à água subterrânea"
        | "Bebendo água da caverna" => "Usa os recursos finitos da caverna".into(),
        "Erguendo abrigo" | "Buscando clareira" => "Precisa de proteção para descansar".into(),
        "Indo desmontar a cabana" | "Desmontando cabana" => {
            "Vai desmontar a cabana antiga e guardar a madeira e a fibra".into()
        }
        "Bolsa cheia para desmontar" => {
            "Precisa de espaço na bolsa para guardar o que sair da cabana".into()
        }
        "Montando fogueira" | "Levando pedras ao abrigo" => "Monta a fogueira com pedras".into(),
        "Montando lareira" | "Levando pedras à casa" => "Monta a lareira da casa".into(),
        "Acendendo fogueira" | "Acendendo lareira" | "Levando lenha ao abrigo" => {
            "Acende o fogo com lenha e lascas".into()
        }
        "Alimentando fogueira"
        | "Alimentando lareira"
        | "Levando lenha à fogueira"
        | "Levando lenha à lareira" => "Mantém o fogo aceso com lenha".into(),
        "Acendendo fornalha" | "Alimentando fornalha" | "Levando lenha à fornalha" => {
            "Mantém a fornalha acesa com lenha".into()
        }
        "Fazendo agulha de osso" => "Prepara a agulha antes de costurar".into(),
        "Costurando couro" | "Levando couro ao abrigo" => {
            "Costura a roupa com a agulha de osso".into()
        }
        "Construindo · Fornalha" | "Levando pedras à fornalha" => {
            "Ergue a fornalha para fundir minério".into()
        }
        "Fundindo minério" | "Levando minério à fornalha" => {
            "Funde o minério na fornalha".into()
        }
        "Forjando martelo" => "Faz o martelo antes de forjar ferramentas".into(),
        "Forjando picareta de metal" | "Levando metal à fornalha" => {
            "Forja a picareta com o martelo".into()
        }
        "Cunhando moedas" => "Cunha moedas com metal, martelo e fornalha acesa".into(),
        "Instalando assoalho" | "Levando tábuas ao abrigo" => {
            "Coloca o assoalho para descansar mais rápido".into()
        }
        "Lascando pedras" => "Faz a faca de pedra".into(),
        "Encaixando lâmina" => "Monta o machado para cortar madeira".into(),
        s if s.starts_with("Fabricando ") => {
            format!(
                "Fabrica {} para avançar no vale",
                s.trim_start_matches("Fabricando ")
            )
        }
        "Rastreando presa" | "Caçando com arco" | "Caçando com lança" => {
            "Busca alimento e materiais".into()
        }
        "Buscando minério" | "Extraindo minério" => {
            "Extrai minério para metal e ferramentas".into()
        }
        "Avaliando terreno" => "Escolhe um lugar seguro no vale".into(),
        "Definindo preço" => "Pensa no preço da tábua antes de vender".into(),
        "Abastecendo loja" | "Atendendo na loja" | "Indo à loja" => {
            if a.business.price > 0 {
                format!("Cuida da loja e vende tábua a {} moedas", a.business.price)
            } else {
                "Cuida da loja de madeira".into()
            }
        }
        "Negociando tábuas" | "Visitando a madeireira" => {
            if a.business.seen_price > 0 {
                format!(
                    "Avalia se o saldo de {} moedas cobre a tábua a {}",
                    a.coins, a.business.seen_price
                )
            } else {
                "Compra tábuas na madeireira".into()
            }
        }
        "Coletando" if a.hunger >= 50 => "Fome".into(),
        _ if a.hp == 0 => "Vida encerrada".into(),
        s if gathering_why(a).is_some()
            && (s.starts_with("Construindo")
                || s.starts_with("Levando materiais")
                || matches!(
                    s,
                    "Buscando madeira"
                        | "Buscando fibras"
                        | "Desdobrando tora"
                        | "Talhando cabos"
                        | "Coletando"
                )) =>
        {
            gathering_why(a).unwrap_or_else(|| "Segue o projeto de construção".into())
        }
        "Buscando madeira" if !a.skill => "Junta madeira para testar as amarras".into(),
        "Buscando madeira" if a.home.is_none() => "Junta madeira para a cabana".into(),
        "Buscando madeira" if !a.axe => "Junta madeira para o machado".into(),
        "Buscando madeira" if a.hearth && (!a.fire || a.fire_fuel < projects::FIRE_LOW) => {
            "Junta lenha para manter o fogo aceso".into()
        }
        "Buscando madeira" if a.furnace.is_some() && a.furnace_fuel == 0 => {
            "Junta lenha para acender a fornalha".into()
        }
        "Buscando madeira" => "Junta madeira para ferramentas e reservas".into(),
        "Buscando fibras" if !a.skill => "Junta fibra para testar as amarras".into(),
        "Buscando fibras" if a.home.is_none() => "Junta fibra para a cabana".into(),
        "Buscando fibras" => "Junta fibra para ferramentas e reservas".into(),
        "Buscando pedras" if !a.knife => "Junta pedra para a faca".into(),
        "Buscando pedras" if !a.axe => "Junta pedra para o machado".into(),
        "Buscando pedras" if !a.hearth => "Junta pedra para a fogueira ou a lareira".into(),
        "Buscando pedras" if a.furnace.is_none() && a.stage() >= 2 => {
            "Junta pedra para a fornalha".into()
        }
        "Buscando pedras" => "Junta pedra para ferramentas".into(),
        "Pescando" | "Indo pescar" => "Pesca porque isso combina com o que gosta de viver".into(),
        "Comendo peixe" => "Fome".into(),
        "Ficando no abrigo" | "Observando o vale" => {
            "Escolheu ficar quieto e viver o próprio ritmo".into()
        }
        _ if !a.skill => "Procura materiais para um experimento".into(),
        _ if a.home.is_none() => "Prepara o abrigo".into(),
        _ if !a.axe => "Prepara o machado para cuidar do abrigo".into(),
        _ if next_plan(a).is_some() => {
            gathering_why(a).unwrap_or_else(|| "Segue o projeto que escolheu".into())
        }
        _ => "Segue o próprio jeito de viver no vale".into(),
    }
}
pub(super) fn voice(a: &Person) -> String {
    let mut text = conversation::fold(&a.prompt);
    text.push(' ');
    text.push_str(&conversation::fold(&a.life.identity.belief));
    for taste in &a.tastes {
        text.push(' ');
        text.push_str(&conversation::fold(taste));
    }
    text.push(' ');
    text.push_str(&conversation::fold(&a.life.specialty));
    text
}
pub(super) fn mentions(text: &str, keys: &[&str]) -> bool {
    keys.iter().any(|key| text.contains(key))
}
pub(super) fn river_known(a: &Person) -> bool {
    a.life.observed.values().any(|&tile| tile == 1) || a.atlas.iter().any(|cell| cell.water > 0)
}
fn skill_of(a: &Person, field: &str) -> i32 {
    (a.life.skills.get(field).copied().unwrap_or(0) as i32 / 4).min(6)
}
fn salt(a: &Person, t: usize, n: usize) -> i32 {
    let mix = a
        .name
        .bytes()
        .fold(t / 50 + n * 11, |acc, b| acc.wrapping_add(b as usize));
    (mix % 5) as i32
}
pub(super) fn likes_fish(a: &Person) -> bool {
    let text = voice(a);
    mentions(&text, &["pesca", "pescar", "pesco", "peixe", "rio"])
        || a.life.specialty == "Pesca"
        || a.tastes
            .iter()
            .any(|taste| conversation::fold(taste).contains("agua"))
}
pub(super) fn food_stock(a: &Person) -> u32 {
    a.goods.get("Peixe").copied().unwrap_or(0)
        + a.goods.get("Carne").copied().unwrap_or(0)
        + a.bag[0] as u32
}
pub(super) fn simple_life(a: &Person) -> bool {
    mentions(
        &voice(a),
        &[
            "so pesco",
            "só pesco",
            "so pesca",
            "só pesca",
            "vida simples",
        ],
    )
}
pub(super) fn keep_fishing(a: &Person) -> bool {
    if a.hunger >= 40 {
        return true;
    }
    if a.business.idea.is_some() || a.business.wish.is_some() {
        return false;
    }
    food_stock(a) < 6 || simple_life(a)
}
pub(super) fn wants_pick(a: &Person) -> bool {
    let text = voice(a);
    a.life.identity.goal == 2
        || a.focus == "minerar"
        || a.furnace.is_some()
        || a.life.specialty == "Mineração"
        || skill_of(a, "Mineração") >= 4
        || mentions(&text, &["miner", "picareta"])
        || (a.life.identity.points[5] >= 4 && a.life.identity.value == 2)
}
pub(super) fn wants_hunt_gear(a: &Person) -> bool {
    if a.avoids_hunt() {
        return false;
    }
    let text = voice(a);
    if mentions(&text, &["sem caca", "comida sem caca"]) {
        return false;
    }
    a.life.identity.goal == 3
        || a.focus == "caçar"
        || a.life.specialty == "Caça"
        || skill_of(a, "Caça") >= 4
        || mentions(&text, &["cacar", "caca", "lanca", "arco"])
}
pub(super) fn wants_recipe(a: &Person, tool: &str) -> bool {
    match tool {
        "Picareta" => wants_pick(a),
        "Lança" | "Arco" => wants_hunt_gear(a),
        _ => false,
    }
}
pub(super) fn wants_garden(a: &Person) -> bool {
    let text = voice(a);
    a.life.identity.goal == 0
        || a.hunger >= 45
        || mentions(&text, &["cultiv", "horta", "plantar", "pomar", "fruta"])
}
fn theme(text: &str, words: &[&str]) -> i32 {
    words.iter().filter(|word| text.contains(*word)).count() as i32
}
fn stuck_on(a: &Person, focus: &str) -> i32 {
    let needle = format!("Decidi {focus}");
    let times = a
        .log
        .iter()
        .take(8)
        .filter(|line| line.contains(&needle))
        .count();
    if times >= 2 {
        let base = if matches!(focus, "pescar" | "ficar") {
            10
        } else {
            4
        };
        base + a.life.identity.points[3] as i32
    } else {
        0
    }
}
pub fn self_view(a: &Person) -> String {
    let practice = a
        .life
        .skills
        .iter()
        .max_by_key(|(_, n)| *n)
        .map(|(field, n)| format!(" Minha prática maior é {field}, com {n} vezes."));
    let memory = a
        .log
        .iter()
        .find(|line| line.contains("Decidi"))
        .map(|line| {
            let bit = line.split("Decidi").nth(1).unwrap_or(line);
            format!(" Da última vez pensei: {}.", bit.trim())
        });
    let prompt = a.prompt.trim();
    let who = if prompt.is_empty() {
        "Penso a partir do que já vivi, dos meus atributos e do vale que conheço.".into()
    } else {
        format!(
            "Penso assim: {}.",
            prompt.chars().take(110).collect::<String>()
        )
    };
    format!(
        "{who}{}{}",
        practice.unwrap_or_default(),
        memory.unwrap_or_default()
    )
}
fn unfinished_work(a: &Person) -> bool {
    a.business.idea.is_some()
        || a.business.wish.is_some()
        || a.business.goal > a.business.sites.len()
}
fn lean_scores(a: &Person, t: usize) -> [(&'static str, i32, String); 9] {
    let id = &a.life.identity;
    let p = id.points;
    let text = voice(a);
    let river = river_known(a);
    let mine = a.goods.get("Minério").copied().unwrap_or(0);
    let food = a.goods.get("Carne").copied().unwrap_or(0)
        + a.goods.get("Peixe").copied().unwrap_or(0)
        + a.bag[0] as u32;
    let ambition = p[5] as i32;
    let courage = p[6] as i32;
    let empathy = p[7] as i32;
    let social = p[8] as i32;
    let aggression = p[9] as i32;
    let curiosity = a.traits[3] as i32;
    let caution = a.traits[4] as i32;
    let mind = 2 + p[3] as i32 / 2;
    let simple = mentions(
        &text,
        &[
            "cabana",
            "ficar",
            "quiet",
            "simples",
            "so pesca",
            "so pesco",
            "apenas pesca",
            "nao constru",
        ],
    );
    let want_build = theme(
        &text,
        &[
            "constru",
            "obra",
            "oficina",
            "forja",
            "loja",
            "comerci",
            "vender",
            "crescer",
            "crescimento",
            "ambic",
            "foco",
            "focado",
            "avanc",
        ],
    );
    let want_explore = theme(&text, &["explor", "conhecer", "viaj", "curios", "mapa"]);
    let want_mine = theme(
        &text,
        &["miner", "minerio", "picareta", "metal", "fornalha"],
    );
    let want_hunt = theme(&text, &["cac", "lanca", "arco"]);
    let want_fish = theme(&text, &["pesca", "pesco", "peixe"]);
    let want_wood = theme(&text, &["madeira", "lenha", "carpint"]);
    let want_meet = theme(
        &text,
        &["colabor", "amig", "familia", "convers", "persuas", "ensin"],
    );
    let mut stay = (5 - ambition) * 3
        + caution * 2
        + if id.value == 0 { 5 } else { 0 }
        + if a.home.is_some() { 4 } else { 0 }
        + if a.life.stress > 40 { 4 } else { 0 }
        + if simple { 10 } else { 0 }
        + theme(&text, &["quiet", "simples", "ficar", "cabana"]) * mind
        - if ambition >= 4 { 8 } else { 0 }
        - want_build * mind
        - if id.goal == 1 && curiosity >= 2 { 4 } else { 0 }
        - stuck_on(a, "ficar");
    stay += salt(a, t, 1);
    let mut fish = if river {
        2 + skill_of(a, "Pesca")
            + if likes_fish(a) { 12 } else { 0 }
            + if a.avoids_hunt() { 5 } else { 0 }
            + if food < 3 { 4 } else { 0 }
            + want_fish * mind
            + if mentions(&text, &["pesca", "pesco", "peixe"]) {
                8
            } else {
                0
            }
            - food.min(12) as i32 * 2
            - if !keep_fishing(a) { 14 } else { 0 }
            - stuck_on(a, "pescar")
            - if ambition >= 4 && !likes_fish(a) {
                3
            } else {
                0
            }
    } else {
        -8
    };
    fish += salt(a, t, 2);
    let mut explore = curiosity * 3
        + courage
        + p[3] as i32
        + if id.goal == 1 { 10 } else { 0 }
        + if id.value == 1 { 6 } else { 0 }
        + want_explore * mind
        + if mentions(&text, &["explor", "conhecer o vale", "viaj"]) {
            8
        } else {
            0
        }
        - stuck_on(a, "explorar")
        - caution * 2
        - a.life.fear as i32 / 5
        - a.life.stress as i32 / 8;
    if a.life.stress > 55 || id.value == 0 && a.energy < 30 {
        explore -= 6;
    }
    explore += salt(a, t, 3);
    let mut mine_score = ambition * 2
        + if id.goal == 2 { 14 } else { 0 }
        + if id.value == 2 { 6 } else { 0 }
        + skill_of(a, "Mineração")
        + if wants_pick(a) { 6 } else { 0 }
        + want_mine * mind
        + if mentions(&text, &["miner"]) { 8 } else { 0 }
        - mine.min(12) as i32 * 2
        - stuck_on(a, "minerar");
    if !a.has("Picareta") && !wants_pick(a) {
        mine_score -= 16;
    }
    mine_score += salt(a, t, 4);
    let mut hunt = aggression * 2
        + courage
        + if id.goal == 3 { 14 } else { 0 }
        + skill_of(a, "Caça")
        + want_hunt * mind
        + if wants_hunt_gear(a) { 5 } else { 0 }
        - stuck_on(a, "caçar")
        - food.min(10) as i32 * 2
        - a.life.fear as i32 / 4
        - empathy;
    if a.avoids_hunt() || (!wants_hunt_gear(a) && id.goal != 3) {
        hunt -= 12;
    }
    hunt += salt(a, t, 5);
    let mut wood = if a.bag[1] < 3 { 3 } else { 0 }
        + want_wood * mind
        + if mentions(&text, &["madeira", "lenha"]) {
            6
        } else {
            0
        }
        - stuck_on(a, "madeira")
        + skill_of(a, "Coleta") / 2
        + if a.traits[5] >= 2 { 3 } else { 0 };
    wood += salt(a, t, 6);
    let mut build = ambition * 3
        + p[4] as i32 * 2
        + if id.value == 2 { 5 } else { 0 }
        + skill_of(a, "Construção")
        + if a.life.specialty == "Construção" {
            6
        } else {
            0
        }
        + want_build * mind
        + if mentions(&text, &["constru", "obra", "loja", "oficina", "ambic"]) {
            10
        } else {
            0
        }
        - stuck_on(a, "construir")
        + if unfinished_work(a) { 8 } else { 0 }
        + if food >= 6 && a.home.is_some() && a.axe {
            6
        } else {
            0
        }
        + if a
            .life
            .milestones
            .iter()
            .any(|(_, _, mark)| mark.contains("Constru") || mark.contains("Ergui"))
        {
            3
        } else {
            0
        }
        - if ambition <= 2 && want_build == 0 && !unfinished_work(a) {
            4
        } else {
            0
        }
        - if simple { 12 } else { 0 };
    if a.home.is_none() {
        build -= 20;
    }
    if river && !a.sails() && mentions(&text, &["atravess", "barco", "ponte", "outro lado"]) {
        build += 8;
    }
    build += salt(a, t, 7);
    let mut meet = social * 2
        + empathy
        + if id.value == 3 { 6 } else { 0 }
        + if !a.life.partners.is_empty() { 3 } else { 0 }
        + want_meet * mind
        + if mentions(&text, &["amig", "familia", "convers"]) {
            6
        } else {
            0
        }
        - stuck_on(a, "encontrar")
        - if social <= 1 { 6 } else { 0 };
    meet += salt(a, t, 8);
    let mut rest = if a.energy < 45 { 12 } else { 0 }
        + if a.life.sleep > 60 { 8 } else { 0 }
        + caution
        + if mentions(&text, &["descans"]) { 6 } else { 0 };
    rest += salt(a, t, 9);
    [
        (
            "ficar",
            stay,
            if simple {
                "quero uma vida simples perto do que já tenho".into()
            } else {
                "quero seguir o meu ritmo, sem obrigação de avançar".into()
            },
        ),
        (
            "pescar",
            fish,
            if likes_fish(a) {
                "gosto do rio e quero pescar".into()
            } else {
                "o rio pode me dar comida sem eu caçar".into()
            },
        ),
        ("explorar", explore, "quero ver o vale do meu jeito".into()),
        (
            "minerar",
            mine_score,
            "a mineração combina com o que eu busco".into(),
        ),
        ("caçar", hunt, "quero caçar porque isso me cabe".into()),
        (
            "madeira",
            wood,
            "quero juntar madeira para o que eu mesmo escolher".into(),
        ),
        (
            "construir",
            build,
            if unfinished_work(a) {
                a.business
                    .idea
                    .as_ref()
                    .map(|idea| format!("ainda quero terminar {}", idea.name))
                    .or_else(|| {
                        a.business
                            .wish
                            .as_ref()
                            .map(|name| format!("ainda quero construir {name}"))
                    })
                    .unwrap_or_else(|| "ainda quero o projeto que escolhi".into())
            } else {
                "quero erguer algo porque isso nasceu de mim".into()
            },
        ),
        ("encontrar", meet, "quero estar com alguém do vale".into()),
        (
            "descansar",
            rest,
            "preciso parar e recuperar o corpo".into(),
        ),
    ]
}
fn chosen(a: &Person, t: usize) -> (&'static str, String) {
    lean_scores(a, t)
        .into_iter()
        .max_by_key(|item| item.1 + learning::adjustment(a, item.0, t))
        .map(|item| (item.0, item.2))
        .unwrap_or(("ficar", "quero seguir o meu ritmo".into()))
}
pub fn decide(a: &mut Person, t: usize) {
    if a.hp <= 0 || t < a.until {
        return;
    }
    let (focus, mut reason) = chosen(a, t);
    if a.focus != focus && learning::adjustment(a, &a.focus, t) < 0 {
        reason = format!("não avancei ao tentar {}, então {reason}", a.focus);
    }
    a.focus = focus.into();
    if focus == "construir"
        && a.business.idea.is_none()
        && a.business.wish.is_none()
        && let Some(name) = catalog::choose(a, t)
    {
        reason = format!("quero erguer {name}. {reason}");
    }
    a.until = t + 70 + a.life.identity.points[3] as usize * 12 + a.traits[4] as usize * 8;
    a.note(t, &format!("Decidi {focus} · {reason}"));
}

pub fn priority(a: &Person, t: usize) -> &str {
    if t < a.until && !a.focus.is_empty() {
        return &a.focus;
    }
    chosen(a, t).0
}
pub fn contact(a: &mut Person, b: &mut Person, t: usize) {
    if a.action == "Fugindo do lobo" || b.action == "Fugindo do lobo" {
        return;
    }
    let traits = a.life.identity.points;
    let willing = traits[7] + traits[8] + u8::from(a.life.identity.value == 3) >= 4;
    if !willing || t < a.life.last_contact + 5 {
        return;
    }
    a.life.last_contact = t;
    if a.skill && !b.skill && b.wait == 0 && b.life.teacher.is_none() {
        b.life.teacher = Some(a.name.clone());
        b.life.lessons += 1;
        b.note(t, &format!("Aprendi com {} a testar amarras.", a.name));
        a.note(t, &format!("Ensinei amarras a {}.", b.name));
    }
    if a.ties.get(&b.name).copied().unwrap_or(0) >= 2 && !a.life.partners.contains(&b.name) {
        a.life.partners.push(b.name.clone());
        a.note(
            t,
            &format!("Fiz parceria com {} depois de uma troca.", b.name),
        );
    }
    if a.life.partners.contains(&b.name)
        && a.bag[0] > 0
        && a.hunger < 30
        && b.hunger > 60
        && b.bag[0] == 0
    {
        a.bag[0] -= 1;
        b.bag[0] = b.bag[0].saturating_add(1);
        a.note(t, &format!("Partilhei fruta com {}.", b.name));
        b.note(t, &format!("Recebi fruta de {}.", a.name))
    }
}
pub fn greet(a: &mut Person, b: &mut Person, t: usize, i: usize, j: usize) {
    if (a.player && !a.manual.is_empty()) || (b.player && !b.manual.is_empty()) {
        return;
    }
    if a.hp <= 0
        || b.hp <= 0
        || a.action.starts_with("Fugindo")
        || b.action.starts_with("Fugindo")
        || a.thirst >= 55
        || b.thirst >= 55
        || a.hunger >= 50
        || b.hunger >= 50
        || practicing(a)
        || practicing(b)
    {
        return;
    }
    if a.hail == b.name && b.hail == a.name && a.focus == "conversa" && t < a.until {
        a.action = format!("Conversando com {}", b.name);
        b.action = format!("Conversando com {}", a.name);
        return;
    }
    let recent = a
        .life
        .last_talk
        .get(&b.name)
        .copied()
        .into_iter()
        .chain(b.life.last_talk.get(&a.name).copied())
        .max()
        .unwrap_or(0);
    if recent > 0 && t < recent + 220 {
        return;
    }
    let open_a = opening(a, b);
    let open_b = answer(b, a);
    let (need_a, need_b) = council(a, b, t);
    let stamp = format!("{:02}:{:02}", t / 60 % 24, t % 60);
    let talk = format!(
        "{stamp}  {}  ·  {open_a}\n{}  ·  {open_b}\n{}  ·  {need_a}\n{}  ·  {need_b}",
        a.name, b.name, a.name, b.name
    );
    a.hear_from(Some(j), talk.clone());
    b.hear_from(Some(i), talk);
    a.note(
        t,
        &format!("Conversei com {}. Eu: {open_a} {need_a}", b.name),
    );
    b.note(
        t,
        &format!("Conversei com {}. Eu: {open_b} {need_b}", a.name),
    );
    a.note(t, &format!("{} disse: {open_b}", b.name));
    b.note(t, &format!("{} disse: {open_a}", a.name));
    share_if_hungry(a, b, t);
    share_if_hungry(b, a, t);
    *a.ties.entry(b.name.clone()).or_insert(1) += 1;
    *b.ties.entry(a.name.clone()).or_insert(1) += 1;
    a.life.last_talk.insert(b.name.clone(), t);
    b.life.last_talk.insert(a.name.clone(), t);
    hold(a, &b.name, t);
    hold(b, &a.name, t);
}
fn practicing(person: &Person) -> bool {
    person.wait > 0
        && (person.action == "Testando amarras"
            || person.action.starts_with("Erguendo")
            || person.action.starts_with("Fabricando"))
}
fn hold(person: &mut Person, other: &str, t: usize) {
    person.hail = other.into();
    person.focus = "conversa".into();
    person.until = t + 16;
    person.wait = 0;
    person.walk = None;
    person.seek.clear();
    person.action = format!("Conversando com {other}");
}
fn opening(a: &Person, b: &Person) -> String {
    let meetings = a.ties.get(&b.name).copied().unwrap_or(0);
    if meetings <= 1 {
        format!("Oi, {}. Sou {}.", b.name, a.name)
    } else if a.life.partners.iter().any(|name| name == &b.name) {
        format!("Oi, {}. Que bom te ver de novo.", b.name)
    } else {
        format!("Oi de novo, {}.", b.name)
    }
}
fn answer(a: &Person, b: &Person) -> String {
    if a.life.identity.points[4] >= 3 || a.traits[4] >= 2 {
        format!("Oi, {}. Ainda estou te observando.", b.name)
    } else if a.hunger > 55 {
        format!("Oi, {}. Estou com fome.", b.name)
    } else if a.thirst > 50 {
        format!("Oi, {}. Preciso beber água.", b.name)
    } else {
        format!("Oi, {}. Pode falar.", b.name)
    }
}
struct Plan {
    task: String,
    goal_a: &'static str,
    goal_b: &'static str,
    build: Option<String>,
}
fn council(a: &mut Person, b: &mut Person, t: usize) -> (String, String) {
    if !a.adult || !b.adult {
        return (remark(a, b), remark(b, a));
    }
    if let (Some(pa), Some(pb)) = (&a.life.pact, &b.life.pact)
        && pa.with == b.name
        && pb.with == a.name
        && t < pa.until
        && t < pb.until
    {
        return (
            format!("Ainda vale o que combinamos: {}.", pa.task),
            "Sim. Eu continuo nisso com você.".into(),
        );
    }
    let plan = propose(a, b);
    let line_a = format!("{}, vamos {}?", b.name, plan.task);
    if accepts(a, b, &plan) && accepts(b, a, &plan) {
        bind(a, &b.name, &plan.task, plan.goal_a, t);
        bind(b, &a.name, &plan.task, plan.goal_b, t);
        if let Some(name) = &plan.build {
            if plan.goal_a == "construir" {
                a.propose_creation(name, &format!("Obra combinada com {}", b.name));
            }
            if plan.goal_b == "construir" {
                b.propose_creation(name, &format!("Obra combinada com {}", a.name));
            }
        }
        a.note(t, &format!("Combinamos com {}: {}.", b.name, plan.task));
        b.note(t, &format!("Combinamos com {}: {}.", a.name, plan.task));
        (
            line_a,
            format!(
                "Topo. Eu fico com {} e você segue o combinado.",
                plan.goal_b
            ),
        )
    } else {
        (
            line_a,
            "Agora não. Prefiro seguir meu próprio plano.".into(),
        )
    }
}
fn propose(a: &Person, b: &Person) -> Plan {
    if a.home.is_none() && b.home.is_none() {
        return Plan {
            task: "juntar madeira e erguer nossos abrigos perto um do outro".into(),
            goal_a: "construir",
            goal_b: "construir",
            build: None,
        };
    }
    if a.home.is_none() {
        return Plan {
            task: format!("erguer o abrigo de {}", a.name),
            goal_a: "construir",
            goal_b: "madeira",
            build: None,
        };
    }
    if b.home.is_none() {
        return Plan {
            task: format!("erguer o abrigo de {}", b.name),
            goal_a: "madeira",
            goal_b: "construir",
            build: None,
        };
    }
    if let Some(name) = work_name(a) {
        return Plan {
            task: format!("construir {name} juntos"),
            goal_a: "construir",
            goal_b: "madeira",
            build: Some(name),
        };
    }
    if let Some(name) = work_name(b) {
        return Plan {
            task: format!("construir {name} juntos"),
            goal_a: "madeira",
            goal_b: "construir",
            build: Some(name),
        };
    }
    if (a.bag[1] < 3 || b.bag[1] < 3) && (!a.axe || !b.axe) {
        return Plan {
            task: "juntar madeira juntos".into(),
            goal_a: "madeira",
            goal_b: "madeira",
            build: None,
        };
    }
    let lean_a = chosen(a, 1).0;
    let lean_b = chosen(b, 1).0;
    if lean_a == "ficar" && lean_b == "ficar" {
        return Plan {
            task: "cada um seguir o próprio ritmo".into(),
            goal_a: "ficar",
            goal_b: "ficar",
            build: None,
        };
    }
    if lean_a == "pescar" || lean_b == "pescar" {
        return Plan {
            task: "pescar juntos e repartir o que sair".into(),
            goal_a: if lean_a == "pescar" { "pescar" } else { lean_a },
            goal_b: if lean_b == "pescar" { "pescar" } else { lean_b },
            build: None,
        };
    }
    if lean_a == "construir" || lean_b == "construir" {
        let builder_a = lean_a == "construir"
            && (lean_b != "construir"
                || a.life.skills.get("Construção").copied().unwrap_or(0)
                    >= b.life.skills.get("Construção").copied().unwrap_or(0));
        let name = catalog::choose(if builder_a { a } else { b }, 1);
        if let Some(name) = name {
            return Plan {
                task: format!("construir {name} juntos"),
                goal_a: if builder_a { "construir" } else { "madeira" },
                goal_b: if !builder_a { "construir" } else { "madeira" },
                build: Some(name),
            };
        }
    }
    if (a.has("Picareta") || b.has("Picareta"))
        && a.goods.get("Minério").copied().unwrap_or(0)
            + b.goods.get("Minério").copied().unwrap_or(0)
            < 3
    {
        return Plan {
            task: "minerar juntos e repartir o minério".into(),
            goal_a: if a.has("Picareta") {
                "minerar"
            } else {
                "madeira"
            },
            goal_b: if b.has("Picareta") {
                "minerar"
            } else {
                "madeira"
            },
            build: None,
        };
    }
    if (a.has("Lança") || b.has("Lança"))
        && !a.avoids_hunt()
        && !b.avoids_hunt()
        && a.goods.get("Carne").copied().unwrap_or(0) + b.goods.get("Carne").copied().unwrap_or(0)
            < 2
    {
        return Plan {
            task: "caçar juntos e dividir a comida".into(),
            goal_a: if a.has("Lança") {
                "caçar"
            } else {
                "explorar"
            },
            goal_b: if b.has("Lança") {
                "caçar"
            } else {
                "explorar"
            },
            build: None,
        };
    }
    Plan {
        task: "explorar o vale juntos e contar o que acharmos".into(),
        goal_a: "explorar",
        goal_b: "explorar",
        build: None,
    }
}
fn work_name(person: &Person) -> Option<String> {
    person
        .business
        .wish
        .clone()
        .or_else(|| person.business.idea.as_ref().map(|idea| idea.name.clone()))
}
fn accepts(person: &Person, other: &Person, plan: &Plan) -> bool {
    if person.life.betrayed.as_ref() == Some(&other.name)
        && person.trust.get(&other.name).copied().unwrap_or(0) < 6
    {
        return false;
    }
    if let Some(pact) = &person.life.pact
        && pact.with != other.name
        && pact.until > 0
        && plan.goal_a != "construir"
        && plan.goal_b != "construir"
    {
        return false;
    }
    let cautious = person.traits[4] >= 2 || person.life.identity.points[4] >= 3;
    let meetings = person.ties.get(&other.name).copied().unwrap_or(0);
    let urgent = person.home.is_none() || other.home.is_none();
    !(cautious && meetings < 2 && !urgent && !person.life.partners.iter().any(|n| n == &other.name))
}
fn bind(person: &mut Person, other: &str, task: &str, goal: &str, t: usize) {
    person.life.pact = Some(life::Pact {
        with: other.into(),
        goal: goal.into(),
        task: task.into(),
        until: t + 360,
        asked: false,
    });
}
fn remark(a: &Person, b: &Person) -> String {
    if a.hunger > 50 && a.bag[0] == 0 && b.bag[0] > 0 {
        format!("{}, você pode me passar uma fruta?", b.name)
    } else if b.hunger > 50 && b.bag[0] == 0 && a.bag[0] > 1 {
        format!("Você parece com fome, {}. Toma uma fruta.", b.name)
    } else if a.life.partners.iter().any(|name| name == &b.name) {
        format!("Podemos seguir juntos, {}.", b.name)
    } else if a.skill && !b.skill {
        format!("Se quiser, {0}, eu te mostro as amarras.", b.name)
    } else if a.home.is_none() {
        format!("Ainda procuro um lugar seguro neste vale, {}.", b.name)
    } else if let Some(name) = a
        .business
        .wish
        .clone()
        .or_else(|| a.business.idea.as_ref().map(|idea| idea.name.clone()))
    {
        format!("Estou na obra {name}. E você, {}?", b.name)
    } else if a.action.contains("Colet") || a.action.contains("Buscando") {
        format!(
            "Estou juntando o que preciso, {}. Depois eu decido pelo meu jeito.",
            b.name
        )
    } else {
        format!("Estou {}. E você?", a.action)
    }
}
fn share_if_hungry(a: &mut Person, b: &mut Person, t: usize) {
    if b.life.intrigue && b.bag[0] <= 4 {
        return;
    }
    if a.hunger > 50 && a.bag[0] == 0 && b.bag[0] > 1 {
        b.bag[0] -= 1;
        a.bag[0] = a.bag[0].saturating_add(1);
        b.note(t, &format!("Partilhei fruta com {}.", a.name));
        a.note(t, &format!("Recebi fruta de {}.", b.name));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rebuilding_trust_after_betrayal() {
        let mut a = Person::default();
        let b = Person {
            name: "Bia".into(),
            ..Default::default()
        };
        a.life.betrayed = Some(b.name.clone());
        let plan = propose(&a, &b);
        assert!(!accepts(&a, &b, &plan));
        a.trust.insert(b.name.clone(), 6);
        assert!(accepts(&a, &b, &plan));
    }

    #[test]
    fn specialty_follows_strongest_skill() {
        let mut a = Person::default();
        for _ in 0..5 {
            a.life.practice("Pescando", true);
        }
        for _ in 0..4 {
            a.life.practice("Extraindo minério", true);
        }
        assert_eq!(a.life.specialty, "Pesca");
        for _ in 0..2 {
            a.life.practice("Extraindo minério", true);
        }
        assert_eq!(a.life.specialty, "Mineração");
    }

    #[test]
    fn local_learning() {
        let mut a = Person {
            skill: true,
            name: "Ana".into(),
            ..Default::default()
        };
        let mut b = Person::default();
        contact(&mut a, &mut b, 10);
        assert_eq!(b.life.teacher.as_deref(), Some("Ana"));
        assert!(!b.skill);
    }
    #[test]
    fn preferences() {
        let mut a = Person::default();
        a.life.identity.goal = 2;
        assert_eq!(priority(&a, 1), "minerar");
        a.life.identity.goal = 3;
        assert_eq!(priority(&a, 1), "caçar");
    }
    #[test]
    fn cabin_fisher_can_choose_a_simple_life() {
        let mut a = Person {
            name: "Lia".into(),
            hp: 100,
            home: Some(10),
            axe: true,
            floor: true,
            energy: 80,
            prompt: "Vivo numa cabana e só pesco.".into(),
            ..Default::default()
        };
        a.life.identity.points[5] = 1;
        a.life.observed.insert(11, 1);
        a.tastes.push("a água do rio".into());
        decide(&mut a, 8);
        assert!(
            matches!(a.focus.as_str(), "pescar" | "ficar" | "descansar"),
            "{}",
            a.focus
        );
        assert!(!a.log.iter().any(|line| line.contains("travessia")));
        assert!(!a.log.iter().any(|line| line.contains("obra nova")));
    }
    #[test]
    fn repeated_choice_gives_way_to_another_life() {
        let mut a = Person {
            name: "Nilo".into(),
            hp: 100,
            home: Some(10),
            axe: true,
            floor: true,
            energy: 90,
            prompt: "Quero explorar o vale.".into(),
            ..Default::default()
        };
        a.life.identity.points[3] = 4;
        a.life.identity.goal = 1;
        a.log
            .push_front("Decidi ficar · quero seguir o meu ritmo".into());
        a.log
            .push_front("Decidi ficar · quero seguir o meu ritmo".into());
        decide(&mut a, 20);
        assert_ne!(a.focus, "ficar");
        assert!(
            a.log.front().is_some_and(|line| line.contains("explorar")),
            "{:?}",
            a.log.front()
        );
    }
    #[test]
    fn stocked_fisher_turns_to_building() {
        let mut a = Person {
            name: "Iara".into(),
            hp: 100,
            home: Some(10),
            axe: true,
            knife: true,
            floor: true,
            energy: 90,
            hunger: 12,
            prompt: "Quero construir uma padaria no bairro.".into(),
            ..Default::default()
        };
        a.life.identity.points[5] = 5;
        a.life.identity.value = 2;
        a.life.observed.insert(11, 1);
        a.goods.insert("Peixe".into(), 8);
        a.life.skills.insert("Pesca".into(), 8);
        decide(&mut a, 8);
        assert_ne!(a.focus, "pescar", "{}", a.focus);
        assert!(!keep_fishing(&a));
    }
    #[test]
    fn ambitious_builder_may_choose_to_build() {
        let mut a = Person {
            name: "Rui".into(),
            hp: 100,
            home: Some(10),
            axe: true,
            floor: true,
            energy: 90,
            prompt: "Tenho ambição e quero construir obras no vale.".into(),
            ..Default::default()
        };
        a.life.identity.points[5] = 5;
        a.life.identity.points[4] = 4;
        a.life.identity.value = 2;
        decide(&mut a, 8);
        assert_eq!(a.focus, "construir");
    }
    #[test]
    fn motive_names_sawmill_when_cutting_wood() {
        let mut a = Person {
            hp: 100,
            hunger: 20,
            skill: true,
            home: Some(10),
            knife: true,
            axe: true,
            floor: true,
            action: "Coletando".into(),
            bag: [2, 3, 4],
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            ..Default::default()
        };
        a.goods.insert("Tábua".into(), 4);
        a.business.sites = vec![1, 2, 3];
        a.business.goal = 4;
        let text = motive(&a);
        assert!(text.contains("Serraria"), "{text}");
        assert!(text.contains("tábuas 4/20"), "{text}");
        assert!(text.contains("toras 3/10"), "{text}");
    }
    #[test]
    fn motive_keeps_survival_over_project() {
        let mut a = Person {
            hp: 100,
            hunger: 60,
            skill: true,
            home: Some(10),
            axe: true,
            action: "Coletando".into(),
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            ..Default::default()
        };
        a.business.sites = vec![1, 2, 3];
        a.business.goal = 4;
        assert_eq!(motive(&a), "Fome");
    }
    #[test]
    fn shop_and_river_do_not_force_a_crossing() {
        let mut a = Person {
            name: "Nilo".into(),
            hp: 100,
            home: Some(10),
            axe: true,
            floor: true,
            energy: 80,
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            prompt: "Prefiro ficar perto da cabana.".into(),
            ..Default::default()
        };
        a.business.sites = vec![10, 20, 30, 40, 50];
        a.business.goal = 5;
        a.life.identity.points[5] = 1;
        a.life.observed.insert(11, 1);
        decide(&mut a, 8);
        assert_ne!(a.focus, "construir");
        assert!(a.until > 8);
        assert!(
            !a.log.iter().any(|line| line.contains("travessia")),
            "{:?}",
            a.log
        );
    }
}
