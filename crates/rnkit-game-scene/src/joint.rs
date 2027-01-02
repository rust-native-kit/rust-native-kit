//! Authoring data for a joint between two bodies, or a body and the world.
use crate::{Body, BodyKind, BodySpace, NodeId, SceneDocument, SceneError, SceneResult};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointKind {
    /// Rotate around `axis` at the anchor, like a door or a wheel. In 2D the
    /// axis always points out of the screen.
    #[default]
    Hinge,
    /// Move along `axis` without turning, like an elevator or a drawer.
    Slider,
    /// Rotate freely around the anchor, like a chain link. The same as a hinge
    /// in 2D.
    Ball,
    /// Keep the starting offset. Use it for parts that can break off.
    Fixed,
    /// Limit the distance to the target. Slack is allowed.
    Rope,
    /// Pull towards a distance from the target with a spring.
    Spring,
}
impl JointKind {
    /// These join two separate points instead of one shared anchor.
    pub const fn spans(self) -> bool {
        matches!(self, Self::Rope | Self::Spring)
    }
    /// These have one free direction that limits and a motor act on.
    pub const fn driven(self) -> bool {
        matches!(self, Self::Hinge | Self::Slider)
    }
}

/// Add it to a rigid body. The starting pose of the scene is the rest pose, so
/// place the objects first. Zero degrees or meters is where they start.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Joint {
    pub kind: JointKind,
    /// The other body. Nothing connects to the world itself.
    #[serde(with = "crate::patrol::reference")]
    pub target: Option<NodeId>,
    /// Pivot in this object's local units, before its scale.
    pub anchor: Vec3,
    /// Where a rope or spring is tied to the target, in its local units.
    pub target_anchor: Vec3,
    /// Local direction of a slider, or the pin of a 3D hinge.
    pub axis: Vec3,
    /// Stop a hinge at `min` and `max` degrees, or a slider at meters.
    pub limited: bool,
    pub min: f32,
    pub max: f32,
    /// Drive a hinge at `speed` degrees or a slider at meters per second.
    pub motor: bool,
    pub speed: f32,
    /// Strongest push of the motor in N, or N·m for a hinge.
    pub strength: f32,
    /// Length of a rope or resting spring in meters. 0 uses the start distance.
    pub length: f32,
    /// Spring force per meter, and its resistance to motion.
    pub stiffness: f32,
    pub damping: f32,
    /// Let the two joined bodies touch each other.
    pub collide: bool,
    /// Force in N that tears the joint apart. 0 never breaks.
    pub break_force: f32,
}
impl Default for Joint {
    fn default() -> Self {
        Self {
            kind: JointKind::Hinge,
            target: None,
            anchor: Vec3::ZERO,
            target_anchor: Vec3::ZERO,
            axis: Vec3::Z,
            limited: false,
            min: -45.,
            max: 45.,
            motor: false,
            speed: 90.,
            strength: 100.,
            length: 0.,
            stiffness: 40.,
            damping: 2.,
            collide: false,
            break_force: 0.,
        }
    }
}
impl Joint {
    pub const KEY: &'static str = "rnkit.joint";

    pub fn new(kind: JointKind, target: Option<NodeId>) -> Self {
        let slides = kind == JointKind::Slider;
        Self {
            kind,
            target,
            axis: if slides { Vec3::Y } else { Vec3::Z },
            min: if slides { -1. } else { -45. },
            max: if slides { 1. } else { 45. },
            speed: if slides { 1. } else { 90. },
            ..Self::default()
        }
    }
    #[must_use]
    pub fn at(self, anchor: Vec3) -> Self {
        Self { anchor, ..self }
    }
    #[must_use]
    pub fn along(self, axis: Vec3) -> Self {
        Self { axis, ..self }
    }
    #[must_use]
    pub fn between(self, min: f32, max: f32) -> Self {
        Self {
            limited: true,
            min,
            max,
            ..self
        }
    }
    #[must_use]
    pub fn driven(self, speed: f32, strength: f32) -> Self {
        Self {
            motor: true,
            speed,
            strength,
            ..self
        }
    }
    #[must_use]
    pub fn breaking_at(self, force: f32) -> Self {
        Self {
            break_force: force,
            ..self
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        for (name, v) in [
            ("anchor", self.anchor),
            ("target_anchor", self.target_anchor),
        ] {
            if !v.is_finite() || v.abs().max_element() > 100000. {
                return Err(format!("Keep {name} between -100000 and 100000."));
            }
        }
        if !self.axis.is_finite() || self.axis.length() < 1e-4 {
            return Err("Give the axis a direction, for example 0, 1, 0.".into());
        }
        for (name, value, limit) in [
            ("min", self.min.abs(), 100000.),
            ("max", self.max.abs(), 100000.),
            ("speed", self.speed.abs(), 100000.),
            ("strength", self.strength, 1e9),
            ("length", self.length, 100000.),
            ("stiffness", self.stiffness, 1e9),
            ("damping", self.damping, 1e9),
            ("break_force", self.break_force, 1e9),
        ] {
            if !(0. ..=limit).contains(&value) {
                return Err(format!("Set {name} to at most {limit}."));
            }
        }
        if self.limited && self.kind.driven() {
            if self.min > self.max {
                return Err("Set the smaller limit in min and the larger one in max.".into());
            }
            if self.kind == JointKind::Hinge && (self.min < -180. || self.max > 180.) {
                return Err("Keep hinge limits between -180 and 180 degrees.".into());
            }
        }
        Ok(())
    }

    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<()> {
        let node = doc.node(id)?;
        let fail = |e: &str| {
            Err(SceneError::Component(
                id,
                format!("{:?} · {} ({e})", node.name, Self::KEY),
            ))
        };
        if let Err(e) = self.validate() {
            return fail(&e);
        }
        let Some(body) = node.read::<Body>(Body::KEY)? else {
            return fail("Add a rigid body to this object first.");
        };
        if body.space == BodySpace::Planar
            && self.kind == JointKind::Slider
            && self.axis.truncate().length() < 1e-4
        {
            return fail("Point a 2D slider along X or Y.");
        }
        let Some(target) = self.target else {
            if self.kind.spans() {
                return fail(
                    "Choose a target body for a rope or spring. A fixed body can be the hook.",
                );
            }
            if body.kind != BodyKind::Dynamic {
                return fail("Set Motion to dynamic, or choose a dynamic target.");
            }
            return Ok(());
        };
        if target == id {
            return fail("Choose another object as the target.");
        }
        let Some(other) = doc.node(target)?.read::<Body>(Body::KEY)? else {
            return fail("Add a rigid body to the target.");
        };
        if other.space != body.space {
            return fail("Choose a target in the same 2D or 3D world.");
        }
        if body.kind != BodyKind::Dynamic && other.kind != BodyKind::Dynamic {
            return fail("Set Motion to dynamic on at least one of the two bodies.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mistakes_name_the_object_and_the_way_out() {
        let mut doc = SceneDocument::new("Joints").unwrap();
        let (door, frame, flat, bare) = doc
            .edit(|e| {
                let mut add = |name: &str, body: Option<Body>| {
                    let id = e.insert(name, None)?;
                    if let Some(body) = body {
                        e.node(id)?.set(Body::KEY, body)?;
                    }
                    SceneResult::Ok(id)
                };
                Ok((
                    add("Door", Some(Body::dynamic(BodySpace::Spatial)))?,
                    add("Frame", Some(Body::fixed(BodySpace::Spatial)))?,
                    add("Flat", Some(Body::dynamic(BodySpace::Planar)))?,
                    add("Bare", None)?,
                ))
            })
            .unwrap();
        let attach = |id, joint: Joint| {
            doc.clone()
                .edit(|e| e.node(id)?.set(Joint::KEY, joint))
                .map_err(|e| e.to_string())
        };
        attach(door, Joint::default()).unwrap();
        attach(door, Joint::new(JointKind::Rope, Some(frame))).unwrap();
        attach(frame, Joint::new(JointKind::Fixed, Some(door))).unwrap();
        for (id, joint, hint) in [
            (bare, Joint::default(), "Add a rigid body to this object"),
            (
                door,
                Joint::new(JointKind::Ball, Some(bare)),
                "to the target",
            ),
            (
                door,
                Joint::new(JointKind::Ball, Some(door)),
                "another object",
            ),
            (
                door,
                Joint::new(JointKind::Ball, Some(flat)),
                "same 2D or 3D",
            ),
            (door, Joint::new(JointKind::Spring, None), "target body"),
            (frame, Joint::default(), "dynamic"),
            (
                flat,
                Joint::new(JointKind::Slider, None).along(Vec3::Z),
                "X or Y",
            ),
            (door, Joint::default().between(20., 10.), "smaller limit"),
            (door, Joint::default().between(-300., 10.), "-180 and 180"),
            (door, Joint::default().along(Vec3::ZERO), "direction"),
        ] {
            let error = attach(id, joint).unwrap_err();
            assert!(error.contains(hint), "{error}");
        }
    }

    #[test]
    fn deleting_a_target_is_refused_like_every_other_reference() {
        let mut doc = SceneDocument::new("Joints").unwrap();
        let hook = doc
            .edit(|e| {
                let hook = e.insert("Hook", None)?;
                e.node(hook)?
                    .set(Body::KEY, Body::fixed(BodySpace::Planar))?;
                let weight = e.insert("Weight", None)?;
                let node = e.node(weight)?;
                node.set(Body::KEY, Body::dynamic(BodySpace::Planar))?;
                node.set(Joint::KEY, Joint::new(JointKind::Rope, Some(hook)))?;
                Ok(hook)
            })
            .unwrap();
        assert!(matches!(
            doc.edit(|e| e.delete(hook)),
            Err(SceneError::BrokenLink { .. })
        ));
    }
}
