use super::*;
pub fn observe(a: &mut Person, m: &[u8]) {
    let x = a.pos % 64;
    let y = a.pos / 64;
    let r = 8 + a.life.identity.points[11] as usize;
    for row in y.saturating_sub(r)..=(y + r).min(63) {
        for col in x.saturating_sub(r)..=(x + r).min(63) {
            let p = row * 64 + col;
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
pub fn motive(a: &Person) -> String {
    let s = a.action.as_str();
    match s {
        "Fugindo do lobo" => "Perigo próximo",
        "Bebendo água" | "Indo ao rio" => "Precisa se hidratar",
        "Descansando" | "Voltando ao abrigo" => "Sono ou cansaço",
        "Preparando caça" | "Comendo fruta" => "Fome",
        "Lavando-se" | "Indo se lavar" => "Higiene baixa ou ferimento",
        "Buscando privacidade" => "Necessidade fisiológica",
        "Testando amarras" => "Investiga como fixar os galhos",
        "Plantando sementes" => "Quer ter alimento por perto",
        "Explorando o vale" => "Cartografa o vale célula a célula",
        "Explorando a caverna" | "Entrando na caverna" | "Indo à caverna" | "Saindo da caverna" => {
            "Explora a caverna, os veios e a água subterrânea"
        }
        "Explorando veios da caverna"
        | "Buscando cogumelos"
        | "Indo à água subterrânea"
        | "Bebendo água da caverna" => "Usa os recursos finitos da caverna",
        "Erguendo abrigo" => "Precisa de proteção para descansar",
        "Acendendo fogueira" | "Levando lenha ao abrigo" => {
            "Usa lenha e lascas para aquecer o abrigo"
        }
        "Costurando couro" | "Levando couro ao abrigo" => "Transforma couro e osso em roupa",
        "Fundindo minério" | "Levando minério à bancada" => {
            "Aprende a usar o minério na bancada"
        }
        "Forjando picareta de metal" => "Melhora a ferramenta de mineração",
        s if s.starts_with("Construindo") || s.starts_with("Levando materiais") => {
            "Usa os materiais para evoluir a moradia"
        }
        "Buscando madeira" | "Desdobrando tora" | "Talhando cabos"
            if a.business.goal > a.business.sites.len() =>
        {
            "Junta materiais para o próximo projeto"
        }
        "Rastreando presa" | "Caçando com arco" | "Caçando com lança" => {
            "Busca alimento e materiais"
        }
        _ if a.hp == 0 => "Vida encerrada",
        _ if !a.skill => "Procura materiais para um experimento",
        _ if a.home.is_none() => "Prepara o abrigo",
        _ if !a.axe || a.tools.len() < 3 => "Desenvolve ferramentas",
        _ if a.business.goal > a.business.sites.len() => "Evolui com um projeto de construção",
        _ => "Mantém as reservas e registra o vale",
    }
    .into()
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
}
