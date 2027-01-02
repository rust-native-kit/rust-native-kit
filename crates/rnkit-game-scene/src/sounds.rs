//! Portable sound references for loaders that do not host the ECS or audio graph.
use super::{AssetId, SceneDocument, SceneError, SceneResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The same typed asset reference is used in the SDK, prefabs and the packager.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundAsset {
    #[serde(rename = "$asset")]
    pub id: AssetId,
}

impl SoundAsset {
    pub const SOURCE_KEY: &'static str = "rnkit.audio_source";
}

pub use rnkit_game_assets::{SoundBus, SoundSettings};

/// Wire format used by both runtime components and offline scene checks.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundSourceData {
    pub clip: SoundAsset,
    #[serde(default)]
    pub settings: SoundSettings,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundListenerData {}
impl SoundListenerData {
    pub const KEY: &'static str = "rnkit.audio_listener";
}

impl SceneDocument {
    /// Validate built-in sound settings and collect the unique short clips,
    /// including hidden nodes. Custom components may stream longer tracks.
    pub fn sound_clips(&self) -> SceneResult<BTreeSet<AssetId>> {
        let mut clips = BTreeSet::new();
        let mut listener = None;
        for (id, node) in self.nodes() {
            if let Some(value) = node.components.get(SoundListenerData::KEY) {
                SoundListenerData::deserialize(value).map_err(|e| {
                    SceneError::Component(id, format!("invalid sound listener ({e})"))
                })?;
                if let Some(first) = listener.replace(id) {
                    return Err(SceneError::Component(
                        id,
                        format!("sound listener already assigned to node {first}"),
                    ));
                }
            }
            if let Some(value) = node.components.get(SoundAsset::SOURCE_KEY) {
                let source = SoundSourceData::deserialize(value).map_err(|e| {
                    SceneError::Component(id, format!("invalid sound source ({e})"))
                })?;
                source
                    .settings
                    .validate()
                    .map_err(|e| SceneError::Component(id, e))?;
                clips.insert(source.clip.id);
            }
        }
        Ok(clips)
    }
}
