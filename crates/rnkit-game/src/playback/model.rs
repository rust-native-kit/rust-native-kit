//! Static metadata in the simulation. Only a 3D render world needs assets.
//! Animation time is sampled on demand rather than advanced in a second clock.
use super::*;
use crate::scene::{AssetId, Model3D, ModelPlayback, ModelSelection, SceneError};
use std::collections::BTreeSet;

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneModel {
    pub model: Model3D,
    started: u64,
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Model3D, _, _>(Model3D::KEY, Model3D::validate, |model, e, _| {
            e.insert(SceneModel {
                model: model.clone(),
                started: 0,
            });
        })
        .expect("reserved 3D model component");
}

impl ScenePlayer {
    pub fn model(&self, id: NodeId) -> Option<&Model3D> {
        Some(
            &self
                .world()
                .get::<SceneModel>(self.instance.entity(id)?)?
                .model,
        )
    }
    pub fn has_models(&self) -> bool {
        !self.model_nodes.is_empty()
    }
    pub fn models(&self) -> impl Iterator<Item = (NodeId, &Model3D)> {
        self.model_nodes
            .iter()
            .filter_map(|&i| Some((self.frame[i].id, self.model_at(i)?)))
    }
    pub fn model_selections(&self) -> BTreeMap<AssetId, BTreeSet<ModelSelection>> {
        let mut result = BTreeMap::new();
        for (id, model) in self.models() {
            let animator = self.animator(id).map(SceneAnimator::settings);
            result
                .entry(model.asset.id.clone())
                .or_insert_with(BTreeSet::new)
                .extend(model.selections(animator));
        }
        for id in self.scattered_models() {
            result.entry(id.clone()).or_insert_with(BTreeSet::new);
        }
        result
    }

    /// Replace an existing model and restart it at the current simulation
    /// tick. For a different GLB or scene, call Model3D::bind first so
    /// picking and automatic collider bounds reflect that scene.
    pub fn set_model(&mut self, id: NodeId, model: Model3D) -> SceneResult<()> {
        model.validate().map_err(|e| SceneError::Component(id, e))?;
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(old) = self.model(id) else {
            return Err(SceneError::Component(
                id,
                "Assign a model to this object first".into(),
            ));
        };
        let bounds_changed = old.bounds != model.bounds;
        if old.asset != model.asset || old.selection() != model.selection() {
            self.model_revision = self.model_revision.wrapping_add(1);
        }
        let started = self.ticks();
        self.sim
            .world_mut()
            .entity_mut(entity)
            .insert(SceneModel { model, started });
        if bounds_changed {
            self.dirty_collider(self.index[&id]);
        }
        Ok(())
    }
    /// Restart a clip without touching the saved scene or other instances.
    /// The loader validates that the current model contains the clip.
    pub fn play_model(
        &mut self,
        id: NodeId,
        clip: u16,
        playback: ModelPlayback,
    ) -> SceneResult<()> {
        let mut model = self
            .model(id)
            .ok_or_else(|| SceneError::Component(id, "Assign a model to this object first".into()))?
            .clone();
        model.clip = clip;
        model.playback = playback;
        model.start = 0.;
        self.set_model(id, model)
    }
    /// Interpolated game seconds since this node's last model change.
    pub fn model_elapsed(&self, id: NodeId) -> Option<f64> {
        let entry = self.world().get::<SceneModel>(self.instance.entity(id)?)?;
        let completed = self.ticks().saturating_sub(entry.started);
        Some(if completed == 0 {
            0.
        } else {
            (completed.saturating_sub(1) as f64 + f64::from(self.alpha))
                / f64::from(self.tick_rate().hz())
        })
    }
    pub fn model_time(&self, id: NodeId, duration: f32) -> Option<f32> {
        self.model(id)?.sample(self.model_elapsed(id)?, duration)
    }
    pub(crate) fn model_at(&self, i: usize) -> Option<&Model3D> {
        let pose = &self.poses[i];
        if !pose.has_model {
            return None;
        }
        Some(&self.world().get::<SceneModel>(pose.entity)?.model)
    }

    /// Keep the parent's actual transform chain. Decomposing a single world
    /// matrix would discard shear under rotated, non-uniformly scaled parents.
    #[cfg(all(feature = "3d", feature = "window"))]
    pub(crate) fn model_transforms(&self, id: NodeId, out: &mut Vec<Transform>) {
        out.clear();
        let mut current = self.index.get(&id).copied();
        while let Some(i) = current {
            let pose = &self.poses[i];
            out.push(pose.presentation(if pose.moving { self.alpha } else { 1. }));
            current = pose.parent;
        }
        out.reverse();
    }

    /// The model's transformed rest bounds, or the ordinary primitive.
    /// No model file or rendering context is needed.
    pub fn spatial_node(&self, id: NodeId) -> Option<RenderNode> {
        Some(self.spatial_geometry(*self.index.get(&id)?))
    }
    pub(crate) fn spatial_geometry(&self, i: usize) -> RenderNode {
        let mut node = self.frame[i];
        if let Some(model) = self.model_at(i) {
            if let Some(b) = model.bounds {
                node.world = node.world
                    * Mat4::from_translation(Vec3::from_array(b.center))
                    * Mat4::from_scale(Vec3::from_array(b.pick_size()));
            }
            node.primitive = Some(Primitive::new(Shape::Box, [255; 3]));
        }
        node
    }
}
