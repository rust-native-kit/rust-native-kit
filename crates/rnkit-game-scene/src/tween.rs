//! Movement between two poses, authored without code. The pose of the scene is
//! the start, the settings describe how far the other end is away from it.
use crate::{
    Body, BodyKind, Character, LocalTransform, NodeId, Patrol, PatrolDrive, SceneDocument,
    SceneError, SceneResult, WidgetData,
};
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TweenRepeat {
    /// Move to the end and stay there.
    Once,
    /// Jump back to the start after the end. Good for full turns.
    Loop,
    /// Move to the end and back again.
    #[default]
    PingPong,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    /// The same speed all the way.
    Linear,
    /// Start and stop gently.
    #[default]
    Smooth,
    /// Start gently and arrive at full speed.
    In,
    /// Start at full speed and arrive gently.
    Out,
}
impl Ease {
    /// Progress from 0 to 1 at a share of the time from 0 to 1.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0., 1.);
        match self {
            Self::Linear => t,
            Self::Smooth => t * t * (3. - 2. * t),
            Self::In => t * t,
            Self::Out => t * (2. - t),
        }
    }
}

/// Move, turn or resize a node over time. Give a platform or door a kinematic
/// body to push and carry others.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tween {
    /// Distance to the end in the parent's units.
    #[serde(rename = "move")]
    pub offset: Vec3,
    /// Turn to the end in degrees around the node's own X, Y and Z axes. More
    /// than 180 is a longer way round, 360 a full turn.
    pub turn: Vec3,
    /// Size at the end as a multiple of the size at the start.
    pub scale: Vec3,
    pub seconds: f32,
    pub delay: f32,
    /// Rest at each end before going on.
    pub hold: f32,
    pub ease: Ease,
    pub repeat: TweenRepeat,
    /// Start with the scene. Turn it off for a door that code opens.
    pub playing: bool,
}
impl Default for Tween {
    fn default() -> Self {
        Self {
            offset: Vec3::Y,
            turn: Vec3::ZERO,
            scale: Vec3::ONE,
            seconds: 1.5,
            delay: 0.,
            hold: 0.,
            ease: Ease::Smooth,
            repeat: TweenRepeat::PingPong,
            playing: true,
        }
    }
}
impl Tween {
    pub const KEY: &'static str = "rnkit.tween";

    pub fn validate(&self) -> Result<(), String> {
        for (name, v, limit) in [
            ("move", self.offset, 100000.),
            ("turn", self.turn, 36000.),
            ("scale", self.scale, 1000.),
        ] {
            if !v.is_finite() || v.abs().max_element() > limit {
                return Err(format!("Keep {name} between -{limit} and {limit}."));
            }
        }
        if self.scale.min_element() < 0.001 {
            return Err("Use a scale of at least 0.001. Hide the object to remove it.".into());
        }
        for (name, value, lo) in [
            ("seconds", self.seconds, 0.01),
            ("delay", self.delay, 0.),
            ("hold", self.hold, 0.),
        ] {
            if !(lo..=3600.).contains(&value) {
                return Err(format!("Set {name} between {lo} and 3600."));
            }
        }
        Ok(())
    }

    /// Where between start (0) and end (1) the node is after `seconds`.
    pub fn progress(&self, seconds: f64) -> f32 {
        let time = seconds - f64::from(self.delay);
        if time <= 0. {
            return 0.;
        }
        let run = f64::from(self.seconds);
        let cycle = run + f64::from(self.hold);
        let share = match self.repeat {
            TweenRepeat::Once => time / run,
            TweenRepeat::Loop => time % cycle / run,
            TweenRepeat::PingPong => {
                let time = time % (2. * cycle);
                if time < cycle {
                    time / run
                } else {
                    1. - ((time - cycle) / run).min(1.)
                }
            }
        };
        self.ease.at(share.min(1.) as f32)
    }
    /// The pose at a progress from 0 to 1. Zero is exactly `start`.
    pub fn pose(&self, start: LocalTransform, progress: f32) -> LocalTransform {
        if progress == 0. {
            return start;
        }
        let turn = self.turn * progress;
        let rotation = if turn == Vec3::ZERO {
            start.rotation
        } else {
            let turn = Quat::from_euler(
                EulerRot::YXZ,
                turn.y.to_radians(),
                turn.x.to_radians(),
                turn.z.to_radians(),
            );
            (start.rotation * turn).normalize()
        };
        LocalTransform {
            translation: start.translation + self.offset * progress,
            rotation,
            scale: start.scale * Vec3::ONE.lerp(self.scale, progress),
        }
    }

    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<()> {
        let node = doc.node(id)?;
        let fail = |e: String| {
            Err(SceneError::Component(
                id,
                format!("{:?} · {} ({e})", node.name, Self::KEY),
            ))
        };
        if let Err(e) = self.validate() {
            return fail(e);
        }
        let has = |key: &str| node.components.contains_key(key);
        if has(WidgetData::KEY) {
            return fail("Use a world object. HUD widgets have their own layout.".into());
        }
        if has(Character::KEY) {
            return fail("A character moves by itself. Put the tween on another object.".into());
        }
        if has(crate::VELOCITY_KEY) {
            return fail("Remove Velocity. Only one of them can move the object.".into());
        }
        if node
            .read::<Patrol>(Patrol::KEY)?
            .is_some_and(|p| p.drive == PatrolDrive::Direct)
        {
            return fail("Remove Patrol, or set its Drive to Game code.".into());
        }
        if let Some(body) = node.read::<Body>(Body::KEY)?
            && body.kind != BodyKind::Kinematic
        {
            return fail("Set Motion of the rigid body to Kinematic.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_repeat_mode_holds_its_ends_and_starts_after_the_delay() {
        let tween = |repeat| Tween {
            seconds: 2.,
            delay: 1.,
            hold: 0.5,
            ease: Ease::Linear,
            repeat,
            ..Tween::default()
        };
        for (repeat, expected) in [
            (TweenRepeat::Once, [0., 0., 0.5, 1., 1., 1., 1.]),
            (TweenRepeat::Loop, [0., 0., 0.5, 1., 1., 0.25, 0.75]),
            (TweenRepeat::PingPong, [0., 0., 0.5, 1., 1., 0.75, 0.25]),
        ] {
            let t = tween(repeat);
            let at = [0., 1., 2., 3., 3.25, 4., 5.].map(|s| t.progress(s));
            for (a, b) in at.iter().zip(expected) {
                assert!((a - b).abs() < 1e-5, "{repeat:?} {at:?}");
            }
        }
        for ease in [Ease::Linear, Ease::Smooth, Ease::In, Ease::Out] {
            assert_eq!((ease.at(0.), ease.at(1.)), (0., 1.));
            assert!((1..=20).all(|i| ease.at(i as f32 / 20.) > ease.at((i - 1) as f32 / 20.)));
        }
    }

    #[test]
    fn turns_can_be_longer_than_half_a_circle_and_the_start_is_exact() {
        let start = LocalTransform {
            translation: Vec3::new(0.1, 0.2, 0.3),
            rotation: Quat::from_rotation_z(0.3),
            scale: Vec3::splat(1.7),
        };
        let wheel = Tween {
            offset: Vec3::ZERO,
            turn: Vec3::Z * 360.,
            scale: Vec3::new(2., 1., 1.),
            ..Tween::default()
        };
        assert_eq!(wheel.pose(start, 0.), start);
        let quarter = wheel.pose(start, 0.25).rotation;
        assert!(
            quarter.angle_between(Quat::from_rotation_z(0.3 + std::f32::consts::FRAC_PI_2)) < 1e-3
        );
        let end = wheel.pose(start, 1.);
        assert!(end.rotation.angle_between(start.rotation) < 1e-3);
        assert!((end.scale - Vec3::new(3.4, 1.7, 1.7)).length() < 1e-5);
    }
}
