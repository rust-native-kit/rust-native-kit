//! Assets keep explicit IDs across imports. Renderers hold their own handles.
use std::{collections::HashMap, fmt};

/// A build-time PNG. References to its bytes are copied, the image is not.
#[derive(Clone, Copy)]
pub struct Texture {
    pub key: &'static str,
    pub bytes: &'static [u8],
    pub nearest: bool,
    source: Option<[u32; 2]>,
}
impl Texture {
    pub const fn png(key: &'static str, bytes: &'static [u8]) -> Self {
        Self {
            key,
            bytes,
            nearest: false,
            source: None,
        }
    }
    /// An image supplied by the world's ImageBank. Regions always use
    /// original sheet coordinates, even when the package has smaller mips.
    pub const fn packed(key: &'static str, source: [u32; 2]) -> Self {
        Self {
            key,
            bytes: &[],
            nearest: false,
            source: Some(source),
        }
    }
    /// Keep only the PNG dimensions as compile-time metadata.
    pub const fn packed_png(key: &'static str, data: &[u8]) -> Self {
        assert!(data.len() >= 33);
        Self::packed(
            key,
            [
                u32::from_be_bytes([data[16], data[17], data[18], data[19]]),
                u32::from_be_bytes([data[20], data[21], data[22], data[23]]),
            ],
        )
    }
    pub const fn pixel_art(mut self) -> Self {
        self.nearest = true;
        self
    }
    /// Decode an embedded source for Bevy. Use srgb for color and linear
    /// channels for normal, roughness and other data maps.
    #[cfg(feature = "images")]
    pub fn decode(self, srgb: bool) -> Result<bevy::image::Image, AssetError> {
        use bevy::{
            asset::RenderAssetUsages,
            image::{CompressedImageFormats, Image, ImageSampler, ImageType},
        };
        self.size()?;
        let sampler = if self.nearest {
            ImageSampler::nearest()
        } else {
            ImageSampler::linear()
        };
        Image::from_buffer(
            self.bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            srgb,
            sampler,
            RenderAssetUsages::RENDER_WORLD,
        )
        .map_err(|e| AssetError::Decode(format!("{} ({e})", self.key)))
    }
    /// Check dimensions before asking the decoder to allocate its output.
    pub fn size(self) -> Result<[u32; 2], AssetError> {
        if let Some([w, h]) = self.source {
            if self.key.is_empty() || !(1..=16384).contains(&w) || !(1..=16384).contains(&h) {
                return Err(AssetError::InvalidTexture(self.key));
            }
            return Ok([w, h]);
        }
        let data = self.bytes;
        if self.key.is_empty()
            || data.get(..8) != Some(b"\x89PNG\r\n\x1a\n")
            || data.get(8..16) != Some(b"\0\0\0\rIHDR")
            || data.len() < 33
        {
            return Err(AssetError::InvalidTexture(self.key));
        }
        let w = u32::from_be_bytes(data[16..20].try_into().unwrap());
        let h = u32::from_be_bytes(data[20..24].try_into().unwrap());
        if w == 0
            || h == 0
            || w > 16384
            || h > 16384
            || u64::from(w) * u64::from(h) > 64 * 1024 * 1024
        {
            return Err(AssetError::InvalidTexture(self.key));
        }
        Ok([w, h])
    }
}
impl fmt::Debug for Texture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Texture").field(&self.key).finish()
    }
}
impl PartialEq for Texture {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
            && self.nearest == other.nearest
            && self.key == other.key
            && std::ptr::eq(self.bytes, other.bytes)
    }
}

/// Pixel bounds in the source sheet. The pivot represents the point on the
/// sprite that stays fixed when switching clips, e.g. the soles of the feet.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub pivot: [f32; 2],
}
impl Region {
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            pivot: [0.5, 0.5],
        }
    }
    pub const fn pivot(mut self, x: f32, y: f32) -> Self {
        self.pivot = [x, y];
        self
    }
    pub fn fits(&self, [w, h]: [u32; 2]) -> bool {
        self.width > 0
            && self.height > 0
            && self.pivot.iter().all(|v| v.is_finite())
            && self.x.checked_add(self.width).is_some_and(|r| r <= w)
            && self.y.checked_add(self.height).is_some_and(|b| b <= h)
    }
    pub fn cell([w, h]: [u32; 2], columns: u32, rows: u32, index: u32) -> Option<Self> {
        if columns == 0 || rows == 0 || w < columns || h < rows || index / columns >= rows {
            return None;
        }
        let edge = |index: u32, n: u32, length: u32| {
            (u64::from(index) * u64::from(length) / u64::from(n)) as u32
        };
        let (col, row) = (index % columns, index / columns);
        let (x, y) = (edge(col, columns, w), edge(row, rows, h));
        Some(Self::new(
            x,
            y,
            edge(col + 1, columns, w) - x,
            edge(row + 1, rows, h) - y,
        ))
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetError {
    InvalidTexture(&'static str),
    DuplicateKey(&'static str),
    BudgetExceeded { requested: usize, limit: usize },
    Decode(String),
}
impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTexture(id) => write!(f, "Invalid or oversized PNG {id}"),
            Self::DuplicateKey(id) => write!(f, "Different assets use the same key {id}"),
            Self::BudgetExceeded { requested, limit } => {
                write!(f, "Need {requested} bytes with a {limit} byte cache budget")
            }
            Self::Decode(err) => write!(f, "Image decoding failed ({err})"),
        }
    }
}
impl std::error::Error for AssetError {}
struct Entry<T> {
    value: T,
    source: Texture,
    bytes: usize,
    used: u64,
}
/// Scene-local strong references. Eviction only releases this cache's handle.
/// Visible assets remain pinned for the current frame and external handles live on.
pub struct TextureCache<T> {
    entries: HashMap<&'static str, Entry<T>>,
    limit: usize,
    used: usize,
    epoch: u64,
}
impl<T> TextureCache<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: HashMap::new(),
            limit,
            used: 0,
            epoch: 0,
        }
    }
    pub fn begin_frame(&mut self) {
        self.epoch = self.epoch.saturating_add(1);
    }
    pub fn used_bytes(&self) -> usize {
        self.used
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.used = 0;
    }
    /// The loader runs only on a cache miss. A failed decode leaves resident
    /// assets untouched. The byte budget estimates decoded RGBA8 storage.
    pub fn get_or_load(
        &mut self,
        source: Texture,
        load: impl FnOnce(Texture) -> Result<T, AssetError>,
    ) -> Result<&T, AssetError> {
        if let Some(entry) = self.entries.get_mut(source.key) {
            if entry.source != source {
                return Err(AssetError::DuplicateKey(source.key));
            }
            entry.used = self.epoch;
        } else {
            let [w, h] = source.size()?;
            let bytes = w as usize * h as usize * 4;
            let mut evictions = Vec::new();
            if bytes > self.limit.saturating_sub(self.used) {
                let mut oldest: Vec<_> = self
                    .entries
                    .iter()
                    .filter(|(_, v)| v.used < self.epoch)
                    .map(|(&key, v)| (v.used, key, v.bytes))
                    .collect();
                oldest.sort_unstable();
                let mut resident = self.used;
                for (_, key, cost) in oldest {
                    resident -= cost;
                    evictions.push(key);
                    if bytes <= self.limit.saturating_sub(resident) {
                        break;
                    }
                }
                if bytes > self.limit.saturating_sub(resident) {
                    return Err(AssetError::BudgetExceeded {
                        requested: bytes.saturating_add(resident),
                        limit: self.limit,
                    });
                }
            }
            let value = load(source)?;
            for key in evictions {
                self.used -= self.entries.remove(key).unwrap().bytes;
            }
            self.entries.insert(
                source.key,
                Entry {
                    value,
                    source,
                    bytes,
                    used: self.epoch,
                },
            );
            self.used += bytes;
        }
        Ok(&self.entries[source.key].value)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const HEADER: &[u8] =
        b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x10\0\0\0\x10\x08\x06\0\0\0\0\0\0\0";
    #[test]
    fn non_divisible_grid_covers_last_pixel_and_rejects_invalid_cells() {
        let r = Region::cell([1774, 887], 4, 2, 7).unwrap();
        assert_eq!([r.x + r.width, r.y + r.height], [1774, 887]);
        assert!(!Region::new(u32::MAX, 0, 2, 2).fits([128, 128]));
        assert_eq!(Region::cell([10, 10], 0, 2, 0), None);
    }
    #[test]
    fn pinned_cache_failures_are_transactional() {
        let mut c = TextureCache::new(1024);
        let a = Texture::png("fruit", HEADER);
        let b = Texture::png("hero", HEADER);
        assert_eq!(c.get_or_load(a, |_| Ok(3)), Ok(&3));
        assert!(c.get_or_load(b, |_| Ok(2)).is_err());
        c.begin_frame();
        assert!(
            c.get_or_load(b, |_| Err(AssetError::Decode("bad".into())))
                .is_err()
        );
        assert_eq!(c.get_or_load(a, |_| panic!()), Ok(&3));
        c.begin_frame();
        assert_eq!(c.get_or_load(b, |_| Ok(2)), Ok(&2));
        assert_eq!(c.used_bytes(), 1024);
        assert_eq!(c.len(), 1);
    }
}
#[cfg(feature = "glb")]
mod glb;
#[cfg(feature = "glb")]
pub use glb::{Surface, glb_surface, inspect_glb};
#[cfg(feature = "glb")]
mod lighter;
#[cfg(feature = "glb")]
pub use lighter::{
    LEAST_TRIANGLES, LighterFile, LighterMesh, LighterPart, embed_lighter, lighter_meshes,
    take_lighter,
};
mod model;
pub use model::{MAX_GLB_BYTES, ModelBounds, ModelClip, ModelInfo, ModelScene, ModelUsage};
pub mod blocks;
#[cfg(all(feature = "glb", feature = "texture-import"))]
mod pictures;
#[cfg(all(feature = "glb", feature = "texture-import"))]
pub use pictures::{BlockSupport, BlockTarget, compress_images, prepare_images};
mod id;
mod sounds;
mod sources;
mod texture_settings;
pub use texture_settings::TextureSettings;
#[cfg(feature = "texture-import")]
pub mod texture;
pub use id::{AssetId, InvalidId};
#[cfg(feature = "audio")]
pub use sounds::ClipBudget;
pub use sounds::{SoundBus, SoundSettings};
pub use sources::{font_path, kind_paths, model_paths, scene_paths, sound_paths, texture_paths};
pub mod bundle;
pub use bundle::{AssetData, Bundle, Payload, Platform};
#[cfg(feature = "images")]
mod bank;
mod stream;
#[cfg(feature = "images")]
pub use bank::{ImageBank, PackedImage};
pub use stream::{AssetStream, Ready, Request, RequestError, StreamBudget, Transfer};
#[cfg(test)]
mod tests_bundle;
