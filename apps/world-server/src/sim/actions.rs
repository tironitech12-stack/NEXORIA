use super::*;
impl Person {
    pub(super) fn progress(&mut self, t: usize, m: &mut [u8], animals: &mut [usize]) {
        let p = self.pos;
        self.wait -= 1;
        if self.wait > 0 {
            return;
        }
        if self.player
            && matches!(
                (self.manual.as_str(), self.action.as_str()),
                ("beber", "Bebendo água")
                    | ("lavar", "Lavando-se")
                    | (
                        "comer",
                        "Comendo fruta" | "Preparando caça" | "Preparando peixe"
                    )
                    | ("plantar", "Plantando sementes")
                    | ("colher", "Coletando")
                    | ("descansar", "Descansando")
                    | ("abrigo", "Erguendo abrigo")
            )
        {
            self.manual = "parar".into();
        }
        if self.housing_done() {
            return;
        }
        let msg = match self.action.as_str() {
            "Construindo em blocos" => {
                self.finish_creation(t, m);
                return;
            }
            "Lavando-se" if adjacent(p).any(|q| m[q] == 1) => {
                self.life.hygiene = 100;
                "Lavei-me na margem."
            }
            "Buscando privacidade" => {
                self.life.waste = 0;
                self.life.hygiene = self.life.hygiene.saturating_sub(8);
                "Cuidei das necessidades do corpo."
            }
            "Plantando sementes"
                if self.home == Some(p) && self.bag[0] > 0 && self.life.garden.is_none() =>
            {
                if let Some(q) = adjacent(p)
                    .find(|&q| m[q] == 0 && !projects::tile_taken(m, &self.claims, q))
                    .or_else(|| projects::open_near(m, &self.claims, p))
                {
                    self.bag[0] -= 1;
                    m[q] = 7;
                    self.life.plot = Some(q);
                    let delay =
                        if let Some(n) = self.goods.get_mut("Fertilizante").filter(|n| **n > 0) {
                            *n -= 1;
                            180
                        } else {
                            260
                        };
                    self.life.garden = Some(t + delay);
                    "Plantei uma fruta perto do abrigo."
                } else {
                    "O plantio falhou por falta de espaço."
                }
            }

            "Preparando caça" if self.goods.get("Carne").copied().unwrap_or(0) > 0 => {
                *self.goods.get_mut("Carne").unwrap() -= 1;
                self.hunger = 0;
                self.life.digestion = 35;
                "Comi uma porção de carne."
            }
            "Preparando peixe" if self.goods.get("Peixe").copied().unwrap_or(0) > 0 => {
                *self.goods.get_mut("Peixe").unwrap() -= 1;
                self.hunger = 0;
                self.life.digestion = 35;
                "Comi um peixe."
            }
            "Pescando" if adjacent(p).any(|q| m[q] == 1) => {
                let skill = self.life.skills.get("Pesca").copied().unwrap_or(0);
                let n = 1 + u32::from(skill >= 6) + u32::from(self.life.identity.points[11] >= 4);
                *self.goods.entry("Peixe".into()).or_default() += n;
                if n == 1 {
                    "Pesquei · +1 peixe."
                } else {
                    "Pesquei · peixes na bolsa."
                }
            }
            "Caçando com lança" | "Caçando com arco" => {
                let made = self.hunting_reach();
                let bow = self.has("Arco") || made == Some(5);
                let range = if self.action == "Caçando com arco" && bow {
                    5
                } else {
                    1
                };
                if let Some(i) = self.prey.take()
                    && i > 0
                    && i < animals.len()
                    && animals[i] < crate::sim::AREA
                    && distance(p, animals[i]) <= range
                    && (self.has("Lança") || made.is_some())
                {
                    animals[i] = crate::sim::AREA;
                    // Grandão: o que o yeti dá vale por três caças.
                    let size = if crate::sim::cave::is_yeti(i) { 3 } else { 1 };
                    for (item, n) in [
                        ("Carne", 2),
                        ("Couro", 1),
                        ("Osso", 1),
                        ("Sebo", 1),
                        ("Chifre", 1),
                    ] {
                        *self.goods.entry(item.into()).or_default() += n * size;
                    }
                    if size > 1 {
                        "Abati um yeti · +6 carne, +3 couro, +3 osso."
                    } else {
                        "Caça · +2 carne, +1 couro, +1 osso."
                    }
                } else {
                    "A presa escapou."
                }
            }
            "Desdobrando tora" if self.axe && self.bag[1] > 0 => {
                self.bag[1] -= 1;
                let yield_count = if self
                    .business
                    .creations
                    .iter()
                    .any(|c| c.design.name.eq_ignore_ascii_case("Serraria"))
                {
                    4
                } else {
                    3
                };
                *self.goods.entry("Tábua".into()).or_default() += yield_count;
                *self.goods.entry("Lasca".into()).or_default() += 1;
                if yield_count == 4 {
                    "Serraria · −1 tora, +4 tábuas, +1 lasca."
                } else {
                    "Desdobrei uma tora · −1 tora, +3 tábuas, +1 lasca."
                }
            }
            "Talhando cabos" if self.knife && self.goods.get("Tábua").copied().unwrap_or(0) > 0 => {
                *self.goods.get_mut("Tábua").unwrap() -= 1;
                *self.goods.entry("Cabo".into()).or_default() += 2;
                "Talhei cabos · −1 tábua, +2 cabos."
            }
            "Instalando assoalho"
                if !self.floor
                    && self.home == Some(p)
                    && m[p] == 6
                    && self.goods.get("Tábua").copied().unwrap_or(0) >= 2 =>
            {
                *self.goods.get_mut("Tábua").unwrap() -= 2;
                self.floor = true;
                "Abrigo com assoalho · −2 tábuas."
            }
            "Extraindo minério" if self.has("Picareta") && (m[p] == 4 || m[p] == cave::ORE) => {
                let cave_vein = m[p] == cave::ORE;
                m[p] = if cave_vein { cave::FLOOR } else { 0 };
                *self.goods.entry("Minério".into()).or_default() += if cave_vein { 2 } else { 1 };
                if cave_vein {
                    "Extraí um veio finito da caverna · +2 minério."
                } else {
                    "Extraí minério da rocha."
                }
            }
            "Montando fogueira" if !self.hearth && self.home == Some(p) && self.stone >= 3 => {
                self.stone -= 3;
                self.hearth = true;
                "Montei a fogueira com 3 pedras. Falta acender."
            }
            "Montando lareira"
                if !self.hearth
                    && self.home == Some(p)
                    && self.stone >= 4
                    && self.goods.get("Tábua").copied().unwrap_or(0) >= 2 =>
            {
                self.stone -= 4;
                *self.goods.get_mut("Tábua").unwrap() -= 2;
                self.hearth = true;
                "Montei a lareira da casa · −4 pedras, −2 tábuas."
            }
            "Acendendo fogueira" | "Acendendo lareira"
                if self.hearth
                    && !self.fire
                    && self.home == Some(p)
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 2
                    && self.goods.get("Lasca").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Lenha").unwrap() -= 2;
                *self.goods.get_mut("Lasca").unwrap() -= 1;
                self.light_hearth();
                if self.action == "Acendendo lareira" {
                    "Lareira acesa · −2 lenha, −1 lasca. A casa fica mais quente enquanto houver lenha."
                } else {
                    "Fogueira acesa · −2 lenha, −1 lasca. O abrigo fica mais quente enquanto houver lenha."
                }
            }
            "Alimentando fogueira" | "Alimentando lareira"
                if self.hearth
                    && self.fire
                    && self.home == Some(p)
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Lenha").unwrap() -= 1;
                self.feed_hearth();
                if self.action == "Alimentando lareira" {
                    "Coloquei lenha na lareira · −1 lenha."
                } else {
                    "Coloquei lenha na fogueira · −1 lenha."
                }
            }
            "Fazendo agulha de osso"
                if !self.needle
                    && self.goods.get("Osso").copied().unwrap_or(0) >= 1
                    && self.bag[2] >= 1 =>
            {
                *self.goods.get_mut("Osso").unwrap() -= 1;
                self.bag[2] -= 1;
                self.needle = true;
                "Fiz uma agulha de osso · −1 osso, −1 fibra."
            }
            "Costurando couro"
                if !self.clothes
                    && self.needle
                    && self.home == Some(p)
                    && self.goods.get("Couro").copied().unwrap_or(0) >= 3 =>
            {
                *self.goods.get_mut("Couro").unwrap() -= 3;
                self.clothes = true;
                "Costurei roupa de couro com a agulha · −3 couro."
            }
            "Construindo · Fornalha"
                if self.furnace.is_none()
                    && self.stone >= 6
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 2 =>
            {
                if projects::fits(m, &self.claims, p, projects::FURNACE, Some(p)) {
                    self.stone -= 6;
                    *self.goods.get_mut("Lenha").unwrap() -= 2;
                    self.furnace = Some(p);
                    "Fornalha pronta · −6 pedras, −2 lenha. Agora posso fundir minério."
                } else {
                    "A obra foi adiada · o lugar da fornalha já está ocupado."
                }
            }
            "Acendendo fornalha"
                if self.furnace == Some(p)
                    && self.furnace_fuel == 0
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 2 =>
            {
                *self.goods.get_mut("Lenha").unwrap() -= 2;
                self.furnace_fuel = projects::FURNACE_LIGHT;
                "Fornalha acesa · −2 lenha. O fogo dura enquanto houver combustível."
            }
            "Alimentando fornalha"
                if self.furnace == Some(p)
                    && self.furnace_fuel > 0
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Lenha").unwrap() -= 1;
                self.furnace_fuel = self
                    .furnace_fuel
                    .saturating_add(projects::FURNACE_FEED)
                    .min(projects::FURNACE_CAP);
                "Coloquei lenha na fornalha · −1 lenha."
            }
            "Fundindo minério"
                if self.furnace == Some(p)
                    && self.furnace_fuel > 0
                    && self.goods.get("Minério").copied().unwrap_or(0) >= 2
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Minério").unwrap() -= 2;
                *self.goods.get_mut("Lenha").unwrap() -= 1;
                *self.goods.entry("Metal".into()).or_default() += 1;
                "Fundi minério na fornalha · −2 minério, −1 lenha, +1 metal."
            }
            "Forjando martelo"
                if !self.has("Martelo")
                    && self.goods.get("Metal").copied().unwrap_or(0) >= 1
                    && self.goods.get("Cabo").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Metal").unwrap() -= 1;
                *self.goods.get_mut("Cabo").unwrap() -= 1;
                self.tools.push("Martelo".into());
                "Forjei um martelo · −1 metal, −1 cabo."
            }
            "Cunhando moedas"
                if self.has("Martelo")
                    && self.furnace == Some(p)
                    && self.furnace_fuel > 0
                    && economy::spare_metal(self) >= 1 =>
            {
                *self.goods.get_mut("Metal").unwrap() -= 1;
                self.coins += economy::COINS_PER_METAL;
                self.minted += economy::COINS_PER_METAL;
                "Cunhei moedas na fornalha · −1 metal, +4 moedas."
            }
            "Forjando picareta de metal"
                if self.has("Picareta")
                    && self.has("Martelo")
                    && self.furnace == Some(p)
                    && self.furnace_fuel > 0
                    && !self.has("Picareta de metal")
                    && self.goods.get("Metal").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Metal").unwrap() -= 1;
                self.tools.push("Picareta de metal".into());
                "Forjei uma picareta de metal · −1 metal. A extração ficou mais rápida."
            }
            "Abastecendo loja" if self.boards() >= 4 => {
                *self.goods.get_mut("Tábua").unwrap() -= 4;
                self.business.offers = 3;
                self.business.reprice = true;
                "Abasteci a loja com tábuas."
            }
            "Definindo preço" if self.has_shop() => {
                let (price, why) = economy::quote_board(self);
                self.business.price = price;
                self.business.price_why = why.clone();
                self.business.reprice = false;
                self.life.practice("Definindo preço", true);
                self.note(
                    t,
                    &format!("Pensei no preço · 1 tábua por {price} moedas. {why}"),
                );
                return;
            }
            "Atendendo na loja" | "Negociando tábuas" => return,
            action if action.starts_with("Fabricando ") => {
                let name = action.trim_start_matches("Fabricando ");
                if let Some(&(tool, w, f, k)) = RECIPES.iter().find(|r| r.0 == name)
                    && !self.has(tool)
                    && self.axe
                    && self.bag[1] >= w
                    && self.bag[2] >= f
                    && self.stone >= k
                    && (w != 0 || self.goods.get("Cabo").copied().unwrap_or(0) > 0)
                {
                    if w == 0 {
                        *self.goods.get_mut("Cabo").unwrap() -= 1;
                    }
                    self.bag[1] -= w;
                    self.bag[2] -= f;
                    self.stone -= k;
                    self.tools.push(tool.into());
                    self.life.practice(&self.action, true);
                    self.note(
                        t,
                        &format!(
                            "Aprendi a fazer {tool} · −{}, −{f} fibra, −{k} pedra.",
                            if w == 0 {
                                "1 cabo".to_string()
                            } else {
                                format!("{w} toras")
                            }
                        ),
                    );
                    return;
                } else {
                    "Materiais insuficientes."
                }
            }

            "Bebendo água" | "Bebendo água da caverna" => {
                self.thirst = 0;
                if self.action == "Bebendo água da caverna" {
                    "Bebi da água subterrânea."
                } else {
                    "Bebi no rio."
                }
            }
            "Comendo fruta" if self.bag[0] > 0 => {
                self.bag[0] -= 1;
                self.hunger = 0;
                self.life.digestion = 35;
                "Comi uma fruta."
            }
            "Rachando lenha" if self.axe && self.bag[1] > 0 => {
                self.bag[1] -= 1;
                *self.goods.entry("Lenha".into()).or_default() += 4;
                "Rachei uma tora com o machado · −1 tora, +4 lenhas."
            }
            "Descansando" => {
                self.energy = 100;
                self.life.sleep = 0;
                if self.hp > 0
                    && self.hp < 100
                    && !self.sick
                    && self.home == Some(p)
                    && self.hunger < 50
                    && self.thirst < 55
                    && self.life.hygiene >= 25
                    && self.life.wound == 0
                {
                    self.hp = (self.hp
                        + if self.fire { 12 } else { 8 }
                        + (self.lodge.level as i32 - 2).max(0))
                    .min(100);
                    "Descansei no abrigo e recuperei saúde e energia."
                } else {
                    "Recuperei energia."
                }
            }
            "Testando amarras" if self.bag[1] > 0 && self.bag[2] > 0 => {
                self.bag[1] -= 1;
                self.bag[2] -= 1;
                self.tries += 1;
                self.skill = self.tries > 1
                    || self.profile == 0
                    || self.life.teacher.is_some()
                    || self.life.identity.points[4] >= 4;
                if self.skill {
                    "Amarras descobertas · −1 madeira, −1 fibra."
                } else {
                    "A amarra soltou · −1 madeira, −1 fibra."
                }
            }
            "Desmontando cabana"
                if self.skill
                    && self.dismantle == Some(p)
                    && self.home != Some(p)
                    && m[p] == 6
                    && self.bag[1] <= 253
                    && self.bag[2] <= 254 =>
            {
                m[p] = 0;
                self.bag[1] = self.bag[1].saturating_add(2);
                self.bag[2] = self.bag[2].saturating_add(1);
                self.dismantle = None;
                "Desmontei a cabana antiga · +2 toras, +1 fibra."
            }
            "Erguendo abrigo" if self.skill && self.bag[1] >= 2 && self.bag[2] > 0 && m[p] == 0 => {
                if projects::fits(m, &self.claims, p, 6, Some(p)) {
                    self.bag[1] -= 2;
                    self.bag[2] -= 1;
                    self.home = Some(p);
                    m[p] = 6;
                    "Abrigo pronto · −2 madeiras, −1 fibra."
                } else {
                    "O abrigo foi adiado · este lugar já tem construção."
                }
            }
            "Lascando pedras" if !self.knife && self.stone >= 2 => {
                self.stone -= 2;
                self.knife = true;
                "Descobri a faca de pedra · −2 pedras. Agora corto fibras mais rápido."
            }
            "Encaixando lâmina"
                if self.skill
                    && self.knife
                    && !self.axe
                    && self.stone >= 1
                    && self.bag[1] >= 1
                    && self.bag[2] >= 1 =>
            {
                self.stone -= 1;
                self.bag[1] -= 1;
                self.bag[2] -= 1;
                self.axe = true;
                "Descobri o machado · −1 pedra, −1 madeira, −1 fibra. Corte mais rápido."
            }
            "Coletando" if m[p] == 4 && self.stone < if self.has("Picareta") { 12 } else { 2 } => {
                m[p] = 0;
                if self.has("Picareta") {
                    self.stone = (self.stone + 3).min(12);
                    "Quebrei a rocha com a picareta e guardei as pedras."
                } else {
                    self.stone += 1;
                    "Recolhi uma pedra."
                }
            }
            "Coletando" if m[p] == 8 => {
                self.citizen.harvests += 1;
                self.bag[0] = self.bag[0].saturating_add(3);
                if self.life.plot == Some(p) {
                    m[p] = 7;
                    self.life.garden = Some(t + 1440);
                } else {
                    m[p] = 0;
                }
                "Colheita · +3 frutas."
            }
            "Coletando" if m[p] == cave::SHROOM => {
                self.bag[0] = self.bag[0].saturating_add(1);
                m[p] = cave::FLOOR;
                "Colhi um cogumelo da caverna."
            }
            "Coletando" if m[p] == 3 && self.axe && self.bag[1] <= 253 => {
                m[p] = 0;
                self.bag[1] = self.bag[1].saturating_add(2);
                *self.goods.entry("Lenha".into()).or_default() += 1;
                "Derrubei uma árvore · +2 toras e +1 lenha."
            }
            "Coletando" if matches!(m[p], 2 | 3 | 5) => {
                let j = match m[p] {
                    2 => 0,
                    3 => 1,
                    _ => 2,
                };
                m[p] = 0;
                self.bag[j] = self.bag[j].saturating_add(1);
                ["Colhi uma fruta.", "Recolhi uma tora.", "Coletei fibras."][j]
            }
            _ if self.action.starts_with("Construindo · ") && self.business.idea.is_some() => {
                self.finish_creation(t, m);
                return;
            }
            _ if self.action.starts_with("Construindo · ") => {
                let done = self.finish_site(m);
                self.life
                    .practice("Instalando assoalho", done.contains("concluída"));
                self.note(t, &done);
                return;
            }
            _ => {
                if self
                    .log
                    .front()
                    .is_some_and(|line| line.contains("já não está aqui"))
                {
                    self.action = "Olhando em volta".into();
                    return;
                }
                "O recurso já não está aqui."
            }
        };
        self.life.practice(
            &self.action,
            !["escapou", "soltou", "falhou", "já não", "adiada"]
                .iter()
                .any(|k| msg.contains(k)),
        );
        self.note(t, msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserves_and_recovery() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        let a = &mut w.people[0];
        let p = a.pos;
        a.home = Some(p);
        a.hp = 18;
        a.hunger = 10;
        a.thirst = 10;
        a.life.hygiene = 80;
        a.axe = true;
        a.bag = [0, 5, 0];
        for (work, t) in [("Rachando lenha", 1), ("Descansando", 2)] {
            a.start(work, 1);
            a.progress(t, &mut w.tiles, &mut w.animals);
        }
        assert_eq!((a.bag[1], a.goods["Lenha"], a.hp), (4, 4, 26));
        a.tools.push("Picareta".into());
        w.tiles[p] = 4;
        a.start("Coletando", 1);
        a.progress(3, &mut w.tiles, &mut w.animals);
        assert_eq!(a.stone, 3);
    }
    #[test]
    fn crop_cycle() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        let a = &mut w.people[0];
        let p = a.pos;
        a.home = Some(p);
        a.bag[0] = 1;
        w.tiles[p] = 6;
        w.tiles[p + 1] = 0;
        a.start("Plantando sementes", 2);
        a.progress(1, &mut w.tiles, &mut w.animals);
        assert_eq!(a.bag[0], 1);
        a.progress(2, &mut w.tiles, &mut w.animals);
        assert_eq!(a.bag[0], 0);
        let plot = a.life.plot.unwrap();
        assert_eq!(w.tiles[plot], 7);
        w.tick = 260;
        w.step();
        assert_eq!(w.tiles[plot], 7);
        w.step();
        assert_eq!(w.tiles[plot], 8);
        assert!(w.people[0].life.cultivated);
        let a = &mut w.people[0];
        a.pos = plot;
        a.start("Coletando", 1);
        a.progress(263, &mut w.tiles, &mut w.animals);
        assert_eq!((a.bag[0], w.tiles[plot], a.life.garden), (3, 7, Some(1703)));
        w.tick = 1702;
        w.step();
        assert_eq!(w.tiles[plot], 8);
    }
    #[test]
    fn advanced_work_needs_artifacts() {
        let mut a = Person {
            pos: 128,
            home: Some(128),
            hearth: true,
            stone: 6,
            ..Default::default()
        };
        a.goods.insert("Lenha".into(), 3);
        a.goods.insert("Lasca".into(), 1);
        a.goods.insert("Minério".into(), 2);
        a.goods.insert("Couro".into(), 3);
        a.goods.insert("Osso".into(), 1);
        a.bag[2] = 1;
        let mut m = [0; crate::sim::AREA];
        let mut animals = [800];
        a.start("Fundindo minério", 1);
        a.progress(1, &mut m, &mut animals);
        assert_eq!(a.goods["Minério"], 2);
        assert!(!a.goods.contains_key("Metal"));
        a.furnace = Some(128);
        a.start("Fundindo minério", 1);
        a.progress(2, &mut m, &mut animals);
        assert!(!a.goods.contains_key("Metal"));
        a.start("Acendendo fornalha", 1);
        a.progress(2, &mut m, &mut animals);
        assert!(a.furnace_fuel > 0);
        a.start("Fundindo minério", 1);
        a.progress(2, &mut m, &mut animals);
        assert_eq!(a.goods["Metal"], 1);
        a.start("Costurando couro", 1);
        a.progress(3, &mut m, &mut animals);
        assert!(!a.clothes);
        a.start("Fazendo agulha de osso", 1);
        a.progress(4, &mut m, &mut animals);
        assert!(a.needle);
        a.start("Costurando couro", 1);
        a.progress(5, &mut m, &mut animals);
        assert!(a.clothes);
        a.fire = false;
        a.hearth = false;
        a.stone = 3;
        a.goods.insert("Lenha".into(), 3);
        a.goods.insert("Lasca".into(), 1);
        a.start("Acendendo fogueira", 1);
        a.progress(6, &mut m, &mut animals);
        assert!(!a.fire);
        a.start("Montando fogueira", 1);
        a.progress(7, &mut m, &mut animals);
        assert!(a.hearth);
        a.start("Acendendo fogueira", 1);
        a.progress(8, &mut m, &mut animals);
        assert!(a.fire);
        assert!(a.fire_fuel > 0);
        a.goods.insert("Lenha".into(), 1);
        a.fire_fuel = 20;
        a.start("Alimentando fogueira", 1);
        a.progress(9, &mut m, &mut animals);
        assert!(a.fire_fuel > 20);
        for t in 10..10 + a.fire_fuel as usize {
            a.burn_fuel(t);
        }
        assert!(!a.fire);
        assert_eq!(a.fire_fuel, 0);
        a.furnace_fuel = 3;
        a.burn_fuel(500);
        a.burn_fuel(501);
        a.burn_fuel(502);
        assert_eq!(a.furnace_fuel, 0);
    }
    #[test]
    fn minting_turns_metal_into_coins() {
        let mut a = Person {
            pos: 128,
            coins: 0,
            purse: true,
            purse_settled: true,
            ..Default::default()
        };
        a.tools.push("Martelo".into());
        a.goods.insert("Metal".into(), 1);
        a.furnace = Some(128);
        a.furnace_fuel = 20;
        let mut m = [0; crate::sim::AREA];
        let mut animals = [800];
        a.start("Cunhando moedas", 1);
        a.progress(1, &mut m, &mut animals);
        assert_eq!(a.goods["Metal"], 0);
        assert_eq!(a.coins, 4);
        assert_eq!(a.minted, 4);
    }
    #[test]
    fn practice_reduces_time() {
        let mut a = Person::default();
        a.start("Coletando", 5);
        let base = a.wait;
        for _ in 0..8 {
            a.life.practice("Coletando", true)
        }
        a.start("Coletando", 5);
        assert!(a.wait < base)
    }
}

#[test]
fn wood_chain() {
    let mut a = Person {
        axe: true,
        knife: true,
        pos: 12,
        ..Default::default()
    };
    let mut map = [0; crate::sim::AREA];
    map[12] = 3;
    for action in ["Coletando", "Desdobrando tora", "Talhando cabos"] {
        a.start(action, 1);
        a.progress(1, &mut map, &mut []);
    }
    assert_eq!(a.bag[1], 1);
    assert_eq!(a.goods["Tábua"], 2);
    assert_eq!(a.goods["Cabo"], 2);
    assert_eq!(a.goods["Lasca"], 1);
    assert_eq!(a.goods["Lenha"], 1);
    assert_eq!(map[12], 0);
    a.home = Some(12);
    map[12] = 6;
    a.start("Instalando assoalho", 1);
    a.progress(2, &mut map, &mut []);
    assert!(a.floor);
    assert_eq!(a.goods["Tábua"], 0);
    a.start("Talhando cabos", 1);
    a.progress(3, &mut map, &mut []);
    assert_eq!(a.goods["Cabo"], 2);
}
