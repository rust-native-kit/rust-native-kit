//! Packaging constraints that depend on other scene and prefab records.
use super::{Payload, Platform, Record, invalid, io};
pub(super) use rnkit_game_assets::texture::{convert, convert_surface};

pub(super) fn check_grid(
    grid: Option<[u32; 2]>,
    record: &Record,
    platform: Platform,
) -> io::Result<()> {
    // Check converted sizes even on cache hits. A mobile variant can be
    // smaller than a grid that is valid in the editor.
    if let Some(size) = grid {
        check_size(&record.id, &record.payload, size, platform)?;
    }
    Ok(())
}
fn check_size(
    id: &AssetId,
    payload: &Payload,
    [cols, rows]: [u32; 2],
    platform: Platform,
) -> io::Result<()> {
    let Payload::Rgba8 { width, height, .. } = *payload else {
        return Err(invalid(format!("Sprite {id} requires a texture")));
    };
    if width < cols || height < rows {
        return Err(invalid(format!(
            "Sprite {id} needs a {cols}×{rows} grid but {} produced {width}×{height} pixels. Increase the texture size or use a smaller grid.",
            platform.name()
        )));
    }
    Ok(())
}
use rnkit_game_assets::{
    AssetId,
    texture::{self, SPRITE_FRAME_BYTES, SPRITE_STAGING_BYTES, SPRITE_STAGING_REQUESTS},
};
use rnkit_game_scene::SceneDocument;
use std::path::Path;

/// Usage of the unique textures referenced by an entry scene. A packaged
/// stream reserves compressed bytes as well as the decoded mip chain.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneSprites {
    pub count: usize,
    pub decoded_bytes: usize,
    pub staging_bytes: usize,
}

impl SceneSprites {
    pub(super) fn add(&mut self, id: &AssetId, decoded: usize, staging: usize) -> io::Result<()> {
        if decoded > SPRITE_FRAME_BYTES {
            return Err(invalid(format!(
                "Sprite {id} needs {decoded} bytes in one frame. The starter allows {SPRITE_FRAME_BYTES}. Set texture.max_edge to 2048 or less."
            )));
        }
        let next = Self {
            count: self.count + 1,
            decoded_bytes: self.decoded_bytes.saturating_add(decoded),
            staging_bytes: self.staging_bytes.saturating_add(staging),
        };
        if next.count > SPRITE_STAGING_REQUESTS || next.staging_bytes > SPRITE_STAGING_BYTES {
            return Err(invalid(format!(
                "Sprite {id} brings the starting scene to {} images and {} staging bytes. The starter allows {SPRITE_STAGING_REQUESTS} images and {SPRITE_STAGING_BYTES} bytes. Reduce max_edge or move images to a later scene.",
                next.count, next.staging_bytes
            )));
        }
        *self = next;
        Ok(())
    }
}

/// Check that the images of all 3D surfaces exist and are readable, before a
/// game opens. Returns their number and size on the graphics card.
pub fn check_scene_surfaces(
    root: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    scene: &SceneDocument,
) -> io::Result<SceneSprites> {
    let images = scene.surface_images().map_err(|e| invalid(e.to_string()))?;
    let mut usage = SceneSprites::default();
    if images.is_empty() {
        return Ok(usage);
    }
    let files = rnkit_game_assets::texture_paths(root, manifest, images.keys().cloned())?;
    for (id, (path, settings)) in files {
        let data = rnkit_game_save::read_bounded(&path, super::PAYLOAD_LIMIT)
            .map_err(|e| invalid(format!("{id} at {} ({e})", path.display())))?;
        let settings = settings.for_surface(images[&id].color);
        let (_, bytes) = texture::inspect(&data, Platform::Portable, settings)
            .map_err(|e| invalid(format!("{id} at {} ({e})", path.display())))?;
        usage.count += 1;
        usage.decoded_bytes += bytes;
        usage.staging_bytes += data.len();
    }
    Ok(usage)
}

/// Check the same file paths, sizes and sheet layout as development playback.
/// Decode all referenced files for headless verification. For a fast launch
/// plan leave pixel decoding to the player's worker.
pub fn check_scene_sprites(
    root: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    scene: &SceneDocument,
    decode: bool,
) -> io::Result<SceneSprites> {
    let grids = scene.sprite_grids().map_err(|e| invalid(e.to_string()))?;
    let files = rnkit_game_assets::texture_paths(root, manifest, grids.keys().cloned())?;
    let mut usage = SceneSprites::default();
    for (id, (path, settings)) in files {
        let load = || -> io::Result<_> {
            let data = rnkit_game_save::read_bounded(
                &path,
                SPRITE_STAGING_BYTES.saturating_sub(usage.decoded_bytes),
            )?;
            let (payload, bytes) = texture::inspect(&data, Platform::Portable, settings)?;
            check_size(&id, &payload, grids[&id], Platform::Portable)?;
            let mut next = usage;
            next.add(&id, bytes, bytes)?;
            if decode {
                texture::convert(&data, Platform::Portable, settings)?;
            }
            Ok(next)
        };
        usage = load().map_err(|e| invalid(format!("{} at {} ({e})", id, path.display())))?;
    }
    Ok(usage)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compressed_input_reservations_count_and_an_error_keeps_the_previous_usage() {
        let id = AssetId::new("atlas").unwrap();
        let mut used = SceneSprites::default();
        let initial = used;
        assert!(
            used.add(&id, SPRITE_FRAME_BYTES + 1, SPRITE_FRAME_BYTES + 1)
                .is_err()
        );
        assert_eq!(used, initial);
        for _ in 0..3 {
            used.add(&id, SPRITE_FRAME_BYTES, 32 << 20).unwrap();
        }
        assert_eq!(used.staging_bytes, SPRITE_STAGING_BYTES);
        let full = used;
        assert!(used.add(&id, 4, 4).is_err());
        assert_eq!(used, full);
        let mut used = SceneSprites::default();
        for _ in 0..SPRITE_STAGING_REQUESTS {
            used.add(&id, 4, 4).unwrap();
        }
        assert!(used.add(&id, 4, 4).is_err());
    }
}
