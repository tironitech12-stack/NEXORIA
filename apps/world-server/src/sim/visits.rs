use super::AREA;
use serde::{
    Deserializer, Serializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
};
use std::fmt;

// Accept legacy dense arrays and write only visited positions.
pub fn serialize<S: Serializer>(values: &[u16], s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(values.iter().enumerate().filter(|(_, v)| **v != 0))
}
pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u16>, D::Error> {
    struct Visits;
    impl<'de> Visitor<'de> for Visits {
        type Value = Vec<u16>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("visit counts")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut v = Vec::new();
            while let Some(n) = seq.next_element()? {
                v.push(n);
            }
            Ok(v)
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut v = vec![0; AREA];
            while let Some((p, n)) = map.next_entry::<usize, u16>()? {
                *v.get_mut(p)
                    .ok_or_else(|| A::Error::custom("invalid tile"))? = n;
            }
            Ok(v)
        }
    }
    d.deserialize_any(Visits)
}
