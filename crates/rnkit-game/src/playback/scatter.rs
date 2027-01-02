//! Grass and scattered models. Only a renderer lets them grow, so they cost a
//! simulation or a server nothing.
use super::*;
use crate::scene::{Scatter3D, SceneError};
use std::sync::Arc;

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneScatter(pub(crate) Arc<Scatter3D>);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Scatter3D, _, _>(Scatter3D::KEY, Scatter3D::validate, |data, e, _| {
            e.insert(SceneScatter(Arc::new(data.clone())));
        })
        .expect("reserved scatter component");
}

impl ScenePlayer {
    pub fn scatter(&self, id: NodeId) -> Option<&Scatter3D> {
        let entity = self.instance.entity(id)?;
        Some(&self.world().get::<SceneScatter>(entity)?.0)
    }
    /// Change what grows, for example less of it on a slow device.
    pub fn set_scatter(&mut self, id: NodeId, scatter: Scatter3D) -> SceneResult<()> {
        scatter
            .validate()
            .map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.world().get::<SceneScatter>(entity) else {
            return Err(SceneError::Component(
                id,
                "Add grass and scatter to this object first.".into(),
            ));
        };
        if *old.0 != scatter {
            if old.0.model != scatter.model {
                self.model_revision = self.model_revision.wrapping_add(1);
            }
            self.sim
                .world_mut()
                .entity_mut(entity)
                .insert(SceneScatter(Arc::new(scatter)));
        }
        Ok(())
    }
    #[cfg_attr(not(all(feature = "3d", feature = "window")), allow(dead_code))]
    pub(crate) fn has_scatters(&self) -> bool {
        !self.scatter_nodes.is_empty()
    }
    pub(crate) fn scattered_models(&self) -> impl Iterator<Item = &crate::scene::AssetId> {
        self.scatter_nodes.iter().filter_map(|&i| {
            let scatter = self.world().get::<SceneScatter>(self.poses[i].entity)?;
            Some(&scatter.0.model.as_ref()?.id)
        })
    }
    /// Visible areas for the renderer.
    #[cfg_attr(not(all(feature = "3d", feature = "window")), allow(dead_code))]
    pub(crate) fn scatter_frames(&self) -> impl Iterator<Item = (NodeId, &SceneScatter, Mat4)> {
        self.scatter_nodes.iter().filter_map(|&i| {
            let node = &self.frame[i];
            let scatter = self.world().get::<SceneScatter>(self.poses[i].entity)?;
            node.visible.then_some((node.id, scatter, node.world))
        })
    }
}
