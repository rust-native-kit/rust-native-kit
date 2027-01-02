//! Authoring data for scene lighting. Validation and asset compilation do not
//! depend on a renderer. The 2D view uses Light2D and Ambient2D instead.
use crate::{Ambient2D, Light2D, Node, NodeId, SceneDocument, SceneError, SceneResult, WidgetData};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LightKind {
    /// Shines in every direction from the node, up to `range`.
    #[default]
    Point,
    /// A cone along the node's local -Z axis, up to `range`.
    Spot,
    /// Parallel light along the node's local -Z axis. Position has no effect.
    /// The first one replaces the built-in sun.
    Sun,
}

/// A light at the node's world position. Hide the node to switch it off.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Light3D {
    pub kind: LightKind,
    pub color: [u8; 3],
    /// One is a useful default for each kind. A sun of 1 is as bright as the
    /// built-in one, a point or spot light of 1 lights a room of a few meters.
    pub brightness: f32,
    /// Distance in meters where a point or spot light has faded out.
    /// Smaller ranges are cheaper to draw.
    pub range: f32,
    /// Full opening angle of a spot light in degrees.
    pub cone: f32,
    /// Share of the cone that fades towards its edge. 0 cuts off sharply.
    pub softness: f32,
    /// Shadows cost another drawing of the scene, six for a point light.
    pub shadows: bool,
}
impl Default for Light3D {
    fn default() -> Self {
        Self {
            kind: LightKind::Point,
            color: [255, 236, 210],
            brightness: 1.,
            range: 12.,
            cone: 60.,
            softness: 0.3,
            shadows: false,
        }
    }
}
impl Light3D {
    pub const KEY: &'static str = "rnkit.light";
    pub const LIMIT: usize = 256;
    /// Renderers handle ten directional lights. Authored scenes rarely need two.
    pub const SUNS: usize = 4;

    pub fn spot() -> Self {
        Self {
            kind: LightKind::Spot,
            shadows: true,
            ..Self::default()
        }
    }
    pub fn sun() -> Self {
        Self {
            kind: LightKind::Sun,
            color: [255, 245, 230],
            shadows: true,
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("brightness", self.brightness, 0., 1000.),
            ("range", self.range, 0.1, 10000.),
            ("cone", self.cone, 1., 170.),
            ("softness", self.softness, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
}

/// Background, ambient light and fog of the whole 3D scene. At most one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Environment {
    pub background: [u8; 3],
    /// A real sky instead of the background. Its color and light follow the
    /// direction of the sun, from noon to sunset. `ambient` scales its light.
    pub sky: bool,
    /// Even light from all sides. It keeps shaded faces readable.
    pub ambient_color: [u8; 3],
    pub ambient: f32,
    /// Use the built-in sun while the scene has no sun of its own. Turn it off
    /// for a night or an interior that is lit by point and spot lights.
    pub default_sun: bool,
    pub fog: bool,
    pub fog_color: [u8; 3],
    /// Distances from the camera in meters where fog begins and is complete.
    pub fog_start: f32,
    pub fog_end: f32,
    /// Dust or moisture in the air that makes beams of light visible, 0 to 1.
    pub haze: f32,
}
impl Default for Environment {
    fn default() -> Self {
        Self {
            background: [29, 34, 45],
            sky: false,
            ambient_color: [222, 237, 255],
            ambient: 1.,
            default_sun: true,
            fog: false,
            fog_color: [29, 34, 45],
            fog_start: 15.,
            fog_end: 80.,
            haze: 0.,
        }
    }
}
impl Environment {
    pub const KEY: &'static str = "rnkit.environment";

    pub fn validate(&self) -> Result<(), String> {
        if !(0. ..=100.).contains(&self.ambient) {
            return Err("Set ambient between 0 and 100.".into());
        }
        if !(0. ..=100000.).contains(&self.fog_start) || !(0. ..=100000.).contains(&self.fog_end) {
            return Err("Set fog distances between 0 and 100000.".into());
        }
        if !(0. ..=1.).contains(&self.haze) {
            return Err("Set haze between 0 and 1.".into());
        }
        if self.fog && self.fog_end <= self.fog_start {
            return Err("Set the fog end farther away than its start.".into());
        }
        Ok(())
    }
}

/// Limits that need the whole document.
#[derive(Default)]
pub(crate) struct LightChecks {
    lights: usize,
    suns: usize,
    environment: Option<NodeId>,
    flat: usize,
    ambient: Option<NodeId>,
}
impl LightChecks {
    pub fn read(
        &mut self,
        id: NodeId,
        node: &Node,
        key: &str,
        value: &serde_json::Value,
    ) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{:?} · {key} ({e})", node.name));
        if node.components.contains_key(WidgetData::KEY) {
            return Err(fail("Use a world object instead of a HUD widget.".into()));
        }
        if key == Environment::KEY {
            Environment::deserialize(value)
                .map_err(|e| fail(e.to_string()))?
                .validate()
                .map_err(fail)?;
            if let Some(first) = self.environment.replace(id) {
                return Err(fail(format!(
                    "Node #{} already sets the environment. Keep one.",
                    first.0
                )));
            }
            return Ok(());
        }
        if key == Ambient2D::KEY {
            Ambient2D::deserialize(value)
                .map_err(|e| fail(e.to_string()))?
                .validate()
                .map_err(fail)?;
            if let Some(first) = self.ambient.replace(id) {
                return Err(fail(format!(
                    "Node #{} already sets the 2D ambient light. Keep one.",
                    first.0
                )));
            }
            return Ok(());
        }
        if key == Light2D::KEY {
            let light = Light2D::deserialize(value).map_err(|e| fail(e.to_string()))?;
            light.validate().map_err(fail)?;
            self.flat += 1;
            if self.flat > Light2D::LIMIT {
                return Err(SceneError::Limit("256 2D lights"));
            }
            return Ok(());
        }
        let light = Light3D::deserialize(value).map_err(|e| fail(e.to_string()))?;
        light.validate().map_err(fail)?;
        self.lights += 1;
        self.suns += usize::from(light.kind == LightKind::Sun);
        if self.lights > Light3D::LIMIT {
            return Err(SceneError::Limit("256 lights"));
        }
        if self.suns > Light3D::SUNS {
            return Err(SceneError::Limit("4 suns"));
        }
        Ok(())
    }
}

impl SceneDocument {
    /// The node holding the 2D ambient light, if any.
    pub fn ambient_2d(&self) -> SceneResult<Option<(NodeId, Ambient2D)>> {
        for (id, node) in self.nodes() {
            if let Some(settings) = node.read::<Ambient2D>(Ambient2D::KEY)? {
                return Ok(Some((id, settings)));
            }
        }
        Ok(None)
    }
    /// The node holding the scene's environment settings, if any.
    pub fn environment(&self) -> SceneResult<Option<(NodeId, Environment)>> {
        for (id, node) in self.nodes() {
            if let Some(settings) = node.read::<Environment>(Environment::KEY)? {
                return Ok(Some((id, settings)));
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;

    #[test]
    fn saved_defaults_stay_short_and_unknown_settings_are_reported() {
        let light: Light3D =
            serde_json::from_value(json!({"kind":"sun","brightness":0.5})).unwrap();
        assert_eq!(light.kind, LightKind::Sun);
        assert_eq!(light.range, Light3D::default().range);
        assert!(serde_json::from_value::<Light3D>(json!({"colour":[1,2,3]})).is_err());
        for bad in [
            Light3D {
                brightness: f32::NAN,
                ..Light3D::default()
            },
            Light3D {
                range: 0.,
                ..Light3D::default()
            },
            Light3D {
                cone: 180.,
                ..Light3D::default()
            },
        ] {
            assert!(bad.validate().is_err());
        }
    }

    #[test]
    fn one_environment_and_bounded_suns_are_checked_across_the_scene() {
        let mut doc = SceneDocument::new("Night").unwrap();
        let first = doc
            .edit(|e| {
                let id = e.insert("Environment", None)?;
                e.node(id)?.set(Environment::KEY, Environment::default())?;
                Ok(id)
            })
            .unwrap();
        assert_eq!(doc.environment().unwrap().unwrap().0, first);
        let error = doc
            .edit(|e| {
                let id = e.insert("Second", None)?;
                e.node(id)?.set(Environment::KEY, Environment::default())
            })
            .unwrap_err();
        assert!(error.to_string().contains("already sets the environment"));
        let add = |e: &mut crate::Edit| {
            let id = e.insert("Sun", None)?;
            e.node(id)?.set(Light3D::KEY, Light3D::sun())
        };
        for _ in 0..Light3D::SUNS {
            doc.edit(add).unwrap();
        }
        assert!(doc.edit(add).is_err());
        let inverted = Environment {
            fog: true,
            fog_end: 1.,
            ..Environment::default()
        };
        assert!(
            doc.edit(|e| e.node(first)?.set(Environment::KEY, inverted))
                .is_err()
        );
    }
}
