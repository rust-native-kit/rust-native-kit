//! Goals of limbs. The renderer applies them after the animation.
use super::*;
use crate::scene::{Reach, SceneError};

/// A goal while playing. Change it from game code to grab or let go.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct SceneReach {
    pub settings: Reach,
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Reach, _, _>(Reach::KEY, Reach::validate, |reach, e, _| {
            e.insert(SceneReach {
                settings: reach.clone(),
            });
        })
        .expect("reserved goal component");
}

impl ScenePlayer {
    pub fn has_reaches(&self) -> bool {
        !self.reach_nodes.is_empty()
    }
    /// Each visible goal with its model, its place in the world and settings.
    pub fn reaches(&self) -> impl Iterator<Item = (NodeId, NodeId, Mat4, &Reach)> {
        self.reach_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let settings = &self
                .world()
                .get::<SceneReach>(self.poses[i].entity)?
                .settings;
            let model = settings.model.or_else(|| {
                let mut at = Some(i);
                while let Some(i) = at {
                    if self.poses[i].has_model {
                        return Some(self.frame[i].id);
                    }
                    at = self.poses[i].parent;
                }
                None
            })?;
            node.visible
                .then_some((node.id, model, node.world, settings))
        })
    }
    /// Seconds of the picture on screen. Stands still in a pause.
    #[cfg(all(feature = "3d", feature = "window"))]
    pub(crate) fn picture_time(&self) -> f64 {
        (self.ticks() as f64 + f64::from(self.alpha)) * f64::from(self.tick_rate().delta())
    }
    pub fn reach(&self, goal: NodeId) -> Option<&Reach> {
        let entity = self.instance().entity(goal)?;
        Some(&self.world().get::<SceneReach>(entity)?.settings)
    }
    /// How strongly the limb follows its goal, from 0 to 1. Change it over
    /// several ticks for a smooth grip.
    pub fn set_reach_weight(&mut self, goal: NodeId, weight: f32) -> Result<(), SceneError> {
        let fail = |e: &str| SceneError::Component(goal, format!("{} ({e})", Reach::KEY));
        if !(0. ..=1.).contains(&weight) {
            return Err(fail("Set weight between 0 and 1."));
        }
        let entity = self.instance().entity(goal);
        let mut reach = entity
            .and_then(|e| self.sim.world_mut().get_mut::<SceneReach>(e))
            .ok_or_else(|| fail("This object is no goal."))?;
        reach.settings.weight = weight;
        Ok(())
    }
}
