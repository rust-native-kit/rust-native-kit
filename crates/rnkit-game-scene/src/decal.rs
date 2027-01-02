//! Pictures that lie on whatever surface is inside a box, such as signs on a
//! road, moss on a wall, tracks and burn marks.
use crate::{NodeId, SceneDocument, SceneError, SceneResult, SpriteImage, SurfaceUse};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The node is a box of one meter. The picture lies on its top, X to the right
/// and Z towards the reader, and is pressed down through the box. Scale the
/// node for the size, and turn it for walls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Decal3D {
    /// Without one, a soft round spot.
    pub color_image: Option<SpriteImage>,
    pub normal_image: Option<SpriteImage>,
    /// Tint of the image, or the color of the spot.
    pub color: [u8; 3],
    pub opacity: f32,
    pub roughness: u8,
    pub metallic: u8,
    /// 0 is dark, 1 the full color, more also glows into its surroundings.
    pub brightness: f32,
    /// Degrees that a surface may lean away from the picture. Steeper ones
    /// stay free, where it would be stretched.
    pub angle: f32,
}
impl Default for Decal3D {
    fn default() -> Self {
        Self {
            color_image: None,
            normal_image: None,
            color: [255; 3],
            opacity: 1.,
            roughness: 200,
            metallic: 0,
            brightness: 0.,
            angle: 70.,
        }
    }
}
impl Decal3D {
    pub const KEY: &'static str = "rnkit.decal";
    pub const LIMIT: usize = 4096;

    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("opacity", self.opacity, 0., 1.),
            ("brightness", self.brightness, 0., 1000.),
            ("angle", self.angle, 1., 90.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
    pub fn images(&self) -> impl Iterator<Item = (&SpriteImage, bool)> {
        let color = self.color_image.iter().map(|i| (i, true));
        color.chain(self.normal_image.iter().map(|i| (i, false)))
    }
    pub(crate) fn read(id: NodeId, name: &str, value: &serde_json::Value) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{name:?} · {} ({e})", Self::KEY));
        Self::deserialize(value)
            .map_err(|e| fail(e.to_string()))?
            .validate()
            .map_err(fail)
    }
}
impl SceneDocument {
    pub(crate) fn decal_images(
        &self,
        images: &mut BTreeMap<crate::AssetId, SurfaceUse>,
    ) -> SceneResult<()> {
        for (_, node) in self.nodes() {
            if let Some(decal) = node.read::<Decal3D>(Decal3D::KEY)? {
                for (image, color) in decal.images() {
                    images
                        .entry(image.id.clone())
                        .or_default()
                        .merge(SurfaceUse {
                            color,
                            normal: !color,
                            detail: false,
                        });
                }
            }
        }
        Ok(())
    }
}
