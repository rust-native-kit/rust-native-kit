//! Water while playing.
use super::*;
use crate::scene::{SceneError, Water3D};

/// Change it from a fixed-tick system or [`ScenePlayer::set_water`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneWater(pub Water3D);

/// Water of the scene in this tick, for bodies that float.
#[derive(Resource, Default)]
pub(in crate::playback) struct Waters(pub Vec<(Mat4, Mat4, Water3D)>);
impl Waters {
    /// Height of the surface over a place below it, also of water that lets
    /// bodies sink.
    #[cfg_attr(not(feature = "physics3d"), allow(dead_code))]
    pub fn around(&self, place: Vec3) -> Option<f32> {
        let heights = self.0.iter().filter_map(|(world, inverse, _)| {
            let p = inverse.transform_point3(place);
            let inside = p.x.abs() <= 0.5 && p.z.abs() <= 0.5;
            let y = world.transform_point3(Vec3::new(p.x, 0., p.z)).y;
            (inside && place.y < y).then_some(y)
        });
        heights.max_by(f32::total_cmp)
    }
    /// Height of the surface over a place, if a body with this lowest point
    /// touches it.
    #[cfg_attr(not(feature = "physics3d"), allow(dead_code))]
    pub fn at(&self, place: Vec3, low: f32) -> Option<(f32, &Water3D)> {
        self.0
            .iter()
            .filter_map(|(world, inverse, water)| {
                let p = inverse.transform_point3(place);
                let inside = p.x.abs() <= 0.5 && p.z.abs() <= 0.5;
                let y = world.transform_point3(Vec3::new(p.x, 0., p.z)).y;
                (inside && low < y && water.lift > 0.).then_some((y, water))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Water3D, _, _>(Water3D::KEY, Water3D::validate, |data, e, _| {
            e.insert(SceneWater(*data));
        })
        .expect("reserved water component");
}

impl ScenePlayer {
    pub fn water(&self, id: NodeId) -> Option<Water3D> {
        let entity = self.instance.entity(id)?;
        Some(self.world().get::<SceneWater>(entity)?.0)
    }
    pub fn set_water(&mut self, id: NodeId, water: Water3D) -> SceneResult<()> {
        water.validate().map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let missing = || SceneError::Component(id, "Add water to this object first.".into());
        self.sim
            .world_mut()
            .get_mut::<SceneWater>(entity)
            .ok_or_else(missing)?
            .set_if_neq(SceneWater(water));
        Ok(())
    }
    pub(super) fn fill_waters(&mut self) {
        if self.water_nodes.is_empty() {
            return;
        }
        // The same memory every tick.
        let list = &mut self.sim.world_mut().get_resource_or_init::<Waters>().0;
        let mut waters = std::mem::take(list);
        waters.clear();
        waters.extend(
            self.water_frames()
                .map(|(_, water, world)| (world, world.inverse(), water.0)),
        );
        self.sim.world_mut().resource_mut::<Waters>().0 = waters;
    }
    pub(crate) fn has_water(&self) -> bool {
        !self.water_nodes.is_empty()
    }
    /// Visible water for the renderer.
    pub(crate) fn water_frames(&self) -> impl Iterator<Item = (NodeId, &SceneWater, Mat4)> {
        self.water_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let water = self.world().get::<SceneWater>(self.poses[i].entity)?;
            node.visible.then_some((node.id, water, node.world))
        })
    }
    /// Height of the highest water above or below a place in the world. Compare
    /// it with the feet of a character to let it swim, or play a splash.
    pub fn water_height(&self, x: f32, z: f32) -> Option<f32> {
        self.water_frames()
            .filter_map(|(_, _, world)| {
                let p = world.inverse().transform_point3(Vec3::new(x, 0., z));
                (p.x.abs() <= 0.5 && p.z.abs() <= 0.5)
                    .then(|| world.transform_point3(Vec3::new(p.x, 0., p.z)).y)
            })
            .max_by(f32::total_cmp)
    }
}
