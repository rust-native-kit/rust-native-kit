//! Goals for the hands, feet and eyes of a model. Any node can be a goal.
use crate::{Model3D, NodeId, SceneDocument, SceneError, SceneResult};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReachKind {
    /// Bring the bone here by bending the two bones above it, such as a hand
    /// with the upper and lower arm.
    #[default]
    Reach,
    /// Turn the bone so that what the model faces turns to here, such as a head.
    Look,
    /// Keep a foot on uneven ground, with the two bones above it. The height of
    /// this node is the floor that the animation was made for.
    Foot,
}

/// Put it on the node to be reached or looked at. The animation of the model
/// plays as before, and its limb is corrected afterwards. This changes only
/// the picture. Colliders and rules do not notice.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Reach {
    /// The model. Without a choice, the nearest one at or above this node.
    #[serde(with = "crate::patrol::reference")]
    pub model: Option<NodeId>,
    /// Name of the bone in the file. Empty does nothing.
    pub bone: String,
    pub kind: ReachKind,
    /// From the animation alone (0) to the goal alone (1).
    pub weight: f32,
    /// The bone takes over the rotation of this node as well.
    pub turn: bool,
    /// Where the elbow or knee points, seen from the model. Zero follows the
    /// animation.
    pub bend: Vec3,
    /// Largest turn in degrees of a look.
    pub limit: f32,
    /// Largest height in meters that a foot is raised or lowered.
    pub step: f32,
}
impl Default for Reach {
    fn default() -> Self {
        Self {
            model: None,
            bone: String::new(),
            kind: ReachKind::Reach,
            weight: 1.,
            turn: false,
            bend: Vec3::ZERO,
            limit: 75.,
            step: 0.4,
        }
    }
}
impl Reach {
    pub const KEY: &'static str = "rnkit.reach";
    pub const LIMIT: usize = 1024;

    pub fn new(kind: ReachKind, bone: impl Into<String>) -> Self {
        Self {
            kind,
            bone: bone.into(),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.bone.len() > 128 || self.bone.chars().any(char::is_control) {
            return Err("Use a bone name of at most 128 letters.".into());
        }
        if !(0. ..=1.).contains(&self.weight) {
            return Err("Set weight between 0 and 1.".into());
        }
        if !self.bend.is_finite() || self.bend.abs().max_element() > 1e6 {
            return Err("Use a finite bend direction.".into());
        }
        if !(0. ..=180.).contains(&self.limit) {
            return Err("Set limit between 0 and 180 degrees.".into());
        }
        if !(0. ..=100.).contains(&self.step) {
            return Err("Set step between 0 and 100 meters.".into());
        }
        Ok(())
    }
    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{} ({e})", Self::KEY));
        self.validate().map_err(fail)?;
        if let Some(model) = self.model {
            let node = doc.node(model)?;
            if node.read::<Model3D>(Model3D::KEY)?.is_none() {
                return Err(fail(format!("{:?} has no 3D model.", node.name)));
            }
        }
        Ok(())
    }
}
