//! A development restart may transfer explicitly named, small values.
//! No application resources, live handles or code are part of the payload.
use super::VERSION;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RESTORE_LIMIT: usize = 64 * 1024;
pub const ITEM_LIMIT: usize = 8 * 1024;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    version: u16,
    pub current: String,
    pub next: String,
}
fn valid_id(id: &str) -> bool {
    (1..=80).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
impl Capture {
    pub fn new(current: &str, next: &str) -> Option<Self> {
        (current != next && valid_id(current) && valid_id(next)).then(|| Self {
            version: VERSION,
            current: current.into(),
            next: next.into(),
        })
    }
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("capture request")
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 512 {
            return None;
        }
        let req: Self = serde_json::from_slice(bytes).ok()?;
        if req.version != VERSION {
            return None;
        }
        Self::new(&req.current, &req.next)
    }
    pub fn file(build: &str) -> Option<String> {
        valid_id(build).then(|| format!("rnkit-restore-{build}.json"))
    }
}
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Saved {
    pub version: u32,
    pub kind: String,
    pub data: String,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u16,
    pub target: String,
    pub values: BTreeMap<String, Saved>,
}
impl Snapshot {
    pub fn empty(target: &str) -> Self {
        Self {
            version: VERSION,
            target: target.into(),
            values: BTreeMap::new(),
        }
    }
    pub fn encode(&self) -> Option<String> {
        let encoded = serde_json::to_string(self).ok()?;
        (encoded.len() <= RESTORE_LIMIT).then_some(encoded)
    }
    pub fn decode(bytes: &[u8], target: &str) -> Option<Self> {
        if bytes.len() > RESTORE_LIMIT {
            return None;
        }
        let snapshot: Self = serde_json::from_slice(bytes).ok()?;
        (snapshot.version == VERSION
            && snapshot.target == target
            && snapshot
                .values
                .iter()
                .all(|(k, v)| !k.is_empty() && k.len() <= 160 && v.data.len() <= ITEM_LIMIT))
        .then_some(snapshot)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requests_are_versioned_and_scoped_to_safe_build_names() {
        for key in [
            "",
            ".a",
            "../x",
            "path/file",
            "A:B",
            "\\\\",
            "one two",
            "a\nb",
            "-x;",
        ] {
            assert!(Capture::new("source", key).is_none());
            assert!(Capture::file(key).is_none());
        }
        let r = Capture::new("session-1", "session-2").unwrap();
        assert_eq!(Capture::decode(r.encode().as_bytes()), Some(r));
        assert!(Capture::decode(&[b' '; 520]).is_none());
    }
    #[test]
    fn restored_values_only_belong_to_the_intended_next_build() {
        let mut out = Snapshot::empty("app-2");
        out.values.insert(
            "page".into(),
            Saved {
                kind: "u32".into(),
                version: 1,
                data: "7".into(),
            },
        );
        let bytes = out.encode().unwrap();
        assert!(Snapshot::decode(bytes.as_bytes(), "app-3").is_none());
        assert_eq!(Snapshot::decode(bytes.as_bytes(), "app-2"), Some(out));
        assert!(Snapshot::decode(&vec![0; RESTORE_LIMIT + 1], "app-2").is_none());
    }
}
