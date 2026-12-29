//! Tramas: o que um habitante PODE tentar contra, com ou por outro.
//!
//! Nada aqui é obrigatório nem roteirizado. A cada ciclo o vale calcula as possibilidades reais
//! de cada pessoa (quem está por perto, o que falta, quem a feriu), pesa pelo temperamento e pelo
//! prompt, e quem decide é a IA dela: local, Jev ou GPT. "Nada" está sempre entre as opções.
//!
//! - `conflict`: roubo, ameaça, briga, morte, vingança, denúncia, reconciliação.
//! - `power`: monopólio, bando, tributo, boato, chantagem, suborno, golpe.
//! - `temper`: lê personalidade, traços e prompt e devolve as inclinações.
//! - `guide`: transforma a conversa do jogador em sugestão, que a pessoa aceita ou recusa.
use super::*;
use serde_json::{Value, json};

pub(crate) mod body;
pub(crate) mod civic;
pub(crate) mod province;
mod conflict;
pub(crate) mod guide;
mod power;
mod temper;
pub(crate) mod war;
pub(crate) use temper::Temper;

/// Marca de tudo que a pessoa esconde. Linha com isto nunca sai da cabeça dela, seja qual for o texto.
pub(crate) const SECRET: &str = "Em segredo · ";

/// Catálogo: id usado no save, na IA e na tela; frase que explica a escolha para a IA.
pub(crate) const ACTS: [(&str, &str); 16] = [
    ("roubar", "pegar algo dessa pessoa sem que ela veja"),
    ("ameacar", "intimidar essa pessoa para que entregue algo ou obedeça"),
    ("brigar", "partir para a briga com essa pessoa"),
    ("matar", "tentar matar essa pessoa"),
    ("vingar", "cobrar dessa pessoa o mal que ela me fez"),
    ("denunciar", "contar ao vale o que essa pessoa fez"),
    ("proteger", "defender essa pessoa de quem a persegue"),
    ("reconciliar", "pedir desculpas ou perdoar essa pessoa"),
    ("monopolizar", "tomar o controle de um recurso e ditar o preço"),
    ("recrutar", "chamar essa pessoa para o meu bando"),
    ("cobrar", "exigir tributo dessa pessoa em troca de proteção"),
    ("boato", "espalhar uma história contra alguém através dessa pessoa"),
    ("chantagear", "usar um segredo dessa pessoa para tirar vantagem"),
    ("subornar", "comprar o silêncio ou a lealdade dessa pessoa"),
    ("golpe", "tomar a liderança do bando dessa pessoa"),
    ("romper", "abandonar o bando e seguir sozinho"),
];
pub(crate) fn meaning(act: &str) -> &'static str {
    ACTS.iter().find(|(id, _)| *id == act).map_or_else(|| if war::is_war(act) { war::meaning(act) } else { civic::meaning(act) }, |a| a.1)
}

/// Uma possibilidade concreta para alguém agora. `weight` 0..=100 já inclui o temperamento.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chance {
    pub act: &'static str,
    pub target: usize,
    pub weight: u8,
    /// Motivo na primeira pessoa, curto: "Estou com fome e Davi tem comida guardada".
    pub why: String,
}
/// Trama em andamento: a pessoa caminha até o alvo e age quando chega.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Scheme {
    pub act: String,
    pub target: String,
    pub why: String,
    /// Quem decidiu: "local", nome do modelo ou "jogador" (sugestão aceita).
    pub by: String,
    pub since: usize,
    pub until: usize,
}
/// Algo que a pessoa sabe sobre outra e pode usar.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Secret {
    pub who: String,
    pub act: String,
    pub victim: String,
    pub at: usize,
}
/// Sugestão do jogador. Pesa na decisão; nunca é ordem.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Tip {
    /// Ato aconselhado; vazio num desaconselho geral ("larga essa vida").
    pub act: String,
    pub target: String,
    pub at: usize,
    /// "Não faça isso."
    pub against: bool,
    /// Morador que aconselhou; vazio quando foi o jogador da própria pessoa.
    pub from: String,
    /// Já foi cumprido (ou tentado): não recomeça sozinho.
    pub tried: bool,
}
/// Lado sombrio (e a reparação) de cada pessoa. Fica em `life.shade`.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Shade {
    pub scheme: Option<Scheme>,
    /// Rancor por pessoa, 0..=100. Decai devagar.
    pub grudge: BTreeMap<String, u8>,
    /// Medo por pessoa, 0..=100. Quem teme cede, foge ou se cala.
    pub dread: BTreeMap<String, u8>,
    pub secrets: VecDeque<Secret>,
    /// Quem esta pessoa percebeu olhando quando fez algo que esconde: nome -> tick.
    pub seen_by: BTreeMap<String, usize>,
    pub tips: VecDeque<Tip>,
    /// Bando a que pertence (chave em `Chronicle::gangs`), vazio se nenhum.
    pub gang: String,
    /// Fama de perigoso, 0..=100, só do que o vale descobriu.
    pub notoriety: u8,
    pub kills: u32,
    pub thefts: u32,
    /// Nome de quem matou esta pessoa, se foi morta.
    pub slain_by: String,
    /// O vale sabe quem matou. Enquanto não sabe, `slain_by` não vai para a tela de ninguém.
    pub exposed: bool,
    /// Próximo tick em que volta a considerar uma trama.
    pub next: usize,
    /// Recurso que o bando desta pessoa domina agora. Mantido por `power::upkeep`.
    pub hold: String,
    /// Quanto o preço sobe por causa de um monopólio (0..=3). Mantido por `power::upkeep`.
    pub squeeze: u8,
    /// Último tick em que um modelo externo decidiu por ela; por um tempo o sorteio local espera.
    pub minded: usize,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Gang {
    pub boss: String,
    pub members: Vec<String>,
    /// Recurso dominado: "madeira", "comida", "minério"... vazio se nenhum.
    pub grip: String,
    pub vault: u32,
    /// Tributo pago em mercadoria: quase ninguém tem moeda no começo do vale.
    pub stash: BTreeMap<String, u32>,
    pub since: usize,
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    pub at: usize,
    pub pos: usize,
    pub act: String,
    pub who: String,
    pub target: String,
    /// Frase pronta para o jogador.
    pub text: String,
    /// O vale sabe quem foi? Se não, `who` não vai para a tela dos outros.
    pub known: bool,
    pub ok: bool,
}
/// Memória do vale sobre as tramas. Fica em `Land::plots`.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Chronicle {
    pub gangs: BTreeMap<String, Gang>,
    pub events: VecDeque<Event>,
    pub civic: civic::Civic,
    pub war: war::Wars,
}
pub(crate) const EVENTS: usize = 60;
/// Intervalo médio entre duas considerações da mesma pessoa.
const PONDER: usize = 360;
/// Sem resposta do modelo externo por este tempo, a IA local volta a decidir.
const SILENCE: usize = PONDER * 3;
const PATIENCE: usize = 260;

impl Land {
    /// Pessoas que podem agir ou ser alvo. Criança nunca entra em trama, de nenhum lado.
    pub(crate) fn schemer(&self, i: usize) -> bool {
        self.people.get(i).is_some_and(|a| a.hp > 0 && a.adult)
    }
    fn at_ease(&self, i: usize) -> bool {
        let a = &self.people[i];
        self.schemer(i)
            && !self.jailed(i)
            && a.manual.is_empty()
            && !a.life.explicit_stop
            && a.walk.is_none()
            && a.hail_who.is_none()
            && a.dismantle.is_none()
            && a.life.pact.is_none()
            && a.life.shade.scheme.is_none()
            && !a.action.starts_with("Fugindo")
            && !(a.focus == "conversa" && a.until > self.tick)
    }
    /// Todas as possibilidades desta pessoa agora, das mais às menos prováveis (até 8).
    pub(crate) fn chances(&self, i: usize) -> Vec<Chance> {
        if !self.schemer(i) || self.jailed(i) {
            return vec![];
        }
        let temper = Temper::of(&self.people[i]);
        let mut all = conflict::chances(self, i, &temper);
        all.extend(power::chances(self, i, &temper));
        all.retain(|c| c.weight > 0 && c.target != i && self.schemer(c.target));
        for c in &mut all {
            c.weight = guide::sway(self, i, c, &temper);
        }
        all.retain(|c| c.weight > 0);
        all.sort_by_key(|c| std::cmp::Reverse(c.weight));
        all.truncate(8);
        // A vida pública entra à parte, para não disputar as oito vagas das tramas.
        let mut public = civic::chances(self, i, &temper);
        for c in &mut public {
            c.weight = guide::sway(self, i, c, &temper);
        }
        public.retain(|c| c.weight > 0);
        all.extend(public);
        let mut martial = war::chances(self, i, &temper);
        for c in &mut martial {
            c.weight = guide::sway(self, i, c, &temper);
        }
        martial.retain(|c| c.weight > 0);
        all.extend(martial);
        all
    }
    /// Formato para Jev e GPT. O id é estável dentro da mesma consulta: "roubar:Davi".
    pub(crate) fn chances_view(&self, i: usize) -> Value {
        if !self.at_ease(i) {
            return json!([]);
        }
        json!(self.chances(i).iter().map(|c| json!({
            "id": format!("{}:{}", c.act, self.people[c.target].name),
            "ato": meaning(c.act), "com": self.people[c.target].name,
            "porque": c.why, "inclinacao": c.weight,
        })).collect::<Vec<_>>())
    }
    /// Resposta da IA externa: "roubar:Davi" ou "nada". Só vale se ainda for possível.
    pub(crate) fn choose_chance(&mut self, i: usize, id: &str, by: &str) -> bool {
        if i < self.people.len() {
            self.people[i].life.shade.minded = self.tick;
        }
        if !self.at_ease(i) {
            return false;
        }
        self.people[i].life.shade.next = self.tick + PONDER;
        let Some((act, name)) = id.split_once(':') else {
            return false;
        };
        let Some(c) = self
            .chances(i)
            .into_iter()
            .find(|c| c.act == act && self.people[c.target].name == name)
        else {
            return false;
        };
        self.begin(i, c, by)
    }
    /// Anota na memória algo que a pessoa não contaria a ninguém.
    pub(crate) fn confide(&mut self, i: usize, text: &str) {
        let t = self.tick;
        self.people[i].note(t, &format!("{SECRET}{text}"));
    }
    pub(crate) fn begin(&mut self, i: usize, c: Chance, by: &str) -> bool {
        let (t, target) = (self.tick, self.people[c.target].name.clone());
        let a = &mut self.people[i];
        a.trace(t, &format!("{SECRET}Tramei {} · {target} · {}", c.act, c.why));
        if war::is_war(c.act) {
            return war::act(self, i, c.target, c.act);
        }
        // Votar, propor, publicar e afins não exigem caminhar.
        if civic::is_civic(c.act) && !civic::walks(c.act) {
            return civic::act(self, i, c.target, c.act);
        }
        a.life.shade.scheme = Some(Scheme {
            act: c.act.into(),
            target,
            why: c.why,
            by: by.into(),
            since: t,
            until: t + PATIENCE,
        });
        true
    }
    /// Um passo das tramas. Chamado uma vez por tick em `Land::step`.
    pub(super) fn schemes(&mut self) {
        let t = self.tick;
        conflict::upkeep(self);
        power::upkeep(self);
        civic::upkeep(self);
        war::upkeep(self);
        for i in 0..self.people.len() {
            if self.people[i].life.shade.scheme.is_some() {
                self.pursue(i);
            } else if t.is_multiple_of(5) && self.at_ease(i) && self.keep_word(i) {
            } else if t >= self.people[i].life.shade.next && self.at_ease(i) {
                self.ponder(i);
            }
        }
    }
    /// Quem topou o conselho de quem o criou cumpre assim que houver como, sem sorteio
    /// e sem esperar o modelo externo. O que não dá ainda fica guardado até dar.
    fn keep_word(&mut self, i: usize) -> bool {
        // Guerra se aconselha a quem lidera, seja quem for o jogador que fala; aceitar é com ele.
        let pending = |t: &Tip| (t.from.is_empty() || t.act == war::DECLARE) && !t.against && !t.tried;
        if !self.people[i].life.shade.tips.iter().any(pending) {
            return false;
        }
        let Some(c) = self
            .chances(i)
            .into_iter()
            .find(|c| guide::vowed(self, i, c))
        else {
            return false;
        };
        let target = self.people[c.target].name.clone();
        for tip in &mut self.people[i].life.shade.tips {
            if pending(tip) && guide::covers(tip, c.act, &target) {
                tip.tried = true;
            }
        }
        self.begin(i, c, "jogador")
    }
    /// IA local: sorteio pesado, com "nada" sempre forte. Com modelo externo, espera por ele.
    fn ponder(&mut self, i: usize) {
        let t = self.tick;
        let jitter = chaos(self.seed, t, i) % (PONDER / 2);
        let first = self.people[i].life.shade.next == 0;
        let minded = self.people[i].life.shade.minded;
        if minded > 0 && t < minded + SILENCE {
            self.people[i].life.shade.next = minded + SILENCE;
            return;
        }
        self.people[i].life.shade.next = t + PONDER * 3 / 4 + jitter;
        if first {
            return;
        }
        // Peso 1 é possível, mas só acontece com conselho ou decisão de um modelo externo.
        let mut all = self.chances(i);
        // Declarar guerra nunca sai de sorteio: só de conselho aceito ou de um modelo externo.
        all.retain(|c| c.weight > 1 && c.act != war::DECLARE);
        // Vida pública primeiro, com "nada" mais fraco: é o que faz o vale andar sozinho.
        let (public, all): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| civic::is_civic(c.act));
        let sum: usize = public.iter().map(|c| c.weight as usize).sum();
        let mut roll = chaos(self.seed ^ 0xc1f1c, t, i) % (sum + 50);
        for c in public {
            let w = c.weight as usize;
            if roll < w {
                let by = if guide::urged(self, i, &c) { "jogador" } else { "local" };
                self.begin(i, c, by);
                return;
            }
            roll -= w;
        }
        let total: usize = all.iter().map(|c| c.weight as usize).sum();
        // Peso de não fazer nada: gente comum quase sempre segue a vida.
        let mut roll = chaos(self.seed ^ 0x5eed, t, i) % (total + 160);
        for c in all {
            let w = c.weight as usize;
            if roll < w {
                let by = if guide::urged(self, i, &c) { "jogador" } else { "local" };
                self.begin(i, c, by);
                return;
            }
            roll -= w;
        }
    }
    fn pursue(&mut self, i: usize) {
        let t = self.tick;
        let s = self.people[i].life.shade.scheme.clone().unwrap();
        let j = self
            .people
            .iter()
            .position(|p| p.name == s.target && p.hp > 0 && p.adult);
        let quit = !self.schemer(i)
            || self.jailed(i)
            || t >= s.until
            || !self.people[i].manual.is_empty()
            || self.people[i].life.explicit_stop;
        let Some(j) = j.filter(|_| !quit) else {
            let a = &mut self.people[i];
            a.life.shade.scheme = None;
            if a.seek == s.target {
                a.seek.clear();
                a.seek_cell = None;
                a.until = t;
            }
            return;
        };
        if self.people[i].action.starts_with("Fugindo") {
            return;
        }
        // Fome, sede e sono vêm antes da trama: solta a caminhada e deixa a vida agir.
        // Exceção: quem vai roubar com fome está justamente indo atrás de comida.
        let body = &self.people[i];
        let starving = s.act == "roubar" && body.thirst < 55 && body.energy >= 18;
        if !body.guide_ready() && !starving {
            let a = &mut self.people[i];
            if a.seek == s.target {
                a.seek.clear();
                a.seek_cell = None;
                a.focus.clear();
                a.until = t;
            }
            return;
        }
        // `seek_friend` para a 2 casas; exigir menos deixaria a pessoa parada até desistir.
        if distance(self.people[i].pos, self.people[j].pos) > 2 {
            // Reaproveita a caminhada até uma pessoa (`guide_seeks`).
            let dest = self.people[j].pos;
            let a = &mut self.people[i];
            a.seek = s.target;
            a.seek_cell = None;
            // `guide_seeks` ignora quem tem fome; sem destino a pessoa ficaria parada.
            a.target = Some(dest);
            a.focus = "encontrar".into();
            a.until = t + 40;
            return;
        }
        {
            let a = &mut self.people[i];
            a.life.shade.scheme = None;
            a.seek.clear();
            a.seek_cell = None;
            a.focus.clear();
            a.until = t;
        }
        if !civic::act(self, i, j, &s.act) && !conflict::act(self, i, j, &s) {
            power::act(self, i, j, &s);
        }
    }
    /// Registra o que aconteceu. `known` diz se o vale sabe o autor.
    pub(crate) fn tell(&mut self, act: &str, i: usize, j: usize, ok: bool, known: bool, text: String) {
        self.plots.events.push_front(Event {
            at: self.tick,
            pos: self.people[j].pos,
            act: act.into(),
            who: self.people[i].name.clone(),
            target: self.people[j].name.clone(),
            text,
            known,
            ok,
        });
        self.plots.events.truncate(EVENTS);
        civic::witnessed(self, act, i, ok, known);
    }
    /// Adultos vivos que viram a cena entre `i` e `j`.
    pub(crate) fn witnesses(&self, i: usize, j: usize) -> Vec<usize> {
        (0..self.people.len())
            .filter(|&k| k != i && k != j && self.schemer(k) && self.can_hear(k, j))
            .collect()
    }
    /// O que a tela recebe. `me` vê os próprios segredos; dos outros, só o que o vale sabe.
    pub(crate) fn plots_view(&self, me: Option<usize>) -> Value {
        let mine = me.map(|i| self.people[i].name.as_str()).unwrap_or("");
        let events: Vec<_> = self.plots.events.iter().take(24).map(|e| {
            let open = e.known || e.who == mine;
            json!({"at": e.at, "pos": e.pos, "act": e.act, "target": e.target, "ok": e.ok,
                "known": open, "who": if open { e.who.as_str() } else { "" },
                "text": if open { e.text.clone() } else { guide::veiled(e) }})
        }).collect();
        let gangs: Vec<_> = self.plots.gangs.iter().map(|(name, g)| json!({
            "name": name, "boss": g.boss, "members": g.members, "grip": g.grip,
            "spots": province::spots(self, g.members.iter().chain([&g.boss])),
            "vault": (g.members.iter().any(|m| m == mine) || g.boss == mine).then_some(g.vault),
            "stash": (g.members.iter().any(|m| m == mine) || g.boss == mine).then_some(&g.stash),
        })).collect();
        json!({"events": events, "gangs": gangs, "civic": self.civic_view(), "wars": self.wars_view(),
            "mine": me.map(|i| self.chances_view(i))})
    }
}
/// Sorteio determinístico: mesma semente, mesmo vale.
pub(crate) fn chaos(seed: u32, t: usize, i: usize) -> usize {
    let mut n = (seed as u64) ^ ((t as u64) << 20) ^ ((i as u64 + 1) * 0x9E37_79B9);
    n = (n ^ (n >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((n ^ (n >> 31)) >> 1) as usize
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn children_never_take_part() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w.add("Davi", 1, 1);
        w.people[1].adult = false;
        w.people[1].pos = w.people[0].pos;
        assert!(w.chances(0).iter().all(|c| c.target != 1));
        assert!(w.chances(1).is_empty());
        assert!(!w.choose_chance(0, "matar:Davi", "teste"));
    }
    #[test]
    fn external_choice_must_be_possible() {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        assert!(!w.choose_chance(0, "roubar:Ninguém", "teste"));
        assert!(!w.choose_chance(0, "nada", "teste"));
        assert!(w.people[0].life.shade.scheme.is_none());
    }
}
