//! An authored model is a reference and playback settings. Render-world
//! entities, animation graphs and loader paths never enter a scene file.
use super::{AssetId, SceneDocument, SceneError, SceneResult};
use rnkit_game_assets::{ModelBounds, ModelInfo};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelAsset {
    #[serde(rename = "$asset")]
    pub id: AssetId,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelPlayback {
    /// Rest pose, including for files with no animation.
    #[default]
    Still,
    Loop,
    Once,
    PingPong,
}

fn normal_speed() -> f32 {
    1.
}

/// Choose a scene and clip by their zero-based glTF indices. Starts in
/// the rest pose unless playback is enabled explicitly.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model3D {
    pub asset: ModelAsset,
    #[serde(default)]
    pub scene: u16,
    #[serde(default)]
    pub playback: ModelPlayback,
    #[serde(default)]
    pub clip: u16,
    /// Seconds of animation advanced in one second of game time.
    #[serde(default = "normal_speed")]
    pub speed: f32,
    /// Start offset in animation seconds.
    #[serde(default)]
    pub start: f32,
    /// Cached rest pose for headless picking, framing and automatic colliders.
    /// Keep it in sync with the selected scene using [Self::bind].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<ModelBounds>,
}

impl Model3D {
    pub const KEY: &'static str = "rnkit.model";
    pub fn new(id: AssetId) -> Self {
        Self {
            asset: ModelAsset { id },
            scene: 0,
            playback: ModelPlayback::Still,
            clip: 0,
            speed: 1.,
            start: 0.,
            bounds: None,
        }
    }

    /// Choose the first visible scene and play its first animation, if any.
    pub fn from_info(id: AssetId, info: &ModelInfo) -> Result<Self, String> {
        let mut model = Self::new(id);
        model.scene = info.first_visible().ok_or_else(|| {
            format!(
                "{} has no visible meshes. Export the mesh with the scene.",
                model.asset.id
            )
        })?;
        if let Some(index) = info.first_clip(model.scene) {
            model.clip = index;
            model.playback = ModelPlayback::Loop;
        }
        model.bind(info)?;
        Ok(model)
    }

    pub fn validate(&self) -> Result<(), String> {
        let id = &self.asset.id;
        if !(0. ..=16.).contains(&self.speed) {
            return Err(format!("{id} needs a playback speed from 0 to 16"));
        }
        if !(0. ..=86400.).contains(&self.start) {
            return Err(format!("{id} needs a start offset from 0 to 86400 seconds"));
        }
        if self.bounds.is_some_and(|bounds| !bounds.is_valid()) {
            return Err(format!("{id} has invalid bounds. Assign the model again."));
        }
        Ok(())
    }

    pub fn selection(&self) -> ModelSelection {
        ModelSelection {
            scene: self.scene,
            animation: (self.playback != ModelPlayback::Still).then_some(self.clip),
        }
    }

    /// Everything this model can show, with all clips of its animator.
    pub fn selections(&self, animator: Option<&crate::AnimatorGraph>) -> Vec<ModelSelection> {
        let scene = self.scene;
        match animator.filter(|a| !a.states.is_empty()) {
            Some(animator) => animator
                .clips()
                .map(|clip| ModelSelection {
                    scene,
                    animation: Some(clip),
                })
                .collect(),
            None => vec![self.selection()],
        }
    }

    /// Validate the selection and refresh the rest bounds together. Failure
    /// leaves this component unchanged.
    pub fn bind(&mut self, info: &ModelInfo) -> Result<(), String> {
        let bounds = self.selection().check(&self.asset.id, info)?;
        let previous = self.bounds.replace(bounds);
        if let Err(e) = self.validate() {
            self.bounds = previous;
            return Err(e);
        }
        Ok(())
    }

    /// Animation time at an absolute simulation time. Sampling the same time
    /// twice does not advance the pose, including after an asynchronous load.
    pub fn sample(&self, seconds: f64, duration: f32) -> Option<f32> {
        if self.playback == ModelPlayback::Still {
            return None;
        }
        if !duration.is_finite() || duration <= 0. {
            return Some(0.);
        }
        let length = f64::from(duration);
        let time = seconds.max(0.) * f64::from(self.speed) + f64::from(self.start);
        if !time.is_finite() {
            return Some(0.);
        }
        let t = match self.playback {
            ModelPlayback::Still => return None,
            ModelPlayback::Loop => time.rem_euclid(length),
            ModelPlayback::Once => time.clamp(0., length),
            ModelPlayback::PingPong => length - (time.rem_euclid(length * 2.) - length).abs(),
        };
        Some(t as f32)
    }
}

/// One asset may be used in several poses and by many nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModelSelection {
    pub scene: u16,
    pub animation: Option<u16>,
}

impl ModelSelection {
    pub fn check(self, id: &AssetId, info: &ModelInfo) -> Result<ModelBounds, String> {
        let scene = self.scene;
        let selected = info.scenes.get(scene as usize).ok_or_else(|| {
            format!(
                "{id} has {} scene(s), starting at 0. Choose another scene instead of {scene}.",
                info.scenes.len()
            )
        })?;
        let bounds = selected.bounds.filter(|b| b.is_valid()).ok_or_else(|| {
            format!("{id} scene {scene} has no visible mesh. Choose a scene with geometry.")
        })?;
        if let Some(clip) = self.animation {
            let entry = info.clips.get(clip as usize).ok_or_else(|| format!(
                "{id} has {} animation clip(s), starting at 0. Choose a valid clip instead of {clip} or choose Still.", info.clips.len()
            ))?;
            if !entry.scenes.contains(&scene) {
                return Err(format!(
                    "{id} clip {clip} has no targets in scene {scene}. Choose another clip or Still."
                ));
            }
        }
        Ok(bounds)
    }
}

impl SceneDocument {
    /// Unique scene and clip references, including temporarily hidden models.
    pub fn model_selections(&self) -> SceneResult<BTreeMap<AssetId, BTreeSet<ModelSelection>>> {
        let mut map = BTreeMap::new();
        for (id, node) in self.nodes() {
            if let Some(model) = node.read::<Model3D>(Model3D::KEY)? {
                model.validate().map_err(|e| SceneError::Component(id, e))?;
                let animator = node.read::<crate::AnimatorGraph>(crate::AnimatorGraph::KEY)?;
                let selections = model.selections(animator.as_ref());
                map.entry(model.asset.id)
                    .or_insert_with(BTreeSet::new)
                    .extend(selections);
            }
            if let Some(scatter) = node.read::<crate::Scatter3D>(crate::Scatter3D::KEY)?
                && let Some(model) = scatter.model
            {
                // Any scene of it, the first visible one is drawn.
                map.entry(model.id).or_insert_with(BTreeSet::new);
            }
        }
        Ok(map)
    }
}
