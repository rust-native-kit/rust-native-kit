//! Grass, flowers, stones and trees that grow by themselves over an area.
use crate::{ModelAsset, NodeId, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

/// Covers the ground below the node in a square of one meter. Scale the node
/// for the area. The same settings always grow the same plants.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Scatter3D {
    /// What grows. Without a model it is grass that moves in the wind.
    pub model: Option<ModelAsset>,
    /// Plants on a square meter.
    pub density: f32,
    /// Meters that grass is high, or the scale of the model.
    pub size: f32,
    /// How much sizes differ, from 0 to 1.
    pub variation: f32,
    /// Only on this ground of a terrain, 1 to 4. 0 grows on all of them.
    pub ground: u8,
    /// Steepest slope in degrees.
    pub slope: f32,
    /// Lean with the ground instead of growing straight up, from 0 to 1.
    pub lean: f32,
    /// Meters until nothing is drawn.
    pub distance: f32,
    pub seed: u32,
    /// Color of the grass at the ground and at its tips.
    pub root: [u8; 3],
    pub tip: [u8; 3],
    pub wind: f32,
}
impl Default for Scatter3D {
    fn default() -> Self {
        Self {
            model: None,
            density: 24.,
            size: 0.4,
            variation: 0.5,
            ground: 1,
            slope: 40.,
            lean: 0.3,
            distance: 60.,
            seed: 1,
            root: [44, 66, 26],
            tip: [142, 168, 78],
            wind: 0.5,
        }
    }
}
impl Scatter3D {
    pub const KEY: &'static str = "rnkit.scatter";
    pub const LIMIT: usize = 64;

    /// Copies of a model with sizes and distances that suit trees and stones.
    pub fn model(id: crate::AssetId) -> Self {
        Self {
            model: Some(ModelAsset { id }),
            density: 0.02,
            size: 1.,
            variation: 0.3,
            lean: 0.,
            distance: 200.,
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("density", self.density, 0.0001, 100.),
            ("size", self.size, 0.001, 1000.),
            ("variation", self.variation, 0., 1.),
            ("slope", self.slope, 0., 90.),
            ("lean", self.lean, 0., 1.),
            ("distance", self.distance, 1., 5000.),
            ("wind", self.wind, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        if self.ground > 4 {
            return Err("Choose ground 1 to 4, or 0 for all.".into());
        }
        // Millions of plants would neither fit into memory nor on a screen.
        let area = std::f32::consts::PI * self.distance * self.distance;
        if area * self.density > 400_000. {
            return Err(
                "That is more than 400,000 plants in view. Lower the density or the distance."
                    .into(),
            );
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
            .map_err(fail)
    }
}
