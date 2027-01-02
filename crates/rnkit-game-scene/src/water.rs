//! Rivers, lakes and seas.
use crate::{NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// A level square of one meter around the node. Scale the node for the size.
/// What lies below shines through, less the deeper it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Water3D {
    pub shallow: [u8; 3],
    pub deep: [u8; 3],
    /// Meters until nothing below is visible.
    pub clarity: f32,
    /// Height of the ripples from a mirror (0) to a storm (1).
    pub waves: f32,
    /// Meters from one large ripple to the next.
    pub length: f32,
    pub speed: f32,
    /// Direction in which it flows, in degrees around Y.
    pub flow: f32,
    /// Meters of foam along the shore.
    pub foam: f32,
    /// How strongly bodies are pushed up, in multiples of their weight. At 1
    /// they hover, above that they float, and at 0 they sink.
    pub lift: f32,
    /// Speed in meters per second at which the flow carries bodies along.
    pub current: f32,
}
impl Default for Water3D {
    fn default() -> Self {
        Self {
            shallow: [70, 170, 165],
            deep: [10, 52, 74],
            clarity: 4.,
            waves: 0.35,
            length: 3.5,
            speed: 1.,
            flow: 20.,
            foam: 0.35,
            lift: 1.6,
            current: 0.,
        }
    }
}
impl Water3D {
    pub const KEY: &'static str = "rnkit.water";
    pub const LIMIT: usize = 256;

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("clarity", self.clarity, 0.01, 1000.),
            ("waves", self.waves, 0., 1.),
            ("length", self.length, 0.05, 1000.),
            ("speed", self.speed, 0., 100.),
            ("flow", self.flow, -360., 360.),
            ("foam", self.foam, 0., 100.),
            ("lift", self.lift, 0., 20.),
            ("current", self.current, 0., 100.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
    pub(crate) fn read(
        id: NodeId,
        node: &crate::Node,
        value: &serde_json::Value,
    ) -> SceneResult<()> {
        let fail =
            |e: String| SceneError::Component(id, format!("{:?} · {} ({e})", node.name, Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)?;
        if node.components.contains_key(crate::PRIMITIVE_KEY) {
            return Err(fail(
                "Use an object without a shape. The water is its surface.".into(),
            ));
        }
        Ok(())
    }
}
