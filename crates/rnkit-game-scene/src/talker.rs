//! Somebody to talk to.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TalkStart {
    /// The player presses Interact while near.
    #[default]
    Interact,
    /// The player comes near.
    Near,
}
/// Begins a `talk` of the story of the project with the local character.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Talker {
    /// The name behind `talk` in a story file.
    pub talk: String,
    pub start: TalkStart,
    /// How near the character has to be, in meters.
    pub reach: f32,
}
impl Default for Talker {
    fn default() -> Self {
        Self {
            talk: "hello".into(),
            start: TalkStart::default(),
            reach: 1.5,
        }
    }
}
impl crate::SceneDocument {
    /// The panel for conversations that Studio offers: `Speaker`, `Line` and
    /// three choices.
    pub fn dialogue() -> crate::SceneResult<Self> {
        Self::parse(include_bytes!("../presets/dialogue.scene"))
    }
    /// The panel for the bag that Studio offers, with 24 places.
    pub fn bag() -> crate::SceneResult<Self> {
        Self::parse(include_bytes!("../presets/bag.scene"))
    }
}
impl Talker {
    pub const KEY: &'static str = "rnkit.talker";
    pub fn new(talk: impl Into<String>) -> Self {
        Self {
            talk: talk.into(),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let name = |c: char| c.is_alphanumeric() || c == '_';
        if self.talk.is_empty() || !self.talk.chars().all(name) {
            return Err("Write the name of a talk of the story, without spaces.".into());
        }
        if !(0.01..=1000.).contains(&self.reach) {
            return Err("Use a reach of 0.01 to 1000 meters.".into());
        }
        Ok(())
    }
}
