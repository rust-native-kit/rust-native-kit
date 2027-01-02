//! Surfaces of authored shapes. The images are loaded with the 3D models.
use super::*;
use crate::scene::{AssetId, SceneError, Surface3D};
use std::sync::Arc;

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneSurface(pub(crate) Arc<Surface3D>);
/// Authored size of the object in meters. Its images keep their place when
/// gameplay stretches it.
#[derive(Component, Clone, Copy)]
pub(crate) struct SurfaceSize(pub Vec3);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Surface3D, _, _>(Surface3D::KEY, Surface3D::validate, |data, e, _| {
            e.insert(SceneSurface(Arc::new(data.clone())));
        })
        .expect("reserved surface component");
}

impl ScenePlayer {
    /// Remember the size of each object once the authored frame is known.
    pub(super) fn measure_surfaces(&mut self) {
        for &i in &self.surface_nodes {
            let m = self.frame[i].world;
            let size = [m.x_axis, m.y_axis, m.z_axis].map(|v| v.truncate().length());
            let entity = self.poses[i].entity;
            self.sim
                .world_mut()
                .entity_mut(entity)
                .insert(SurfaceSize(size.into()));
        }
    }
    pub fn surface(&self, id: NodeId) -> Option<&Surface3D> {
        let entity = self.instance.entity(id)?;
        Some(&self.world().get::<SceneSurface>(entity)?.0)
    }
    /// Change the look of a shape that has a surface, such as a lamp that
    /// turns on or a ghost that fades. New images load in the background.
    pub fn set_surface(&mut self, id: NodeId, surface: Surface3D) -> SceneResult<()> {
        surface
            .validate()
            .map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.world().get::<SceneSurface>(entity) else {
            return Err(SceneError::Component(
                id,
                "Add a surface to this object first.".into(),
            ));
        };
        if *old.0 != surface {
            self.surface_revision = self.surface_revision.wrapping_add(1);
            self.sim
                .world_mut()
                .entity_mut(entity)
                .insert(SceneSurface(Arc::new(surface)));
        }
        Ok(())
    }
    pub fn has_surfaces(&self) -> bool {
        !self.surface_nodes.is_empty() || !self.terrain_nodes.is_empty() || self.has_decals()
    }
    /// Some surface mirrors its surroundings.
    #[cfg_attr(not(all(feature = "3d", feature = "window")), allow(dead_code))]
    pub(crate) fn has_mirrors(&self) -> bool {
        self.surface_nodes.iter().any(|&i| {
            let surface = self.world().get::<SceneSurface>(self.poses[i].entity);
            surface.is_some_and(|s| s.0.reflections)
        })
    }
    /// Images of all surfaces, whether each is used for colors and whether it
    /// keeps hard pixels. Hidden objects count, as they can appear any time.
    pub fn surface_images(&self) -> std::collections::BTreeSet<(AssetId, bool, bool)> {
        self.surface_nodes
            .iter()
            .filter_map(|&i| self.world().get::<SceneSurface>(self.poses[i].entity))
            .flat_map(|s| {
                let hard = s.0.pixelated;
                s.0.images()
                    .map(move |(id, color)| (id.clone(), color, hard))
            })
            .chain(self.decals().flat_map(|decal| {
                let images = decal.0.images();
                images.map(|(image, color)| (image.id.clone(), color, false))
            }))
            .chain(self.terrains().flat_map(|(_, terrain)| {
                let images = terrain.layers.iter().flat_map(|layer| layer.images());
                images.map(|(image, color)| (image.id.clone(), color, false))
            }))
            .collect()
    }
    pub(crate) fn surface_at(&self, i: usize) -> Option<(&Arc<Surface3D>, Vec3)> {
        let pose = &self.poses[i];
        if !pose.has_surface {
            return None;
        }
        let entity = self.world().entity(pose.entity);
        Some((
            &entity.get::<SceneSurface>()?.0,
            entity.get::<SurfaceSize>().map_or(Vec3::ONE, |s| s.0),
        ))
    }
}
