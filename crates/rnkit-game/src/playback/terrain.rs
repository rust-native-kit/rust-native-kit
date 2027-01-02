//! Terrains while playing. Craters and trenches can change the ground, and
//! collisions, paths and the picture follow.
use super::*;
use crate::scene::{SceneError, Sculpt, Terrain, TerrainPatch};
use std::sync::Arc;

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneTerrain {
    pub(crate) ground: Arc<Terrain>,
    /// Different for each version of the ground.
    pub(crate) revision: u64,
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Terrain, _, _>(Terrain::KEY, Terrain::validate, |data, e, _| {
            e.insert(SceneTerrain {
                ground: Arc::new(data.clone()),
                revision: 0,
            });
        })
        .expect("reserved terrain component");
}

impl SceneTerrain {
    /// The space that it takes up for collisions, before the node's scale.
    #[cfg_attr(
        not(any(feature = "physics2d", feature = "physics3d")),
        allow(dead_code)
    )]
    pub(crate) fn bounds(&self) -> (Vec3, Vec3) {
        let (lo, hi) = self.ground.range();
        let size = self.ground.size();
        // A flat one still needs a volume.
        let rise = (hi - lo).max(0.01);
        (Vec3::Y * (lo + hi) * 0.5, Vec3::new(size, rise, size))
    }
}

impl ScenePlayer {
    pub fn terrain(&self, id: NodeId) -> Option<&Terrain> {
        let entity = self.instance.entity(id)?;
        Some(&self.world().get::<SceneTerrain>(entity)?.ground)
    }
    pub fn terrains(&self) -> impl Iterator<Item = (NodeId, &Terrain)> {
        self.terrain_nodes.iter().filter_map(|&i| {
            let terrain = self.world().get::<SceneTerrain>(self.poses[i].entity)?;
            Some((self.frame[i].id, &*terrain.ground))
        })
    }
    /// Visible terrains for the renderer.
    #[cfg_attr(not(all(feature = "3d", feature = "window")), allow(dead_code))]
    pub(crate) fn terrain_frames(&self) -> impl Iterator<Item = (NodeId, &SceneTerrain, Mat4)> {
        self.terrain_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let terrain = self.world().get::<SceneTerrain>(self.poses[i].entity)?;
            node.visible.then_some((node.id, terrain, node.world))
        })
    }
    /// Height of the highest terrain at a place in the world, for example to
    /// put a tree or a treasure on the ground.
    pub fn terrain_height(&self, x: f32, z: f32) -> Option<f32> {
        self.terrain_nodes
            .iter()
            .filter_map(|&i| {
                let node = &self.frame[i];
                let terrain = self.world().get::<SceneTerrain>(self.poses[i].entity)?;
                let place = node.world.inverse().transform_point3(Vec3::new(x, 0., z));
                let (y, _) = terrain.ground.ground(place.x, place.z)?;
                Some(
                    node.world
                        .transform_point3(Vec3::new(place.x, y, place.z))
                        .y,
                )
            })
            .max_by(f32::total_cmp)
    }
    /// Change the ground with a round, soft brush at a place in the world, such
    /// as a crater. The saved scene is unchanged.
    pub fn sculpt_terrain(
        &mut self,
        id: NodeId,
        at: Vec3,
        radius: f32,
        tool: Sculpt,
    ) -> SceneResult<Option<TerrainPatch>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let i = self.index[&id];
        let place = self.frame[i].world.inverse().transform_point3(at);
        let Some(old) = self.world().get::<SceneTerrain>(entity) else {
            return Err(SceneError::Component(
                id,
                "This object has no terrain.".into(),
            ));
        };
        let (mut ground, revision) = ((*old.ground).clone(), old.revision);
        let patch = ground.sculpt(Vec2::new(place.x, place.z), radius, tool);
        if patch.is_some() {
            self.put_terrain(entity, i, ground, revision);
        }
        Ok(patch)
    }
    pub fn set_terrain(&mut self, id: NodeId, terrain: Terrain) -> SceneResult<()> {
        terrain
            .validate()
            .map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.world().get::<SceneTerrain>(entity) else {
            return Err(SceneError::Component(
                id,
                "This object has no terrain.".into(),
            ));
        };
        if *old.ground != terrain {
            let revision = old.revision;
            self.put_terrain(entity, self.index[&id], terrain, revision);
        }
        Ok(())
    }
    fn put_terrain(&mut self, entity: Entity, i: usize, ground: Terrain, revision: u64) {
        let images = self
            .world()
            .get::<SceneTerrain>(entity)
            .is_some_and(|old| old.ground.layers != ground.layers);
        if images {
            self.surface_revision = self.surface_revision.wrapping_add(1);
        }
        self.sim
            .world_mut()
            .entity_mut(entity)
            .insert(SceneTerrain {
                ground: Arc::new(ground),
                revision: revision.wrapping_add(1),
            });
        self.dirty_collider(i);
    }
}
