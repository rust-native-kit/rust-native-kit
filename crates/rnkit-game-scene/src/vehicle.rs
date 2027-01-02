//! A car with four wheels on a rigid body.
use crate::{Body, BodyKind, BodySpace, CharacterControl, Node, SceneError, SceneResult};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Drive {
    Front,
    #[default]
    Rear,
    All,
}
/// Add it to a dynamic 3D body with the size of the car. Its front looks
/// along -Z. Children named `Wheel 1` to `Wheel 4` turn and spin with the
/// wheels: front left, front right, back left, back right.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Vehicle {
    pub control: CharacterControl,
    pub drive: Drive,
    /// Meters per second.
    pub top_speed: f32,
    /// Meters per second, for each second, at the start.
    pub acceleration: f32,
    pub braking: f32,
    /// The largest angle of the front wheels. Gets smaller when it is fast.
    pub steer: f32,
    /// How well the tires hold. Little makes it drift.
    pub grip: f32,
    pub wheel_radius: f32,
    /// How far the springs give way, in meters.
    pub travel: f32,
    pub follow: bool,
    pub camera_distance: f32,
    pub camera_height: f32,
}
impl Default for Vehicle {
    fn default() -> Self {
        Self {
            control: CharacterControl::Local,
            drive: Drive::Rear,
            top_speed: 32.,
            acceleration: 9.,
            braking: 14.,
            steer: 32.,
            grip: 2.,
            wheel_radius: 0.35,
            travel: 0.25,
            follow: true,
            camera_distance: 6.5,
            camera_height: 2.2,
        }
    }
}
impl Vehicle {
    pub const KEY: &'static str = "rnkit.vehicle";
    pub fn validate(&self) -> Result<(), String> {
        for (name, v, min, max) in [
            ("top_speed", self.top_speed, 0.1, 500.),
            ("acceleration", self.acceleration, 0.1, 200.),
            ("braking", self.braking, 0.1, 200.),
            ("steer", self.steer, 0., 80.),
            ("grip", self.grip, 0.05, 20.),
            ("wheel_radius", self.wheel_radius, 0.02, 10.),
            ("travel", self.travel, 0.01, 5.),
            ("camera_distance", self.camera_distance, 0.5, 200.),
            ("camera_height", self.camera_height, 0., 100.),
        ] {
            if !(min..=max).contains(&v) {
                return Err(format!("Set {name} between {min} and {max}."));
            }
        }
        Ok(())
    }
    pub(crate) fn check(&self, id: crate::NodeId, node: &Node) -> SceneResult<()> {
        let fail = |why: String| {
            SceneError::Component(id, format!("{:?} · {} ({why})", node.name, Self::KEY))
        };
        self.validate().map_err(fail)?;
        match node.read::<Body>(Body::KEY)? {
            Some(b) if b.space == BodySpace::Spatial && b.kind == BodyKind::Dynamic => Ok(()),
            _ => Err(fail(
                "Add a dynamic 3D body with the size of the car.".into(),
            )),
        }
    }
}
