//! Ways that are not walked: ladders, jumps, drops and teleports.
use crate::{NodeId, SceneDocument, SceneError, SceneResult};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// Straight from one end to the other, like a ladder or a rope.
    #[default]
    Climb,
    /// Through the air in an arc.
    Jump,
}

/// Lets actors with floor navigation go from this node to another one where
/// no walkable ground connects them. Put both ends on the ground. The floor
/// needs `climb`, or a shape other than a level box.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NavigationLink {
    #[serde(with = "crate::patrol::reference")]
    pub to: Option<NodeId>,
    pub kind: LinkKind,
    pub both_ways: bool,
    /// Nobody starts to use a closed link.
    pub open: bool,
    /// Meters per second along the link. 0 is the speed of the actor.
    pub speed: f32,
    /// How far a jump rises above the higher end.
    pub height: f32,
    /// Meters of detour an actor accepts before it uses the link.
    pub extra: f32,
}
impl Default for NavigationLink {
    fn default() -> Self {
        Self {
            to: None,
            kind: LinkKind::Climb,
            both_ways: true,
            open: true,
            speed: 0.,
            height: 0.5,
            extra: 0.,
        }
    }
}
impl NavigationLink {
    pub const KEY: &'static str = "rnkit.navigation_link";
    pub const LIMIT: usize = 1024;

    pub fn new(kind: LinkKind, to: NodeId) -> Self {
        Self {
            to: Some(to),
            kind,
            ..Self::default()
        }
    }
    /// A place on the way between two ends, from 0 to 1.
    pub fn point(&self, from: Vec3, to: Vec3, share: f32) -> Vec3 {
        let mut p = from.lerp(to, share);
        if self.kind == LinkKind::Jump {
            // The arc whose top is this far above the higher end.
            let (rise, h) = ((to.y - from.y).abs(), self.height);
            let arc = (rise * 0.5 + h + (h * (h + rise)).sqrt()) * 0.5;
            p.y += 4. * arc * share * (1. - share);
        }
        p
    }
    pub fn validate(&self) -> Result<(), String> {
        for (name, value, most) in [
            ("speed", self.speed, 1000.),
            ("height", self.height, 1000.),
            ("extra", self.extra, 100000.),
        ] {
            if !(0. ..=most).contains(&value) {
                return Err(format!("Set {name} between 0 and {most}."));
            }
        }
        Ok(())
    }
    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<()> {
        let fail = |e: String| SceneError::Component(id, format!("{} ({e})", Self::KEY));
        self.validate().map_err(fail)?;
        if let Some(to) = self.to {
            doc.node(to)?;
            if to == id {
                return Err(fail("Choose another object as the other end.".into()));
            }
        }
        Ok(())
    }
}
