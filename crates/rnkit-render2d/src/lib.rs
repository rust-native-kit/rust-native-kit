//! Tools for static layers and fixed-tick sprite animation.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::num::{NonZeroU32, NonZeroUsize};

/// One non-interleaved layer of flat, colored rectangles. Add back to front.
/// Keep animated or independently selectable objects as separate sprites.
#[derive(Default)]
pub struct RectLayer {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    triangles: Vec<u32>,
}
impl RectLayer {
    pub fn push(&mut self, center: Vec2, size: Vec2, color: Color) {
        let base = self.positions.len() as u32;
        let l = center - size * 0.5;
        let h = center + size * 0.5;
        self.positions.extend([
            [l.x, l.y, 0.],
            [h.x, l.y, 0.],
            [h.x, h.y, 0.],
            [l.x, h.y, 0.],
        ]);
        self.colors.extend([color.to_linear().to_f32_array(); 4]);
        self.triangles
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    /// Upload once and discard the CPU copy. Use a white ColorMaterial.
    pub fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.triangles))
    }
}
/// Contiguous frames in a texture atlas. Sample with simulation ticks so a
/// replay, a slow display and a high-refresh display use the same pose.
#[derive(Clone, Copy, Debug)]
pub struct Clip {
    first: usize,
    count: NonZeroUsize,
    ticks_per_frame: NonZeroU32,
}
impl Clip {
    pub const fn new(first: usize, count: usize, ticks_per_frame: u32) -> Self {
        assert!(first.checked_add(count).is_some());
        Self {
            first,
            count: NonZeroUsize::new(count).expect("empty clip"),
            ticks_per_frame: NonZeroU32::new(ticks_per_frame).expect("zero frame duration"),
        }
    }
    pub fn looping(self, tick: u64) -> usize {
        self.first + (tick / self.ticks_per_frame.get() as u64 % self.count.get() as u64) as usize
    }
    pub fn once(self, tick: u64) -> usize {
        self.first
            + (tick / self.ticks_per_frame.get() as u64).min(self.count.get() as u64 - 1) as usize
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rect_indices_and_clip_end() {
        let mut layer = RectLayer::default();
        layer.push(Vec2::ZERO, Vec2::ONE, Color::WHITE);
        layer.push(Vec2::ONE, Vec2::ONE, Color::BLACK);
        let mesh = layer.into_mesh();
        assert_eq!(mesh.count_vertices(), 8);
        assert_eq!(mesh.indices().unwrap().len(), 12);
        let clip = Clip::new(2, 3, 4);
        assert_eq!([0, 3, 4, 11, 12].map(|t| clip.looping(t)), [2, 2, 3, 4, 2]);
        assert_eq!(clip.once(12), 4);
    }
}

pub use rnkit_gpu::{GameViewport, ViewFit};

mod atlas;
pub use atlas::{Caption, Picture};
/// Draw all text with a TrueType or OpenType font of the game. Characters it
/// lacks come from the device, as they do without a font. Call it once before
/// the first frame, from `GameScene::install`.
pub fn use_font(app: &mut bevy::app::App, bytes: Vec<u8>) -> Result<(), String> {
    use bevy::{asset::AssetId, prelude::Assets, text::Font};
    let known = [&[0, 1, 0, 0][..], b"OTTO", b"ttcf", b"true"];
    if !known.iter().any(|magic| bytes.starts_with(magic)) {
        return Err("Expected a .ttf, .otf or .ttc font".into());
    }
    app.world_mut()
        .get_resource_mut::<Assets<Font>>()
        .ok_or("Install the text plugin before choosing a font")?
        .insert(AssetId::default(), Font::from_bytes(bytes))
        .map_err(|e| e.to_string())
}
pub use rnkit_game_assets::{Region, Texture};
mod lighting;
pub use lighting::{Glow, Illumination, LightCamera, Lighting, LightingPlugin, LightingSystems};
mod draw;
pub use draw::{Draw2D, DrawingLayer, QuadBatch, SpriteImages};
