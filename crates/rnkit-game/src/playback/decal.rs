//! Decals while playing. A burn mark can appear and fade.
use super::*;
use crate::scene::{Decal3D, SceneError};
use std::sync::Arc;

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneDecal(pub(crate) Arc<Decal3D>);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Decal3D, _, _>(Decal3D::KEY, Decal3D::validate, |data, e, _| {
            e.insert(SceneDecal(Arc::new(data.clone())));
        })
        .expect("reserved decal component");
}

impl ScenePlayer {
    pub fn decal(&self, id: NodeId) -> Option<&Decal3D> {
        let entity = self.instance.entity(id)?;
        Some(&self.world().get::<SceneDecal>(entity)?.0)
    }
    /// Change a decal, for example to let a track fade. Move or hide its node
    /// to use the same few decals for many shots.
    pub fn set_decal(&mut self, id: NodeId, decal: Decal3D) -> SceneResult<()> {
        decal.validate().map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.world().get::<SceneDecal>(entity) else {
            return Err(SceneError::Component(
                id,
                "Add a decal to this object first.".into(),
            ));
        };
        if *old.0 != decal {
            if !old.0.images().eq(decal.images()) {
                self.surface_revision = self.surface_revision.wrapping_add(1);
            }
            self.sim
                .world_mut()
                .entity_mut(entity)
                .insert(SceneDecal(Arc::new(decal)));
        }
        Ok(())
    }
    pub(crate) fn has_decals(&self) -> bool {
        !self.decal_nodes.is_empty()
    }
    pub(crate) fn decals(&self) -> impl Iterator<Item = &SceneDecal> {
        self.decal_nodes
            .iter()
            .filter_map(|&i| self.world().get::<SceneDecal>(self.poses[i].entity))
    }
    /// Visible decals for the renderer.
    #[cfg_attr(not(all(feature = "3d", feature = "window")), allow(dead_code))]
    pub(crate) fn decal_frames(&self) -> impl Iterator<Item = (NodeId, &SceneDecal, Mat4)> {
        self.decal_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let decal = self.world().get::<SceneDecal>(self.poses[i].entity)?;
            node.visible.then_some((node.id, decal, node.world))
        })
    }
}
