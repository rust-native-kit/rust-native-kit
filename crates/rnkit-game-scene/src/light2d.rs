//! Light for 2D scenes. A scene without these components is drawn as it is.
use serde::{Deserialize, Serialize};

/// A light at the node's position in XY. Hide the node to switch it off.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Light2D {
    pub color: [u8; 3],
    /// One shows pictures in their full color. Added light stops at two.
    pub brightness: f32,
    /// Distance in meters where the light has faded out.
    pub range: f32,
    /// Full opening angle in degrees around the node's local X axis. 360
    /// shines in every direction.
    pub cone: f32,
    /// Share of the cone that fades towards its edge. 0 cuts off sharply.
    pub softness: f32,
    /// Solid 2D bodies and tiles stop the light. Sensors and characters never.
    pub shadows: bool,
    /// Physics layers of the bodies that stop it.
    pub blocked_by: u16,
}
impl Default for Light2D {
    fn default() -> Self {
        Self {
            color: [255, 224, 178],
            brightness: 1.2,
            range: 6.,
            cone: 360.,
            softness: 0.4,
            shadows: true,
            blocked_by: u16::MAX,
        }
    }
}
impl Light2D {
    pub const KEY: &'static str = "rnkit.light_2d";
    pub const LIMIT: usize = 256;

    pub fn spot() -> Self {
        Self {
            cone: 60.,
            range: 9.,
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, lo, hi) in [
            ("brightness", self.brightness, 0., 100.),
            ("range", self.range, 0.01, 10000.),
            ("cone", self.cone, 1., 360.),
            ("softness", self.softness, 0., 1.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        Ok(())
    }
}

/// How bright a 2D scene is away from its lights. At most one. A scene with
/// lights but without this uses the default.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ambient2D {
    pub color: [u8; 3],
    /// One leaves pictures as they are, zero is black.
    pub brightness: f32,
}
impl Default for Ambient2D {
    fn default() -> Self {
        Self {
            color: [150, 172, 224],
            brightness: 0.35,
        }
    }
}
impl Ambient2D {
    pub const KEY: &'static str = "rnkit.ambient_2d";

    pub fn validate(&self) -> Result<(), String> {
        if !(0. ..=2.).contains(&self.brightness) {
            return Err("Set brightness between 0 and 2.".into());
        }
        Ok(())
    }
}
