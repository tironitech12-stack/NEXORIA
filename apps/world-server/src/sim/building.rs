//! Construção por peças: chão, parede, porta e teto em qualquer tamanho.
//! A planta é uma lista de retângulos, então um muro de 500 casas pesa o mesmo que um de 5:
//! o que cresce com o tamanho é o material e o tempo de obra.
use super::creations::{Creation, Design};
use super::*;

/// Casas assentadas por vez.
const BATCH: u32 = 8;
/// Retângulos por planta. Limita o peso da mensagem, não o tamanho da obra.
const PIECES: usize = 64;
const WIDE: u32 = 576;
const TALL: u32 = 640;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub kind: String,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

fn piece(kind: &str, x: u32, y: u32, w: u32, h: u32) -> Option<Piece> {
    if x >= WIDE || y >= TALL || w == 0 || h == 0 {
        return None;
    }
    Some(Piece {
        kind: kind.into(),
        x: x as u16,
        y: y as u16,
        w: w.min(WIDE - x) as u16,
        h: h.min(TALL - y) as u16,
    })
}

fn passage(kind: &str) -> bool {
    matches!(kind, "porta" | "portao")
}
fn cost(kind: &str) -> u32 {
    if passage(kind) { 2 } else { 1 }
}
fn spot(origin: usize, x: u16, y: u16) -> Option<usize> {
    let (ox, oy) = xy(origin);
    let (x, y) = (ox + usize::from(x), oy + usize::from(y));
    (x < WIDE as usize && y < TALL as usize).then(|| index(x, y))
}
/// Retângulo no mundo: x, y, largura e altura. A obra é calculada assim, nunca casa por casa:
/// o custo não cresce com o tamanho dela e nada por casa fica guardado.
pub(super) type Rect = [usize; 4];

fn on_ground(origin: usize, x: usize, y: usize, w: usize, h: usize) -> Option<Rect> {
    let (ox, oy) = xy(origin);
    let (x, y) = (ox + x, oy + y);
    let (wide, tall) = (WIDE as usize, TALL as usize);
    (x < wide && y < tall && w > 0 && h > 0).then(|| [x, y, w.min(wide - x), h.min(tall - y)])
}
pub(super) fn within(r: Rect, x: usize, y: usize) -> bool {
    (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y)
}
/// Cada peça com quantas das suas casas já foram assentadas.
fn laid(d: &Design) -> impl Iterator<Item = (&Piece, u32)> {
    d.pieces.iter().scan(d.built, |left, p| {
        let n = area(p).min(*left);
        *left -= n;
        Some((p, n))
    })
}
/// Quantas casas de parede já estão de pé.
pub(super) fn wall_count(d: &Design) -> u32 {
    laid(d).filter(|(p, _)| p.kind == "parede").map(|(_, n)| n).sum()
}
/// Paredes já assentadas: linhas cheias e a linha incompleta, no máximo dois retângulos por peça.
pub(super) fn wall_rects(origin: usize, d: &Design) -> impl Iterator<Item = Rect> + '_ {
    laid(d)
        .filter(|(p, n)| p.kind == "parede" && *n > 0)
        .flat_map(move |(p, n)| {
            let (x, y, w) = (usize::from(p.x), usize::from(p.y), usize::from(p.w));
            let (full, rest) = (n as usize / w, n as usize % w);
            [on_ground(origin, x, y, w, full), on_ground(origin, x, y + full, rest, 1)]
                .into_iter()
                .flatten()
        })
}
/// Casas de passagem. O vão da porta fica livre desde o começo.
pub(super) fn door_rects(origin: usize, d: &Design) -> impl Iterator<Item = Rect> + '_ {
    d.pieces.iter().filter(|p| passage(&p.kind)).filter_map(move |p| {
        on_ground(origin, p.x.into(), p.y.into(), p.w.into(), p.h.into())
    })
}
pub(super) fn holes(origin: usize, d: &Design) -> impl Iterator<Item = usize> + '_ {
    d.holes.iter().filter_map(move |&(x, y)| spot(origin, x, y))
}
/// Registra o vão em toda obra de `a` que tem parede nesta casa.
pub(super) fn open_hole(a: &mut Person, q: usize) {
    let (x, y) = xy(q);
    let hole = |origin: usize, d: &mut Design| {
        let (ox, oy) = xy(origin);
        let at = (x.wrapping_sub(ox) as u16, y.wrapping_sub(oy) as u16);
        if !d.holes.contains(&at) && wall_rects(origin, d).any(|r| within(r, x, y)) {
            d.holes.push(at);
        }
    };
    for c in &mut a.business.creations {
        hole(c.pos, &mut c.design);
    }
    if let Some(d) = a.business.idea.as_mut()
        && let Some(o) = d.origin
    {
        hole(o, d);
    }
}
fn area(p: &Piece) -> u32 {
    u32::from(p.w) * u32::from(p.h)
}
pub(super) fn cells(pieces: &[Piece]) -> u32 {
    pieces.iter().map(area).sum()
}
/// Quantas casas entram no próximo lote e quanto material elas pedem.
fn batch(pieces: &[Piece], built: u32) -> (u32, u32) {
    let (mut skip, mut n, mut price) = (built, 0, 0);
    for p in pieces {
        let here = area(p);
        if skip >= here {
            skip -= here;
            continue;
        }
        // Um lote nunca pede mais do que a bolsa de pedra leva.
        let room = (u32::from(super::creations::STONES) - price) / cost(&p.kind);
        let take = (here - skip).min(BATCH - n).min(room);
        skip = 0;
        n += take;
        price += take * cost(&p.kind);
        if n == BATCH || take < here {
            break;
        }
    }
    (n, price)
}
/// Material já gasto nas primeiras `built` casas.
pub(super) fn spent(pieces: &[Piece], built: u32) -> u32 {
    let mut left = built;
    pieces
        .iter()
        .map(|p| {
            let n = area(p).min(left);
            left -= n;
            n * cost(&p.kind)
        })
        .sum()
}

pub(super) fn material(text: &str) -> &'static str {
    let s = conversation::fold(text);
    if s.contains("metal") || s.contains("ferro") || s.contains("aco ") || s.ends_with("aco") {
        "metal"
    } else if s.contains("pedra") || s.contains("tijolo") || s.contains("castelo") {
        "pedra"
    } else {
        "madeira"
    }
}

/// Medidas ditas na frase: "12x8", "12 por 8" ou "30 metros".
fn sizes(text: &str) -> Option<(u32, u32)> {
    let words: Vec<String> = conversation::fold(text)
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
        .collect();
    let num = |w: &str| w.parse::<u32>().ok().filter(|&n| n > 0);
    for (i, w) in words.iter().enumerate() {
        if let Some((a, b)) = w.split_once('x')
            && let (Some(a), Some(b)) = (num(a), num(b))
        {
            return Some((a, b));
        }
        if let Some(a) = num(w) {
            let next = words.get(i + 1).map(String::as_str).unwrap_or("");
            if matches!(next, "x" | "por")
                && let Some(b) = words.get(i + 2).and_then(|w| num(w))
            {
                return Some((a, b));
            }
            if matches!(next, "metros" | "blocos" | "casas" | "passos")
                || (next == "de" && words.get(i + 2).is_some_and(|w| w == "comprimento"))
            {
                return Some((a, 1));
            }
        }
    }
    None
}

/// Portão largo no meio do lado de baixo.
fn gate(w: u32, h: u32) -> Option<Piece> {
    piece("portao", (w / 2).saturating_sub(1), h - 1, 3, 1)
}

fn walls(w: u32, h: u32) -> Vec<Option<Piece>> {
    vec![
        piece("parede", 0, 0, w, 1),
        piece("parede", 0, h - 1, w, 1),
        piece("parede", 0, 1, 1, h.saturating_sub(2)),
        piece("parede", w - 1, 1, 1, h.saturating_sub(2)),
        piece("porta", w / 2, h - 1, 1, 1),
    ]
}

/// Planta que sai das palavras do pedido. Sem medidas, casa e castelo seguem o modelo pronto.
pub(super) fn plan(text: &str) -> Vec<Piece> {
    let s = conversation::fold(text);
    let has = |list: &[&str]| {
        s.split(|c: char| !c.is_alphanumeric())
            .any(|w| list.contains(&w))
    };
    let line = has(&["parede", "paredes", "muro", "muros", "muralha", "muralhas", "cerca"]);
    let floor = has(&["chao", "piso", "assoalho", "calcada"]);
    let roof = has(&["teto", "telhado", "cobertura"]);
    let realm = has(&["reino"]);
    let fort = realm || has(&["castelo", "forte", "fortaleza", "palacio"]);
    let gated = has(&["portao", "portoes"]);
    let room = has(&[
        "casa", "sala", "comodo", "quarto", "galpao", "torre", "celeiro", "templo", "salao",
    ]);
    let asked = sizes(&s);
    let (w, h) = match asked {
        Some((w, h)) => (w.min(WIDE), h.min(TALL)),
        None if has(&["parede", "paredes"]) => (6, 1),
        None if floor || roof => (4, 4),
        None if realm => (40, 30),
        None if gated && !line => (3, 1),
        None => return vec![],
    };
    let out = if fort && w >= 7 && h >= 7 {
        let mut out = vec![piece("chao", 1, 1, w - 2, h - 2)];
        out.extend(walls(w, h));
        out.pop();
        out.push(gate(w, h));
        for (x, y) in [(0, 0), (w - 3, 0), (0, h - 3), (w - 3, h - 3)] {
            out.push(piece("parede", x, y, 3, 3));
        }
        out
    } else if (room || fort) && !line && w >= 3 && h >= 3 {
        let mut out = vec![piece("chao", 1, 1, w - 2, h - 2)];
        out.extend(walls(w, h));
        out.push(piece("teto", 0, 0, w, h));
        out
    } else if line && w >= 3 && h >= 3 {
        let mut out = walls(w, h);
        if gated {
            out.pop();
            out.push(gate(w, h));
        }
        out
    } else if line {
        let mut out = vec![piece("parede", 0, 0, w, h)];
        if gated && w >= 5 {
            out.push(piece("portao", w / 2 - 1, 0, 3, h));
        }
        out
    } else if gated {
        vec![piece("portao", 0, 0, w, h)]
    } else if floor {
        vec![piece("chao", 0, 0, w, h)]
    } else if roof {
        vec![piece("teto", 0, 0, w, h)]
    } else {
        vec![]
    };
    out.into_iter().flatten().collect()
}

/// Planta desenhada pela IA: `[{"tipo":"parede","x":0,"y":0,"l":12,"a":1}]`.
pub(super) fn drawn(value: &serde_json::Value) -> Vec<Piece> {
    let num = |v: &serde_json::Value| v.as_u64().map(|n| n.min(u64::from(TALL)) as u32);
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let kind = match conversation::fold(p["tipo"].as_str()?).as_str() {
                "parede" | "muro" => "parede",
                "chao" | "piso" => "chao",
                "porta" => "porta",
                "portao" => "portao",
                "teto" | "telhado" => "teto",
                _ => return None,
            };
            piece(
                kind,
                num(&p["x"]).unwrap_or(0),
                num(&p["y"]).unwrap_or(0),
                num(&p["l"]).unwrap_or(1),
                num(&p["a"]).unwrap_or(1),
            )
        })
        .take(PIECES)
        .collect()
}

impl Person {
    /// "Aqui" é o padrão; perto de casa ou num setor, se a frase disser.
    pub(super) fn place_plan(&mut self, msg: &str, name: &str) {
        let s = conversation::fold(msg);
        let cell = s
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.starts_with(|c: char| c.is_alphabetic()) && w.ends_with(|c: char| c.is_ascii_digit()))
            .find_map(atlas::parse_cell);
        let anchor = match cell {
            Some(c) => Some(atlas::cell_spot(c)),
            None if ["perto de casa", "em casa", "junto de casa", "ao lado de casa"].iter().any(|k| s.contains(k)) => self.home,
            None => None,
        };
        let Some(anchor) = anchor else {
            return;
        };
        let key = conversation::fold(name);
        for d in self.business.idea.iter_mut().chain(&mut self.business.waiting) {
            if !d.pieces.is_empty() && conversation::fold(&d.name) == key {
                d.anchor = Some(anchor);
            }
        }
    }

    /// Casas de parede do próximo lote: ali não pode haver ninguém. Olha só o lote.
    fn next_walls(origin: usize, idea: &Design) -> Vec<usize> {
        let (mut skip, mut left) = (idea.built, batch(&idea.pieces, idea.built).0);
        let mut next = Vec::with_capacity(left as usize);
        for p in &idea.pieces {
            let here = area(p);
            if skip >= here {
                skip -= here;
                continue;
            }
            let take = (here - skip).min(left);
            if p.kind == "parede" {
                let w = u32::from(p.w);
                next.extend(
                    (skip..skip + take)
                        .filter_map(|k| spot(origin, p.x + (k % w) as u16, p.y + (k / w) as u16)),
                );
            }
            (skip, left) = (0, left - take);
            if left == 0 {
                break;
            }
        }
        next.retain(|&q| {
            let (x, y) = xy(q);
            !door_rects(origin, idea).any(|r| within(r, x, y))
        });
        next
    }

    fn material_held(&self, material: &str) -> u32 {
        match material {
            "pedra" => u32::from(self.stone),
            "metal" => self.goods.get("Metal").copied().unwrap_or(0),
            _ => self.boards(),
        }
    }

    /// Onde a obra cabe: perto de casa, no chão mais livre, sem cair em cima de outra obra minha.
    fn ground_for(&self, m: &[u8], pieces: &[Piece], anchor: usize) -> Option<usize> {
        let w = pieces.iter().map(|p| usize::from(p.x + p.w)).max()?;
        let h = pieces.iter().map(|p| usize::from(p.y + p.h)).max()?;
        let (hx, hy) = xy(anchor);
        let taken: Vec<_> = self
            .business
            .creations
            .iter()
            .map(|c| {
                let (x, y) = xy(c.pos);
                let cw = c.design.pieces.iter().map(|p| usize::from(p.x + p.w)).max();
                let ch = c.design.pieces.iter().map(|p| usize::from(p.y + p.h)).max();
                (x, y, cw.unwrap_or(2), ch.unwrap_or(2))
            })
            .collect();
        let mut best: Option<(usize, usize)> = None;
        for r in 1..48usize {
            for (dx, dy) in (0..=2 * r)
                .flat_map(|k| [(k, 0), (k, 2 * r), (0, k), (2 * r, k)])
            {
                let x = (hx + dx).saturating_sub(r).min(WIDE as usize - w);
                let y = (hy + dy).saturating_sub(r).min(TALL as usize - h);
                if taken
                    .iter()
                    .any(|&(a, b, c, d)| x < a + c && a < x + w && y < b + d && b < y + h)
                {
                    continue;
                }
                let (sx, sy) = ((w / 8).max(1), (h / 8).max(1));
                let (mut free, mut all) = (0, 0);
                for cy in (y..y + h).step_by(sy) {
                    for cx in (x..x + w).step_by(sx) {
                        all += 1;
                        free += usize::from(m.get(index(cx, cy)) == Some(&0));
                    }
                }
                let score = free * 100 / all;
                if score == 100 {
                    return Some(index(x, y));
                }
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, index(x, y)));
                }
            }
        }
        best.map(|b| b.1)
    }

    pub(super) fn piece_work(&mut self, t: usize, m: &[u8], idea: &Design) -> bool {
        let (_, price) = batch(&idea.pieces, idea.built);
        if self.material_held(&idea.material) < price {
            return match idea.material.as_str() {
                "pedra" => self.gather_stone(t, m, price as u8),
                "metal" => self.forge(t, m),
                _ => self.load_wood(t, m, price, 0),
            };
        }
        let origin = match idea.origin {
            Some(o) => o,
            None => {
                let Some(o) = self.ground_for(m, &idea.pieces, idea.anchor.unwrap_or(self.pos)) else {
                    return false;
                };
                if let Some(d) = self.business.idea.as_mut() {
                    d.origin = Some(o);
                }
                o
            }
        };
        let next = Self::next_walls(origin, idea);
        if next.iter().any(|q| self.bodies.contains(q)) {
            return false;
        }
        if next.contains(&self.pos) {
            // Sai de cima antes de erguer a parede.
            let Some(q) = navigation::route(self.pos, m, |q| !next.contains(&q)) else {
                return false;
            };
            self.pos = q;
            // Já está na obra: começa daqui. Voltar a caminhar o poria de novo no traçado.
            self.start(&format!("Construindo · {}", idea.name), BATCH as u8);
            return true;
        }
        // Vai até a obra; se não há caminho, trabalha de onde está.
        if distance(self.pos, origin) > 3 && self.go_to(m, origin, &format!("Levando materiais · {}", idea.name)) {
            return true;
        }
        self.start(&format!("Construindo · {}", idea.name), BATCH as u8);
        true
    }

    /// Assenta um lote. A última leva transforma a planta em obra pronta.
    pub(super) fn lay_pieces(&mut self, t: usize) {
        let Some(mut idea) = self.business.idea.clone() else {
            return;
        };
        let Some(origin) = idea.origin else {
            return;
        };
        let (n, price) = batch(&idea.pieces, idea.built);
        if self.material_held(&idea.material) < price {
            return;
        }
        if Self::next_walls(origin, &idea).iter().any(|q| *q == self.pos || self.bodies.contains(q)) {
            return;
        }
        match idea.material.as_str() {
            "pedra" => self.stone -= price as u8,
            "metal" => *self.goods.entry("Metal".into()).or_default() -= price,
            _ => *self.goods.entry("Tábua".into()).or_default() -= price,
        }
        idea.built += n;
        if idea.built < cells(&idea.pieces) {
            self.business.idea = Some(idea);
            return;
        }
        self.note(t, &format!("Terminei {}, peça por peça.", idea.name));
        let effect = (!idea.effect.is_empty()).then(|| idea.effect.clone());
        self.business
            .creations
            .push(Creation::new(origin, self.name.clone(), idea, t, effect));
        self.business.idea = None;
        self.business.wish = None;
    }

    /// Desmonta uma obra minha e devolve o material para a bolsa.
    pub(super) fn dismantle_request(&mut self, msg: &str) -> Option<String> {
        let s = conversation::fold(msg);
        if !["desmont", "demol", "derrub"].iter().any(|w| s.contains(w))
            || s.contains("derrubar arvore")
        {
            return None;
        }
        let named = |name: &str| s.contains(&conversation::fold(name));
        if self
            .business
            .idea
            .as_ref()
            .is_some_and(|d| !d.pieces.is_empty() && named(&d.name))
        {
            let idea = self.business.idea.take()?;
            self.business.wish = None;
            self.give_back(&idea.material, spent(&idea.pieces, idea.built));
            return Some(format!("Desmontei o começo de {} e guardei as peças.", idea.name));
        }
        let k = self
            .business
            .creations
            .iter()
            .rposition(|c| named(&c.design.name))?;
        let mut c = self.business.creations.remove(k);
        let name = c.design.name.clone();
        if c.design.pieces.is_empty() {
            let d = &c.design;
            *self.goods.entry("Tábua".into()).or_default() += d.boards;
            *self.goods.entry("Cabo".into()).or_default() += d.handles;
            *self.goods.entry("Metal".into()).or_default() += d.metal;
            self.bag[1] = self.bag[1].saturating_add(d.logs);
            self.bag[2] = self.bag[2].saturating_add(d.fiber);
            self.stone = self.stone.saturating_add(d.stone);
            return Some(format!("Desmontei {name} e separei o material."));
        }
        // Pedra tem limite na bolsa: o que não couber continua de pé.
        if c.design.material == "pedra" {
            let room = u32::from(u8::MAX - self.stone);
            let mut left = c.design.built;
            while left > 0 && spent(&c.design.pieces, c.design.built) - spent(&c.design.pieces, left - 1) <= room {
                left -= 1;
            }
            self.give_back("pedra", spent(&c.design.pieces, c.design.built) - spent(&c.design.pieces, left));
            if left > 0 {
                c.design.built = left;
                self.business.creations.insert(k, c);
                return Some(format!(
                    "Desmontei parte de {name}. Minha bolsa de pedra encheu; o resto continua de pé."
                ));
            }
        } else {
            self.give_back(&c.design.material, spent(&c.design.pieces, c.design.built));
        }
        Some(format!("Desmontei {name} e separei as peças."))
    }

    fn give_back(&mut self, material: &str, n: u32) {
        match material {
            "pedra" => self.stone = self.stone.saturating_add(n.min(255) as u8),
            "metal" => *self.goods.entry("Metal".into()).or_default() += n,
            _ => *self.goods.entry("Tábua".into()).or_default() += n,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builder() -> Person {
        Person {
            name: "Tironi".into(),
            home: Some(64 * 20 + 20),
            pos: 64 * 20 + 20,
            axe: true,
            hp: 100,
            ..Default::default()
        }
    }
    fn finish(a: &mut Person) {
        let m = vec![0u8; AREA];
        for t in 0..20_000 {
            if a.business.idea.is_none() {
                return;
            }
            a.goods.insert("Tábua".into(), 1000);
            a.stone = 200;
            assert!(a.creation_work(t, &m));
            if a.action.starts_with("Construindo") {
                a.lay_pieces(t);
            }
        }
        panic!("a obra não terminou");
    }

    /// A obra casa por casa, como referência para os retângulos.
    fn naive(origin: usize, d: &Design) -> Vec<usize> {
        let mut out: Vec<usize> = laid(d)
            .filter(|(p, _)| p.kind == "parede")
            .flat_map(|(p, n)| {
                let w = u32::from(p.w);
                (0..n).filter_map(move |k| spot(origin, p.x + (k % w) as u16, p.y + (k / w) as u16))
            })
            .collect();
        out.sort_unstable();
        out
    }
    fn giant(kind: &str, built: u32) -> Design {
        let mut a = builder();
        a.creation_request("construa uma parede 6x1").unwrap();
        let mut d = a.business.idea.take().unwrap();
        d.pieces = vec![piece(kind, 0, 0, WIDE, TALL).unwrap()];
        d.built = built;
        d.origin = Some(index(0, 0));
        d
    }

    #[test]
    fn wall_rectangles_match_the_cells() {
        let mut d = giant("parede", 0);
        d.pieces = [("chao", 0, 0, 9, 4), ("parede", 60, 3, 11, 7), ("portao", 2, 2, 3, 3), ("parede", 570, 630, 40, 40)]
            .into_iter()
            .filter_map(|(k, x, y, w, h)| piece(k, x, y, w, h))
            .collect();
        for origin in [index(0, 0), index(100, 200), index(500, 620)] {
            for built in 0..=cells(&d.pieces) {
                d.built = built;
                let mut got: Vec<usize> = wall_rects(origin, &d)
                    .flat_map(|[x, y, w, h]| (y..y + h).flat_map(move |v| (x..x + w).map(move |u| index(u, v))))
                    .collect();
                got.sort_unstable();
                assert_eq!(got, naive(origin, &d), "{built}");
            }
        }
    }

    #[test]
    fn a_batch_costs_the_same_in_a_giant_work() {
        for (kind, walls) in [("parede", BATCH as usize), ("portao", 0)] {
            let d = giant(kind, 300_000);
            let origin = d.origin.unwrap();
            let bytes = crate::heap::allocated(|| {
                for _ in 0..100 {
                    assert_eq!(Person::next_walls(origin, &d).len(), walls, "{kind}");
                }
            });
            assert!(bytes < 100 * 512, "{kind}: {bytes} bytes em 100 lotes");
        }
    }

    #[test]
    fn sizes_come_from_the_sentence() {
        assert_eq!(sizes("muralha de 30 por 2"), Some((30, 2)));
        assert_eq!(sizes("casa 12x8"), Some((12, 8)));
        assert_eq!(sizes("muro de 500 metros"), Some((500, 1)));
        assert_eq!(sizes("um foguete"), None);
    }

    #[test]
    fn any_size_is_a_few_rectangles() {
        let wall = plan("muralha de pedra de 500 metros");
        assert_eq!(wall.len(), 1);
        assert_eq!(cells(&wall), 500);
        assert!(plan("castelo 80x60").len() < 12);
        assert!(plan("castelo").is_empty(), "sem medida, o modelo pronto continua");
    }

    #[test]
    fn a_house_is_laid_piece_by_piece_and_costs_by_size() {
        let mut a = builder();
        a.creation_request("construa uma casa 6x5").unwrap();
        let total = cells(&a.business.idea.as_ref().unwrap().pieces);
        a.goods.insert("Tábua".into(), 100);
        let m = vec![0u8; AREA];
        while !a.action.starts_with("Construindo") {
            assert!(a.creation_work(0, &m));
        }
        a.lay_pieces(1);
        assert_eq!(a.business.idea.as_ref().unwrap().built, BATCH);
        assert_eq!(a.boards(), 100 - BATCH);
        finish(&mut a);
        assert_eq!(a.business.creations[0].design.built, total);
    }

    #[test]
    fn the_same_thing_can_be_built_twice_in_different_places() {
        let mut a = builder();
        for _ in 0..2 {
            a.creation_request("construa uma parede 6x1").unwrap();
            finish(&mut a);
        }
        assert_eq!(a.business.creations.len(), 2);
        assert_ne!(a.business.creations[0].pos, a.business.creations[1].pos);
    }

    #[test]
    fn dismantling_returns_the_pieces() {
        let mut a = builder();
        a.creation_request("construa uma parede 10x1").unwrap();
        finish(&mut a);
        a.goods.insert("Tábua".into(), 0);
        a.dismantle_request("desmonte a parede 10x1").unwrap();
        assert_eq!(a.boards(), 10);
        assert!(a.business.creations.is_empty());
    }

    #[test]
    fn only_the_owner_dismantles() {
        let mut w = Land::new(7, false);
        w.add("Ana", 0, 0);
        w.add("Bia", 0, 0);
        let mut a = builder();
        a.creation_request("construa uma parede 6x1").unwrap();
        finish(&mut a);
        w.people[0].business.creations = a.business.creations.clone();
        w.converse(0, "desmonte a parede 6x1");
        assert_eq!(w.people[0].business.creations.len(), 1, "fala de outro não desmonta");
        w.player_advice(0, "desmonte a parede 6x1");
        assert!(w.people[0].business.creations.is_empty());
    }

    #[test]
    fn a_small_plan_never_buys_a_machine_or_a_big_effect() {
        let one = serde_json::json!([{"tipo":"chao","x":0,"y":0,"l":1,"a":1}]);
        let none = serde_json::Value::Null;
        for name in ["Foguete", "Ponte"] {
            let mut a = builder();
            assert!(a.propose_built(name, "", &none, &one));
            let d = a.business.idea.iter().chain(&a.business.waiting).next().unwrap();
            assert!(d.pieces.is_empty(), "{name} segue a receita real");
        }
        let mut a = builder();
        a.propose_built("Castelo", "", &none, &one);
        assert!(a.business.idea.as_ref().unwrap().effect.is_empty());
    }

    #[test]
    fn the_ai_can_draw_its_own_plan() {
        let drawn = drawn(&serde_json::json!([
            {"tipo":"parede","x":0,"y":0,"l":20,"a":1},
            {"tipo":"chão","x":0,"y":1,"l":20,"a":3},
            {"tipo":"dragão","x":0,"y":0},
            {"tipo":"teto","x":900,"y":0}
        ]));
        assert_eq!(drawn.len(), 2);
        assert_eq!(cells(&drawn), 80);
    }
}
