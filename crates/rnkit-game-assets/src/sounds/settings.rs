//! Portable playback metadata for short clips. No mixer or device required.
use serde::{Deserialize, Serialize};

/// Portable channel names in scene files, independent of the device plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundBus {
    Music,
    #[default]
    Effects,
    Voice,
    Ambience,
    Ui,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SoundSettings {
    pub bus: SoundBus,
    pub gain: f32,
    pub priority: u8,
    pub looping: bool,
    pub spatial: bool,
    pub near: f32,
    pub far: f32,
}
impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            bus: SoundBus::Effects,
            gain: 1.,
            priority: 64,
            looping: false,
            spatial: false,
            near: 1.,
            far: 24.,
        }
    }
}

impl SoundSettings {
    pub fn validate(&self) -> Result<(), String> {
        let s = self;
        if !(0.0..=4.0).contains(&s.gain) {
            return Err("expected gain in the range 0..=4".into());
        }
        if !s.near.is_finite() || !s.far.is_finite() || s.near < 0. || s.far <= s.near {
            return Err("expected finite distances with 0 <= near < far".into());
        }
        Ok(())
    }
}

#[cfg(feature = "audio")]
impl From<SoundBus> for rnkit_game_audio::Bus {
    fn from(value: SoundBus) -> Self {
        match value {
            SoundBus::Effects => Self::Effects,
            SoundBus::Music => Self::Music,
            SoundBus::Voice => Self::Voice,
            SoundBus::Ambience => Self::Ambience,
            SoundBus::Ui => Self::Ui,
        }
    }
}
