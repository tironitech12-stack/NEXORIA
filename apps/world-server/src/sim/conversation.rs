use super::atlas;
use super::projects;
use super::*;
impl Person {
    pub fn talk(&mut self, msg: &str, t: usize) {
        let s = msg.to_lowercase();
        let reply = if s.contains("saúde") || s.contains("sente") || s.contains("sentindo") {
            format!(
                "Sinto {}. Minha saúde está em {}%, minha dor em {}% e meu sono em {}%.",
                self.life.feeling().to_lowercase(),
                self.hp,
                self.life.pain,
                self.life.sleep
            )
        } else if s.contains("objetivo") || s.contains("meta") {
            let project = if self.business.goal > self.business.sites.len() {
                format!(
                    " Agora meu projeto é {}.",
                    projects::PLANS[self.business.goal - 1].title
                )
            } else {
                String::new()
            };
            format!(
                "Quero {}. Minha prioridade agora é {}.{}",
                [
                    "cultivar alimentos",
                    "explorar o vale",
                    "investigar minerais",
                    "aprender a caçar"
                ][self.life.identity.goal as usize],
                self.action.to_lowercase(),
                project
            )
        } else if s.contains("caverna") || s.contains("gruta") {
            if self.cave_seen || self.seen_cave() {
                format!(
                    "Conheço a caverna. Lá dentro há veios de minério, cogumelos e água subterrânea. Agora estou {}.",
                    self.action.to_lowercase()
                )
            } else {
                "Ainda não encontrei uma caverna neste vale.".into()
            }
        } else if s.contains("mapa") || s.contains("célula") || s.contains("celula") {
            let here = atlas::pos_name(self.pos);
            let known = self.atlas.iter().filter(|c| c.seen).count();
            format!(
                "Estou na célula {here}. Já registrei {known} células do vale, com o que vi em cada área."
            )
        } else if s.contains("acredita") || s.contains("crença") {
            if self.life.identity.belief.is_empty() {
                "Ainda não defini uma crença.".into()
            } else {
                self.life.identity.belief.clone()
            }
        } else if s.contains("aprendeu") || s.contains("habilidade") {
            format!(
                "Venho praticando {}.",
                if self.life.skills.is_empty() {
                    "os primeiros passos no vale".to_string()
                } else {
                    self.life
                        .skills
                        .keys()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            )
        } else if s.contains("fazendo") || s.contains("plano") {
            format!(
                "Agora estou nesta atividade — {}. Motivo — {}.",
                self.action, self.life.cause
            )
        } else if s.contains("lembra") || s.contains("memória") {
            self.life
                .milestones
                .front()
                .map(|v| format!("Lembro disto: {}", v.2))
                .unwrap_or_else(|| "Ainda estou conhecendo a região.".into())
        } else if s.contains("inventário") || s.contains("recursos") {
            format!(
                "Tenho {} frutas, {} madeiras, {} fibras e {} pedras.",
                self.bag[0], self.bag[1], self.bag[2], self.stone
            )
        } else if s.contains("tábua") || s.contains("tabua") || s.contains("carpint") {
            self.focus = "madeira".into();
            self.until = t + 120;
            if self.axe {
                format!(
                    "Tenho {} toras e {} tábuas. Posso abrir uma tora em três tábuas e uma lasca.",
                    self.bag[1],
                    self.goods.get("Tábua").copied().unwrap_or(0)
                )
            } else {
                "Preciso de um machado antes de abrir as toras.".into()
            }
        } else if let Some(reply) = self.project_chat(&s, t) {
            reply
        } else if s.contains("casa") || s.contains("cabana") {
            if self.stage() >= 1 {
                "Já evoluí a cabana para uma casa de madeira.".into()
            } else if self.home.is_some() {
                format!(
                    "Tenho uma cabana. Para a casa de madeira preciso de tábuas, toras e fibras. Agora tenho {} tábuas, {} toras e {} fibras.",
                    self.boards(),
                    self.bag[1],
                    self.bag[2]
                )
            } else if self.skill {
                format!(
                    "Sei fazer uma cabana. Tenho {} madeiras e {} fibras.",
                    self.bag[1], self.bag[2]
                )
            } else {
                "Primeiro preciso descobrir como amarrar os galhos.".into()
            }
        } else if let Some((_, goal)) = [
            ("madeira", "madeira"),
            ("caç", "caçar"),
            ("explor", "explorar"),
            ("minér", "minerar"),
        ]
        .into_iter()
        .find(|(word, _)| s.contains(word))
        {
            self.focus = goal.into();
            self.until = t + 150;
            format!(
                "Vou considerar sua ideia sobre {goal}. Agora estou com esta tarefa: {}.",
                self.action.to_lowercase()
            )
        } else if s.contains("água") || s.contains("beber") {
            self.hint = t + 45;
            "Vou pensar em ir ao rio quando sentir sede.".into()
        } else if s.contains("ferrament") || s.contains("machado") || s.contains("faca") {
            if self.axe {
                "Aprendi a fazer uma faca e um machado. Posso cortar madeira e fibras mais rápido."
            } else if self.knife {
                "Já lasquei uma faca. Quero prender uma pedra num galho usando fibras."
            } else {
                "Quero testar se consigo uma borda afiada batendo duas pedras."
            }
            .into()
        } else if s.contains("abrigo") || s.contains("casa") {
            if self.home.is_some() {
                "Já tenho onde dormir."
            } else if self.skill {
                "Sei unir os galhos. Preciso de madeira e espaço."
            } else {
                "Quero testar se os galhos ficam firmes com fibras."
            }
            .to_string()
        } else if s.contains("fome") || s.contains("comida") {
            format!(
                "Minha fome está em {}%. Tenho {} frutas.",
                self.hunger, self.bag[0]
            )
        } else if s.ends_with('?') {
            format!(
                "Agora estou pensando nisso — {}. Minha energia está em {}%.",
                self.action.to_lowercase(),
                self.energy
            )
        } else {
            format!(
                "Ouvi você. Por enquanto, meu plano é continuar assim — {}.",
                self.action.to_lowercase()
            )
        };
        self.chat.push_front(format!(
            "{:02}:{:02}  Você  ·  {msg}\n{}  ·  IA local  ·  {reply}",
            t / 60 % 24,
            t % 60,
            self.name
        ));
        self.chat.truncate(24);
        self.note(t, "Recebi um conselho.")
    }
}
