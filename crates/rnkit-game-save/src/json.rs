//! serde_json normally keeps the last value when a JSON map contains duplicate
//! keys. Authoring data with an ambiguous key must fail before it can be saved.
use serde::{
    Deserializer,
    de::{self, Deserialize, MapAccess, SeqAccess, Visitor},
};
use serde_json::Value;
use std::fmt;
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Reader;
        impl<'de> Visitor<'de> for Reader {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("unambiguous JSON")
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_bool<E: de::Error>(self, x: bool) -> Result<Unique, E> {
                Ok(Unique(x.into()))
            }
            fn visit_u64<E: de::Error>(self, x: u64) -> Result<Unique, E> {
                Ok(Unique(x.into()))
            }
            fn visit_i64<E: de::Error>(self, x: i64) -> Result<Unique, E> {
                Ok(Unique(x.into()))
            }
            fn visit_f64<E: de::Error>(self, x: f64) -> Result<Unique, E> {
                if !x.is_finite() {
                    return Err(E::custom("non-finite number"));
                }
                Ok(Unique(x.into()))
            }
            fn visit_str<E: de::Error>(self, x: &str) -> Result<Unique, E> {
                Ok(Unique(x.into()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut values = vec![];
                while let Some(Unique(v)) = seq.next_element()? {
                    values.push(v);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut values = serde_json::Map::new();
                while let Some(key) = map.next_key::<String>()? {
                    if values.contains_key(&key) {
                        return Err(de::Error::custom(format!(
                            "duplicate key {:?}",
                            key.chars().take(128).collect::<String>()
                        )));
                    }
                    let Unique(v) = map.next_value()?;
                    values.insert(key, v);
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        d.deserialize_any(Reader)
    }
}
pub fn unique_json(bytes: &[u8]) -> Result<Value, serde_json::Error> {
    serde_json::from_slice::<Unique>(bytes).map(|u| u.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_floats_round_trip_without_changing_scene_or_save_data() {
        for value in [
            f64::from(0.12_f32),
            f64::MIN_POSITIVE,
            f64::MAX,
            -0.0,
            1.2345678901234567,
        ] {
            let bytes = serde_json::to_vec(&value).unwrap();
            assert_eq!(
                unique_json(&bytes).unwrap().as_f64().unwrap().to_bits(),
                value.to_bits()
            );
        }
    }
    #[test]
    fn rejects_escaped_duplicates_anywhere() {
        assert!(unique_json(br#"{"a":[{"a":1,"\u0061":2}]}"#).is_err());
        assert!(unique_json(br#"{"n":null,"a":[-1,2,1.25,"x",false]}"#).is_ok());
    }
}
