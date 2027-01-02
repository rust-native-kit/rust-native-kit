//! What a room looks like from inside, for everything that shines in it.
use crate::{NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// The node is a box of one meter. Scale it to the walls of a room. Its middle
/// looks around once, and shapes inside the box then mirror the room and take
/// its light, instead of that of the sky.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Probe3D {
    pub brightness: f32,
    /// How much of the box blends into what is around it, from its sides.
    pub fade: f32,
    /// Pixels along each of the six pictures.
    pub detail: ProbeDetail,
    /// The walls are where the box ends. Turn it off outdoors, where what it
    /// mirrors is far away.
    pub walls: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeDetail {
    Low,
    #[default]
    Medium,
    High,
}
impl ProbeDetail {
    pub fn pixels(self) -> u32 {
        match self {
            Self::Low => 64,
            Self::Medium => 128,
            Self::High => 256,
        }
    }
}
impl Default for Probe3D {
    fn default() -> Self {
        Self {
            brightness: 1.,
            fade: 0.1,
            detail: ProbeDetail::default(),
            walls: true,
        }
    }
}
impl Probe3D {
    pub const KEY: &'static str = "rnkit.reflection_probe";
    /// The eight that are nearest to the camera are drawn.
    pub const LIMIT: usize = 64;

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, hi) in [
            ("brightness", self.brightness, 100.),
            ("fade", self.fade, 1.),
        ] {
            if !(0. ..=hi).contains(&value) {
                return Err(format!("Set {name} between 0 and {hi}."));
            }
        }
        Ok(())
    }
    pub(crate) fn read(id: NodeId, name: &str, value: &serde_json::Value) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{name:?} · {} ({e})", Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)
    }
}
