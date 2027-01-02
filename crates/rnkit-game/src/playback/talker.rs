//! Who the local character can talk to. Only scenes with a talker look.
use super::*;
use crate::scene::{BodySpace, TalkStart, Talker};

#[derive(Component, Clone, Debug)]
pub(super) struct SceneTalker {
    data: Talker,
    near: bool,
}
pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Talker, _, _>(Talker::KEY, Talker::validate, |data, e, _| {
            e.insert(SceneTalker {
                data: data.clone(),
                near: false,
            });
        })
        .expect("reserved talker component");
}
/// Lets the local character stand still.
#[derive(Resource)]
pub(super) struct Held;

impl ScenePlayer {
    /// Ignore the movement of the player, for example during a conversation.
    /// The HUD and everything else go on.
    pub fn hold_character(&mut self, hold: bool) {
        let world = self.sim.world_mut();
        if hold {
            world.insert_resource(Held);
        } else {
            world.remove_resource::<Held>();
        }
    }
    /// The nearest talker in reach of the local character.
    pub fn talker(&self) -> Option<(NodeId, &Talker)> {
        let near = self.talkers.iter().filter_map(|&i| {
            let (talker, distance) = self.talk_distance(i)?;
            (distance <= talker.data.reach).then_some((i, talker, distance))
        });
        near.min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, talker, _)| (self.frame[i].id, &talker.data))
    }
    fn talk_distance(&self, i: usize) -> Option<(&SceneTalker, f32)> {
        let node = self.frame.get(i).filter(|node| node.visible)?;
        let talker = self.world().get::<SceneTalker>(self.poses[i].entity)?;
        let heroes = [BodySpace::Planar, BodySpace::Spatial];
        let heroes = heroes.into_iter().filter_map(|space| {
            let hero = self.node(self.local_character(space)?)?;
            let way = hero.world.w_axis - node.world.w_axis;
            Some(match space {
                // Depth is only the order of drawing there.
                BodySpace::Planar => way.truncate().truncate().length(),
                BodySpace::Spatial => way.truncate().length(),
            })
        });
        heroes.min_by(f32::total_cmp).map(|d| (talker, d))
    }
    /// The talk that begins in this tick, once. `interact` tells whether the
    /// player pressed the key or button for it.
    pub fn take_talk(&mut self, interact: bool) -> Option<String> {
        if self.talkers.is_empty() {
            return None;
        }
        let mut found = None;
        for k in 0..self.talkers.len() {
            let i = self.talkers[k];
            let Some((talker, distance)) = self.talk_distance(i) else {
                continue;
            };
            let near = distance <= talker.data.reach;
            if near == talker.near {
                continue;
            }
            if near && talker.data.start == TalkStart::Near && found.is_none() {
                found = Some(talker.data.talk.clone());
            }
            let entity = self.poses[i].entity;
            if let Some(mut talker) = self.sim.world_mut().get_mut::<SceneTalker>(entity) {
                talker.near = near;
            }
        }
        if found.is_none() && interact {
            let talker = self.talker().filter(|t| t.1.start == TalkStart::Interact);
            found = talker.map(|t| t.1.talk.clone());
        }
        found
    }
}
