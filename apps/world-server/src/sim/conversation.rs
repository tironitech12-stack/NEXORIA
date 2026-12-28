use super::atlas;
use super::projects;
use super::*;

impl Person {
    pub fn talk(&mut self, msg: &str, t: usize) {
        if !self.adult && !self.parents.is_empty() {
            let reply = self.child_reply();
            self.hear(format!(
                "{:02}:{:02}  Você  ·  {msg}\n{}  ·  IA local  ·  {reply}",
                t / 60 % 24,
                t % 60,
                self.name
            ));
            self.note(t, "Recebi um conselho.");
            return;
        }
        let folded = fold(msg);
        let previous = self.last_user_text();
        let reply = self
            .housing_chat(&folded, t)
            .or_else(|| self.dismantle_request(msg))
            .or_else(|| self.creation_request(msg))
            .or_else(|| self.recognize(msg))
            .unwrap_or_else(|| self.answer(&folded, previous.as_deref(), t));
        self.hear(format!(
            "{:02}:{:02}  Você  ·  {msg}\n{}  ·  IA local  ·  {reply}",
            t / 60 % 24,
            t % 60,
            self.name
        ));
        self.note(t, "Recebi um conselho.")
    }

    fn last_user_text(&self) -> Option<String> {
        self.chat.front().and_then(|entry| {
            entry
                .split_once("Você  ·  ")
                .and_then(|(_, rest)| rest.split_once('\n'))
                .map(|(msg, _)| fold(msg))
        })
    }

    fn answer(&mut self, s: &str, previous: Option<&str>, t: usize) -> String {
        let mut ask = Ask::read(s);
        if ask.is_follow_up()
            && let Some(prev) = previous
        {
            ask.absorb_follow_up(prev, s);
        }
        self.apply_advice(&ask, s, t);

        if wants_dismantle(s) {
            return self.reply_dismantle();
        }
        if ask.cave {
            return self.reply_cave(s);
        }
        if let Some(reply) = self.reply_seek(s) {
            return reply;
        }
        if ask.price {
            if !self.has_shop()
                && ask.project
                && let Some(reply) = self.reply_project(&ask, s, t)
            {
                return reply;
            }
            return self.reply_price();
        }
        if ask.money {
            return self.reply_money();
        }
        if let Some(reply) = self.reply_project(&ask, s, t) {
            return reply;
        }
        if ask.greeting && ask.topics() <= 1 {
            return self.reply_greeting();
        }
        if ask.thanks && ask.topics() <= 1 {
            return self.reply_thanks();
        }
        if ask.who && ask.topics() <= 2 {
            return self.reply_who();
        }
        if ask.needs {
            return self.reply_needs();
        }
        if ask.why && (ask.action || ask.topics() <= 2) {
            return self.reply_why();
        }
        if ask.where_q
            && let Some(reply) = self.reply_where(&ask)
        {
            return reply;
        }

        let mut parts = Vec::new();
        if ask.status || ask.health {
            parts.push(self.reply_status(ask.health));
        }
        if ask.hunger {
            parts.push(self.reply_hunger());
        }
        if ask.thirst {
            parts.push(self.reply_thirst());
        }
        if ask.energy {
            parts.push(self.reply_energy());
        }
        if ask.fear {
            parts.push(self.reply_fear());
        }
        if ask.weather {
            parts.push(self.reply_weather(t));
        }
        if ask.action {
            parts.push(self.reply_action());
        }
        if ask.goal {
            parts.push(self.reply_goal());
        }
        if ask.bag {
            parts.push(self.reply_bag());
        }
        if ask.tools {
            parts.push(self.reply_tools());
        }
        if ask.shelter {
            parts.push(self.reply_shelter());
        }
        if ask.fire {
            parts.push(self.reply_fire());
        }
        if ask.map {
            parts.push(self.reply_map());
        }
        if ask.belief {
            parts.push(self.reply_belief());
        }
        if ask.skills {
            parts.push(self.reply_skills());
        }
        if ask.memory {
            parts.push(self.reply_memory(s));
        }
        if ask.people {
            parts.push(self.reply_people());
        }
        if ask.carpentry {
            parts.push(self.reply_carpentry());
        }
        if let Some(reply) = self.reply_advice(&ask) {
            parts.push(reply);
        }
        if !parts.is_empty() {
            return join_reply(&parts);
        }
        if ask.question {
            return self.reply_unknown_question();
        }
        self.reply_listen()
    }

    fn apply_advice(&mut self, ask: &Ask, s: &str, t: usize) {
        if ask.thirst {
            self.hint = t + 45;
        }
        if ask.advice_wood {
            self.focus = "madeira".into();
            self.until = t + 150;
        } else if ask.advice_hunt && !self.avoids_hunt() {
            self.focus = "caçar".into();
            self.until = t + 150;
        } else if ask.advice_explore {
            self.focus = "explorar".into();
            self.until = t + 150;
        } else if ask.advice_mine {
            self.focus = "minerar".into();
            self.until = t + 150;
        }
        if ask.cave && !(self.cave_seen || self.seen_cave()) {
            self.focus = "caverna".into();
            self.until = t + 220;
            self.target = mentioned_cell(s).map(cell_spot);
        } else if ask.cave
            && (s.contains("explor")
                || s.contains("vamos")
                || s.contains("olha")
                || has_word(s, "ver")
                || has_word(s, "veja"))
        {
            self.focus = "explorar".into();
            self.until = t + 180;
        }
    }

    fn reply_seek(&self, s: &str) -> Option<String> {
        let going = [
            "vá até",
            "va ate",
            "vá para",
            "va para",
            "procure",
            "encontre",
            "encontrar",
            "setor",
            "célula",
            "celula",
            "vá ao",
            "va ao",
        ]
        .iter()
        .any(|k| s.contains(k));
        if !going {
            return None;
        }
        if let Some(cell) = atlas::parse_cell(s) {
            return Some(format!(
                "Vou tentar chegar ao setor {}. Se o corpo pedir água, comida ou descanso, isso vem antes.",
                atlas::cell_name(cell)
            ));
        }
        for name in self.ties.keys() {
            if s.contains(&fold(name)) {
                return Some(format!(
                    "Vou procurar {name} no vale. Quando chegar perto, posso conversar, ensinar ou trocar."
                ));
            }
        }
        Some(
            "Vou procurar essa pessoa no vale. Quando estivermos perto, posso interagir com ela."
                .into(),
        )
    }

    fn reply_cave(&self, s: &str) -> String {
        if self.cave_seen || self.seen_cave() {
            format!(
                "Conheço a caverna. Lá dentro há veios de minério, cogumelos e água subterrânea. Agora estou {}.",
                self.action.to_lowercase()
            )
        } else {
            match mentioned_cell(s).map(cell_spot) {
                Some(dest) => format!(
                    "Ainda não vi essa caverna. Fiquei curioso e vou até {} olhar o que tem lá.",
                    atlas::pos_name(dest)
                ),
                None => {
                    "Ainda não vi essa caverna. Fiquei curioso e vou procurar a entrada.".into()
                }
            }
        }
    }

    fn reply_project(&mut self, ask: &Ask, s: &str, t: usize) -> Option<String> {
        if ask.project {
            return self.project_chat(s, t);
        }
        if ask.shelter
            && s.contains("casa")
            && (self.stage() >= 1 || self.home.is_some() && self.axe)
        {
            return self.project_chat(s, t);
        }
        None
    }

    fn reply_greeting(&self) -> String {
        format!(
            "Oi. Sou {}. Estou {} e me sinto {}. {}",
            self.name,
            self.action.to_lowercase(),
            self.life.feeling().to_lowercase(),
            self.need_clause()
        )
    }

    fn reply_thanks(&self) -> String {
        format!(
            "De nada. Continuo em {} porque {}.",
            self.action.to_lowercase(),
            self.life.cause.to_lowercase()
        )
    }

    fn child_reply(&self) -> String {
        let kin = if self.parents.len() >= 2 {
            format!(
                "Sou {} de {} e {}.",
                if self.sex == 1 { "filha" } else { "filho" },
                self.parents[0],
                self.parents[1]
            )
        } else {
            "Ainda estou crescendo com minha família.".into()
        };
        let taste = if self.tastes.is_empty() {
            "Ainda estou descobrindo do que gosto.".into()
        } else {
            format!("Gosto de {}.", self.tastes.join(", "))
        };
        format!(
            "{kin} Tenho {} anos e estou na fase de {}. {taste}",
            self.life.age,
            match self.stage {
                0 => "recém-nascido",
                1 => "bebê",
                2 => "criança",
                _ => "jovem",
            }
        )
    }

    fn reply_who(&self) -> String {
        let goal = goal_name(self.life.identity.goal);
        let value = value_name(self.life.identity.value);
        let sex = if self.sex == 1 { "mulher" } else { "homem" };
        let mut text = format!(
            "Sou {}, {} de {} anos. Meu objetivo é {} e valorizo {}.",
            self.name, sex, self.life.age, goal, value
        );
        if !self.life.identity.belief.is_empty() {
            text.push_str(&format!(" Acredito que {}.", self.life.identity.belief));
        }
        if !self.prompt.trim().is_empty() {
            text.push_str(&format!(" Sobre mim: {}", self.prompt.trim()));
        }
        if !self.life.specialty.is_empty() {
            text.push_str(&format!(
                " Tenho prática em {}.",
                self.life.specialty.to_lowercase()
            ));
        }
        text
    }

    fn reply_needs(&self) -> String {
        let mut needs = Vec::new();
        if self.hp < 70 || self.life.pain > 20 {
            needs.push(format!("cuidar da saúde, que está em {}%", self.hp));
        }
        if self.thirst >= 40 {
            needs.push(format!("beber água, sede em {}%", self.thirst));
        }
        if self.hunger >= 40 {
            needs.push(format!("comer, fome em {}%", self.hunger));
        }
        if self.energy < 30 || self.life.sleep > 70 {
            needs.push("descansar".into());
        }
        if self.home.is_none() {
            needs.push("um abrigo".into());
        } else if !self.fire {
            needs.push("fogo para me aquecer".into());
        }
        if needs.is_empty() {
            format!(
                "Por agora estou estável. Sigo em {} porque {}.",
                self.action.to_lowercase(),
                self.life.cause.to_lowercase()
            )
        } else {
            format!("Agora eu preciso de {}.", join_pt(&needs))
        }
    }

    fn reply_why(&self) -> String {
        if self.action.contains("Colet") || self.action.contains("Buscando") {
            format!("{} {}", cognition::motive(self), self.need_clause())
        } else {
            format!(
                "Estou {} porque {}. {}",
                self.action.to_lowercase(),
                self.life.cause.to_lowercase(),
                self.need_clause(),
            )
        }
    }

    fn reply_where(&self, ask: &Ask) -> Option<String> {
        if ask.thirst {
            return Some(self.reply_place("água", |c| c.water > 0, "rio"));
        }
        if ask.hunger {
            return Some(self.reply_place("fruta", |c| c.fruit > 0, "fruta"));
        }
        if ask.advice_wood || ask.carpentry {
            return Some(self.reply_place("madeira", |c| c.wood > 0, "árvore"));
        }
        if ask.advice_mine {
            return Some(self.reply_place("pedra", |c| c.stone > 0, "pedra"));
        }
        if ask.cave {
            return Some(self.reply_place("caverna", |c| c.cave > 0, "caverna"));
        }
        if ask.map || ask.shelter {
            return Some(format!(
                "Estou na célula {}. {}",
                atlas::pos_name(self.pos),
                self.reply_map()
            ));
        }
        None
    }

    fn reply_place(&self, label: &str, pred: impl Fn(&atlas::Cell) -> bool, noun: &str) -> String {
        let here = atlas::pos_name(self.pos);
        let known: Vec<_> = self
            .atlas
            .iter()
            .enumerate()
            .filter(|(_, cell)| cell.seen && pred(cell))
            .map(|(id, _)| atlas::cell_name(id))
            .collect();
        if known.is_empty() {
            if label == "água" {
                format!(
                    "Ainda não marquei {noun} no mapa. Bebo no rio quando encontro água. Estou em {here}, com sede em {}%.",
                    self.thirst
                )
            } else {
                format!(
                    "Ainda não registrei {label} no mapa. Estou em {here} e continuo procurando."
                )
            }
        } else {
            let shown = known.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
            if label == "água" {
                format!(
                    "Vi {noun} nas células {shown}. Estou em {here}. Minha sede está em {}%.",
                    self.thirst
                )
            } else {
                format!("Vi {label} nas células {shown}. Estou em {here}.")
            }
        }
    }

    fn reply_status(&self, health_focus: bool) -> String {
        if health_focus {
            format!(
                "Sinto {}. Saúde {}%, dor {}%, sono {}%, higiene {}%. {}",
                self.life.feeling().to_lowercase(),
                self.hp,
                self.life.pain,
                self.life.sleep,
                self.life.hygiene,
                if self.sick {
                    "Estou doente."
                } else if self.life.wound > 0 {
                    "Ainda tenho um ferimento."
                } else {
                    "O corpo está aguentando o vale."
                }
            )
        } else {
            format!(
                "Estou {}. Saúde {}%, fome {}%, sede {}%, energia {}%. Agora estou {}.",
                self.life.feeling().to_lowercase(),
                self.hp,
                self.hunger,
                self.thirst,
                self.energy,
                self.action.to_lowercase()
            )
        }
    }

    fn reply_hunger(&self) -> String {
        let meat = self.goods.get("Carne").copied().unwrap_or(0);
        let food = if meat > 0 {
            format!("{} frutas e {} carnes", self.bag[0], meat)
        } else {
            format!("{} frutas", self.bag[0])
        };
        if self.hunger >= 50 {
            format!(
                "Estou com fome, em {}%. Tenho {food}. Preciso comer logo.",
                self.hunger
            )
        } else if self.bag[0] == 0 && meat == 0 {
            format!(
                "A fome está em {}% e não tenho comida. Vou precisar procurar alimento.",
                self.hunger
            )
        } else {
            format!("A fome está em {}%. Tenho {food}.", self.hunger)
        }
    }

    fn reply_thirst(&self) -> String {
        if self.thirst >= 55 {
            format!(
                "Estou com sede, em {}%. Vou ao rio beber água.",
                self.thirst
            )
        } else {
            format!(
                "A sede está em {}%. Quando apertar, vou ao rio. Seu conselho me lembrou da água.",
                self.thirst
            )
        }
    }

    fn reply_energy(&self) -> String {
        let rest = if self.home.is_some() {
            "Posso descansar no abrigo."
        } else {
            "Sem abrigo, o descanso rende menos."
        };
        format!(
            "Minha energia está em {}% e o sono em {}%. {rest}",
            self.energy, self.life.sleep
        )
    }

    fn reply_fear(&self) -> String {
        if self.life.fear > 35 || self.action == "Fugindo do lobo" {
            format!(
                "Estou com medo. O medo está em {}%. {}",
                self.life.fear,
                if self.action == "Fugindo do lobo" {
                    "Há um lobo perto e estou fugindo."
                } else {
                    "Ainda estou alerta."
                }
            )
        } else {
            format!(
                "Não estou com medo agora. Me sinto {}.",
                self.life.feeling().to_lowercase()
            )
        }
    }

    fn reply_weather(&self, t: usize) -> String {
        let (rain, air) = life::weather(t);
        format!(
            "{} Faz {} °C no vale. Meu corpo está em {:.1} °C{}.",
            if rain {
                "Está chovendo."
            } else {
                "O tempo está firme."
            },
            air,
            self.life.temperature as f32 / 10.0,
            if self.clothes {
                " e estou com roupa"
            } else {
                ""
            }
        )
    }

    fn reply_action(&self) -> String {
        format!(
            "Agora estou {}. Motivo: {}.",
            self.action.to_lowercase(),
            self.life.cause
        )
    }

    fn reply_goal(&self) -> String {
        let mut text = format!(
            "Quero {}. Minha prioridade agora é {}.",
            goal_name(self.life.identity.goal),
            if self.until > 0 && !self.focus.is_empty() {
                self.focus.clone()
            } else {
                self.action.to_lowercase()
            }
        );
        if self.business.goal > self.business.sites.len() {
            text.push_str(&format!(
                " Meu projeto é {}.",
                projects::PLANS[self.business.goal - 1].title
            ));
        }
        if let Some(idea) = &self.business.idea {
            if matches!(self.focus.as_str(), "ficar" | "pescar" | "descansar") {
                text.push_str(&format!(
                    " Deixei {} de lado por agora, porque escolhi outro rumo.",
                    idea.name
                ));
            } else {
                text.push_str(&format!(" Agora quero terminar {}.", idea.name));
            }
        } else if let Some(wish) = &self.business.wish {
            if self.focus == "construir" {
                text.push_str(&format!(" Quero construir {wish}."));
            }
        } else if self.focus == "pescar" {
            text.push_str(" Quero pescar e viver perto do rio.");
        } else if matches!(self.focus.as_str(), "ficar" | "descansar") {
            text.push_str(" Por agora prefiro ficar no meu ritmo.");
        }
        text
    }

    fn reply_bag(&self) -> String {
        let mut items = vec![
            format!("{} moedas", self.coins),
            format!("{} frutas", self.bag[0]),
            format!("{} toras", self.bag[1]),
            format!("{} fibras", self.bag[2]),
            format!("{} pedras", self.stone),
        ];
        for (name, n) in &self.goods {
            if *n > 0 {
                items.push(format!("{n} {}", name.to_lowercase()));
            }
        }
        format!("No inventário tenho {}.", join_pt(&items))
    }

    fn reply_tools(&self) -> String {
        let mut tools = Vec::new();
        if self.knife {
            tools.push("faca".into());
        }
        if self.axe {
            tools.push("machado".into());
        }
        for tool in &self.tools {
            tools.push(tool.to_lowercase());
        }
        if self.needle {
            tools.push("agulha de osso".into());
        }
        if tools.is_empty() {
            if self.stone >= 2 {
                "Ainda não tenho ferramenta. Quero lascar uma pedra para fazer uma faca.".into()
            } else {
                "Ainda não tenho ferramenta. Preciso juntar pedras e testar uma borda afiada."
                    .into()
            }
        } else {
            format!("Já sei usar {}.", join_pt(&tools))
        }
    }

    fn reply_dismantle(&self) -> String {
        if !self.skill {
            "Ainda não sei desmontar uma cabana. Preciso entender as amarras primeiro.".into()
        } else if self.stage() >= 1 {
            "Consigo desmontar a cabana antiga. Se ela ainda estiver de pé, guardo 2 toras e 1 fibra.".into()
        } else if self.home.is_some() {
            "A cabana ainda é meu abrigo. A cabana antiga só sai se houver outra de pé.".into()
        } else {
            "Consigo desmontar uma cabana antiga e guardar 2 toras e 1 fibra, se ela ainda estiver de pé.".into()
        }
    }

    fn reply_shelter(&self) -> String {
        if let Some(home) = housing::TIERS.get((self.lodge.level as usize).wrapping_sub(2)) {
            format!(
                "Moro bem: {}, melhor que a cabana.",
                home.title.to_lowercase()
            )
        } else if self.stage() >= 1 {
            "Já tenho uma casa de madeira, melhor que a cabana.".into()
        } else if self.home.is_some() {
            format!(
                "Tenho uma cabana{}. Para a casa de madeira ainda preciso de tábuas, toras e fibras. Agora tenho {} tábuas, {} toras e {} fibras.",
                if self.floor { " com assoalho" } else { "" },
                self.boards(),
                self.bag[1],
                self.bag[2]
            )
        } else if self.skill {
            format!(
                "Sei fazer uma cabana. Tenho {} toras e {} fibras.",
                self.bag[1], self.bag[2]
            )
        } else {
            "Ainda não tenho abrigo. Primeiro preciso descobrir como amarrar os galhos.".into()
        }
    }

    fn reply_fire(&self) -> String {
        if self.fire {
            format!(
                "O fogo está aceso e ainda rende cerca de {} minutos. Preciso repor lenha antes que apague.",
                self.fire_fuel
            )
        } else if self.hearth {
            format!(
                "O fogo apagou. Preciso de 2 lenha e 1 lasca para acender de novo. Tenho {} lenha.",
                self.goods.get("Lenha").copied().unwrap_or(0)
            )
        } else if self.home.is_none() {
            "Ainda não tenho abrigo, então o fogo fica para depois da cabana.".into()
        } else {
            format!(
                "Ainda não acendi o fogo. Preciso de pedras, lenha e lasca. Tenho {} pedras e {} lenha.",
                self.stone,
                self.goods.get("Lenha").copied().unwrap_or(0)
            )
        }
    }

    fn reply_map(&self) -> String {
        let here = atlas::pos_name(self.pos);
        let known = self.atlas.iter().filter(|c| c.seen).count();
        let detail = self
            .atlas
            .get(atlas::cell_id(self.pos))
            .filter(|c| c.seen)
            .map(atlas::summary)
            .unwrap_or_else(|| "ainda estou reconhecendo o terreno".into());
        format!("Estou na célula {here}, onde vi {detail}. Já registrei {known} células do vale.")
    }

    fn reply_belief(&self) -> String {
        if self.life.identity.belief.is_empty() {
            format!(
                "Ainda não escrevi uma crença. Valorizo {}.",
                value_name(self.life.identity.value)
            )
        } else {
            format!(
                "Acredito que {}. Isso combina com o valor de {}.",
                self.life.identity.belief,
                value_name(self.life.identity.value)
            )
        }
    }

    fn reply_skills(&self) -> String {
        if self.life.skills.is_empty() {
            "Ainda estou nos primeiros passos. Observo, testo e só então firmo uma técnica.".into()
        } else {
            let list = self
                .life
                .skills
                .iter()
                .map(|(name, n)| format!("{} ({n})", name.to_lowercase()))
                .collect::<Vec<_>>();
            let extra = if self.life.specialty.is_empty() {
                String::new()
            } else {
                format!(
                    " Minha prática mais firme é {}.",
                    self.life.specialty.to_lowercase()
                )
            };
            format!("Venho praticando {}.{extra}", join_pt(&list))
        }
    }

    fn reply_memory(&self, s: &str) -> String {
        // Só o próprio jogador ouve o que comprometeria a pessoa.
        let safe = |line: &str| {
            !line.contains(schemes::SECRET) && (self.player || !schemes::guide::private(line))
        };
        let hit = self
            .life
            .milestones
            .iter()
            .filter(|m| safe(&m.2))
            .find(|(_, _, text)| {
                let folded = fold(text);
                s.split_whitespace()
                    .filter(|w| w.len() > 3)
                    .any(|w| folded.contains(w))
            });
        if let Some((_, pos, text)) =
            hit.or_else(|| self.life.milestones.iter().find(|m| safe(&m.2)))
        {
            format!("Lembro disto, na célula {}: {text}", atlas::pos_name(*pos))
        } else if let Some(event) = self
            .log
            .iter()
            .find(|line| !line.contains("Recebi um conselho") && safe(line))
        {
            format!("Do diário recente: {event}")
        } else {
            "Ainda estou conhecendo a região. Pouca coisa ficou marcada.".into()
        }
    }

    fn reply_people(&self) -> String {
        if !self.company.is_empty() {
            let names: Vec<String> = self
                .company
                .iter()
                .filter_map(|p| p.get("nome").and_then(|v| v.as_str()).map(str::to_string))
                .collect();
            let known: Vec<String> = self
                .company
                .iter()
                .filter(|p| {
                    p.get("conhecido")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                })
                .filter_map(|p| {
                    let name = p.get("nome")?.as_str()?;
                    let cell = p.get("setor").and_then(|v| v.as_str()).unwrap_or("?");
                    let n = p.get("encontros").and_then(|v| v.as_u64()).unwrap_or(0);
                    Some(format!("{name} no setor {cell}, {n} encontro(s)"))
                })
                .collect();
            let near = self.company.iter().any(|p| {
                p.get("perto").and_then(|v| v.as_bool()).unwrap_or(false)
                    || p.get("avistado").and_then(|v| v.as_bool()).unwrap_or(false)
            });
            let caution = self.traits[4];
            let social = self.life.identity.points[8];
            let stance = if !self.life.partners.is_empty() {
                format!("Tenho parceria com {}.", join_pt(&self.life.partners))
            } else if caution >= 2 && social <= 2 {
                "Ainda meço se vale a pena me aproximar. Uma aliança pode ajudar, mas também pode me distrair ou me colocar em risco.".into()
            } else if social >= 3 {
                "Uma parceria pode render troca, ensino e ajuda no trabalho, se a confiança crescer.".into()
            } else {
                "Posso ganhar com uma aliança, mas ainda observo o jeito de cada um.".into()
            };
            let seen = if known.is_empty() {
                format!("Há outro habitante no vale: {}.", join_pt(&names))
            } else {
                format!("Já cruzei com {}.", join_pt(&known))
            };
            let place = if near {
                "Alguém está perto o bastante para eu notar."
            } else {
                "Agora não estou lado a lado com essa pessoa."
            };
            return format!("{seen} {place} {stance}");
        }
        if let Some(teacher) = &self.life.teacher {
            return format!("Aprendi as amarras com {teacher}.");
        }
        if !self.life.partners.is_empty() {
            return format!("Tenho parceria com {}.", join_pt(&self.life.partners));
        }
        if let Some((name, n)) = self.ties.iter().max_by_key(|(_, n)| *n) {
            format!("Já cruzei com {name} {n} vez(es). Ainda estou formando laços.")
        } else {
            "Ainda não formei parceria com ninguém neste vale.".into()
        }
    }

    fn reply_carpentry(&self) -> String {
        if self.axe {
            format!(
                "Tenho {} toras e {} tábuas. Com o machado, uma tora vira três tábuas e uma lasca.",
                self.bag[1],
                self.boards()
            )
        } else {
            "Preciso de um machado antes de abrir as toras em tábuas.".into()
        }
    }

    fn reply_advice(&self, ask: &Ask) -> Option<String> {
        if ask.advice_hunt && self.avoids_hunt() {
            return Some(
                "Prefiro não caçar. Posso buscar fruta, fibra e outros recursos do vale.".into(),
            );
        }
        if ask.advice_wood {
            return Some(format!(
                "Vou considerar a madeira. Tenho {} toras e agora estou {}.",
                self.bag[1],
                self.action.to_lowercase()
            ));
        }
        if ask.advice_hunt {
            return Some(format!(
                "Vou considerar a caça. {}",
                if self.has("Lança") || self.has("Arco") {
                    "Já tenho arma para isso."
                } else {
                    "Ainda preciso de lança ou arco."
                }
            ));
        }
        if ask.advice_explore {
            return Some(format!(
                "Vou considerar explorar. Já registrei {} células e estou em {}.",
                self.atlas.iter().filter(|c| c.seen).count(),
                atlas::pos_name(self.pos)
            ));
        }
        if ask.advice_mine {
            return Some(format!(
                "Vou considerar a mineração. {}",
                if self.has("Picareta") {
                    format!(
                        "Tenho picareta e {} de minério.",
                        self.goods.get("Minério").copied().unwrap_or(0)
                    )
                } else {
                    "Ainda preciso fabricar uma picareta.".into()
                }
            ));
        }
        None
    }

    fn reply_unknown_question(&self) -> String {
        format!(
            "Pelo que sei agora, estou {} porque {}. {} {}",
            self.action.to_lowercase(),
            self.life.cause.to_lowercase(),
            self.need_clause(),
            cognition::self_view(self)
        )
    }

    fn reply_listen(&self) -> String {
        if self.action.contains("Colet") || self.action.contains("Buscando") {
            format!(
                "Ouvi você. {} {}",
                cognition::motive(self),
                self.voice_tail()
            )
        } else {
            format!(
                "Ouvi você. Continuo em {} porque {}. {}",
                self.action.to_lowercase(),
                self.life.cause.to_lowercase(),
                self.voice_tail()
            )
        }
    }

    fn need_clause(&self) -> String {
        if self.thirst >= 55 {
            format!("A sede está alta, em {}%.", self.thirst)
        } else if self.hunger >= 50 {
            format!("A fome está alta, em {}%.", self.hunger)
        } else if self.energy < 25 {
            format!("A energia está baixa, em {}%.", self.energy)
        } else if self.home.is_none() {
            "Ainda preciso de um abrigo.".into()
        } else {
            format!(
                "No momento me sinto {}.",
                self.life.feeling().to_lowercase()
            )
        }
    }

    fn voice_tail(&self) -> String {
        let prompt = fold(&self.prompt);
        if prompt.contains("cautel") {
            "Vou com cautela.".into()
        } else if prompt.contains("explor") || self.life.identity.goal == 1 {
            "Quero conhecer melhor o vale.".into()
        } else if self.traits[4] >= 2 {
            "Prefiro não me arriscar à toa.".into()
        } else {
            self.need_clause()
        }
    }

    pub(super) fn avoids_hunt(&self) -> bool {
        let prompt = fold(&self.prompt);
        prompt.contains("vegetarian")
            || prompt.contains("nao cacar")
            || prompt.contains("nao caçar")
            || prompt.contains("so pesca")
            || prompt.contains("so pesco")
            || self
                .tastes
                .iter()
                .any(|taste| fold(taste).contains("sem caca"))
    }
}

struct Ask {
    greeting: bool,
    thanks: bool,
    who: bool,
    status: bool,
    health: bool,
    hunger: bool,
    thirst: bool,
    energy: bool,
    fear: bool,
    weather: bool,
    action: bool,
    why: bool,
    goal: bool,
    needs: bool,
    bag: bool,
    tools: bool,
    shelter: bool,
    fire: bool,
    cave: bool,
    map: bool,
    belief: bool,
    skills: bool,
    memory: bool,
    people: bool,
    carpentry: bool,
    project: bool,
    money: bool,
    price: bool,
    advice_wood: bool,
    advice_hunt: bool,
    advice_explore: bool,
    advice_mine: bool,
    where_q: bool,
    question: bool,
}

impl Ask {
    fn read(s: &str) -> Self {
        Self {
            greeting: has_word(s, "oi")
                || has_word(s, "ola")
                || has_any(s, &["bom dia", "boa tarde", "boa noite", "eae", "e ai"]),
            thanks: has_any(s, &["obrigad", "valeu", "agradec"]),
            who: has_any(
                s,
                &[
                    "quem e voce",
                    "quem e vc",
                    "seu nome",
                    "personalidade",
                    "como voce e",
                    "fale de voce",
                ],
            ),
            status: has_any(
                s,
                &[
                    "como esta",
                    "como vai",
                    "tudo bem",
                    "como voce esta",
                    "como se sente",
                    "como ta",
                ],
            ),
            health: has_any(
                s,
                &[
                    "saude",
                    "sente",
                    "sentindo",
                    "dor",
                    "ferido",
                    "doente",
                    "ferimento",
                    "sono",
                    "higiene",
                ],
            ),
            hunger: has_any(
                s,
                &["fome", "comida", "comer", "fruta", "alimento", "carne"],
            ),
            thirst: has_any(s, &["agua", "sede", "beber", "rio", "sede"]),
            energy: has_any(s, &["energia", "cansad", "descans", "dormir", "exaust"]),
            fear: has_any(s, &["medo", "lobo", "perigo", "assust"]),
            weather: has_any(
                s,
                &["chuva", "chovendo", "clima", "frio", "calor", "temperatura"],
            ),
            action: has_any(
                s,
                &[
                    "fazendo",
                    "faz agora",
                    "plano",
                    "ocupad",
                    "trabalh",
                    "o que voce faz",
                    "o que esta fazendo",
                ],
            ),
            why: has_any(s, &["por que", "porque", "por quê", "motivo", "razao"]),
            goal: has_any(
                s,
                &["objetivo", "meta", "proposito", "o que voce quer", "planos"],
            ),
            needs: has_any(
                s,
                &[
                    "precisa",
                    "necessidade",
                    "o que falta",
                    "posso ajudar",
                    "como ajudar",
                ],
            ),
            bag: has_any(
                s,
                &[
                    "inventario",
                    "recursos",
                    "mochila",
                    "o que voce tem",
                    "estoque",
                    "itens",
                ],
            ),
            tools: has_any(
                s,
                &[
                    "ferrament",
                    "machado",
                    "faca",
                    "picareta",
                    "lanca",
                    "arco",
                    "arma",
                ],
            ),
            shelter: has_any(s, &["abrigo", "cabana", "casa", "moradia", "dormir"]),
            fire: has_any(s, &["fogo", "fogueira", "lareira", "lenha", "aquecer"]),
            cave: has_any(s, &["caverna", "gruta"]),
            map: has_any(
                s,
                &["mapa", "celula", "onde voce esta", "onde esta", "local"],
            ),
            belief: has_any(s, &["acredita", "crenca", "valor"]),
            skills: has_any(
                s,
                &["aprendeu", "habilidade", "tecnica", "sabe fazer", "oficio"],
            ),
            memory: has_any(s, &["lembra", "memoria", "diario", "aconteceu"]),
            people: has_any(
                s,
                &[
                    "amigo",
                    "parceir",
                    "quem te ensinou",
                    "relacao",
                    "conhece alguem",
                    "pessoas",
                    "pessoa",
                    "alianca",
                    "ajudar",
                    "ajuda",
                    "sozinho",
                    "desconfi",
                    "gostou",
                    "chama",
                    "chame",
                    "habitante",
                    "alguem",
                ],
            ),
            carpentry: has_any(s, &["tabua", "carpint", "tora", "cabo"]),
            money: has_any(
                s,
                &[
                    "dinheiro",
                    "saldo",
                    "moeda",
                    "moedas",
                    "cunh",
                    "quanto voce tem de dinheiro",
                ],
            ),
            price: has_any(
                s,
                &[
                    "preco",
                    "quanto custa",
                    "quanto cobra",
                    "valor da tabua",
                    "a quanto",
                    "por quanto",
                ],
            ),
            project: has_any(
                s,
                &[
                    "comercio",
                    "madeireira",
                    "loja",
                    "comerciante",
                    "vender",
                    "serraria",
                    "deposito",
                    "bancada",
                ],
            ),
            advice_wood: has_any(s, &["madeira", "lenha", "arvore"]) && !s.contains("casa"),
            advice_hunt: has_any(s, &["cac", "caca", "presa"]),
            advice_explore: has_any(s, &["explor"]),
            advice_mine: has_any(s, &["miner", "minerio"]),
            where_q: has_any(s, &["onde", "aonde", "em que lugar"]),
            question: s.contains('?')
                || has_any(
                    s,
                    &[
                        "como", "onde", "quando", "quem", "qual", "quanto", "por que", "porque",
                    ],
                ),
        }
    }

    fn topics(&self) -> u8 {
        [
            self.greeting,
            self.thanks,
            self.who,
            self.status,
            self.health,
            self.hunger,
            self.thirst,
            self.energy,
            self.fear,
            self.weather,
            self.action,
            self.why,
            self.goal,
            self.needs,
            self.bag,
            self.tools,
            self.shelter,
            self.fire,
            self.cave,
            self.map,
            self.belief,
            self.skills,
            self.memory,
            self.people,
            self.carpentry,
            self.project,
            self.money,
            self.price,
            self.advice_wood,
            self.advice_hunt,
            self.advice_explore,
            self.advice_mine,
        ]
        .into_iter()
        .filter(|v| *v)
        .count() as u8
    }

    fn is_follow_up(&self) -> bool {
        self.topics() == 0
            || (self.why && self.topics() == 1)
            || (self.where_q && self.topics() == 1)
    }

    fn absorb_follow_up(&mut self, previous: &str, current: &str) {
        let prev = Ask::read(previous);
        if current.contains("agua") || current.contains("sede") || prev.thirst {
            self.thirst = true;
        }
        if prev.hunger {
            self.hunger = true;
        }
        if prev.health || prev.status {
            self.status = true;
        }
        if prev.action || self.why {
            self.action = true;
            self.why = true;
        }
        if prev.shelter {
            self.shelter = true;
        }
        if prev.cave {
            self.cave = true;
        }
        if prev.map || self.where_q {
            self.map = true;
        }
        if prev.goal {
            self.goal = true;
        }
        if prev.bag {
            self.bag = true;
        }
        if self.where_q {
            self.thirst |= prev.thirst;
            self.hunger |= prev.hunger;
            self.advice_wood |= prev.advice_wood;
            self.advice_mine |= prev.advice_mine;
        }
    }
}

pub(super) fn wants_dismantle(text: &str) -> bool {
    let s = fold(text);
    s.contains("desmont")
        || s.contains("desmanch")
        || s.contains("cabana antiga")
        || (s.contains("reaproveit") && (s.contains("cabana") || s.contains("abrigo")))
}

pub(super) fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}

fn has_any(s: &str, words: &[&str]) -> bool {
    words.iter().any(|w| s.contains(w))
}

fn has_word(s: &str, word: &str) -> bool {
    s.split(|c: char| !c.is_alphanumeric())
        .any(|part| part == word)
}

fn join_pt(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} e {b}"),
        _ => {
            let (last, rest) = items.split_last().unwrap();
            format!("{} e {last}", rest.join(", "))
        }
    }
}

fn join_reply(parts: &[String]) -> String {
    parts.join(" ")
}

fn goal_name(goal: u8) -> &'static str {
    [
        "cultivar alimentos",
        "explorar o vale",
        "investigar minerais",
        "aprender a caçar",
    ][goal.min(3) as usize]
}

fn value_name(value: u8) -> &'static str {
    ["segurança", "liberdade", "riqueza", "solidariedade"][value.min(3) as usize]
}

fn mentioned_cell(s: &str) -> Option<usize> {
    atlas::parse_cell(s)
}

fn cell_spot(id: usize) -> usize {
    atlas::cell_spot(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person() -> Person {
        let mut a = Person {
            name: "Lia".into(),
            hp: 100,
            hunger: 20,
            thirst: 30,
            energy: 80,
            action: "Explorando o vale".into(),
            adult: true,
            ..Default::default()
        };
        a.life.cause = "Cartografa o vale célula a célula".into();
        a.life.born("Lia", 0);
        a
    }

    #[test]
    fn water_question_mentions_river() {
        let mut a = person();
        a.talk("Onde tem água?", 10);
        assert!(a.chat[0].contains("rio"), "{}", a.chat[0]);
        assert!(a.hint > 10);
    }

    #[test]
    fn status_uses_real_needs() {
        let mut a = person();
        a.hunger = 72;
        a.talk("Como está?", 12);
        assert!(a.chat[0].contains("fome 72%"), "{}", a.chat[0]);
        assert!(a.chat[0].contains("Explorando") || a.chat[0].contains("explorando"));
    }

    #[test]
    fn why_explains_motive() {
        let mut a = person();
        a.talk("Por que você está fazendo isso?", 8);
        assert!(a.chat[0].to_lowercase().contains("porque") || a.chat[0].contains("Motivo"));
        assert!(a.chat[0].contains("Cartografa") || a.chat[0].contains("cartografa"));
    }

    #[test]
    fn follow_up_keeps_previous_topic() {
        let mut a = person();
        a.talk("Está com fome?", 4);
        a.talk("E a água?", 5);
        assert!(a.chat[0].contains("rio") || a.chat[0].to_lowercase().contains("sede"));
    }

    #[test]
    fn personality_refuses_hunt() {
        let mut a = person();
        a.prompt = "Prefiro não caçar.".into();
        a.talk("Vamos caçar?", 9);
        assert!(a.chat[0].to_lowercase().contains("não caçar") || a.chat[0].contains("Prefiro"));
        assert_ne!(a.focus, "caçar");
    }

    #[test]
    fn unknown_question_uses_current_plan() {
        let mut a = person();
        a.talk("Qual é o sentido disso?", 3);
        assert!(!a.chat[0].contains("Ouvi você"));
        assert!(a.chat[0].contains("explorando") || a.chat[0].contains("Explorando"));
    }

    #[test]
    fn cave_hint_keeps_curiosity() {
        let mut a = person();
        a.talk("caverna esta perto de c3", 6);
        assert!(a.chat[0].contains("Fiquei curioso"));
        assert!(a.chat[0].contains("c3"));
        assert_eq!(a.focus, "caverna");
        assert_eq!(
            a.target,
            Some(atlas::cell_spot(atlas::parse_cell("c3").unwrap()))
        );
        assert_eq!(a.hint, 0);
    }

    #[test]
    fn money_question_reports_balance() {
        let mut a = person();
        a.coins = 12;
        a.purse = true;
        a.talk("Quanto você tem de dinheiro?", 7);
        assert!(a.chat[0].contains("12 moedas"), "{}", a.chat[0]);
    }

    #[test]
    fn price_question_thinks_before_shop() {
        let mut a = person();
        a.coins = 12;
        a.talk("Quanto custa a tábua?", 8);
        assert!(
            a.chat[0].to_lowercase().contains("preço") || a.chat[0].contains("loja"),
            "{}",
            a.chat[0]
        );
    }

    #[test]
    fn dismantle_question_is_not_just_shelter() {
        let mut a = person();
        a.skill = true;
        a.home = Some(12);
        a.business.sites.push(12);
        a.talk(
            "vc consegue desmontar sua cabana antiga e reaproveita recursos?",
            11,
        );
        assert!(a.chat[0].contains("desmontar"), "{}", a.chat[0]);
        assert!(a.chat[0].contains("2 toras"), "{}", a.chat[0]);
        assert!(!a.chat[0].contains("melhor que a cabana"), "{}", a.chat[0]);
    }

    #[test]
    fn money_question_explains_minting() {
        let mut a = person();
        a.talk("De onde vêm as moedas?", 9);
        assert!(
            a.chat[0].contains("fornalha") || a.chat[0].contains("cunh"),
            "{}",
            a.chat[0]
        );
    }

    #[test]
    fn people_question_uses_valley_company() {
        let mut a = person();
        a.company = vec![serde_json::json!({
            "nome":"Zé",
            "setor":"d6",
            "conhecido":true,
            "encontros":1,
            "perto":false,
            "avistado":false
        })];
        a.talk("pq nao chama ele pra te ajudar?", 11);
        assert!(a.chat[0].contains("Zé"), "{}", a.chat[0]);
        assert!(
            a.chat[0].contains("aliança")
                || a.chat[0].contains("parceria")
                || a.chat[0].contains("desconfi")
                || a.chat[0].contains("aproximar"),
            "{}",
            a.chat[0]
        );
    }
}
