use super::catalog::{self, Work};
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Design {
    pub name: String,
    pub description: String,
    pub shape: String,
    #[serde(default)]
    pub boards: u32,
    #[serde(default)]
    pub logs: u8,
    #[serde(default)]
    pub fiber: u8,
    #[serde(default)]
    pub stone: u8,
    #[serde(default)]
    pub handles: u32,
    #[serde(default)]
    pub metal: u32,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub effect: String,
    #[serde(default)]
    pub time: u8,
    /// Peças e insumos produzidos pelo vale ou por quem os descobriu.
    #[serde(default)]
    pub parts: matter::Parts,
    #[serde(default)]
    pub held: matter::Parts,
    /// Do que são feitas as peças principais, para mostrar a quem pediu.
    #[serde(default)]
    pub bill: String,
    /// Peças que ninguém no vale sabe obter ainda.
    #[serde(default)]
    pub unknown: Vec<String>,
    #[serde(default)]
    pub since: usize,
    /// Planta por peças; vazia nas obras de modelo pronto.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pieces: Vec<building::Piece>,
    #[serde(default)]
    pub material: String,
    /// Casas da planta já assentadas.
    #[serde(default)]
    pub built: u32,
    #[serde(default)]
    pub origin: Option<usize>,
    /// Em volta de onde a obra por peças deve nascer.
    #[serde(default)]
    pub anchor: Option<usize>,
    /// Casas derrubadas, relativas à origem.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<(u16, u16)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Creation {
    pub pos: usize,
    builder: String,
    pub design: Design,
    tick: usize,
    logs: u8,
    #[serde(default)]
    pub effect: Option<String>,
}

impl Creation {
    pub(super) fn new(pos: usize, builder: String, design: Design, tick: usize, effect: Option<String>) -> Self {
        Self { pos, builder, design, tick, logs: 0, effect }
    }
}

impl Design {
    fn from_work(name: &str, detail: &str, work: Work) -> Self {
        Self {
            name: name.into(),
            description: detail.into(),
            shape: work.shape.into(),
            boards: work.boards,
            logs: work.logs.max(1),
            fiber: work.fiber,
            stone: work.stone,
            handles: work.handles,
            metal: work.metal,
            place: work.place.into(),
            effect: work.effect.into(),
            time: work.time.max(8),
            parts: Default::default(),
            held: Default::default(),
            bill: String::new(),
            unknown: vec![],
            since: 0,
            pieces: vec![],
            material: String::new(),
            built: 0,
            origin: None,
            anchor: None,
            holes: vec![],
        }
    }
    /// Por que vai falhar, se a física não permite. Só se descobre testando.
    pub(super) fn law(&self) -> &'static str {
        let known = !catalog::infer(&self.name, "").effect.is_empty();
        let law = matter::judge(&self.name, &self.description, known).law;
        if law.is_empty() && self.unknown.iter().any(|k| matter::impossible(k)) {
            return "Falta uma peça que não existe no mundo real, e sem ela nada funciona.";
        }
        law
    }
    pub(super) fn supplied(&self) -> bool {
        self.parts
            .iter()
            .all(|(k, n)| self.held.get(k).copied().unwrap_or(0) >= *n)
    }
    /// Aplica o custo real. Os materiais da IA só somam em invenções fora do catálogo.
    fn realize(&mut self, catalogued: bool, asked: matter::Parts) {
        let real = matter::judge(&self.name, &self.description, catalogued);
        if !real.law.is_empty() {
            self.effect.clear();
            return;
        }
        let machine = !real.parts.is_empty();
        self.parts = real.parts;
        if machine {
            (self.boards, self.logs, self.fiber, self.stone) = (0, 0, 0, 0);
            (self.handles, self.metal) = (0, 0);
            self.effect = real.effect.into();
            self.shape = real.shape.into();
            self.place = real.place.into();
            self.time = self.time.max(48);
        }
        if !catalogued {
            for (k, n) in asked {
                let small = n.min(20) as u8;
                match k.as_str() {
                    "Tábua" => self.boards = self.boards.max(n),
                    "Cabo" => self.handles = self.handles.max(n),
                    "Metal" => self.metal = self.metal.max(n),
                    "Tora" => self.logs = self.logs.max(small),
                    "Fibra" => self.fiber = self.fiber.max(small),
                    "Pedra" => self.stone = self.stone.max(small),
                    _ => {
                        let v = self.parts.entry(k).or_default();
                        *v = (*v).max(n);
                    }
                }
            }
        }
        self.bill = self
            .parts
            .keys()
            .filter_map(|k| civilization::made_of(k))
            .collect::<Vec<_>>()
            .join("\n");
        self.unknown = self
            .parts
            .keys()
            .filter(|k| !matter::village_makes(k))
            .cloned()
            .collect();
        // A bolsa leva no máximo 12 pedras.
        self.stone = self.stone.min(STONES);
        self.improvise();
    }
    /// Peça que ninguém sabe fazer não segura a ideia: quem constrói improvisa, pagando
    /// em metal, pedra e tempo. A peça que desafia a física não se improvisa: o protótipo
    /// é montado sem ela e falha.
    pub(super) fn improvise(&mut self) {
        for k in self.unknown.clone() {
            let Some(n) = self.parts.remove(&k) else {
                continue;
            };
            if matter::impossible(&k) {
                continue;
            }
            let n = n.min(4);
            self.metal = (self.metal + n).min(12);
            self.stone = (u32::from(self.stone) + n).min(12) as u8;
            self.time = self.time.saturating_add(12 * n as u8);
        }
    }
}

/// Ideias já refutadas que uma pessoa lembra.
const REFUTED: usize = 40;
/// Pedras que cabem na bolsa de quem tem picareta.
pub(super) const STONES: u8 = 12;
/// Teto contra abuso, não contra a criatividade: projetos à espera ao mesmo tempo, por pessoa.
pub(super) const WAITING: usize = 500;

impl Person {
    pub fn propose_creation(&mut self, name: &str, description: &str) -> bool {
        self.propose_made(name, description, &serde_json::Value::Null)
    }
    /// Toda ideia de coisa real é aceita. O que muda é o que a realidade cobra por ela.
    pub fn propose_made(
        &mut self,
        name: &str,
        description: &str,
        materials: &serde_json::Value,
    ) -> bool {
        self.propose_built(name, description, materials, &serde_json::Value::Null)
    }
    pub fn propose_built(
        &mut self,
        name: &str,
        description: &str,
        materials: &serde_json::Value,
        pieces: &serde_json::Value,
    ) -> bool {
        let clean = |s: &str, n| {
            s.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(n)
                .collect::<String>()
        };
        let name = clean(name, 80);
        let key = conversation::fold(&name);
        if !name.chars().any(char::is_alphabetic)
            || self.business.waiting.len() >= WAITING
            || self.refuted(&name)
            || self.awaits(&name).is_some()
            || self
                .business
                .idea
                .as_ref()
                .is_some_and(|d| conversation::fold(&d.name) == key)
        {
            return false;
        }
        let work = catalog::infer(&name, description);
        let mut design = Design::from_work(&name, &clean(description, 400), work);
        design.realize(!work.effect.is_empty(), matter::proposed(materials));
        // Peças: as que a IA desenhou ou as que as medidas do pedido formam.
        // Máquina e travessia custam o que a física pede: planta não substitui peça.
        if design.law().is_empty()
            && design.parts.is_empty()
            && design.effect != "travessia"
            && design.place != "rio"
        {
            design.pieces = building::drawn(pieces);
            if design.pieces.is_empty() {
                design.pieces = building::plan(&name);
            }
        }
        if !design.pieces.is_empty() {
            // Planta menor que o modelo pronto não dá o efeito dele.
            let model = design.boards
                + design.handles
                + design.metal
                + u32::from(design.logs)
                + u32::from(design.stone);
            if building::spent(&design.pieces, building::cells(&design.pieces)) < model {
                design.effect.clear();
            }
            design.anchor = Some(self.pos);
            design.material = building::material(&format!("{name} {description}")).into();
            design.unknown.clear();
            design.bill.clear();
        }
        super::arms::charge(&mut design);
        design.since = self.business.waiting.last().map_or(0, |d| d.since + 1);
        if design.parts.is_empty() && self.business.idea.is_none() {
            self.business.wish = Some(name);
            self.business.idea = Some(design);
        } else {
            // Com as mãos ocupadas, a ideia espera a vez.
            if self.business.idea.is_none() {
                self.business.wish = None;
            }
            self.business.waiting.push(design);
        }
        true
    }
    pub(super) fn refuted(&self, name: &str) -> bool {
        let key = conversation::fold(name);
        self.business
            .refuted
            .iter()
            .any(|k| conversation::fold(k) == key)
    }
    pub(super) fn awaits(&self, name: &str) -> Option<&Design> {
        let key = conversation::fold(name);
        self.business
            .waiting
            .iter()
            .find(|d| conversation::fold(&d.name) == key)
    }

    pub(super) fn creation_request(&mut self, msg: &str) -> Option<String> {
        let lower = msg.to_lowercase();
        let folded = conversation::fold(msg);
        let asked = [
            "construa",
            "construi",
            "constroi",
            "construir",
            "construisse",
            "faz um",
            "faz uma",
            "faca um",
            "faca uma",
            "quero um",
            "quero uma",
            "preciso de um",
            "preciso de uma",
        ]
        .iter()
        .any(|word| folded.contains(word));
        let named = catalog::find(msg);
        let river_need =
            (folded.contains("barco") || folded.contains("ponte") || folded.contains("atravess"))
                && (asked
                    || folded.contains("rio")
                    || folded.starts_with("pq ")
                    || folded.starts_with("por que "));
        if !asked && !river_need {
            return None;
        }
        let (name, detail) = if let Some((_, original)) = msg
            .split_once(' ')
            .filter(|_| lower.starts_with("construa ") || lower.starts_with("construir "))
        {
            if let Some((title, purpose)) = original.split_once('|') {
                (title.trim().to_string(), purpose.trim().to_string())
            } else if let Some((title, purpose)) = original.split_once(" para ") {
                (title.trim().to_string(), format!("Para {purpose}"))
            } else {
                let title = original.trim_end_matches(['.', '!', '?']).trim();
                let title = title
                    .trim_start_matches("um ")
                    .trim_start_matches("uma ")
                    .trim_start_matches("o ")
                    .trim_start_matches("a ");
                (
                    title.to_string(),
                    named
                        .map(|work| work.effect.to_string())
                        .unwrap_or_else(|| "Obra pedida no vale.".into()),
                )
            }
        } else if lower.contains("cerca") || lower.contains("muralha") {
            (
                if lower.contains("cerca") {
                    "Cerca".into()
                } else {
                    "Muralha".into()
                },
                "Delimitar o acampamento e proteger a casa.".into(),
            )
        } else if river_need && (folded.contains("barco") || folded.contains("atravess")) {
            ("Barco".into(), "atravessar o rio".into())
        } else if river_need {
            ("Ponte".into(), "atravessar o rio".into())
        } else {
            let work = named?;
            (work.name.to_string(), work.effect.to_string())
        };
        if name.is_empty() {
            return None;
        }
        // O mesmo corte que o projeto recebe, para frases longas serem reencontradas.
        let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
        let status = if self.propose_creation(&name, &detail) {
            self.place_plan(msg, &name);
            if let Some(d) = self.business.idea.as_ref().filter(|d| !d.pieces.is_empty() && d.name == name) {
                return Some(format!(
                    "Vou montar {} peça por peça: {} casas de {}.",
                    d.name,
                    building::cells(&d.pieces),
                    d.material
                ));
            }
            if let Some(d) = self.awaits(&name) {
                if d.parts.is_empty() {
                    return Some(format!("Anotei {}. Faço assim que terminar a obra atual.", d.name));
                }
                let mut text = format!(
                    "Quero construir {}. Preciso de {}.",
                    d.name,
                    matter::list(&d.parts)
                );
                if !d.bill.is_empty() {
                    text.push_str(&format!(" {}.", d.bill.replace('\n', ". ")));
                }
                text.push_str(if d.unknown.iter().any(|k| matter::impossible(k)) {
                    " Parte disso contraria a natureza, e não há como obter."
                } else {
                    " O vale vai produzir cada peça. Enquanto isso, sigo minha vida."
                });
                return Some(text);
            }
            let idea = self.business.idea.as_ref()?;
            if !idea.law().is_empty() {
                return Some(format!(
                    "Vou montar um protótipo de {} e ver com meus olhos se funciona.",
                    idea.name
                ));
            }
            if idea.effect.is_empty() {
                return Some(format!(
                    "Vou construir {} com o material e o trabalho que pedir: {} toras.",
                    idea.name, idea.logs
                ));
            }
            format!(
                "Vou construir {}. Preciso de {}. O efeito será {}.",
                idea.name,
                catalog::cost_line(&catalog::infer(&idea.name, &idea.description)),
                idea.effect
            )
        } else if self.refuted(&name) {
            format!("já testei {name} e não funciona. A natureza não permite.")
        } else if let Some(d) = self.awaits(&name) {
            let left: matter::Parts = d
                .parts
                .iter()
                .map(|(k, n)| (k.clone(), n - d.held.get(k).copied().unwrap_or(0).min(*n)))
                .filter(|(_, n)| *n > 0)
                .collect();
            format!("{} ainda espera {}.", d.name, matter::list(&left))
        } else if self.business.waiting.len() >= WAITING {
            format!("Já tenho {WAITING} projetos na fila. Termino alguns antes de anotar {name}.")
        } else if let Some(idea) = &self.business.idea {
            format!("já tenho {} em andamento.", idea.name)
        } else {
            format!("Não consegui começar {name} agora.")
        };
        Some(status)
    }

    fn missing_build(&self, idea: &Design) -> bool {
        !idea.supplied()
            || self.boards() < idea.boards
            || self.bag[1] < idea.logs
            || self.bag[2] < idea.fiber
            || self.stone < idea.stone
            || self.goods.get("Cabo").copied().unwrap_or(0) < idea.handles
            || self.goods.get("Metal").copied().unwrap_or(0) < idea.metal
    }

    /// Perto de casa se der; sem lugar por ali, mais longe.
    fn site_for(&self, m: &[u8], place: &str) -> Option<usize> {
        let home = self.home.unwrap_or(self.pos);
        let occupied = projects::spots(m, &self.claims);
        let steps = navigation::walk_steps(self.pos, m);
        (0..crate::sim::AREA)
            .filter(|&q| {
                let tile_ok = match place {
                    "rio" => m[q] == 1 || adjacent(q).any(|r| m[r] == 1),
                    "margem" => m[q] == 0 && adjacent(q).any(|r| m[r] == 1),
                    _ => m[q] == 0,
                };
                tile_ok
                    && steps[q] != u16::MAX
                    && self.business.creations.iter().all(|c| distance(c.pos, q) > 2)
                    && occupied
                        .iter()
                        .all(|&(p, k)| !projects::sprites_overlap(q, 21, p, k))
            })
            .min_by_key(|&q| (distance(home, q) > 18, distance(self.pos, q), q))
    }

    pub(super) fn creation_work(&mut self, t: usize, m: &[u8]) -> bool {
        if self.business.idea.is_none() {
            if let Some(name) = self.business.wish.clone() {
                let detail = self.business.intention.clone();
                if !self.propose_creation(&name, &detail) {
                    self.business.wish = None;
                    return false;
                }
            } else {
                return false;
            }
        }
        if !self.axe || self.home.is_none() {
            return false;
        }
        // Obra salva antes do teto da bolsa: pediria pedra que nunca caberia.
        if let Some(d) = self.business.idea.as_mut() {
            d.stone = d.stone.min(STONES);
        }
        let Some(idea) = self.business.idea.clone() else {
            return false;
        };
        if !idea.pieces.is_empty() {
            return self.piece_work(t, m, &idea);
        }
        if self.boards() < idea.boards {
            return self.load_wood(t, m, idea.boards, idea.logs);
        }
        if self.bag[1] < idea.logs {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            return true;
        }
        if self.bag[2] < idea.fiber {
            self.seek(t, m, 5, "Buscando fibras", "Coletando", 3);
            return true;
        }
        if self.stone < idea.stone {
            return self.gather_stone(t, m, idea.stone);
        }
        if self.goods.get("Cabo").copied().unwrap_or(0) < idea.handles {
            return self.make_handle(t, m);
        }
        if self.goods.get("Metal").copied().unwrap_or(0) < idea.metal {
            return self.forge(t, m);
        }
        let Some(q) = self.site_for(m, &idea.place) else {
            // Sem água ao alcance: esta espera a vez e não prende as outras.
            if self.business.waiting.iter().any(Design::supplied) {
                self.business.waiting.push(idea);
                self.business.idea = None;
            }
            return false;
        };
        if self.pos == q {
            self.start(&format!("Construindo · {}", idea.name), idea.time);
            true
        } else {
            self.go_to(m, q, &format!("Levando materiais · {}", idea.name))
        }
    }

    /// Pedra para a obra. Sem picareta só cabem duas, então ela vem primeiro.
    pub(super) fn gather_stone(&mut self, t: usize, m: &[u8], need: u8) -> bool {
        if need > 2 && !self.has("Picareta") {
            return self.make_pick(t, m);
        }
        self.seek(t, m, 4, "Buscando pedras", "Coletando", 8);
        true
    }

    fn make_pick(&mut self, t: usize, m: &[u8]) -> bool {
        if self.stone < 2 {
            self.seek(t, m, 4, "Buscando pedras", "Coletando", 8);
        } else if self.bag[2] < 1 {
            self.seek(t, m, 5, "Buscando fibras", "Coletando", 3);
        } else if self.goods.get("Cabo").copied().unwrap_or(0) == 0 {
            return self.make_handle(t, m);
        } else {
            self.start("Fabricando Picareta", 16);
        }
        true
    }

    fn make_handle(&mut self, t: usize, m: &[u8]) -> bool {
        if !self.knife {
            if self.stone < 2 {
                self.seek(t, m, 4, "Buscando pedras", "Coletando", 8);
            } else {
                self.start("Lascando pedras", 18);
            }
        } else if self.boards() == 0 {
            return self.load_wood(t, m, 1, 0);
        } else {
            self.start("Talhando cabos", 8);
        }
        true
    }

    /// Metal não se acha no chão: minério, lenha e fornalha.
    pub(super) fn forge(&mut self, t: usize, m: &[u8]) -> bool {
        let stock = |k: &str| self.goods.get(k).copied().unwrap_or(0);
        let (ore, wood) = (stock("Minério"), stock("Lenha"));
        if !self.has("Picareta") {
            return self.make_pick(t, m);
        }
        if ore < 2 {
            self.seek(t, m, 4, "Buscando minério", "Extraindo minério", 10);
        } else if wood < 2 {
            if self.bag[1] == 0 {
                self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            } else {
                self.start("Rachando lenha", 8);
            }
        } else if let Some(plot) = self.furnace {
            if !self.go_to(m, plot, "Levando minério à fornalha") {
                return false;
            }
            if self.pos == plot {
                if self.furnace_fuel == 0 {
                    self.start("Acendendo fornalha", 10);
                } else {
                    self.start("Fundindo minério", 16);
                }
            }
        } else if self.stone < 6 {
            return self.gather_stone(t, m, 6);
        } else {
            let Some(plot) = self.furnace_plot(m) else {
                return false;
            };
            if !self.go_to(m, plot, "Levando pedras à fornalha") {
                return false;
            }
            if self.pos == plot {
                self.start("Construindo · Fornalha", 20);
            }
        }
        true
    }

    pub(super) fn finish_creation(&mut self, t: usize, m: &mut [u8]) {
        let Some(idea) = self.business.idea.clone() else {
            return;
        };
        if !idea.pieces.is_empty() {
            self.lay_pieces(t);
            return;
        }
        if self.missing_build(&idea)
            || !matches!(m.get(self.pos), Some(0 | 1 | 6 | 22))
            || self.business.creations.iter().any(|c| c.pos == self.pos)
        {
            return;
        }
        let law = idea.law();
        if !law.is_empty() {
            self.bag[1] -= idea.logs;
            self.note(t, &format!("Testei {}. {}", idea.name, law));
            self.business.refuted.push(idea.name);
            if self.business.refuted.len() > REFUTED {
                self.business.refuted.remove(0);
            }
            self.business.idea = None;
            self.business.wish = None;
            return;
        }
        if idea.boards > 0 {
            *self.goods.entry("Tábua".into()).or_default() -= idea.boards;
        }
        if idea.handles > 0 {
            *self.goods.entry("Cabo".into()).or_default() -= idea.handles;
        }
        if idea.metal > 0 {
            *self.goods.entry("Metal".into()).or_default() -= idea.metal;
        }
        self.bag[1] -= idea.logs;
        self.bag[2] = self.bag[2].saturating_sub(idea.fiber);
        self.stone = self.stone.saturating_sub(idea.stone);
        if idea.effect == "travessia" || idea.place == "rio" {
            self.open_crossing(m);
        }
        let effect = (!idea.effect.is_empty()).then(|| idea.effect.clone());
        if effect.is_some() {
            self.settle_landmark(m, &idea);
        }
        let used = effect.as_ref().map_or(String::new(), |e| format!(" Efeito · {e}."));
        self.note(t, &format!("Construí {}.{used}", idea.name));
        if matches!(
            conversation::fold(&idea.name).as_str(),
            "fazenda" | "horta" | "pomar"
        ) && self.life.plot.is_none()
            && let Some(q) =
                adjacent(self.pos).find(|&q| m[q] == 0 && !navigation::solid(q) && !projects::tile_taken(m, &self.claims, q))
        {
            self.life.plot = Some(q);
            self.life.garden = Some(t + 260);
            m[q] = 7;
            self.note(t, "Plantei a primeira safra perto da obra.");
        }
        self.business.creations.push(Creation {
            pos: self.pos,
            builder: self.name.clone(),
            logs: idea.logs,
            design: idea,
            tick: t,
            effect,
        });
        self.business.idea = None;
        self.business.wish = None;
    }

    fn settle_landmark(&mut self, m: &mut [u8], idea: &Design) {
        let key = conversation::fold(&idea.name);
        let house = ["casa", "cabana", "chalé", "chale", "sobrado"]
            .iter()
            .any(|name| key.contains(name));
        if house && self.home == Some(self.pos) && m.get(self.pos) == Some(&6) {
            m[self.pos] = 9;
            if !self.business.sites.contains(&self.pos) {
                self.business.sites.push(self.pos);
            }
            return;
        }
        let kind = if key.contains("bancada") {
            Some(10)
        } else if key.contains("deposito") || key.contains("depósito") {
            Some(11)
        } else if key.contains("serraria") {
            Some(12)
        } else if key.contains("loja") {
            Some(13)
        } else {
            None
        };
        if let Some(kind) = kind
            && m.get(self.pos) == Some(&0)
        {
            m[self.pos] = kind;
            if !self.business.sites.contains(&self.pos) {
                self.business.sites.push(self.pos);
            }
            if kind == 13 {
                self.business.shop = Some(self.pos);
                self.business.reprice = true;
            }
        }
    }

    fn open_crossing(&mut self, m: &mut [u8]) {
        let Some(start) = (0..m.len().min(crate::sim::AREA))
            .filter(|&q| m[q] == 1)
            .min_by_key(|&q| distance(q, self.pos))
        else {
            return;
        };
        let mut stack = vec![start];
        let mut seen = vec![false; crate::sim::AREA];
        let mut opened = 0;
        while let Some(p) = stack.pop() {
            if p >= crate::sim::AREA || seen[p] || m[p] != 1 || distance(p, start) > 6 {
                continue;
            }
            seen[p] = true;
            m[p] = 22;
            opened += 1;
            if opened >= 18 {
                break;
            }
            stack.extend(adjacent(p));
        }
    }
}

#[test]
fn free_build_roundtrip() {
    let mut a = Person {
        home: Some(130),
        pos: 130,
        axe: true,
        hp: 100,
        energy: 80,
        hunger: 10,
        thirst: 10,
        adult: true,
        ..Default::default()
    };
    let mut m = vec![0; crate::sim::AREA];
    m[130] = 9;
    a.bag[1] = 3;
    a.bag[2] = 2;
    a.talk(
        "pq nao construi uma cerca em volta do seu acampamento, tipo uma muralha?",
        1,
    );
    for t in 2..80 {
        if a.wait > 0 {
            a.progress(t, &mut m, &mut []);
        } else if a.business.idea.is_some() {
            assert!(a.creation_work(t, &m));
        }
    }
    assert!(!a.business.creations.is_empty());
    let b: projects::Enterprise =
        serde_json::from_str(&serde_json::to_string(&a.business).unwrap()).unwrap();
    assert_eq!(b.creations[0].design.shape, "fence");
    assert_eq!(b.creations[0].effect.as_deref(), Some("cerca"));
    assert!(
        a.creation_request("construa Observatório | Para ver estrelas")
            .is_some()
    );
    assert_eq!(a.business.idea.unwrap().description, "Para ver estrelas");
}

#[test]
fn any_named_work_can_be_requested() {
    let mut a = Person {
        name: "Tironi".into(),
        home: Some(10),
        axe: true,
        hp: 100,
        ..Default::default()
    };
    let reply = a
        .creation_request("construa um telescópio de madeira")
        .unwrap();
    assert!(
        reply.contains("Telescópio") || reply.contains("telescópio") || reply.contains("construir")
    );
    assert!(a.business.waiting[0].parts.contains_key("Lente"));
}

#[test]
fn boat_opens_river_crossing() {
    let mut a = Person {
        home: Some(64),
        pos: 64,
        axe: true,
        hp: 100,
        bag: [0, 8, 4],
        ..Default::default()
    };
    a.goods.insert("Tábua".into(), 8);
    let mut m = vec![0; crate::sim::AREA];
    for y in 0..640 {
        m[y * 64 + 1] = 1;
    }
    {
        let _sail = navigation::sailing(false);
        assert!(route(64, &m, |q| q == 67).is_none());
    }
    assert!(a.propose_creation("Barco", "atravessar o rio"));
    a.pos = 64;
    a.finish_creation(3, &mut m);
    assert!(a.sails());
    let _sail = navigation::sailing(true);
    assert!(route(64, &m, |q| q == 67).is_some());
}

#[test]
fn bridge_opens_river_for_everyone() {
    let mut a = Person {
        home: Some(64),
        pos: 64,
        axe: true,
        hp: 100,
        bag: [0, 8, 4],
        stone: 4,
        ..Default::default()
    };
    a.goods.insert("Tábua".into(), 10);
    let mut m = vec![0; crate::sim::AREA];
    for y in 0..640 {
        m[y * 64 + 1] = 1;
    }
    {
        let _sail = navigation::sailing(false);
        assert!(route(64, &m, |q| q == 67).is_none());
    }
    assert!(a.propose_creation("Ponte", "atravessar o rio"));
    a.finish_creation(4, &mut m);
    assert!(m.contains(&22));
    let _sail = navigation::sailing(false);
    assert!(route(64, &m, |q| q == 67).is_some());
}

#[test]
fn custom_model_does_not_open_river() {
    let mut a = Person {
        hp: 100,
        bag: [0, 3, 0],
        pos: 64,
        ..Default::default()
    };
    let mut map = vec![0; crate::sim::AREA];
    map[65] = 1;
    let answer = a
        .creation_request("construa Maquete de barco e ponte | Imaginar como atravessar o rio")
        .unwrap();
    assert!(answer.contains("Vou construir"));
    a.finish_creation(3, &mut map);
    assert_eq!(map[65], 1);
    assert!(!a.sails());
    assert_eq!(a.bag[1], 0);
    let saved = serde_json::to_string(&a.business).unwrap();
    let restored: projects::Enterprise = serde_json::from_str(&saved).unwrap();
    let c = &restored.creations[0];
    assert_eq!(c.design.description, "Imaginar como atravessar o rio");
    assert_eq!(c.design.shape, "blocks");
    assert!(c.effect.is_none());
}

#[test]
fn ideas_never_wait_for_a_known_part() {
    let mut a = Person {
        hp: 100,
        ..Default::default()
    };
    assert!(a.propose_creation("Totem da Lua", "Enfeite"));
    assert!(a.propose_creation("Portal de Flores", "Enfeite"));
    assert!(a.propose_made(
        "Sino dos Ventos",
        "Enfeite que canta",
        &serde_json::json!({"Liga estelar": 3})
    ));
    for n in 0..60 {
        assert!(a.propose_creation(&format!("Marco {n}"), "Enfeite"));
    }
    assert!(a.business.waiting.iter().all(Design::supplied));
    assert!(a.business.waiting.iter().any(|d| d.name == "Sino dos Ventos" && d.metal >= 3));
}
