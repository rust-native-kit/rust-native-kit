//! Where sounds change their character. No audio backend is needed here.
use crate::{NodeId, SceneError, SceneResult, SoundBus};
use serde::{Deserialize, Serialize};

/// Which sounds a zone changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundGroup {
    /// Effects, voices and ambience, but neither music nor the interface.
    #[default]
    World,
    /// Everything but the interface.
    Game,
    Music,
    Effects,
    Voice,
    Ambience,
    Ui,
}
impl SoundGroup {
    pub fn contains(self, bus: SoundBus) -> bool {
        match self {
            Self::World => !matches!(bus, SoundBus::Music | SoundBus::Ui),
            Self::Game => bus != SoundBus::Ui,
            Self::Music => bus == SoundBus::Music,
            Self::Effects => bus == SoundBus::Effects,
            Self::Voice => bus == SoundBus::Voice,
            Self::Ambience => bus == SoundBus::Ambience,
            Self::Ui => bus == SoundBus::Ui,
        }
    }
}
/// What makes the sounds of a zone quieter while it plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuckBy {
    #[default]
    Voice,
    Effects,
    Music,
    Ambience,
    Ui,
}
impl DuckBy {
    pub fn bus(self) -> SoundBus {
        match self {
            Self::Voice => SoundBus::Voice,
            Self::Effects => SoundBus::Effects,
            Self::Music => SoundBus::Music,
            Self::Ambience => SoundBus::Ambience,
            Self::Ui => SoundBus::Ui,
        }
    }
}

/// Changes what the player hears while the listener is near this node, such
/// as muffled sounds under water. Zones fade in and out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SoundZone {
    /// Meters around the node with the full effect. 0 covers the whole scene.
    pub radius: f32,
    /// Further meters over which the effect fades out.
    pub fade: f32,
    pub sounds: SoundGroup,
    /// Remove tones above this many hertz. 0 is off.
    pub high_cut: f32,
    /// Remove tones below this many hertz. 0 is off.
    pub low_cut: f32,
    /// Loudness of a clear echo from 0 to 1.
    pub echo: f32,
    pub echo_time: f32,
    pub echo_repeat: f32,
    /// Bring loud and quiet sounds together, from 0 to 1.
    pub even: f32,
    /// Become quieter by this share while `duck_by` plays.
    pub duck: f32,
    pub duck_by: DuckBy,
}
impl Default for SoundZone {
    fn default() -> Self {
        Self {
            radius: 8.,
            fade: 3.,
            sounds: SoundGroup::World,
            high_cut: 800.,
            low_cut: 0.,
            echo: 0.,
            echo_time: 0.3,
            echo_repeat: 0.4,
            even: 0.,
            duck: 0.,
            duck_by: DuckBy::Voice,
        }
    }
}
impl SoundZone {
    pub const KEY: &'static str = "rnkit.sound_zone";
    pub const LIMIT: usize = 256;
    /// Changes nothing. Start from here in code.
    pub const NONE: Self = Self {
        radius: 0.,
        fade: 0.,
        sounds: SoundGroup::World,
        high_cut: 0.,
        low_cut: 0.,
        echo: 0.,
        echo_time: 0.3,
        echo_repeat: 0.4,
        even: 0.,
        duck: 0.,
        duck_by: DuckBy::Voice,
    };

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("radius", self.radius, 0., 100000.),
            ("fade", self.fade, 0., 100000.),
            ("echo", self.echo, 0., 1.),
            ("echo_time", self.echo_time, 0.01, 1.),
            ("echo_repeat", self.echo_repeat, 0., 0.9),
            ("even", self.even, 0., 1.),
            ("duck", self.duck, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        for (name, value) in [("high_cut", self.high_cut), ("low_cut", self.low_cut)] {
            if value != 0. && !(10. ..=20000.).contains(&value) {
                return Err(format!("Set {name} to 0, or between 10 and 20000 hertz."));
            }
        }
        if self.duck > 0. && self.sounds.contains(self.duck_by.bus()) {
            return Err("Sounds cannot become quieter because of themselves.".into());
        }
        Ok(())
    }
    /// Share of the effect at a distance in meters from the node.
    pub fn weight(&self, distance: f32) -> f32 {
        crate::ReverbZone {
            radius: self.radius,
            fade: self.fade,
            ..Default::default()
        }
        .weight(distance)
    }
    /// The same zone with only a share of its effect.
    #[must_use]
    pub fn faded(mut self, weight: f32) -> Self {
        // Frequencies are heard in ratios.
        let from = |open: f32, hz: f32| {
            if hz > 0. {
                open * (hz / open).powf(weight)
            } else {
                0.
            }
        };
        self.high_cut = from(20000., self.high_cut);
        self.low_cut = from(10., self.low_cut);
        for v in [&mut self.echo, &mut self.even, &mut self.duck] {
            *v *= weight;
        }
        self
    }
    /// Both together. The stronger one wins for each effect.
    #[must_use]
    pub fn with(mut self, other: Self) -> Self {
        if other.high_cut > 0. && (self.high_cut == 0. || other.high_cut < self.high_cut) {
            self.high_cut = other.high_cut;
        }
        self.low_cut = self.low_cut.max(other.low_cut);
        self.even = self.even.max(other.even);
        if other.echo > self.echo {
            self.echo = other.echo;
            self.echo_time = other.echo_time;
            self.echo_repeat = other.echo_repeat;
        }
        if other.duck > self.duck {
            self.duck = other.duck;
            self.duck_by = other.duck_by;
        }
        self
    }
    pub(crate) fn read(
        id: NodeId,
        name: &str,
        value: &serde_json::Value,
        count: &mut usize,
    ) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{name:?} · {} ({e})", Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)?;
        *count += 1;
        if *count > Self::LIMIT {
            return Err(SceneError::Limit("256 sound zones"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zones_fade_to_nothing_and_the_stronger_effect_wins() {
        let water = SoundZone {
            high_cut: 200.,
            ..SoundZone::default()
        };
        water.validate().unwrap();
        assert_eq!(water.faded(1.).high_cut, 200.);
        assert!((water.faded(0.5).high_cut - 2000.).abs() < 0.1);
        assert!((water.faded(0.).high_cut - 20000.).abs() < 0.1);
        let echo = SoundZone {
            echo: 0.5,
            echo_time: 0.7,
            high_cut: 0.,
            ..water
        };
        for both in [water.with(echo), echo.with(water)] {
            assert_eq!((both.high_cut, both.echo, both.echo_time), (200., 0.5, 0.7));
        }
        assert!(
            SoundZone {
                high_cut: 5.,
                ..water
            }
            .validate()
            .is_err()
        );
        let duck = |sounds| {
            SoundZone {
                duck: 0.5,
                sounds,
                ..water
            }
            .validate()
        };
        assert!(duck(SoundGroup::Music).is_ok() && duck(SoundGroup::World).is_err());
    }
}
