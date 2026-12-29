use super::*;
impl Person {
    pub(super) fn hunt(&mut self, t: usize, m: &[u8], animals: &[usize]) {
        let p = self.pos;
        let made = self.hunting_reach().unwrap_or(1);
        let range = if self.has("Arco") { 5 } else { made };
        let visible: Vec<_> = animals
            .iter()
            .skip(1)
            .copied()
            .filter(|&r| {
                r < crate::sim::AREA && distance(p, r) <= 8 + self.life.identity.points[11] as usize
            })
            .collect();
        let q = if visible.is_empty() {
            None
        } else {
            route(p, m, |q| visible.iter().any(|&r| distance(q, r) <= range))
        };
        match q {
            Some(q) if q == p => {
                self.prey = animals
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(_, r)| **r < crate::sim::AREA && distance(p, **r) <= range)
                    .min_by_key(|(_, r)| distance(p, **r))
                    .map(|(i, _)| i);
                self.start(
                    if range == 5 && self.prey.is_some_and(|i| distance(p, animals[i]) > 1) {
                        "Caçando com arco"
                    } else {
                        "Caçando com lança"
                    },
                    5,
                )
            }
            Some(q) => {
                self.pos = q;
                self.action = "Rastreando presa".into()
            }
            None => self.explore(m, t),
        }
    }
    pub fn order(&mut self, action: &str, project: &str, t: usize) -> Result<(), &'static str> {
        if !self.player || self.hp <= 0 {
            return Err("Personagem indisponível.");
        }
        if project.chars().count() > 80 || (action != "obra" && !project.is_empty()) {
            return Err("Use um nome de obra com até 80 letras.");
        }
        match action {
            "Picareta" | "Lança" | "Arco" | "lenha" | "vender" | "preço" | "assoalho" => (),
            "obra" => {
                if !project.trim().is_empty()
                    && !self.propose_creation(project, "Projeto escolhido pelo jogador")
                {
                    return Err("Obra repetida, já testada, em andamento ou fila cheia.");
                }
                if !project.trim().is_empty()
                    && let Some(queued) = self.awaits(project.trim())
                {
                    let after = if queued.parts.is_empty() {
                        "Faço depois da obra atual."
                    } else {
                        "O vale vai produzir as peças."
                    };
                    self.note(
                        t,
                        &format!(
                            "Projeto {} registrado. {after}",
                            project.trim()
                        ),
                    );
                    return Ok(());
                }
                if self.business.idea.is_none() {
                    return Err("Escreva o nome de uma obra.");
                }
            }
            "plantar" if self.life.garden.is_some() => return Err("O pomar ainda está crescendo."),
            "auto" | "parar" | "explorar" | "madeira" | "frutas" | "pedras" | "fibras"
            | "pescar" | "caçar" | "minerar" | "caverna" | "descansar" | "ficar" | "plantar"
            | "comprar" | "fabricar" | "abrigo" | "beber" | "lavar" | "tábuas" | "cabos"
            | "colher" | "comer" | "ferramentas" | "construir" => (),
            _ => return Err("Ação desconhecida."),
        }
        self.life.explicit_stop = action == "parar";
        self.life.ai_until = 0;
        self.dismantle = None;
        self.walk = None;
        self.hail_who = None;
        self.hail.clear();
        self.seek.clear();
        self.seek_cell = None;
        self.drop_pact();
        self.wait = 0;
        self.duration = 0;
        self.prey = None;
        self.manual = if action == "auto" {
            String::new()
        } else {
            action.into()
        };
        self.focus = match action {
            "obra" | "fabricar" | "abrigo" | "ferramentas" => "construir",
            "auto" => "",
            _ => action,
        }
        .into();
        self.until = if action == "auto" { t } else { t + 180 };
        self.note(t, &format!("Escolhi {action} {project}"));
        Ok(())
    }

    pub(super) fn manual_work(&mut self, t: usize, m: &mut [u8], animals: &[usize]) -> bool {
        if self.manual.is_empty() {
            return false;
        }
        self.until = t + 180;
        if self.axe {
            let recipe = match self.manual.as_str() {
                "minerar" if !self.has("Picareta") => "Picareta",
                "caçar" if !self.has("Lança") && self.hunting_reach().is_none() => "Lança",
                other => other,
            };
            if let Some(&(name, w, f, k)) = RECIPES.iter().find(|item| item.0 == recipe) {
                if self.has(name) {
                    self.manual = "parar".into();
                    self.action = format!("{name} disponível");
                } else if self.stone < k {
                    self.seek(t, m, 4, "Buscando pedras", "Coletando", 8)
                } else if self.bag[2] < f {
                    self.seek(t, m, 5, "Buscando fibras", "Coletando", 6)
                } else if self.bag[1] < w {
                    self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
                } else if w == 0 && self.goods.get("Cabo").copied().unwrap_or(0) == 0 {
                    if self.boards() > 0 {
                        self.start("Talhando cabos", 8)
                    } else if self.bag[1] > 0 {
                        self.start("Desdobrando tora", 12)
                    } else {
                        self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
                    }
                } else {
                    self.start(&format!("Fabricando {name}"), 16)
                }
                return true;
            }
        }
        match self.manual.as_str() {
            "lenha" if self.axe && self.bag[1] > 0 => self.start("Rachando lenha", 8),
            "lenha" if self.axe => self.seek(t, m, 3, "Buscando madeira", "Coletando", 7),
            "assoalho" if self.floor => {
                self.manual = "parar".into();
                self.action = "Assoalho pronto".into()
            }
            "vender" | "preço" if !self.has_shop() => {
                self.action = "Construa uma loja primeiro".into()
            }
            "preço" => {
                self.start("Definindo preço", 8);
                self.manual = "parar".into()
            }
            "vender" => {
                if self.business.price == 0 || self.business.reprice {
                    self.start("Definindo preço", 8)
                } else if self.boards() == 0 && self.bag[1] > 0 && self.axe {
                    self.start("Desdobrando tora", 12)
                } else if self.boards() == 0 {
                    self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
                } else if let Some(shop) = self.shop_pos() {
                    if self.pos == shop {
                        self.action = "Atendendo na loja".into()
                    } else if let Some(q) = route(self.pos, m, |p| p == shop) {
                        self.pos = q;
                        self.action = "Indo à loja".into()
                    } else {
                        self.action = "Loja inacessível".into()
                    }
                }
            }
            "parar" => self.action = "Aguardando sua escolha".into(),
            "explorar" => self.explore(m, t),
            "frutas" => self.seek(t, m, 2, "Procurando frutos", "Coletando", 5),
            "madeira" => self.seek(t, m, 3, "Buscando madeira", "Coletando", 7),
            "fibras" => self.seek(t, m, 5, "Buscando fibras", "Coletando", 6),
            "pedras" if self.stone >= if self.has("Picareta") { 12 } else { 2 } => {
                self.action = "Sem espaço para pedras".into()
            }
            "pedras" => self.seek(t, m, 4, "Buscando pedras", "Coletando", 8),
            "beber" => self.seek(t, m, 1, "Indo ao rio", "Bebendo água", 5),
            "lavar" => self.seek(t, m, 1, "Indo se lavar", "Lavando-se", 8),
            "comer" if self.bag[0] > 0 => self.start("Comendo fruta", 5),
            "comer" if self.goods.get("Peixe").copied().unwrap_or(0) > 0 => {
                self.start("Preparando peixe", 6)
            }
            "comer" if self.goods.get("Carne").copied().unwrap_or(0) > 0 => {
                self.start("Preparando caça", 6)
            }
            "comer" => self.seek(t, m, 2, "Procurando frutos", "Coletando", 5),
            "pescar" => self.fish(t, m),
            "descansar" | "ficar" => self.stay_put(t, m),
            "caverna" => self.follow_cave_hint(t, m),
            "caçar" if self.has("Lança") || self.hunting_reach().is_some() => {
                self.hunt(t, m, animals)
            }
            "minerar" if self.has("Picareta") => {
                self.seek(t, m, 4, "Buscando minério", "Extraindo minério", 10)
            }
            "comprar" => {
                if !self.buy(t, m) {
                    self.action = "Sem oferta disponível".into()
                }
            }
            "colher" => {
                if let Some(q) = self.life.plot.filter(|&q| m.get(q) == Some(&8)) {
                    if self.pos == q {
                        self.start("Coletando", 5)
                    } else if let Some(step) = route(self.pos, m, |p| p == q) {
                        self.pos = step;
                        self.action = "Indo colher no pomar".into()
                    } else {
                        self.action = "Pomar inacessível".into()
                    }
                } else {
                    self.action = "Sem colheita madura".into()
                }
            }
            "plantar" if self.home.is_some() => {
                if self.life.garden.is_some()
                    || self.life.plot.is_some_and(|q| m.get(q) == Some(&8))
                {
                    self.action = "Pomar já plantado".into()
                } else if self.bag[0] == 0 {
                    self.seek(t, m, 2, "Procurando frutos", "Coletando", 5)
                } else if self.home == Some(self.pos) {
                    self.start("Plantando sementes", 15)
                } else if let Some(q) = route(self.pos, m, |q| Some(q) == self.home) {
                    self.pos = q;
                    self.action = "Levando sementes ao abrigo".into()
                } else {
                    self.action = "Abrigo inacessível".into()
                }
            }
            "abrigo" if self.home.is_some() => self.stay_put(t, m),
            "tábuas" if self.axe && self.bag[1] > 0 => self.start("Desdobrando tora", 12),
            "tábuas" if self.axe => self.seek(t, m, 3, "Buscando madeira", "Coletando", 7),
            "cabos" if self.knife && self.goods.get("Tábua").copied().unwrap_or(0) > 0 => {
                self.start("Talhando cabos", 8)
            }
            "obra" if self.axe && self.home.is_some() => {
                if self.business.idea.is_none() {
                    self.manual = "parar".into();
                    self.action = "Obra concluída".into()
                } else if !self.creation_work(t, m) && !self.craft_work(t, m) {
                    self.action = "Faltam materiais ou terreno".into()
                }
            }
            "fabricar" if self.axe => {
                if !self.craft_work(t, m) {
                    self.action = "Sem receita disponível".into();
                }
            }
            "cabos" if self.knife && self.axe => {
                if self.bag[1] > 0 {
                    self.start("Desdobrando tora", 12)
                } else {
                    self.seek(t, m, 3, "Buscando madeira", "Coletando", 7)
                }
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manual_farm_and_control() {
        let mut a = Person {
            player: true,
            adult: true,
            hp: 100,
            energy: 90,
            axe: true,
            home: Some(130),
            pos: 130,
            ..Default::default()
        };
        a.life.hygiene = 90;
        let mut m = vec![0; AREA];
        m[130] = 9;
        a.bag = [1, 4, 4];
        a.goods.insert("Tábua".into(), 4);
        assert!(a.order("obra", "Fazenda", 1).is_ok());
        assert!(a.order("obra", "Loja", 1).is_ok(), "a segunda obra entra na fila");
        for t in 2..90 {
            a.mind(t, &mut m, &mut [4095]);
        }
        assert_eq!(a.business.creations.len(), 1);
        assert!(a.life.garden.is_some());
        assert!(a.manual.is_empty());
        a.order("parar", "", 92).unwrap();
        a.mind(93, &mut m, &mut [4095]);
        assert_eq!(a.manual, "parar");
        a.order("auto", "", 94).unwrap();
        assert!(a.manual.is_empty());
        a.player = false;
        assert!(a.order("madeira", "", 92).is_err());
    }
    #[test]
    fn distinct_residents() {
        let mut w = Land::new(518, false);
        w.ensure_folk();
        let voices: std::collections::BTreeSet<_> = w.people.iter().map(|a| &a.prompt).collect();
        assert_eq!(voices.len(), 8);
        assert_eq!(
            catalog::choose(&w.people[0], 20).as_deref(),
            Some("Fazenda")
        );
    }
}
