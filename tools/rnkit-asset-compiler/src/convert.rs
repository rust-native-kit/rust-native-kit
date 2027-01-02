use super::{Asset, Kind, Payload, Platform, invalid};
use std::io;

pub fn process(
    spec: &Asset,
    surface: Option<bool>,
    platform: Platform,
    bytes: Vec<u8>,
) -> io::Result<(Payload, Vec<u8>)> {
    let kind = match spec.kind {
        Kind::Texture => {
            let settings = spec.texture.unwrap_or_default();
            return match surface {
                Some(normal) => super::texture::convert_surface(&bytes, platform, settings, normal),
                None => super::texture::convert(&bytes, platform, settings),
            };
        }
        Kind::Scene | Kind::Prefab => {
            let scene = rnkit_game_scene::SceneDocument::parse(&bytes)
                .map_err(|e| invalid(e.to_string()))?;
            let format = if spec.kind == Kind::Scene {
                Payload::Scene
            } else {
                Payload::Prefab
            };
            return Ok((format, serde_json::to_vec(&scene.into_runtime())?));
        }
        Kind::Tiles => {
            let level = rnkit_game_scene::Level::parse(&bytes).map_err(invalid)?;
            return Ok((Payload::Tiles, serde_json::to_vec(&level)?));
        }
        Kind::Wgsl => {
            let s = std::str::from_utf8(&bytes).map_err(|e| invalid(e.to_string()))?;
            let limits = if matches!(platform, Platform::Macos | Platform::Windows) {
                rnkit_shader::Limits::desktop()
            } else {
                rnkit_shader::Limits::default()
            };
            rnkit_shader::Program::parse(spec.id.as_str(), s, limits)
                .map_err(|e| invalid(e.to_string()))?;
            Payload::Wgsl
        }
        // The worker records the checked metadata alongside the cache entry.
        Kind::Glb => {
            use rnkit_game_assets::{BlockTarget, compress_images, embed_lighter};
            let target = match platform {
                Platform::Ios | Platform::Android => Some(BlockTarget::Phone),
                Platform::Macos | Platform::Windows => Some(BlockTarget::Computer),
                // It may run anywhere. The game prepares the images itself.
                Platform::Portable => None,
            };
            let bytes = match target {
                Some(target) => compress_images(bytes, target)?,
                None => bytes,
            };
            return Ok((Payload::Glb, embed_lighter(bytes)?));
        }
        Kind::Font => {
            ttf_parser::Face::parse(&bytes, 0).map_err(|e| invalid(e.to_string()))?;
            Payload::Font
        }
        Kind::Audio => {
            rnkit_game_audio::validate(&bytes, 192000 * 60 * 30)?;
            Payload::Audio
        }
        // All files of a story were checked together before.
        Kind::Story => Payload::Story,
        Kind::Texts => {
            rnkit_game_story::Texts::parse(&bytes).map_err(invalid)?;
            Payload::Texts
        }
        Kind::Data => Payload::Data,
    };
    Ok((kind, bytes))
}
