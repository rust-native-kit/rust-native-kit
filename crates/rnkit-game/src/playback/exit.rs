//! Sensors that lead to another level. Only scenes with an exit look at the
//! contacts of a tick.
use super::*;
use crate::scene::{ExitTrigger, LevelExit};

#[derive(Component, Clone, Debug)]
pub(super) struct Exit(LevelExit);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<LevelExit, _, _>(LevelExit::KEY, LevelExit::validate, |exit, e, _| {
            e.insert(Exit(exit.clone()));
        })
        .expect("reserved level exit component");
}

impl ScenePlayer {
    /// The exit that was entered in the last tick. An empty level name means a
    /// restart. The caller decides when to go, for example after a fade.
    pub fn level_exit(&self) -> Option<(NodeId, &LevelExit)> {
        if !self.has_exits {
            return None;
        }
        self.collisions()
            .iter()
            .filter(|hit| hit.started && hit.sensor)
            .flat_map(|hit| [(hit.a, hit.b), (hit.b, hit.a)])
            .find_map(|(id, visitor)| {
                let Exit(exit) = self.world().get::<Exit>(self.instance.entity(id)?)?;
                let visitor = self.instance.entity(visitor)?;
                (exit.trigger == ExitTrigger::AnyBody
                    || self.world().get::<SceneCharacter>(visitor).is_some())
                .then_some((id, exit))
            })
    }
}
