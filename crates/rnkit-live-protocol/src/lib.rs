//! A whole snapshot of literal changes relative to one compiled build.
//! The separate module channel is reserved for development hosts.
#[cfg(feature = "tunnel")]
pub mod delta;
pub mod module;
pub mod restore;
#[cfg(feature = "tunnel")]
pub mod tunnel;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const LIMIT: usize = 1024 * 1024;
pub const VERSION: u16 = 1;
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub file: String,
    pub line: u32,
    pub column: u32,
}
impl Slot {
    pub fn new(file: &str, line: u32, column: u32) -> Self {
        Self {
            file: file.replace('\\', "/"),
            line,
            column,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Value {
    Text(String),
    Rgb([u8; 3]),
    Radius(u16),
    FontSize(u16),
    Gap(u16),
    Padding(u16),
    Elevation(u16),
}
impl Value {
    pub fn compatible(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub slot: Slot,
    pub original: Value,
    pub value: Value,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    pub version: u16,
    pub build: String,
    pub sequence: u64,
    pub changes: Vec<Change>,
}
impl Patch {
    pub fn new(build: &str, sequence: u64, changes: Vec<Change>) -> Self {
        Self {
            version: VERSION,
            build: build.to_string(),
            sequence,
            changes,
        }
    }
    pub fn valid(&self) -> bool {
        let mut slots = HashSet::new();
        self.version == VERSION
            && !self.build.is_empty()
            && self.build.len() <= 80
            && self.sequence > 0
            && self.changes.iter().all(|c| {
                c.slot.line > 0
                    && c.slot.column > 0
                    && !c.slot.file.is_empty()
                    && slots.insert(&c.slot)
                    && c.original.compatible(&c.value)
            })
    }
    pub fn encode(&self) -> Option<String> {
        if !self.valid() {
            return None;
        }
        let json = serde_json::to_string(self).ok()?;
        (json.len() <= LIMIT).then_some(json)
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > LIMIT {
            return None;
        }
        let patch: Self = serde_json::from_slice(bytes).ok()?;
        patch.valid().then_some(patch)
    }
}

/// A native host writes the receipt after the UI-thread flush. A live slot
/// can legitimately be unmounted (for example, in a deferred destination).
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub build: String,
    pub sequence: u64,
    pub accepted: bool,
    pub mounted: usize,
    /// The new code itself failed while it started. The previous screen stays.
    #[serde(default)]
    pub stopped: bool,
    /// The host retained this module until a native interaction ends.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deferred: bool,
    /// The `#[api]` functions that the new code asks for and this build of the
    /// app does not have. The app has to be built again.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub api: String,
}
impl Receipt {
    pub const FILE: &'static str = "rnkit-live-status.json";
    pub fn encode(&self) -> String {
        serde_json::to_string(self).expect("receipt")
    }
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 512 {
            return None;
        }
        serde_json::from_slice(bytes).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_all_fields_and_reject_ambiguous_or_mixed_type_writes() {
        let one = Change {
            slot: Slot::new("src\\view.rs", 2, 3),
            original: Value::Text("처음".into()),
            value: Value::Text("지금".into()),
        };
        assert_eq!(one.slot.file, "src/view.rs");
        let mut packet = Patch::new("session", 1, vec![one.clone()]);
        assert_eq!(
            Patch::decode(packet.encode().unwrap().as_bytes()),
            Some(packet.clone())
        );
        packet.changes.push(one);
        assert!(packet.encode().is_none());
        packet.changes.pop();
        packet.changes[0].value = Value::Radius(42);
        assert!(packet.encode().is_none());
        packet.changes.clear();
        assert!(packet.valid());
        packet.version += 1;
        assert!(Patch::decode(&serde_json::to_vec(&packet).unwrap()).is_none());
        assert!(Patch::decode(&vec![0; LIMIT + 1]).is_none());
    }
}
