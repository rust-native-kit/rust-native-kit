//! Shared project diagnostics. Reading counters never starts a simulation or search.
use super::ScenePlayer;
use crate::{
    inspect::Counters,
    scene::{BodySpace, SceneCamera},
};

impl ScenePlayer {
    /// Append a snapshot for `GameScene::counters`. Use fresh counters each
    /// time so values for removed components do not survive a scene change.
    /// The camera selects the local 2D or 3D character. Path counters describe
    /// the latest fixed tick, including requests still waiting for a search.
    /// Built-in counters occupy at most 27 of the 32 available slots.
    pub fn write_counters(&self, camera: SceneCamera, values: &mut Counters) {
        values.set("Scene nodes", self.nodes().len() as u64);
        if self.has_models() {
            values.set("3D models", self.models().count() as u64);
        }
        if self.has_sprites() {
            values.set("2D sprites", self.sprites().count() as u64);
        }
        if self.has_tilemaps() {
            let terrain = self.tile_stats();
            values.set("Painted tiles", terrain.tiles as u64);
            values.set("Tile chunks", terrain.chunks as u64);
            values.set("Terrain boxes", terrain.boxes as u64);
        }
        values.set("Omitted components", self.omitted_components().len() as u64);
        if let Some(bodies) = self.physics_stats() {
            values.set("Bodies", (bodies.planar + bodies.spatial) as u64);
            if bodies.characters > 0 {
                values.set("Characters", bodies.characters as u64);
                let space = match camera {
                    SceneCamera::Planar { .. } => BodySpace::Planar,
                    SceneCamera::Spatial { .. } => BodySpace::Spatial,
                };
                if let Some(id) = self.local_character(space)
                    && let Some(character) = self.character(id)
                {
                    let state = character.state();
                    values.set("Player grounded", u64::from(state.grounded));
                    values.set("Player jump tick", state.last_jump.unwrap_or_default());
                    values.set("Player landing tick", state.last_land.unwrap_or_default());
                }
            }
            values.set("Sleeping", bodies.sleeping as u64);
            values.set("Invalid bodies", bodies.invalid as u64);
            values.set("Contact events", bodies.transitions);
            values.set("Dropped contacts", bodies.dropped);
        }
        if self.has_floor_navigation() {
            let paths = self.floor_path_stats();
            values.set("Floor bakes", paths.bakes.into());
            values.set("Floor searches", paths.searches.into());
            values.set("Floor visits", paths.visited.into());
            values.set("Floor reuse", paths.reused.into());
            values.set("Floor queued", paths.queued.into());
            values.set("Floor blocked", paths.blocked.into());
        }
        if self.has_tile_navigation() {
            let paths = self.tile_path_stats();
            values.set("Path searches", paths.searches.into());
            values.set("Path visits", paths.visited.into());
            values.set("Path reuse", paths.reused.into());
            values.set("Paths queued", paths.queued.into());
            values.set("Paths blocked", paths.blocked.into());
        }
    }
}
