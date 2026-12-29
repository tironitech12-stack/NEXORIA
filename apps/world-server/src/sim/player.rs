use super::conversation::fold;
use super::*;
use std::collections::BTreeMap;

const FOLK: &[(&str, u8, usize, usize)] = &[
    ("Iara", 1, 0, 0),
    ("Luan", 0, 1, 1),
    ("Cora", 1, 2, 2),
    ("Tomé", 0, 0, 3),
    ("Bia", 1, 1, 0),
    ("Yuri", 0, 2, 1),
    ("Mira", 1, 0, 2),
    ("Raul", 0, 1, 3),
];
const VOCATIONS: [&str; 8] = [
    "Quero cultivar uma horta e um pomar, partilhar frutas e formar uma fazenda. Sou paciente.",
    "Sou cauteloso. Quero construir uma serraria e trocar tábuas por comida.",
    "Sou sociável. Quero abrir uma loja, comprar de vizinhos e negociar preços justos.",
    "Quero explorar cavernas, minerar e montar uma oficina. Aceito riscos.",
    "Prefiro pescar perto da cabana e ensinar meus amigos. Evito caçar.",
    "Sou curioso. Quero explorar o vale, construir pontes e conhecer pessoas.",
    "Gosto de construir, fabricar ferramentas e aprender metalurgia com parceiros.",
    "Quero caçar e proteger meus amigos. Sou reservado e desconfio de estranhos.",
];
const LEAD_TRUST: u8 = 8;

pub fn sex_from_name(name: &str) -> u8 {
    u8::from(matches!(
        name,
        "Iara" | "Cora" | "Sol" | "Bia" | "Mira" | "Lia" | "Ana"
    ))
}

impl Land {
    pub fn prepare_play(&mut self, accounts: &BTreeMap<String, usize>) {
        for &i in accounts.values() {
            if let Some(person) = self.people.get_mut(i) {
                person.player = true;
            }
        }
        self.ensure_folk();
        for a in self.people.iter_mut().filter(|a| !a.player) {
            if let Some(i) = FOLK.iter().position(|f| f.0 == a.name)
                && matches!(
                    a.prompt.as_str(),
                    "" | "Sou cauteloso e observo antes de confiar."
                        | "Gosto de colher e partilhar o que o vale oferece."
                        | "Tenho curiosidade e testo ideias novas."
                )
            {
                a.prompt = VOCATIONS[i].into();
            }
        }
    }
    pub fn ensure_folk(&mut self) {
        if self.people.iter().any(|p| !p.player) {
            return;
        }
        for (i, (name, sex, profile, look)) in FOLK.iter().enumerate() {
            if self.full() {
                break;
            }
            if self
                .people
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(name))
            {
                continue;
            }
            let born = self.add(name, *profile, *look);
            let a = &mut self.people[born];
            a.sex = *sex;
            a.player = false;
            a.traits = [
                (i % 4) as u8,
                ((i + 1) % 4) as u8,
                if *sex == 1 { 1 } else { (i % 3) as u8 },
                1,
                1,
                1,
            ];
            a.prompt = VOCATIONS[i].into();
        }
    }
    pub fn walk_to(&mut self, i: usize, pos: usize) -> Result<(), &'static str> {
        let Some(person) = self.people.get(i) else {
            return Err("Caminhada indisponível.");
        };
        if !person.player || person.hp <= 0 || pos >= crate::sim::AREA {
            return Err("Caminhada indisponível.");
        }
        self.refresh_walls();
        let _walls = navigation::walled(&self.walls);
        let person = &self.people[i];
        let dest = if person.sails() && matches!(self.tiles[pos], 1 | 23) {
            Some(pos)
        } else {
            self.step_goal(pos)
        }
        .ok_or("Não há caminho até aí.")?;
        let a = &mut self.people[i];
        a.manual = "parar".into();
        a.wait = 0;
        a.duration = 0;
        a.walk = Some(dest);
        a.hail_who = None;
        a.action = "Caminhando".into();
        Ok(())
    }
    pub fn hail(&mut self, i: usize, who: usize) -> Result<(), &'static str> {
        if i == who {
            return Err("Escolha outra pessoa.");
        }
        let Some(target) = self.people.get(who) else {
            return Err("Essa pessoa não está no vale.");
        };
        if target.hp <= 0 {
            return Err("Essa pessoa não está no vale.");
        }
        let Some(player) = self.people.get(i) else {
            return Err("Chamado indisponível.");
        };
        if !player.player || player.hp <= 0 {
            return Err("Chamado indisponível.");
        }
        if !self.can_hear(i, who) {
            let dest = target.pos;
            let name = target.name.clone();
            let a = &mut self.people[i];
            a.wait = 0;
            a.duration = 0;
            a.walk = Some(dest);
            a.hail_who = Some(who);
            a.action = format!("Indo até {name}");
            return Ok(());
        }
        self.attend(i, who);
        Ok(())
    }
    pub fn speak(&mut self, i: usize, text: &str) -> Result<(), &'static str> {
        self.speak_to(i, text, None)
    }
    pub fn speak_to(
        &mut self,
        i: usize,
        text: &str,
        target: Option<usize>,
    ) -> Result<(), &'static str> {
        if !self.people.get(i).is_some_and(|p| p.player) {
            if !self.converse(i, text) {
                self.advise_seek(i, text);
                self.advise_dismantle(i, text);
            }
            return Ok(());
        }
        let seeking = self.people[i].seek.clone();
        // "Chame a Lia para o seu bando" é conselho a quem ouve, não ordem para quem fala.
        if !schemes::guide::concerns(self, i, text) {
            self.advise_seek(i, text);
            self.advise_dismantle(i, text);
        }
        if !self.people[i].seek.is_empty() && self.people[i].seek != seeking {
            let seek = self.people[i].seek.clone();
            self.people[i].note(self.tick, &format!("Vou até {seek}."));
            return Ok(());
        }
        let chosen =
            target.filter(|&who| who != i && self.people.get(who).is_some_and(|p| p.hp > 0));
        if target.is_some() && chosen.is_none() {
            return Err("Destinatário indisponível.");
        }
        let pending = self.people[i]
            .hail_who
            .filter(|&who| who != i && self.people.get(who).is_some_and(|p| p.hp > 0));
        let who = chosen
            .or(pending)
            .or_else(|| self.partner(i))
            .or_else(|| self.nearest_person(i, 2));
        let Some(who) = who else {
            return Err("Aproxime-se e chame alguém para conversar.");
        };
        if !self.can_hear(i, who) {
            if chosen.is_some() || pending.is_some() {
                self.hail(i, who)?;
            }
            return Err("Chegue mais perto para conversar.");
        }
        if self.people[i].hail != self.people[who].name {
            self.attend(i, who);
        }
        if self.people[who].player {
            self.relay_speech(i, who, text);
            return Ok(());
        }
        let plotted = self.converse(who, text);
        if let Some(peer) = self.people[who].chat_peers.front_mut() {
            *peer = Some(i);
        }
        if !plotted {
            self.advise_seek(who, text);
            self.advise_dismantle(who, text);
            self.apply_lead(i, who, text);
        }
        self.bump_trust(who, &self.people[i].name.clone(), 2);
        if let Some(entry) = self.people[who].chat.front().cloned() {
            let npc_name = self.people[who].name.clone();
            let player = &mut self.people[i];
            player.hear_from(Some(who), entry);
            player.action = format!("Conversando com {npc_name}");
        }
        Ok(())
    }
    fn relay_speech(&mut self, i: usize, who: usize, text: &str) {
        let tick = self.tick;
        let speaker = self.people[i].name.clone();
        let listener = self.people[who].name.clone();
        let line = format!(
            "{:02}:{:02}  {speaker}  ·  {text}",
            tick / 60 % 24,
            tick % 60
        );
        self.people[i].hear_from(Some(who), line.clone());
        self.people[who].hear_from(Some(i), line);
        self.people[i].note(tick, &format!("Falei com {listener}: {text}"));
        self.people[who].note(tick, &format!("{speaker} me disse: {text}"));
        self.people[i].action = format!("Conversando com {listener}");
        self.people[who].action = format!("Conversando com {speaker}");
        self.people[who].hail = speaker;
        self.people[who].focus = "conversa".into();
        self.people[who].until = tick + 28;
    }
    pub fn partner(&self, i: usize) -> Option<usize> {
        if let Some(who) = self.people.get(i)?.hail_who
            && who != i
            && self.people.get(who).is_some_and(|p| p.hp > 0)
        {
            return Some(who);
        }
        let name = self.people.get(i)?.hail.as_str();
        if name.is_empty() {
            return None;
        }
        self.people.iter().position(|p| p.hp > 0 && p.name == name)
    }
    fn nearest_person(&self, i: usize, range: usize) -> Option<usize> {
        let pos = self.people.get(i)?.pos;
        self.people
            .iter()
            .enumerate()
            .filter(|(j, p)| *j != i && p.hp > 0 && distance(pos, p.pos) <= range)
            .min_by_key(|(_, p)| distance(pos, p.pos))
            .map(|(j, _)| j)
    }
    fn attend(&mut self, i: usize, who: usize) {
        self.people[i].life.dialogue = None;
        self.people[who].life.dialogue = None;
        let player_name = self.people[i].name.clone();
        let npc_name = self.people[who].name.clone();
        let tick = self.tick;
        {
            let npc = &mut self.people[who];
            let other_player = npc.player;
            if npc.action.starts_with("Fugindo") {
                npc.note(
                    tick,
                    &format!("{player_name} me chamou, mas o perigo vem antes."),
                );
            } else {
                npc.hail = player_name.clone();
                npc.focus = "conversa".into();
                npc.until = tick + 48;
                npc.wait = 0;
                npc.walk = None;
                npc.action = format!("Conversando com {player_name}");
                npc.note(tick, &format!("{player_name} chamou minha atenção."));
                if other_player {
                    npc.hear_from(
                        Some(i),
                        format!(
                            "{:02}:{:02}  {player_name}  ·  te chamou para conversar.",
                            tick / 60 % 24,
                            tick % 60
                        ),
                    );
                }
            }
        }
        self.bump_trust(who, &player_name, 1);
        if !self.people[i].ties.contains_key(&npc_name) {
            self.people[i].ties.insert(npc_name.clone(), 1);
            self.people[who].ties.insert(player_name.clone(), 1);
            self.people[i].note(tick, &format!("Conheci {npc_name}."));
        }
        let reply = if self.people[who].action.starts_with("Fugindo") {
            format!("Agora não, {player_name}! Preciso me afastar do perigo.")
        } else if self.people[who].player {
            format!("{npc_name} parou para conversar.")
        } else {
            format!("Oi, {player_name}. Pode falar.")
        };
        let player = &mut self.people[i];
        player.manual = "parar".into();
        player.wait = 0;
        player.duration = 0;
        player.hail = npc_name.clone();
        player.focus = "conversa".into();
        player.until = tick + 48;
        player.hail_who = None;
        player.walk = None;
        player.action = format!("Conversando com {npc_name}");
        player.hear_from(
            Some(who),
            format!(
                "{:02}:{:02}  {npc_name}  ·  IA local  ·  {reply}",
                tick / 60 % 24,
                tick % 60
            ),
        );
        player.note(tick, &format!("Chamei {npc_name}."));
    }
    fn apply_lead(&mut self, i: usize, who: usize, text: &str) {
        let folded = fold(text);
        let follow = [
            "siga-me",
            "siga me",
            "me siga",
            "me segue",
            "venha comigo",
            "vem comigo",
            "vamos juntos",
            "ande comigo",
        ]
        .iter()
        .any(|k| folded.contains(k));
        let stay = [
            "espere aqui",
            "fique aqui",
            "pode parar",
            "nao me siga",
            "não me siga",
        ]
        .iter()
        .any(|k| folded.contains(k));
        if !follow && !stay {
            return;
        }
        let player_name = self.people[i].name.clone();
        let trust = self.people[who]
            .trust
            .get(&player_name)
            .copied()
            .unwrap_or(0);
        let reply = if stay {
            self.people[who].lead.clear();
            self.people[who].lead_at = None;
            "Certo. Fico por aqui.".to_string()
        } else if trust < LEAD_TRUST {
            format!(
                "Ainda não confio o bastante para te seguir, {player_name}. Converse comigo mais um pouco."
            )
        } else {
            self.people[who].lead = player_name.clone();
            self.people[who].focus = "lideranca".into();
            self.people[who].until = self.tick + 240;
            format!("Confio em você, {player_name}. Vou com você.")
        };
        let speaker = self.people[who].name.clone();
        if let Some(entry) = self.people[who].chat.front_mut()
            && let Some((head, _)) = entry.split_once('\n')
        {
            *entry = format!("{head}\n{speaker}  ·  IA local  ·  {reply}");
        }
    }
    fn bump_trust(&mut self, who: usize, name: &str, amount: u8) {
        let slot = self.people[who].trust.entry(name.into()).or_insert(0);
        *slot = slot.saturating_add(amount).min(100);
    }
    pub fn sync_social(&mut self) {
        let snapshot: Vec<_> = self
            .people
            .iter()
            .map(|p| (p.name.clone(), p.pos, p.hp > 0, p.player))
            .collect();
        let t = self.tick;
        for a in &mut self.people {
            if a.hp <= 0 {
                continue;
            }
            if !a.lead.is_empty() {
                if let Some((_, pos, true, _)) = snapshot
                    .iter()
                    .find(|(name, _, alive, _)| *alive && name == &a.lead)
                {
                    a.lead_at = Some(*pos);
                } else {
                    a.lead.clear();
                    a.lead_at = None;
                }
            }
            if !a.hail.is_empty() {
                let near = snapshot.iter().any(|(name, pos, alive, _)| {
                    *alive && name == &a.hail && distance(a.pos, *pos) <= 3
                });
                if !near {
                    a.hail.clear();
                    if a.focus == "conversa" {
                        a.focus.clear();
                    }
                } else if a.focus == "conversa" && t >= a.until {
                    a.hail.clear();
                    a.focus.clear();
                }
            }
        }
        if t.is_multiple_of(20) {
            for i in 0..self.people.len() {
                if !self.people[i].player || self.people[i].hp <= 0 {
                    continue;
                }
                let name = self.people[i].name.clone();
                let pos = self.people[i].pos;
                for j in 0..self.people.len() {
                    if i == j || self.people[j].player || self.people[j].hp <= 0 {
                        continue;
                    }
                    if distance(pos, self.people[j].pos) <= 2 {
                        self.bump_trust(j, &name, 1);
                    }
                }
            }
        }
    }
    pub fn finish_hails(&mut self) {
        let pending: Vec<_> = self
            .people
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                p.hail_who
                    .filter(|_| p.player && p.hp > 0)
                    .map(|who| (i, who))
            })
            .collect();
        for (i, who) in pending {
            if who >= self.people.len() || self.people[who].hp <= 0 {
                self.people[i].hail_who = None;
                continue;
            }
            if self.can_hear(i, who) {
                self.attend(i, who);
            } else {
                self.people[i].walk = Some(self.people[who].pos);
            }
        }
    }
    fn step_goal(&self, pos: usize) -> Option<usize> {
        if pos < crate::sim::AREA && !cave::blocked(self.tiles[pos]) && !navigation::solid(pos) {
            return Some(pos);
        }
        (0..crate::sim::AREA)
            .filter(|&q| !cave::blocked(self.tiles[q]) && !navigation::solid(q) && distance(q, pos) <= 3)
            .min_by_key(|&q| distance(q, pos))
    }
}

impl Person {
    pub fn act_player(&mut self, t: usize, m: &mut [u8], animals: &mut [usize]) {
        if self.hp > 0
            && self.wait == 0
            && let Some(dest) = self.walk
        {
            if dest >= crate::sim::AREA || self.pos == dest {
                self.walk = None;
            } else if let Some(q) = route(self.pos, m, |q| q == dest) {
                self.pos = q;
                self.action = if self.hail_who.is_some() {
                    self.action.clone()
                } else {
                    "Caminhando".into()
                };
                if self.pos == dest {
                    self.walk = None;
                }
                return;
            } else {
                self.walk = None;
                self.hail_who = None;
                self.action = "Sem caminho".into();
            }
        }
        self.think(t, m, animals);
    }
    pub(super) fn follow_lead(&mut self, t: usize, m: &[u8]) {
        let Some(dest) = self.lead_at.filter(|&p| p < crate::sim::AREA) else {
            self.action = format!("Procurando {}", self.lead);
            return;
        };
        if distance(self.pos, dest) <= 2 {
            self.action = format!("Seguindo {}", self.lead);
            return;
        }
        if let Some(q) = route(self.pos, m, |q| q == dest || distance(q, dest) <= 1) {
            self.pos = q;
            self.action = format!("Seguindo {}", self.lead);
        } else {
            self.note(t, &format!("Não achei caminho até {}.", self.lead));
            self.action = format!("Procurando {}", self.lead);
        }
    }
}
