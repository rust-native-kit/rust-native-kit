//! Where a scene echoes. No audio backend is needed to edit or check it.
use crate::{NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// Sounds of the game echo while the listener is near this node. Zones fade
/// into each other. Music and interface sounds stay dry.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReverbZone {
    /// Meters around the node with the full effect. 0 covers the whole scene.
    pub radius: f32,
    /// Further meters over which the effect fades out.
    pub fade: f32,
    /// Loudness of the echoes from 0 to 1.
    pub amount: f32,
    /// Seconds until the echoes have faded.
    pub decay: f32,
    /// How much high tones fade first, from hard (0) to soft walls (1).
    pub damping: f32,
}
impl Default for ReverbZone {
    fn default() -> Self {
        Self {
            radius: 8.,
            fade: 3.,
            amount: 0.35,
            decay: 1.5,
            damping: 0.5,
        }
    }
}
impl ReverbZone {
    pub const KEY: &'static str = "rnkit.reverb_zone";
    pub const LIMIT: usize = 256;

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("radius", self.radius, 0., 100000.),
            ("fade", self.fade, 0., 100000.),
            ("amount", self.amount, 0., 1.),
            ("decay", self.decay, 0.05, 30.),
            ("damping", self.damping, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
    /// Share of the effect at a distance in meters from the node.
    pub fn weight(&self, distance: f32) -> f32 {
        if self.radius == 0. || distance <= self.radius {
            1.
        } else if distance < self.radius + self.fade {
            1. - (distance - self.radius) / self.fade
        } else {
            0.
        }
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
            return Err(SceneError::Limit("256 reverb zones"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_zone_fades_at_its_edge_and_zero_covers_everything() {
        let zone = ReverbZone {
            radius: 4.,
            fade: 2.,
            ..ReverbZone::default()
        };
        assert_eq!(
            [0., 4., 5., 6., 9.].map(|d| zone.weight(d)),
            [1., 1., 0.5, 0., 0.]
        );
        let sharp = ReverbZone { fade: 0., ..zone };
        assert_eq!([4., 4.01].map(|d| sharp.weight(d)), [1., 0.]);
        let all = ReverbZone { radius: 0., ..zone };
        assert_eq!(all.weight(1e9), 1.);
        assert!(ReverbZone { decay: 0., ..zone }.validate().is_err());
    }
}
