use super::*;
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Identity {
    pub points: [u8; 12],
    pub value: u8,
    pub goal: u8,
    pub belief: String,
}
impl Default for Identity {
    fn default() -> Self {
        Self {
            points: [2; 12],
            value: 0,
            goal: 0,
            belief: String::new(),
        }
    }
}
impl Identity {
    pub fn valid(&self) -> bool {
        self.points.iter().all(|&v| v <= 5)
            && self.points.iter().map(|&v| v as u16).sum::<u16>() <= 30
            && self.value < 4
            && self.goal < 4
            && self.belief.chars().count() <= 120
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Pact {
    pub with: String,
    pub goal: String,
    pub task: String,
    pub until: usize,
    pub asked: bool,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    pub dialogue: Option<super::dialogue::Dialogue>,
    pub last_line: String,
    /// Quem estava ao alcance quando a fala foi dita; só esses a recebem.
    pub heard: Vec<usize>,
    pub intrigue: bool,
    pub ambition: String,
    pub betrayed: Option<String>,
    pub outcomes: BTreeMap<String, (i8, usize)>,
    pub trial: Option<(String, usize, u64, u16)>,
    pub pact: Option<Pact>,
    pub explicit_stop: bool,
    pub ai_goal: String,
    pub ai_until: usize,
    pub mind: String,
    pub short_plan: String,
    pub strategy: String,
    pub decisions: VecDeque<String>,
    pub player_chat: VecDeque<String>,
    pub player_name: Option<String>,
    pub visitor_name: Option<String>,
    pub archive: VecDeque<String>,
    pub identity: Identity,
    pub height: u16,
    pub metabolism: usize,
    pub years: usize,
    pub immunity: u8,
    pub sleep: u8,
    pub digestion: u8,
    pub waste: u8,
    pub hygiene: u8,
    pub temperature: i32,
    pub pain: u8,
    pub danger: Option<usize>,
    pub fear: u8,
    pub joy: u8,
    pub frustration: u8,
    pub confidence: u8,
    pub stress: u8,
    pub skills: BTreeMap<String, u32>,
    pub milestones: VecDeque<(usize, usize, String)>,
    pub observed: BTreeMap<usize, u8>,
    pub partners: Vec<String>,
    pub teacher: Option<String>,
    pub cause: String,
    pub age: usize,
    pub lessons: u8,
    pub garden: Option<usize>,
    pub plot: Option<usize>,
    pub cultivated: bool,
    pub wound: usize,
    pub last_contact: usize,
    pub last_talk: BTreeMap<String, usize>,
    pub specialty: String,
    pub shade: super::schemes::Shade,
}
impl Life {
    pub fn born(&mut self, name: &str, born: usize) {
        let n = name
            .bytes()
            .fold(born, |a, b| a.wrapping_mul(31).wrapping_add(b as usize));
        self.height = 152 + (n % 42) as u16;
        self.metabolism = n / 7 % 4;
        self.years = 58 + n / 13 % 28;
        self.immunity = 35 + (n / 19 % 46) as u8;
        self.hygiene = 100;
        self.temperature = 370;
        self.age = 18;
    }
    pub fn record(&mut self, t: usize, p: usize, msg: &str) {
        if [
            "Descobri",
            "Aprendi",
            "Conheci",
            "abrigo",
            "Abrigo",
            "Amarras",
            "Mordida",
            "Fim da vida",
            "parceria",
            "Ensinei",
            "Colheita",
            "Cheguei",
            "Conversei",
            "Falei",
            "Combinamos",
            "falhou",
            "Troquei",
            "Registrei",
            "caverna",
            "Caverna",
            "veio finito",
            "Projeto",
            "Obra",
            "Fogueira",
            "Lareira",
            "agulha",
            "Fornalha",
            "martelo",
            "Costurei",
            "Fundi",
            "Forjei",
            "Nasci",
            "Cresci",
            "Gostei",
            "Família",
            "Adulto",
        ]
        .iter()
        .any(|k| msg.contains(k))
        {
            self.milestones.push_front((t, p, msg.into()));
            self.milestones.truncate(48);
        }
    }
    pub fn practice(&mut self, action: &str, success: bool) {
        if !success {
            self.frustration = self.frustration.saturating_add(18).min(100);
            return;
        }
        let field = match action {
            "Desdobrando tora" | "Talhando cabos" | "Instalando assoalho" => "Carpintaria",
            x if x.starts_with("Construindo") => "Construção",
            "Acendendo fogueira"
            | "Acendendo lareira"
            | "Alimentando fogueira"
            | "Alimentando lareira"
            | "Montando fogueira"
            | "Montando lareira"
            | "Fazendo agulha de osso"
            | "Costurando couro"
            | "Acendendo fornalha"
            | "Alimentando fornalha"
            | "Fundindo minério"
            | "Forjando martelo"
            | "Forjando picareta de metal" => "Artesanato",
            "Coletando" => "Coleta",
            "Testando amarras" | "Erguendo abrigo" => "Construção",
            "Caçando com arco" | "Caçando com lança" => "Caça",
            "Pescando" => "Pesca",
            "Extraindo minério" => "Mineração",
            "Plantando sementes" => "Cultivo",
            "Lascando pedras" | "Encaixando lâmina" => "Artesanato",
            x if x.starts_with("Fabricando") => "Artesanato",
            _ => return,
        };
        let n = self.skills.entry(field.into()).or_default();
        *n = n.saturating_add(1);
        self.joy = (self.joy + 9).min(100);
        self.confidence = (self.confidence + 3).min(100);
        let experience = *n;
        if experience >= 4
            && field != "Coleta"
            && experience > self.skills.get(&self.specialty).copied().unwrap_or(0)
        {
            self.specialty = field.into()
        }
    }
    pub fn feeling(&self) -> &str {
        if self.fear > 35 {
            "Medo"
        } else if self.stress > 50 {
            "Estresse"
        } else if self.frustration > 22 {
            "Frustração"
        } else if self.joy > 20 {
            "Alegria"
        } else if self.confidence > 45 {
            "Confiança"
        } else {
            "Tranquilidade"
        }
    }
}
pub fn weather(t: usize) -> (bool, i32) {
    let rain = (t / 220) % 5 == 2;
    let hour = t / 60 % 24;
    (
        rain,
        if !(6..20).contains(&hour) {
            15
        } else if rain {
            19
        } else {
            26
        },
    )
}
pub fn physiology(a: &mut Person, t: usize) {
    let l = &mut a.life;
    if l.height == 0 {
        l.born(&a.name, a.born)
    }
    l.age = 18 + (t - a.born) / (365 * 1440);
    let (rain, air) = weather(t);
    if t.is_multiple_of(16) {
        a.thirst = (a.thirst + 1).min(100)
    }
    if t.is_multiple_of(24 + l.metabolism) {
        a.hunger = (a.hunger + 1).min(100)
    }
    if t.is_multiple_of(12 + l.identity.points[1] as usize) {
        a.energy = (a.energy - 1).max(0)
    }
    if t.is_multiple_of(13) {
        l.sleep = (l.sleep + 1).min(100)
    }
    if t.is_multiple_of(18) {
        l.hygiene = l.hygiene.saturating_sub(1)
    }
    if t.is_multiple_of(4) {
        if l.digestion > 0 {
            l.digestion -= 1;
            l.waste = (l.waste + 1).min(100)
        }
        l.fear = l.fear.saturating_sub(2);
        l.joy = l.joy.saturating_sub(1);
        l.frustration = l.frustration.saturating_sub(1);
        let target = if a.home == Some(a.pos) {
            370 + if a.fire { 4 } else { 0 }
        } else {
            370 - (26 - air) / 2 - if rain { 5 } else { 0 } + if a.clothes { 3 } else { 0 }
        };
        // Parede de tijolo ou melhor devolve o calor do corpo mais depressa.
        let pace = if a.home == Some(a.pos) && a.lodge.level >= 3 {
            2
        } else {
            1
        };
        l.temperature += (target - l.temperature).clamp(-pace, pace);
        l.stress = ((l.fear as i32 + l.pain as i32 + l.sleep as i32 + a.hunger + a.thirst) / 4)
            .min(100) as u8;
    }
    if l.wound > 0 && !a.sick {
        if l.hygiene < 20 && t - l.wound > 80 {
            a.sick = true
        } else if l.hygiene >= 50 && t - l.wound > 150 - l.immunity as usize {
            l.wound = 0;
            l.pain = 0
        }
    }
    if a.thirst == 100 || a.hunger == 100 || a.sick {
        a.hp -= 1
    }
    if l.age >= l.years {
        a.hp = 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget() {
        let mut i = Identity::default();
        assert!(i.valid());
        i.points = [5; 12];
        assert!(!i.valid())
    }
    #[test]
    fn fatigue() {
        let mut a = Person {
            hp: 100,
            energy: 90,
            ..Default::default()
        };
        for t in 1..=1440 {
            physiology(&mut a, t)
        }
        assert_eq!(a.life.age, 18);
        assert!(a.life.sleep > 80 && a.life.hygiene < 40)
    }
}

impl super::Person {
    /// Acordo encerrado não deixa plano nem fala para trás: o que foi combinado com um
    /// jogador não pode reaparecer depois na ficha de quem combinou.
    pub(crate) fn drop_pact(&mut self) {
        if self.life.pact.take().is_some() {
            self.life.strategy.clear();
            self.life.short_plan.clear();
            self.life.last_line.clear();
        }
    }
}

#[cfg(test)]
#[test]
fn an_ended_pact_leaves_no_words_behind() {
    let mut w = super::Land::new(518, false);
    w.add("Bia", 1, 1);
    let a = &mut w.people[0];
    a.life.pact = Some(Pact::default());
    a.life.strategy = "combinado".into();
    a.life.last_line = "combinado".into();
    a.drop_pact();
    assert!(a.life.pact.is_none() && a.life.strategy.is_empty() && a.life.last_line.is_empty());
}
