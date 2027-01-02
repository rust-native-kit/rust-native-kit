//! Project identifiers survive file moves, builds and runtime handle changes.
use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct AssetId(String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidId;
impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected an asset ID of 1–96 ASCII letters, digits, dashes, underscores or dots, starting with a letter or digit")
    }
}
impl std::error::Error for InvalidId {}
impl AssetId {
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidId> {
        value.into().try_into()
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn valid(s: &str) -> bool {
        (1..=96).contains(&s.len())
            && s.as_bytes()[0].is_ascii_alphanumeric()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    }
}
impl TryFrom<String> for AssetId {
    type Error = InvalidId;
    fn try_from(v: String) -> Result<Self, InvalidId> {
        if Self::valid(&v) {
            Ok(Self(v))
        } else {
            Err(InvalidId)
        }
    }
}
impl FromStr for AssetId {
    type Err = InvalidId;
    fn from_str(v: &str) -> Result<Self, InvalidId> {
        Self::new(v)
    }
}
impl fmt::Display for AssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for AssetId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl std::borrow::Borrow<str> for AssetId {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
