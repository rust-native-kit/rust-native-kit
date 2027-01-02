//! A single projected grid for rendering, gameplay queries and the editor.
use super::*;
use crate::scene::{ScenePlayer, TileMap2D, TileRect};

/// A screen-space grid with the cell origin at the lower left. Carries
/// both directions of the transform, including reflected and sheared parents.
#[derive(Clone, Copy, Debug)]
pub struct TileProjection {
    center: Vec2,
    lens_center: Vec2,
    basis: Mat2,
    inverse: Mat2,
}
impl TileProjection {
    fn new(l: Lens2d, node: &RenderNode, map: &TileMap2D) -> Option<Self> {
        let xy = |v: bevy::math::Vec4| v.truncate().truncate();
        let axes = Mat2::from_cols(xy(node.world.x_axis), xy(node.world.y_axis)) * map.cell_size();
        let basis = Mat2::from_cols(y_up(axes.x_axis), y_up(axes.y_axis)) * l.scale;
        let product = basis.x_axis.length() * basis.y_axis.length();
        if !product.is_finite()
            || basis.determinant().abs() <= product * 1e-6
            || !l.size.is_finite()
        {
            return None;
        }
        let inverse = basis.inverse();
        // Subtract the camera position first so distant cells retain precision.
        let center = inverse * ((l.center - y_up(xy(node.world.w_axis))) * l.scale);
        if !inverse.is_finite() || !center.is_finite() {
            return None;
        }
        Some(Self {
            center,
            lens_center: l.size * 0.5,
            basis,
            inverse,
        })
    }
    fn local(self, p: Vec2) -> Vec2 {
        self.center + self.inverse * (p - self.lens_center)
    }
    /// Includes empty cells so the same query works for a paint brush.
    pub fn cell(self, cursor: Vec2) -> Option<[i32; 2]> {
        let v = self.local(cursor).floor();
        let cell = [v.x as i32, v.y as i32];
        (v.is_finite() && TileMap2D::DOMAIN.contains(cell)).then_some(cell)
    }
    pub fn screen(self, cell: Vec2) -> Vec2 {
        self.lens_center + self.basis * (cell - self.center)
    }
    /// Top left, top right, bottom right, bottom left in the layer's axes.
    pub fn corners(self, rect: TileRect) -> [Vec2; 4] {
        let [l, b] = rect.min.map(|n| n as f32);
        let [r, t] = rect.max.map(|n| n as f32);
        [vec2(l, t), vec2(r, t), vec2(r, b), vec2(l, b)].map(|p| self.screen(p))
    }
    pub fn cell_corners(self, cell: [i32; 2]) -> [Vec2; 4] {
        self.corners(TileRect::new(cell, cell.map(|v| v.saturating_add(1))))
    }
    /// Conservative, clipped cell window for the whole camera. A rotated
    /// grid can have extra cells along the corners.
    pub fn visible(self) -> TileRect {
        let half = self.inverse.x_axis.abs() * self.lens_center.x
            + self.inverse.y_axis.abs() * self.lens_center.y;
        let lo = (self.center - half).floor();
        let hi = (self.center + half).ceil();
        TileRect::new([lo.x as i32, lo.y as i32], [hi.x as i32, hi.y as i32])
            .intersection(TileMap2D::DOMAIN)
    }
}

impl SceneLens {
    pub fn tile_projection(self, node: &RenderNode, map: &TileMap2D) -> Option<TileProjection> {
        let Self::Planar(l) = self else {
            return None;
        };
        TileProjection::new(l, node, map)
    }
    /// The cursor's cell even when empty. Returns None in 3D and for hidden layers.
    pub fn tile_cell(self, player: &ScenePlayer, id: NodeId, cursor: Vec2) -> Option<[i32; 2]> {
        let n = player.node(id).filter(|n| n.visible)?;
        self.tile_projection(n, player.tilemap(id)?)?.cell(cursor)
    }
    pub(super) fn pick_tiles(
        self,
        player: &ScenePlayer,
        cursor: Vec2,
        foreground: bool,
    ) -> Option<NodeId> {
        player.tile_layers().rev().find_map(|(n, layer)| {
            let m = layer.tiles();
            if !n.visible || m.foreground() != foreground || m.is_empty() {
                return None;
            }
            let p = self.tile_projection(n, m)?.cell(cursor)?;
            (m.at(p) != 0).then_some(n.id)
        })
    }
}

#[cfg(feature = "2d")]
mod drawing {
    use super::*;
    use crate::sprites::Draw2D;
    use bevy::color::Color;

    /// Per-view work for terrain only. The overview affects presentation,
    /// never picking, editing or terrain physics.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TileDrawStats {
        pub chunks: usize,
        pub quads: usize,
        /// Width of a distant sample in cells. One means exact detail.
        pub stride: u8,
    }
    impl TileDrawStats {
        pub const MAX_QUADS: usize = 65_536;
    }

    pub(super) fn render(
        lens: SceneLens,
        draw: &mut Draw2D,
        player: &ScenePlayer,
        preview: Option<(NodeId, &TileMap2D)>,
    ) -> TileDrawStats {
        let mut stats = TileDrawStats {
            stride: 1,
            ..Default::default()
        };
        let nodes = |draw: &mut Draw2D| {
            lens.draw_nodes(draw, player.nodes(), player.has_sprites().then_some(player))
        };
        if !player.has_tilemaps() {
            nodes(draw);
            return stats;
        }
        let layers = || {
            player.tile_layers().filter_map(|(node, layer)| {
                if !node.visible {
                    return None;
                }
                let map = preview
                    .filter(|(id, _)| *id == node.id)
                    .map_or_else(|| layer.tiles(), |(_, m)| m);
                if map.is_empty() {
                    return None;
                }
                let grid = lens.tile_projection(node, map)?;
                Some((map, grid, grid.visible()))
            })
        };

        // Bound geometry even if all 2M cells are in view. Count occupancy
        // per chunk rather than scanning all cells to choose a stride.
        let mut upper = [0usize; 5];
        for (map, _, region) in layers() {
            for chunk in map.chunks_in(region) {
                stats.chunks += 1;
                for (lod, n) in upper.iter_mut().enumerate() {
                    *n += chunk.occupied().min(256 >> (lod * 2));
                }
            }
        }
        let lod = upper
            .iter()
            .position(|&n| n <= TileDrawStats::MAX_QUADS)
            .unwrap_or(4);
        stats.stride = 1 << lod;
        for foreground in [false, true] {
            if foreground {
                nodes(draw);
            }
            for (map, grid, region) in layers().filter(|(m, _, _)| m.foreground() == foreground) {
                let view = grid.lens_center * 2.;
                let sheet = map.sheet();
                let mut batch = draw.quad_batch(sheet.map(|s| &s.image.id));
                let mut paint = |corners: [Vec2; 4], tile: u16, alpha: u8| {
                    // Reject the extra corners of rotated or skewed camera windows.
                    let [a, b, c, d] = corners;
                    if a.max(b).max(c).max(d).cmple(Vec2::ZERO).any()
                        || a.min(b).min(c).min(d).cmpge(view).any()
                    {
                        return;
                    }
                    let (uv, tint) = if let Some(sheet) = sheet {
                        let Some(uv) = sheet.uv(tile) else { return };
                        (uv, Color::linear_rgba(1., 1., 1., f32::from(alpha) / 255.))
                    } else {
                        let Some(style) = map.style(tile) else { return };
                        let [r, g, b] = style.color;
                        ([[0.; 2]; 2], Color::srgba_u8(r, g, b, alpha))
                    };
                    stats.quads += usize::from(batch.push(corners, uv, tint));
                };
                if lod == 0 {
                    for (cell, tile) in map.cells_in(region) {
                        paint(grid.cell_corners(cell), tile, 255);
                    }
                } else {
                    let area = u32::from(stats.stride).pow(2);
                    for chunk in map.chunks_in(region) {
                        chunk.overview(stats.stride, |rect, tile, n| {
                            let alpha = ((u32::from(n) * 255 + area / 2) / area).max(1) as u8;
                            paint(grid.corners(rect), tile, alpha);
                        });
                    }
                }
            }
        }
        stats
    }
    impl SceneLens {
        /// Render with a tentative paint stroke in normal painter order.
        /// Pass None to measure a normal frame without an edit preview.
        pub fn draw_scene_preview(
            self,
            draw: &mut Draw2D,
            player: &ScenePlayer,
            preview: Option<(NodeId, &TileMap2D)>,
        ) -> TileDrawStats {
            render(self, draw, player, preview)
        }
    }
}
#[cfg(feature = "2d")]
pub use drawing::TileDrawStats;
