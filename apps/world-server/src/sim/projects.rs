use super::*;

#[derive(Default, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Enterprise {
    pub goal: usize,
    pub sites: Vec<usize>,
    pub source: String,
    pub sales: u32,
    pub purchases: u32,
    pub offers: u8,
    pub ledger: VecDeque<String>,
    pub plot: Option<usize>,
    pub order: Option<usize>,
    pub last_deal: usize,
    pub neighbor: bool,
    pub intention: String,
}
#[derive(Serialize)]
pub struct Plan {
    pub title: &'static str,
    pub boards: u32,
    pub logs: u8,
    pub fiber: u8,
    pub handles: u32,
    pub tools: usize,
    pub time: u8,
}
const fn plan(
    title: &'static str,
    boards: u32,
    logs: u8,
    fiber: u8,
    handles: u32,
    tools: usize,
    time: u8,
) -> Plan {
    Plan {
        title,
        boards,
        logs,
        fiber,
        handles,
        tools,
        time,
    }
}
pub const PLANS: [Plan; 5] = [
    plan("Casa de madeira", 20, 8, 10, 0, 2, 58),
    plan("Bancada", 6, 0, 0, 2, 2, 18),
    plan("Depósito", 12, 6, 0, 0, 2, 34),
    plan("Serraria manual", 20, 10, 0, 0, 4, 50),
    plan("Loja de madeira", 30, 12, 8, 0, 4, 64),
];
impl Person {
    pub fn boards(&self) -> u32 {
        self.goods.get("Tábua").copied().unwrap_or(0)
    }
    fn handles(&self) -> u32 {
        self.goods.get("Cabo").copied().unwrap_or(0)
    }
    fn stock(&self, name: &str) -> u32 {
        self.goods.get(name).copied().unwrap_or(0)
    }
    pub fn stage(&self) -> usize {
        self.business.sites.len()
    }
    pub fn propose(&mut self, goal: usize, source: &str, t: usize) -> bool {
        if self.hp <= 0 || goal <= self.stage() || goal <= self.business.goal || goal > 5 {
            return false;
        }
        self.business.goal = goal;
        self.business.source = source.into();
        self.business.intention = format!("Construir {}", PLANS[goal - 1].title);
        self.note(
            t,
            &format!("Projeto de vida · {} ({source}).", PLANS[goal - 1].title),
        );
        true
    }
    pub fn grow(&mut self, t: usize) {
        if self.hp <= 0
            || !self.floor
            || !self.has("Picareta")
            || !self.has("Lança")
            || !self.has("Arco")
        {
            return;
        }
        let next = self.stage() + 1;
        if next <= 5 && self.business.goal < next {
            self.propose(next, "Evolução", t);
        }
    }
    pub fn project_chat(&mut self, s: &str, t: usize) -> Option<String> {
        let goal = if [
            "comércio",
            "comercio",
            "madeireira",
            "loja",
            "comerciante",
            "vender",
        ]
        .iter()
        .any(|v| s.contains(v))
        {
            5
        } else if s.contains("serraria") {
            4
        } else if s.contains("depósito") || s.contains("deposito") {
            3
        } else if s.contains("bancada") {
            2
        } else if s.contains("casa") {
            1
        } else {
            return None;
        };
        let recipe = &PLANS[goal - 1];
        if self.stage() >= goal {
            return Some(format!(
                "Já terminei a construção de {}. Tenho {} vendas registradas.",
                recipe.title, self.business.sales
            ));
        }
        let inquiry = [
            "quanto",
            "quantas",
            "quantos",
            "custo",
            "precisa",
            "necessário",
            "necessario",
        ]
        .iter()
        .any(|v| s.contains(v));
        if !inquiry {
            self.propose(goal, "Conversa", t);
        }
        let intent = if self.business.goal >= goal {
            "Está nos meus planos."
        } else if inquiry {
            "Posso considerar esse projeto."
        } else {
            "Prefiro não assumir esse projeto agora."
        };
        Some(format!(
            "{intent} {} exige {} tábuas, {} toras, {} fibras e {} cabos. Já concluí {} etapa(s).",
            recipe.title,
            recipe.boards,
            recipe.logs,
            recipe.fiber,
            recipe.handles,
            self.stage()
        ))
    }
    fn load_wood(&mut self, t: usize, m: &[u8], boards: u32, logs: u8) -> bool {
        if self.boards() < boards && self.bag[1] > 0 {
            self.start("Desdobrando tora", if self.stage() >= 4 { 5 } else { 12 });
            true
        } else if self.boards() < boards || self.bag[1] < logs {
            self.seek(t, m, 3, "Buscando madeira", "Coletando", 4);
            true
        } else {
            false
        }
    }
    fn go_home(&mut self, m: &[u8], walk: &str) -> bool {
        let Some(home) = self.home else {
            return false;
        };
        if let Some(q) = route(self.pos, m, |q| q == home) {
            if q != self.pos {
                self.pos = q;
                self.action = walk.into();
            }
            true
        } else {
            false
        }
    }
    pub(super) fn craft_work(&mut self, _t: usize, m: &[u8]) -> bool {
        if !self.floor || self.home.is_none() {
            return false;
        }
        if !self.fire
            && self.stock("Lenha") >= 2
            && self.stock("Lasca") >= 1
            && self.go_home(m, "Levando lenha ao abrigo")
        {
            if self.home == Some(self.pos) {
                self.start("Acendendo fogueira", 10);
            }
            return true;
        }
        if self.stage() >= 1
            && !self.clothes
            && self.stock("Couro") >= 3
            && self.stock("Osso") >= 1
            && self.go_home(m, "Levando couro ao abrigo")
        {
            if self.home == Some(self.pos) {
                self.start("Costurando couro", 14);
            }
            return true;
        }
        if self.stage() >= 2
            && self.stock("Minério") >= 2
            && self.stock("Lenha") >= 1
            && self.stock("Metal") < 4
            && self.go_home(m, "Levando minério à bancada")
        {
            if self.home == Some(self.pos) {
                self.start("Fundindo minério", 16);
            }
            return true;
        }
        if self.stock("Metal") >= 1 && self.has("Picareta") && !self.has("Picareta de metal") {
            self.start("Forjando picareta de metal", 18);
            return true;
        }
        false
    }
    pub(super) fn plan_work(&mut self, t: usize, m: &[u8]) -> bool {
        let stage = self.stage();
        if !self.floor || !self.axe || !self.knife || !self.skill {
            return false;
        }
        let Some(home) = self.home else {
            return false;
        };
        if stage == 5 {
            let store = self.business.sites[4];
            if self.business.offers < 3 {
                if self.load_wood(t, m, 4, 0) {
                    return true;
                }
                if self.pos == store {
                    self.start("Abastecendo loja", 7);
                    return true;
                }
            } else if t % 120 >= 80 {
                return false;
            }
            if let Some(q) = route(self.pos, m, |q| q == store) {
                if q == self.pos {
                    self.start("Atendendo na loja", 8)
                } else {
                    self.pos = q;
                    self.action = "Indo à loja".into()
                }
                return true;
            }
            return false;
        }
        if stage >= self.business.goal {
            return false;
        }
        let spec = &PLANS[stage];
        if self.tools.len() + 2 < spec.tools {
            return false;
        }
        if self.handles() < spec.handles && self.boards() > 0 {
            self.start("Talhando cabos", if stage >= 2 { 4 } else { 8 });
            return true;
        }
        if self.load_wood(t, m, spec.boards, spec.logs) {
            return true;
        }
        if self.bag[2] < spec.fiber {
            self.seek(t, m, 5, "Buscando fibras", "Coletando", 3);
            return true;
        }
        if stage == 0 {
            self.business.plot = Some(home)
        } else if self.business.plot.is_none_or(|p| m[p] != 0) {
            self.business.plot = (0..4096)
                .filter(|&q| {
                    m[q] == 0
                        && (3..=10).contains(&distance(q, home))
                        && self.business.sites.iter().all(|&r| distance(q, r) >= 3)
                })
                .min_by_key(|&q| distance(q, home) * 10 + distance(q, self.pos));
        }
        if let Some(site) = self.business.plot
            && let Some(q) = route(self.pos, m, |q| q == site)
        {
            if self.pos == site {
                self.start(&format!("Construindo · {}", spec.title), spec.time)
            } else {
                self.pos = q;
                self.action = format!("Levando materiais · {}", spec.title)
            }
            true
        } else {
            self.business.plot = None;
            false
        }
    }
    pub(super) fn finish_site(&mut self, m: &mut [u8]) -> String {
        let stage = self.stage();
        let Some(spec) = PLANS.get(stage) else {
            return "Projeto já encerrado.".into();
        };
        if self.business.goal <= stage
            || self.business.plot != Some(self.pos)
            || self.action != format!("Construindo · {}", spec.title)
            || !self.floor
            || !self.skill
            || !self.axe
            || !self.knife
            || self.tools.len() + 2 < spec.tools
            || (stage == 0 && (m[self.pos] != 6 || self.home != Some(self.pos)))
            || (stage > 0 && m[self.pos] != 0)
            || self.boards() < spec.boards
            || self.bag[1] < spec.logs
            || self.bag[2] < spec.fiber
            || self.handles() < spec.handles
        {
            self.business.plot = None;
            return "Obra adiada · terreno ou materiais indisponíveis.".into();
        }
        *self.goods.entry("Tábua".into()).or_default() -= spec.boards;
        *self.goods.entry("Cabo".into()).or_default() -= spec.handles;
        self.bag[1] -= spec.logs;
        self.bag[2] -= spec.fiber;
        m[self.pos] = 9 + stage as u8;
        self.business.sites.push(self.pos);
        self.business.plot = None;
        self.life.practice("Instalando assoalho", true);
        format!(
            "Obra concluída · {}. Usei {} tábuas, {} toras, {} fibras e {} cabos.",
            spec.title, spec.boards, spec.logs, spec.fiber, spec.handles
        )
    }
    pub(super) fn buy(&mut self, t: usize, m: &[u8]) -> bool {
        if self.stage() == 5
            || self.boards() >= 4
            || self.bag[0] == 0
            || self.hunger >= 40
            || t < self.business.last_deal + 90
        {
            return false;
        }
        let Some(shop) = self.business.order else {
            return false;
        };
        if let Some(q) = route(self.pos, m, |q| distance(q, shop) <= 1) {
            if q == self.pos {
                self.start("Negociando tábuas", 5)
            } else {
                self.pos = q;
                self.action = "Visitando a madeireira".into()
            }
            return true;
        }
        false
    }
}
pub(super) fn sale(seller: &mut Person, buyer: &mut Person, t: usize) {
    if seller.business.offers == 0
        || seller.hp <= 0
        || buyer.hp <= 0
        || seller.business.sites.get(4) != Some(&seller.pos)
        || buyer.business.order != Some(seller.pos)
        || distance(seller.pos, buyer.pos) > 1
        || buyer.action != "Negociando tábuas"
        || buyer.wait > 0
        || buyer.bag[0] == 0
        || buyer.hunger >= 45
        || seller.bag[0] >= 15
        || buyer.boards() >= 4
        || t < buyer.business.last_deal + 90
    {
        return;
    }
    buyer.bag[0] -= 1;
    seller.bag[0] += 1;
    seller.business.offers -= 1;
    *buyer.goods.entry("Tábua".into()).or_default() += 1;
    seller.business.sales += 1;
    buyer.business.purchases += 1;
    buyer.business.last_deal = t;
    buyer.business.order = None;
    let line = format!(
        "D{} · {} → {} · 1 tábua por 1 fruta",
        1 + t / 1440,
        seller.name,
        buyer.name
    );
    for a in [seller, buyer] {
        a.business.ledger.push_front(line.clone());
        a.business.ledger.truncate(30);
        a.note(t, &line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tools_unlock_house_project() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(10),
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            ..Default::default()
        };
        a.grow(20);
        assert_eq!(a.business.goal, 1);
        assert!(a.log.iter().any(|s| s.contains("Casa de madeira")));
    }
    #[test]
    fn house_consumes_boards() {
        let mut a = Person {
            hp: 100,
            floor: true,
            axe: true,
            knife: true,
            skill: true,
            home: Some(12),
            pos: 12,
            bag: [0, 8, 10],
            tools: vec!["Picareta".into(), "Lança".into(), "Arco".into()],
            action: "Construindo · Casa de madeira".into(),
            ..Default::default()
        };
        a.goods.insert("Tábua".into(), 20);
        a.business.goal = 1;
        a.business.plot = Some(12);
        let mut m = [0; 4096];
        m[12] = 6;
        let msg = a.finish_site(&mut m);
        assert!(msg.contains("Casa de madeira"));
        assert_eq!(a.stage(), 1);
        assert_eq!(a.boards(), 0);
        assert_eq!(m[12], 9);
    }
}
