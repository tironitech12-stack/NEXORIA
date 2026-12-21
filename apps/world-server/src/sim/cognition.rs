use super::*;
pub fn observe(a: &mut Person, m: &[u8]) {
    let x = a.pos % 64;
    let y = a.pos / 64;
    let r = 8 + a.life.identity.points[11] as usize;
    for row in y.saturating_sub(r)..=(y + r).min(63) {
        for col in x.saturating_sub(r)..=(x + r).min(63) {
            let p = row * 64 + col;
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
        "Fugindo do lobo" => "Perigo próximo".into(),
        "Bebendo água" | "Indo ao rio" => "Precisa se hidratar".into(),
        "Rachando lenha" => "Transforma toras em combustível sem derrubar outra árvore".into(),
        "Indo colher no pomar" => "Vai repor a reserva de frutas".into(),
        "Descansando" | "Voltando ao abrigo" if a.hp < 40 => {
            "Precisa recuperar a saúde no abrigo".into()
        }
        "Descansando" | "Voltando ao abrigo" => "Sono ou cansaço".into(),
        "Preparando caça" | "Comendo fruta" | "Procurando frutos" => "Fome".into(),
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
        _ if !a.skill => "Procura materiais para um experimento".into(),
        _ if a.home.is_none() => "Prepara o abrigo".into(),
        _ if !a.axe || a.tools.len() < 3 => "Desenvolve ferramentas".into(),
        _ if next_plan(a).is_some() => {
            gathering_why(a).unwrap_or_else(|| "Segue o projeto de construção".into())
        }
        _ => "Mantém as reservas e registra o vale".into(),
    }
}
pub fn priority(a: &Person, t: usize) -> &str {
    if t < a.until {
        return &a.focus;
    }
    let id = &a.life.identity;
    let p = id.points;
    let mine = a.goods.get("Minério").copied().unwrap_or(0);
    let food = a.goods.get("Carne").copied().unwrap_or(0);
    let mut scores = [
        (
            "explorar",
            a.traits[3] as i32 * 3
                + if id.goal == 1 { 8 } else { 0 }
                + if id.value == 1 { 5 } else { 0 },
        ),
        (
            "minerar",
            p[5] as i32 * 2 + if id.goal == 2 { 15 } else { 0 } + if id.value == 2 { 5 } else { 0 }
                - mine.min(20) as i32 * 4,
        ),
        (
            "caçar",
            p[9] as i32 * 2 + p[6] as i32 + if id.goal == 3 { 14 } else { 0 }
                - food.min(20) as i32 * 4
                - a.life.fear as i32 / 4,
        ),
    ];
    if a.life.stress > 55 || id.value == 0 && a.energy < 30 {
        scores[0].1 -= 6
    }
    scores.into_iter().max_by_key(|s| s.1).unwrap().0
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
        b.bag[0] += 1;
        a.note(t, &format!("Partilhei fruta com {}.", b.name));
        b.note(t, &format!("Recebi fruta de {}.", a.name))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
