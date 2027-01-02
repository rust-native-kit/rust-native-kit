//! Images and light of the surface of a shape. The plain color, metal and
//! roughness stay in the primitive and tint what the images give.
use crate::{AssetId, NodeId, SceneDocument, SceneError, SceneResult, SpriteImage};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Surface3D {
    pub color_image: Option<SpriteImage>,
    /// Bumps and grooves, with green pointing up as in glTF and Blender.
    pub normal_image: Option<SpriteImage>,
    /// Shade in red, roughness in green, metal in blue, as in glTF. Material
    /// libraries call it ARM or ORM. It multiplies the values of the shape.
    pub detail_image: Option<SpriteImage>,
    /// Where the surface shines, such as windows at night.
    pub glow_image: Option<SpriteImage>,
    /// Meters that one image covers, however large the object is. 0 stretches
    /// one image over each face.
    pub tile: f32,
    pub glow: [u8; 3],
    /// 0 is dark, 1 the full color, more also glows into its surroundings.
    pub brightness: f32,
    pub opacity: f32,
    /// Leave out parts of the color image with less opacity, for leaves and
    /// fences. 0 is off.
    pub cutout: f32,
    /// Hard pixels up close, for a retro look.
    pub pixelated: bool,
    /// Mirror the objects around it, for polished floors and wet roads. The
    /// shape needs a low roughness.
    pub reflections: bool,
}
impl Default for Surface3D {
    fn default() -> Self {
        Self {
            color_image: None,
            normal_image: None,
            detail_image: None,
            glow_image: None,
            tile: 1.,
            glow: [255; 3],
            brightness: 0.,
            opacity: 1.,
            cutout: 0.,
            pixelated: false,
            reflections: false,
        }
    }
}
impl Surface3D {
    pub const KEY: &'static str = "rnkit.surface";

    /// A surface with one color image.
    pub fn new(color: AssetId) -> Self {
        Self {
            color_image: Some(SpriteImage { id: color }),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("tile", self.tile, 0., 10000.),
            ("brightness", self.brightness, 0., 1000.),
            ("opacity", self.opacity, 0., 1.),
            ("cutout", self.cutout, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        if self.tile != 0. && self.tile < 0.001 {
            return Err("Set tile to 0 or at least 0.001 meters.".into());
        }
        Ok(())
    }
    /// The images and whether each one holds colors, not measurements.
    pub fn images(&self) -> impl Iterator<Item = (&AssetId, bool)> {
        [
            (&self.color_image, true),
            (&self.normal_image, false),
            (&self.detail_image, false),
            (&self.glow_image, true),
        ]
        .into_iter()
        .filter_map(|(image, color)| Some((&image.as_ref()?.id, color)))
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
        if !node.components.contains_key(crate::PRIMITIVE_KEY) {
            return Err(fail(
                "Add it to a box, ball or another shape. Models bring their own surfaces.".into(),
            ));
        }
        Ok(())
    }
}
/// What the image of a surface holds, which decides how it is stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceUse {
    pub color: bool,
    pub normal: bool,
    pub detail: bool,
}
impl SurfaceUse {
    pub fn merge(&mut self, other: Self) {
        self.color |= other.color;
        self.normal |= other.normal;
        self.detail |= other.detail;
    }
    pub fn only_normal(self) -> bool {
        self.normal && !self.color && !self.detail
    }
}
impl SceneDocument {
    /// Images of all surfaces and terrains and what they are used for.
    pub fn surface_images(&self) -> SceneResult<BTreeMap<AssetId, SurfaceUse>> {
        let mut images = BTreeMap::<AssetId, SurfaceUse>::new();
        for (_, node) in self.nodes() {
            if let Some(surface) = node.read::<Surface3D>(Surface3D::KEY)? {
                let normal = surface.normal_image.as_ref().map(|i| &i.id);
                for (id, color) in surface.images() {
                    images.entry(id.clone()).or_default().merge(SurfaceUse {
                        color,
                        normal: !color && normal == Some(id),
                        detail: !color
                            && surface.detail_image.as_ref().is_some_and(|i| i.id == *id),
                    });
                }
            }
        }
        self.terrain_images(&mut images)?;
        self.decal_images(&mut images)?;
        Ok(images)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn a_surface_needs_a_shape_and_reports_its_images() {
        let mut doc = SceneDocument::new("Wall").unwrap();
        let surface = Surface3D {
            normal_image: Some(SpriteImage {
                id: "bumps".parse().unwrap(),
            }),
            ..Surface3D::new("bricks".parse().unwrap())
        };
        let error = doc.edit(|e| {
            let id = e.insert("Empty", None)?;
            e.node(id)?.set(Surface3D::KEY, &surface)
        });
        assert!(error.unwrap_err().to_string().contains("box"));
        doc.edit(|e| {
            let id = e.insert("Wall", None)?;
            e.node(id)?.set(crate::PRIMITIVE_KEY, json!({}))?;
            e.node(id)?.set(Surface3D::KEY, &surface)
        })
        .unwrap();
        let images: Vec<_> = doc
            .surface_images()
            .unwrap()
            .into_iter()
            .map(|(id, used)| (id, used.color, used.only_normal()))
            .collect();
        assert_eq!(
            images,
            [
                ("bricks".parse().unwrap(), true, false),
                ("bumps".parse().unwrap(), false, true)
            ]
        );
        assert_eq!(doc.hierarchy().unwrap().assets.len(), 2);
        for wrong in [
            json!({"tile":-1}),
            json!({"opacity":2}),
            json!({"tile":0.0001}),
            json!({"unknown":1}),
        ] {
            let bad = doc.edit(|e| {
                let id = e.insert("Bad", None)?;
                e.node(id)?.set(crate::PRIMITIVE_KEY, json!({}))?;
                e.node(id)?.set(Surface3D::KEY, wrong.clone())
            });
            assert!(bad.is_err(), "{wrong}");
        }
    }
}
