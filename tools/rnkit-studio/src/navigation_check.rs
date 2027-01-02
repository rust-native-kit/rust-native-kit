//! Aggregate the built-in preview, without another path search or extra ticks.
use rnkit_game::scene::{FloorPathState, NodeId, TilePathState};
use rnkit_studio::Editor;
use serde::Serialize;

#[derive(Default, Serialize)]
pub(super) struct Summary {
    #[serde(skip_serializing_if = "Option::is_none")]
    bakes: Option<u64>,
    searches: u64,
    visited: u64,
    reused: u64,
    peak_queued: u32,
    peak_blocked: u32,
    blocked_ticks: u32,
    first_blocked: Option<Block>,
}

#[derive(Serialize)]
struct Reference {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct Block {
    tick: u64,
    actor: Reference,
    #[serde(skip_serializing_if = "Option::is_none")]
    layer: Option<Reference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    floor: Option<Reference>,
    waypoint: Option<Reference>,
    reason: String,
}

impl Summary {
    pub fn floor() -> Self {
        Self {
            bakes: Some(0),
            ..Self::default()
        }
    }
    pub fn observe(&mut self, editor: &Editor) {
        let player = editor.player();
        let (searches, visited, reused, queued, blocked) = if let Some(bakes) = self.bakes.as_mut()
        {
            let s = player.floor_path_stats();
            *bakes += u64::from(s.bakes);
            (s.searches, s.visited, s.reused, s.queued, s.blocked)
        } else {
            let s = player.tile_path_stats();
            (s.searches, s.visited, s.reused, s.queued, s.blocked)
        };
        self.searches += u64::from(searches);
        self.visited += u64::from(visited);
        self.reused += u64::from(reused);
        self.peak_queued = self.peak_queued.max(queued);
        self.peak_blocked = self.peak_blocked.max(blocked);
        if blocked == 0 {
            return;
        }
        self.blocked_ticks += 1;
        if self.first_blocked.is_some() {
            return;
        }
        let node = |id: NodeId| {
            Some(Reference {
                id: id.0,
                name: editor.history().scene().node(id).ok()?.name.clone(),
            })
        };
        self.first_blocked = player.nodes().iter().find_map(|n| {
            let patrol = player.patrol(n.id)?;
            let (reason, layer, floor) = if self.bakes.is_some() {
                let FloorPathState::Blocked(error) = patrol.floor_state() else {
                    return None;
                };
                (
                    error.to_string(),
                    None,
                    player.floor_navigation(n.id)?.floor.and_then(node),
                )
            } else {
                let TilePathState::Blocked(error) = patrol.path_state() else {
                    return None;
                };
                (
                    error.to_string(),
                    player.tile_navigation(n.id)?.layer.and_then(node),
                    None,
                )
            };
            Some(Block {
                tick: player.ticks(),
                actor: node(n.id)?,
                layer,
                floor,
                waypoint: patrol.intent().waypoint.and_then(node),
                reason,
            })
        });
    }
}
