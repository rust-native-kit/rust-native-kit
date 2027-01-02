//! Sparse 2D terrain shared by the SDK, asset pipeline and Studio.
//! Chunk coordinates and cells grow upwards. Image rows grow downwards.
use super::{AssetId, SpriteImage};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

mod archive;
pub use archive::{TileArchive, TileArchiveBuilder, TileLoadStats, TileWindow};
mod stream;
pub use stream::TileStream;
mod brush;
mod codec;
mod document;
pub(crate) use document::Limits;
mod navigation;
pub use navigation::{TileGrid, TileRoute};
mod outline;
pub use outline::TileEdge;
mod regions;
#[cfg(test)]
mod tests;
pub use regions::{TileChunk, TileRect};

pub(super) const MAX_SCENE_CHUNKS: usize = 8192;
pub(super) const MAX_SCENE_MAPS: usize = 256;
const SIDE: usize = 16;
const EDGE: i32 = SIDE as i32;
const CELLS: usize = SIDE * SIDE;
const LIMIT: i32 = 524_288;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileStyle {
    /// Preview and fallback in sRGB. A loaded sheet uses its original colors.
    pub color: [u8; 3],
    /// Solid cells participate in collision when the layer has a fixed 2D body.
    pub solid: bool,
}
impl TileStyle {
    pub const fn new(color: [u8; 3], solid: bool) -> Self {
        Self { color, solid }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TileSheet {
    pub image: SpriteImage,
    pub columns: u16,
    pub rows: u16,
}
impl TileSheet {
    pub fn new(image: AssetId, columns: u16, rows: u16) -> Result<Self, String> {
        let sheet = Self {
            image: SpriteImage { id: image },
            columns,
            rows,
        };
        sheet.count()?;
        Ok(sheet)
    }
    pub fn count(&self) -> Result<u16, String> {
        let n = u32::from(self.columns) * u32::from(self.rows);
        if !(1..=u32::from(TileMap2D::MAX_TILES)).contains(&n) {
            return Err(format!(
                "{} needs 1 to {} tiles. Check the columns and rows.",
                self.image.id,
                TileMap2D::MAX_TILES
            ));
        }
        Ok(n as u16)
    }
    /// Top-left, bottom-right UVs. Empty cells and invalid tile numbers have no UVs.
    pub fn uv(&self, tile: u16) -> Option<[[f32; 2]; 2]> {
        if tile == 0 || tile > self.count().ok()? {
            return None;
        }
        let i = tile - 1;
        let x = f32::from(i % self.columns);
        let y = f32::from(i / self.columns);
        let [w, h] = [self.columns, self.rows].map(f32::from);
        Some([[x / w, y / h], [(x + 1.) / w, (y + 1.) / h]])
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Chunk {
    tiles: [[u16; SIDE]; SIDE],
    // One bit per occupied cell. Enables empty-row skips during clipped traversal.
    filled: [u16; SIDE],
    // Derived from the current palette, also for layers without physics.
    solid: [u16; SIDE],
    count: u16,
}
impl Chunk {
    fn set(&mut self, [x, y]: [usize; 2], tile: u16, solid: bool) -> i32 {
        let bit = 1u16 << x;
        if solid {
            self.solid[y] |= bit;
        } else {
            self.solid[y] &= !bit;
        }
        let prev = std::mem::replace(&mut self.tiles[y][x], tile);
        match (prev == 0, tile == 0) {
            (true, false) => {
                self.count += 1;
                self.filled[y] |= 1 << x;
                1
            }
            (false, true) => {
                self.count -= 1;
                self.filled[y] &= !(1 << x);
                -1
            }
            _ => 0,
        }
    }
}

type Row = BTreeMap<i32, Arc<Chunk>>;
type Rows = BTreeMap<i32, Arc<Row>>;

/// Paintable terrain. Cloning shares cells and palette until edited.
/// Tile 0 is always empty. Tile 1 is the first palette entry or top-left sheet cell.
#[derive(Clone, Debug)]
pub struct TileMap2D {
    size: f32,
    foreground: bool,
    sheet: Option<TileSheet>,
    styles: Arc<Vec<TileStyle>>,
    data: Arc<Rows>,
    chunks: usize,
    len: usize,
    bounds: OnceLock<Option<TileRect>>,
}
impl PartialEq for TileMap2D {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && self.foreground == other.foreground
            && self.sheet == other.sheet
            && self.styles == other.styles
            && self.len == other.len
            && self.data == other.data
    }
}

fn palette() -> Vec<TileStyle> {
    vec![
        TileStyle::new([76, 180, 145], true),
        TileStyle::new([74, 108, 163], true),
        TileStyle::new([242, 171, 80], false),
        TileStyle::new([163, 128, 224], false),
    ]
}

impl Default for TileMap2D {
    fn default() -> Self {
        Self {
            size: 1.,
            foreground: false,
            sheet: None,
            styles: Arc::new(palette()),
            data: Default::default(),
            chunks: 0,
            len: 0,
            bounds: OnceLock::new(),
        }
    }
}

impl TileMap2D {
    pub const KEY: &'static str = "rnkit.tilemap";
    pub const CHUNK_SIDE: i32 = EDGE;
    pub const MAX_CHUNKS: usize = 4096;
    pub const MAX_TILES: u16 = 4096;
    pub const MAX_EDIT_CELLS: usize = 65_536;
    pub const MAX_COLLIDERS: usize = 8192;
    pub const DOMAIN: TileRect = TileRect {
        min: [-LIMIT; 2],
        max: [LIMIT; 2],
    };

    /// Create an empty layer with two ground and two decoration brushes.
    pub fn new(cell_size: f32) -> Result<Self, String> {
        let mut map = Self::default();
        map.set_cell_size(cell_size)?;
        Ok(map)
    }
    pub fn cell_size(&self) -> f32 {
        self.size
    }
    pub fn set_cell_size(&mut self, size: f32) -> Result<(), String> {
        if !(1. / 1024. ..=1024.).contains(&size) {
            return Err("Choose a tile size from 1/1024 to 1024 world units.".into());
        }
        self.size = size;
        Ok(())
    }
    pub fn foreground(&self) -> bool {
        self.foreground
    }
    /// By default terrain draws underneath sprites and shapes.
    pub fn set_foreground(&mut self, foreground: bool) {
        self.foreground = foreground;
    }
    pub fn sheet(&self) -> Option<&TileSheet> {
        self.sheet.as_ref()
    }
    /// Attach an image without changing tile numbers or collision. Passing
    /// None returns to palette colors. Never silently remove painted cells.
    pub fn set_sheet(&mut self, sheet: Option<TileSheet>) -> Result<(), String> {
        if let Some(s) = &sheet {
            let n = s.count()?;
            if n < self.tile_count()
                && let Some(last) = self.max_used().filter(|&k| k > n)
            {
                return Err(format!(
                    "Tile {last} is painted but {} has only {n} cells. Enlarge the grid or replace that tile first.",
                    s.image.id
                ));
            }
            if n as usize > self.styles.len() {
                Arc::make_mut(&mut self.styles)
                    .resize(n as usize, TileStyle::new([148, 164, 187], false));
            }
        }
        self.sheet = sheet;
        Ok(())
    }
    pub fn tile_count(&self) -> u16 {
        self.sheet
            .as_ref()
            .map_or(self.styles.len() as u16, |s| s.columns * s.rows)
    }
    /// Replace the fallback palette, including the solid flags.
    pub fn set_palette(&mut self, styles: Vec<TileStyle>) -> Result<(), String> {
        if styles.is_empty() || styles.len() > usize::from(Self::MAX_TILES) {
            return Err(format!("Choose 1 to {} tile styles.", Self::MAX_TILES));
        }
        if styles.len() < self.styles.len() {
            let required = if self.sheet.is_some() {
                self.tile_count()
            } else {
                self.max_used().unwrap_or(1)
            };
            if styles.len() < usize::from(required) {
                return Err(format!("Keep at least {required} styles for this layer."));
            }
        }
        let changed = self
            .styles
            .iter()
            .zip(&styles)
            .any(|(a, b)| a.solid != b.solid);
        self.styles = Arc::new(styles);
        if changed {
            self.refresh_solid_rows();
        }
        Ok(())
    }
    pub fn style(&self, tile: u16) -> Option<TileStyle> {
        if tile == 0 || tile > self.tile_count() {
            return None;
        }
        Some(self.styles[usize::from(tile - 1)])
    }
    pub fn set_style(&mut self, tile: u16, style: TileStyle) -> Result<(), String> {
        if tile == 0 || tile > self.tile_count() {
            return Err(format!("Choose a tile from 1 to {}.", self.tile_count()));
        }
        let index = usize::from(tile - 1);
        let old = std::mem::replace(&mut Arc::make_mut(&mut self.styles)[index], style);
        if old.solid != style.solid {
            self.refresh_solid_rows();
        }
        Ok(())
    }
    fn active_styles(&self) -> &[TileStyle] {
        &self.styles[..self.tile_count() as usize]
    }

    // Only a change of the collision flags requires revisiting existing tiles.
    // A palette-only edit shares every chunk with its previous version.
    fn refresh_solid_rows(&mut self) {
        for row in Arc::make_mut(&mut self.data).values_mut() {
            for chunk in Arc::make_mut(row).values_mut() {
                let mut mask = [0u16; SIDE];
                for (j, bits) in mask.iter_mut().enumerate() {
                    let mut occupied = chunk.filled[j];
                    while occupied != 0 {
                        let i = occupied.trailing_zeros() as usize;
                        occupied &= occupied - 1;
                        if self.styles[usize::from(chunk.tiles[j][i] - 1)].solid {
                            *bits |= 1 << i;
                        }
                    }
                }
                if mask != chunk.solid {
                    Arc::make_mut(chunk).solid = mask;
                }
            }
        }
    }
    fn max_used(&self) -> Option<u16> {
        self.data
            .values()
            .flat_map(|row| row.values())
            .flat_map(|c| c.tiles.iter().flatten())
            .copied()
            .max()
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn chunk_count(&self) -> usize {
        self.chunks
    }
    /// Convert local coordinates to the containing cell. Boundaries belong
    /// to the cell on the right / above, including below the origin.
    pub fn cell(&self, local: [f32; 2]) -> Option<[i32; 2]> {
        let c = local.map(|v| (v / self.size).floor());
        c.iter()
            .all(|v| (-(LIMIT as f32)..LIMIT as f32).contains(v))
            .then(|| c.map(|n| n as i32))
    }
    /// Whether this cell collides on a layer with a body.
    pub fn is_solid(&self, cell: [i32; 2]) -> bool {
        let tile = self.at(cell);
        tile != 0 && self.styles[tile as usize - 1].solid
    }
    /// Read a cell, returning zero outside the painted area.
    pub fn at(&self, cell: [i32; 2]) -> u16 {
        let [x, y] = chunk_key(cell);
        let [i, j] = in_chunk(cell);
        self.data
            .get(&y)
            .and_then(|row| row.get(&x))
            .map_or(0, |c| c.tiles[j][i])
    }
    pub fn clear(&mut self) {
        self.data = Default::default();
        self.len = 0;
        self.chunks = 0;
        self.bounds.take();
    }
}

fn chunk_key(cell: [i32; 2]) -> [i32; 2] {
    cell.map(|i| i.div_euclid(EDGE))
}
fn in_chunk(cell: [i32; 2]) -> [usize; 2] {
    cell.map(|i| i.rem_euclid(EDGE) as usize)
}
