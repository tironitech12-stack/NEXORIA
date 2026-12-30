//! Envio incremental do estado. Remendo: `[v]` troca o valor, `[]` apaga a chave
//! e `{chave: remendo}` desce em um objeto ou em uma lista (chave = índice).
use serde_json::{Map, Value, json};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

/// O mapa fica fora da árvore JSON: um byte por bloco, dividido entre as conexões.
pub type Tiles = Arc<Vec<u8>>;

/// Partes iguais para todos (obras, construções, civilização), montadas uma vez e divididas
/// entre as conexões: refeitas a cada pedido, eram o maior gasto de processador.
pub type Common = Arc<Value>;

/// Devolve a cópia já guardada se o mapa não mudou.
pub fn share(cache: &mut Tiles, tiles: &[u8]) -> Tiles {
    if cache.as_slice() != tiles {
        *cache = Arc::new(tiles.to_vec());
    }
    cache.clone()
}

fn diff_tiles(old: &[u8], new: &[u8]) -> Option<Value> {
    if old == new {
        return None;
    }
    if old.len() > new.len() {
        return Some(json!([new]));
    }
    let changed: Vec<_> = (0..new.len())
        .filter(|&i| old.get(i) != Some(&new[i]))
        .collect();
    // Cada troca ocupa menos de 16 bytes e cada bloco do mapa inteiro pelo menos 2.
    let few = changed.len() < new.len() / 8;
    let patch = Value::Object(
        changed
            .into_iter()
            .map(|i| (i.to_string(), json!([new[i]])))
            .collect(),
    );
    if few {
        return Some(patch);
    }
    let whole = json!([new]);
    Some(if patch.to_string().len() < whole.to_string().len() {
        patch
    } else {
        whole
    })
}

fn diff(old: &Value, new: &Value) -> Option<Value> {
    if old == new {
        return None;
    }
    let mut patch = Map::new();
    match (old, new) {
        (Value::Object(a), Value::Object(b)) => {
            for key in a.keys().filter(|k| !b.contains_key(*k)) {
                patch.insert(key.clone(), json!([]));
            }
            for (key, value) in b {
                let change = match a.get(key) {
                    Some(before) => diff(before, value),
                    None => Some(json!([value])),
                };
                if let Some(change) = change {
                    patch.insert(key.clone(), change);
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() <= b.len() => {
            for (i, value) in b.iter().enumerate() {
                let change = match a.get(i) {
                    Some(before) => diff(before, value),
                    None => Some(json!([value])),
                };
                if let Some(change) = change {
                    patch.insert(i.to_string(), change);
                }
            }
            let patch = Value::Object(patch);
            let whole = json!([new]);
            return Some(if patch.to_string().len() < whole.to_string().len() {
                patch
            } else {
                whole
            });
        }
        _ => return Some(json!([new])),
    }
    Some(Value::Object(patch))
}

/// Último estado enviado nesta conexão. Nasce e morre com ela: reconectar ou
/// reiniciar o servidor sempre recomeça com o estado completo.
pub struct Link {
    rev: u64,
    sent: Option<(Value, Option<Tiles>, Option<Common>)>,
}
impl Link {
    pub fn new() -> Self {
        // Começa no relógio para não repetir revisões de uma conexão anterior.
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            rev: now.map_or(1, |t| t.as_millis() as u64),
            sent: None,
        }
    }
    /// `have` é a revisão que o cliente diz ter; `keep` guarda este estado para o próximo envio.
    /// `tiles` e `common` seguem no mesmo pacote para o cliente, junto do resto.
    pub fn pack(
        &mut self,
        have: Option<u64>,
        keep: bool,
        mut packet: Value,
        tiles: Option<Tiles>,
        common: Option<Common>,
    ) -> String {
        let base = self.rev;
        self.rev += 1;
        let text = match &self.sent {
            Some((sent, old, before)) if have == Some(base) => {
                let mut delta = diff(sent, &packet).unwrap_or_else(|| json!({}));
                let change = match (old, &tiles) {
                    (Some(a), Some(b)) => diff_tiles(a, b),
                    (None, Some(b)) => Some(json!([b.as_slice()])),
                    (Some(_), None) => Some(json!([])),
                    (None, None) => None,
                };
                if let Some(change) = change {
                    delta["tiles"] = change;
                }
                // O mesmo bloco de antes não precisa nem ser comparado.
                if let (Some(a), Some(b)) = (before, &common)
                    && !Arc::ptr_eq(a, b)
                    && let Some(Value::Object(changes)) = diff(a, b)
                    && let Some(all) = delta.as_object_mut()
                {
                    all.extend(changes);
                }
                json!({"rev":self.rev,"base":base,"delta":delta}).to_string()
            }
            _ => {
                packet["rev"] = json!(self.rev);
                let mut full = packet.to_string();
                if let Some(o) = packet.as_object_mut() {
                    o.remove("rev");
                }
                if let Some(common) = &common {
                    full.pop();
                    full.push(',');
                    full.push_str(&common.to_string()[1..]);
                }
                if let Some(tiles) = &tiles {
                    full.pop();
                    full.push_str(",\"tiles\":");
                    full.push_str(&serde_json::to_string(tiles.as_slice()).expect("mapa"));
                    full.push('}');
                }
                full
            }
        };
        self.sent = keep.then_some((packet, tiles, common));
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Land, Request, Session, reply};
    use std::collections::BTreeMap;

    fn apply(old: &Value, patch: &Value) -> Value {
        if let Some(set) = patch.as_array() {
            return set[0].clone();
        }
        let mut out = old.clone();
        for (key, change) in patch.as_object().unwrap() {
            match &mut out {
                Value::Object(o) if change == &json!([]) => {
                    o.remove(key);
                }
                Value::Object(o) => {
                    let next = apply(o.get(key).unwrap_or(&Value::Null), change);
                    o.insert(key.clone(), next);
                }
                Value::Array(a) => {
                    let i: usize = key.parse().unwrap();
                    if i >= a.len() {
                        a.resize(i + 1, Value::Null);
                    }
                    a[i] = apply(&a[i], change);
                }
                _ => panic!("remendo sem base"),
            }
        }
        out
    }
    /// Como o servidor: o mapa viaja separado do resto.
    fn pack(link: &mut Link, have: Option<u64>, keep: bool, mut packet: Value) -> String {
        let tiles = packet.as_object_mut().unwrap().remove("tiles").unwrap();
        let tiles: Vec<u8> = serde_json::from_value(tiles).unwrap();
        link.pack(have, keep, packet, Some(Arc::new(tiles)), None)
    }
    fn view(w: &mut Land) -> Value {
        let session = Session {
            key: "aa".into(),
            demo: false,
            room: "LOCAL".into(),
        };
        let mut ids = BTreeMap::from([("aa".to_string(), 0)]);
        let raw = reply(w, &mut ids, session, Request::Poll { have: None }, "LOCAL");
        serde_json::from_str(&raw).unwrap()
    }
    fn parse(raw: &str) -> Value {
        serde_json::from_str(raw).unwrap()
    }
    fn world() -> Land {
        let mut w = Land::new(518, false);
        w.add("Ana", 0, 0);
        w
    }
    fn rev(packet: &Value) -> Option<u64> {
        packet["rev"].as_u64()
    }

    #[test]
    fn map_travels_once_and_then_by_cell() {
        let mut w = world();
        let mut link = Link::new();
        let first = parse(&pack(&mut link, None, true, view(&mut w)));
        assert_eq!(first["tiles"].as_array().unwrap().len(), crate::sim::AREA);
        let same = pack(&mut link, rev(&first), true, view(&mut w));
        assert!(same.len() < 80, "{same}");
        let same = parse(&same);
        assert_eq!(same["delta"], json!({}));
        assert_eq!(same["base"], first["rev"]);
        w.tiles[70] = 9;
        let changed = parse(&pack(&mut link, rev(&same), true, view(&mut w)));
        assert_eq!(changed["delta"]["tiles"], json!({"70":[9]}));
    }
    #[test]
    fn unknown_revision_gets_everything() {
        let mut w = world();
        let mut link = Link::new();
        let first = parse(&pack(&mut link, None, true, view(&mut w)));
        let second = parse(&pack(&mut link, rev(&first), true, view(&mut w)));
        for have in [rev(&first), Some(0), Some(u64::MAX), None] {
            let full = parse(&pack(&mut link, have, true, view(&mut w)));
            assert_eq!(full["tiles"].as_array().unwrap().len(), crate::sim::AREA);
            assert!(full.get("delta").is_none());
        }
        // Outra conexão (ou servidor reiniciado) não aceita a revisão antiga.
        let full = parse(&pack(&mut Link::new(), rev(&second), true, view(&mut w)));
        assert_eq!(full["tiles"].as_array().unwrap().len(), crate::sim::AREA);
    }
    #[test]
    fn old_client_still_gets_full_map() {
        let old = serde_json::from_str(r#"{"op":"Poll"}"#).unwrap();
        assert!(matches!(old, Request::Poll { have: None }));
        let new = serde_json::from_str(r#"{"op":"Poll","have":7}"#).unwrap();
        assert!(matches!(new, Request::Poll { have: Some(7) }));
        let mut w = world();
        let mut link = Link::new();
        for _ in 0..3 {
            let packet = parse(&pack(&mut link, None, false, view(&mut w)));
            assert_eq!(packet["tiles"].as_array().unwrap().len(), crate::sim::AREA);
            w.step();
        }
        assert!(link.sent.is_none());
    }
    #[test]
    fn patches_rebuild_the_exact_state() {
        let mut w = world();
        let mut link = Link::new();
        let mut state = view(&mut w);
        let mut last = parse(&pack(&mut link, None, true, state.clone()));
        for tick in 0..400 {
            w.step();
            if tick == 200 {
                w.add("Noa", 1, 1);
            }
            let now = view(&mut w);
            last = parse(&pack(&mut link, rev(&last), true, now.clone()));
            state = apply(&state, &last["delta"]);
            assert_eq!(state, now);
        }
    }
    #[test]
    fn shared_parts_reach_the_client_like_the_rest() {
        let common = |v: Value| Some(Arc::new(v));
        let mut link = Link::new();
        let first = common(json!({"creations":[1],"walled":[]}));
        let full = parse(&link.pack(None, true, json!({"tick":1}), None, first.clone()));
        assert_eq!((&full["tick"], &full["creations"]), (&json!(1), &json!([1])));
        let same = parse(&link.pack(rev(&full), true, json!({"tick":1}), None, first));
        assert_eq!(same["delta"], json!({}));
        let grown = common(json!({"creations":[1,2],"walled":[]}));
        let next = parse(&link.pack(rev(&same), true, json!({"tick":2}), None, grown));
        assert_eq!(apply(&full, &next["delta"])["creations"], json!([1, 2]));
        assert!(next["delta"].get("walled").is_none());
    }
    #[test]
    fn removes_grows_shrinks_and_nulls() {
        let old = json!({"a":1,"b":[1,2,3],"c":{"x":null},"d":[]});
        let new = json!({"b":[1,2],"c":{"x":[]},"d":[1,2,3,4,5,6,7,8,9,10,11,12],"e":null});
        assert_eq!(apply(&old, &diff(&old, &new).unwrap()), new);
        assert_eq!(apply(&new, &diff(&new, &old).unwrap()), old);
    }
    #[test]
    fn a_connection_keeps_little_memory_and_shares_the_map() {
        let mut w = world();
        let state = view(&mut w);
        let tree = crate::heap::retained(|| state.clone());
        let mut cache = Tiles::default();
        let (mut a, mut b) = (Link::new(), Link::new());
        let kept = crate::heap::retained(|| {
            let mut light = state.clone();
            light.as_object_mut().unwrap().remove("tiles");
            let tiles = share(&mut cache, &w.tiles);
            a.pack(None, true, light, Some(tiles), None);
        });
        let tiles = share(&mut cache, &w.tiles);
        let (first, second) = (a.sent.as_ref().unwrap(), state.clone());
        assert!(Arc::ptr_eq(first.1.as_ref().unwrap(), &tiles));
        b.pack(None, true, second, Some(tiles), None);
        println!("memória por conexão: antes {tree} bytes, agora {kept} bytes (mapa incluído)");
        assert!(
            kept < 3_000_000 && tree > 4 * kept,
            "antes {tree}, agora {kept}"
        );
    }
}
