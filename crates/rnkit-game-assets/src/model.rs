//! Metadata shared by tools, scene files and players. These types need no GPU.
use serde::{Deserialize, Serialize};

/// Rest-pose axis-aligned bounds in model space, before the scene transform.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelBounds {
    pub center: [f32; 3],
    pub size: [f32; 3],
}

impl ModelBounds {
    pub fn is_valid(self) -> bool {
        self.center.iter().all(|v| v.is_finite())
            && self.size.iter().all(|v| v.is_finite() && *v >= 0.)
            && self.size.iter().any(|v| *v > 0.)
            && (0..3).all(|i| (self.center[i].abs() + self.size[i] * 0.5).is_finite())
    }

    /// Keep planar and very thin meshes selectable without changing the mesh itself.
    pub fn pick_size(self) -> [f32; 3] {
        let epsilon = (self.size.into_iter().fold(0f32, f32::max) * 0.002).max(0.0001);
        self.size.map(|v| v.max(epsilon))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelScene {
    pub name: Option<String>,
    /// A scene may contain lights, cameras or anchors only.
    pub bounds: Option<ModelBounds>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelClip {
    pub name: Option<String>,
    pub duration: f32,
    /// Scenes containing at least one of the clip's target nodes.
    pub scenes: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelInfo {
    pub default_scene: u16,
    pub scenes: Vec<ModelScene>,
    pub clips: Vec<ModelClip>,
    /// Named nodes that a clip moves, or that hold such nodes. At most 1024.
    #[serde(default)]
    pub bones: Vec<String>,
    pub vertices: usize,
    pub triangles: usize,
    pub texture_bytes: usize,
}

impl ModelInfo {
    /// Prefer the author's default. Skip camera-only scenes.
    pub fn first_visible(&self) -> Option<u16> {
        if self
            .scenes
            .get(self.default_scene as usize)?
            .bounds
            .is_some()
        {
            return Some(self.default_scene);
        }
        self.scenes
            .iter()
            .position(|s| s.bounds.is_some())?
            .try_into()
            .ok()
    }

    pub fn first_clip(&self, scene: u16) -> Option<u16> {
        self.clips
            .iter()
            .position(|clip| clip.scenes.contains(&scene))?
            .try_into()
            .ok()
    }
}

/// Maximum size of a single binary glTF source, before package compression.
pub const MAX_GLB_BYTES: usize = 64 * 1024 * 1024;

/// Logical source and decoded geometry budgets for one scene. Count a
/// shared GLB once regardless of how many nodes reference it. These counts
/// are not a measurement of driver allocations or total process memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelUsage {
    pub files: usize,
    pub source_bytes: usize,
    pub texture_bytes: usize,
    pub vertices: usize,
    pub triangles: usize,
}

impl ModelUsage {
    pub const MAX_FILES: usize = 64;
    pub const MAX_SOURCES: usize = 128 << 20;
    pub fn check_source(&self, id: &crate::AssetId, bytes: usize) -> Result<(), String> {
        if bytes == 0
            || bytes > MAX_GLB_BYTES
            || self.files >= Self::MAX_FILES
            || bytes > Self::MAX_SOURCES.saturating_sub(self.source_bytes)
        {
            return Err(format!(
                "{id}: use up to 64 GLB files, 64 MiB per file and 128 MiB per scene. Split the scene or resize the embedded textures."
            ));
        }
        Ok(())
    }
    pub fn add(
        &mut self,
        id: &crate::AssetId,
        bytes: usize,
        info: &ModelInfo,
    ) -> Result<(), String> {
        self.check_source(id, bytes)?;
        let mut next = *self;
        next.files += 1;
        next.source_bytes += bytes;
        next.vertices = next.vertices.saturating_add(info.vertices);
        next.triangles = next.triangles.saturating_add(info.triangles);
        next.texture_bytes = next.texture_bytes.saturating_add(info.texture_bytes);
        if next.texture_bytes > 192 << 20 || next.vertices > 4_000_000 || next.triangles > 4_000_000
        {
            return Err(format!(
                "{id}: models in this scene exceed 192 MiB of decoded textures or 4 million unique vertices or triangles. Reduce the detail or load a smaller group."
            ));
        }
        *self = next;
        Ok(())
    }
}
