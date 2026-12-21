use super::*;
impl Person {
    pub(super) fn progress(&mut self, t: usize, m: &mut [u8], animals: &mut [usize]) {
        let p = self.pos;
        self.wait -= 1;
        if self.wait > 0 {
            return;
        }
        let msg = match self.action.as_str() {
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
                if let Some(q) = adjacent(p).find(|&q| m[q] == 0) {
                    self.bag[0] -= 1;
                    m[q] = 7;
                    self.life.plot = Some(q);
                    self.life.garden = Some(t + 260);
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
            "Caçando com lança" | "Caçando com arco" => {
                let range = if self.action == "Caçando com arco" && self.has("Arco") {
                    5
                } else {
                    1
                };
                if let Some(i) = self.prey.take()
                    && i > 0
                    && i < animals.len()
                    && animals[i] < 4096
                    && distance(p, animals[i]) <= range
                    && self.has("Lança")
                {
                    animals[i] = 4096;
                    for (item, n) in [("Carne", 2), ("Couro", 1), ("Osso", 1)] {
                        *self.goods.entry(item.into()).or_default() += n;
                    }
                    "Caça · +2 carne, +1 couro, +1 osso."
                } else {
                    "A presa escapou."
                }
            }
            "Desdobrando tora" if self.axe && self.bag[1] > 0 => {
                self.bag[1] -= 1;
                *self.goods.entry("Tábua".into()).or_default() += 3;
                *self.goods.entry("Lasca".into()).or_default() += 1;
                "Desdobrei uma tora · −1 tora, +3 tábuas, +1 lasca."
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
            "Acendendo fogueira"
                if !self.fire
                    && self.home == Some(p)
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 2
                    && self.goods.get("Lasca").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Lenha").unwrap() -= 2;
                *self.goods.get_mut("Lasca").unwrap() -= 1;
                self.fire = true;
                "Fogueira acesa · −2 lenha, −1 lasca. O abrigo fica mais quente."
            }
            "Costurando couro"
                if !self.clothes
                    && self.home == Some(p)
                    && self.goods.get("Couro").copied().unwrap_or(0) >= 3
                    && self.goods.get("Osso").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Couro").unwrap() -= 3;
                *self.goods.get_mut("Osso").unwrap() -= 1;
                self.clothes = true;
                "Costurei roupa de couro · −3 couro, −1 osso."
            }
            "Fundindo minério"
                if self.home == Some(p)
                    && self.goods.get("Minério").copied().unwrap_or(0) >= 2
                    && self.goods.get("Lenha").copied().unwrap_or(0) >= 1 =>
            {
                *self.goods.get_mut("Minério").unwrap() -= 2;
                *self.goods.get_mut("Lenha").unwrap() -= 1;
                *self.goods.entry("Metal".into()).or_default() += 1;
                "Fundi minério · −2 minério, −1 lenha, +1 metal."
            }
            "Forjando picareta de metal"
                if self.has("Picareta")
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
                "Abasteci a loja com tábuas."
            }
            "Atendendo na loja" | "Negociando tábuas" => "Negociei na madeireira.",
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
            "Descansando" => {
                self.energy = 100;
                self.life.sleep = 0;
                "Recuperei energia."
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
            "Erguendo abrigo" if self.skill && self.bag[1] >= 2 && self.bag[2] > 0 && m[p] == 0 => {
                self.bag[1] -= 2;
                self.bag[2] -= 1;
                self.home = Some(p);
                m[p] = 6;
                "Abrigo pronto · −2 madeiras, −1 fibra."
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
            "Coletando" if m[p] == 4 && self.stone < 2 => {
                self.stone += 1;
                m[p] = 0;
                "Recolhi uma pedra."
            }
            "Coletando" if m[p] == 8 => {
                self.bag[0] += 3;
                m[p] = 0;
                "Colheita · +3 frutas."
            }
            "Coletando" if m[p] == cave::SHROOM => {
                self.bag[0] = self.bag[0].saturating_add(1);
                m[p] = cave::FLOOR;
                "Colhi um cogumelo da caverna."
            }
            "Coletando" if m[p] == 3 && self.axe && self.bag[1] <= 253 => {
                m[p] = 0;
                self.bag[1] += 2;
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
                self.bag[j] += 1;
                ["Colhi uma fruta.", "Recolhi uma tora.", "Coletei fibras."][j]
            }
            _ if self.action.starts_with("Construindo · ") => {
                let done = self.finish_site(m);
                self.life
                    .practice("Instalando assoalho", done.contains("concluída"));
                self.note(t, &done);
                return;
            }
            _ => "O recurso já não está aqui.",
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
    let mut map = [0; 4096];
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
