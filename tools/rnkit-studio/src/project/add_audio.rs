//! Ingest an image, a GLB model or a short audio clip. Assignment to a scene is a separate edit.
//! The caller keeps ownership of the picked file, including temporary copies.
use super::{Manifest, Project, under};
use anyhow::{Context, Result, ensure};
use rnkit_asset_compiler::Kind;
use rnkit_game::{
    assets::{
        AssetId, ClipBudget, MAX_GLB_BYTES, ModelInfo, Platform, TextureSettings, inspect_glb,
        texture,
    },
    audio,
    save::{FileGuard, checked_replace_if, read_bounded, unique_json},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

enum Import {
    Image(TextureSettings),
    Model,
    Clip,
}

const IMAGE_LIMIT: usize = 32 << 20;
const MAX_MANIFEST: usize = 8 << 20;

fn parse(raw: &[u8]) -> Result<(Value, Manifest)> {
    let value = unique_json(raw)?;
    let manifest: Manifest = serde_json::from_value(value.clone())?;
    ensure!(manifest.version == 1, "Unsupported assets version");
    let mut seen = BTreeSet::new();
    for item in &manifest.assets {
        ensure!(seen.insert(&item.id), "Duplicate asset ID {}", item.id);
    }
    Ok((value, manifest))
}

fn read_optional(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match read_bounded(path, MAX_MANIFEST) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn stem(name: &str, ascii_only: bool) -> String {
    let mut label = String::new();
    for ch in name.chars().take(48) {
        if ch.is_alphanumeric() && (!ascii_only || ch.is_ascii()) {
            label.push(ch.to_ascii_lowercase());
        } else if !label.is_empty() && !label.ends_with('-') {
            label.push('-');
        }
    }
    label.trim_end_matches('-').to_owned()
}

impl Project {
    /// Copy a WAV or Ogg Vorbis file into the manifest's sounds/ directory and
    /// register its ID. Runs on a worker. Never opens an output device.
    pub fn add_audio(&self, name: &str, source: &Path) -> Result<AssetId> {
        let picked = Path::new(name);
        ensure!(
            picked.file_name().and_then(|s| s.to_str()) == Some(name) && !name.contains('\\'),
            "Choose one local audio file"
        );
        let ext = picked
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        ensure!(
            matches!(ext.as_str(), "wav" | "ogg"),
            "Choose a WAV or Ogg Vorbis clip"
        );
        let budget = ClipBudget::default();
        let data = read_bounded(source, budget.max_file_bytes)
            .context("Read short clip (maximum 16 MiB)")?;
        ensure!(
            data.starts_with(if ext == "wav" { b"RIFF" } else { b"OggS" }),
            "Audio contents do not match the file extension"
        );
        audio::validate(&data, budget.max_frames_per_clip as u64)
            .context("Decode short clip (maximum 480,000 frames)")?;
        self.register(picked, &ext, &data, Import::Clip)
    }

    /// Copy and register a texture. Never changes the current selection or
    /// scene, so an asynchronously completed import cannot steal an edit.
    pub fn add_image(&self, name: &str, source: &Path) -> Result<AssetId> {
        let picked = Path::new(name);
        ensure!(
            picked.file_name().and_then(|s| s.to_str()) == Some(name) && !name.contains('\\'),
            "Choose one local image"
        );
        let ext = picked
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let data = read_bounded(source, IMAGE_LIMIT).context("Read image (maximum 32 MiB)")?;
        let valid = match ext.as_str() {
            "png" => data.starts_with(b"\x89PNG\r\n\x1a\n"),
            "jpeg" | "jpg" => data.starts_with(&[0xff, 0xd8, 0xff]),
            "webp" => data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP"),
            _ => false,
        };
        ensure!(
            valid,
            "Choose a PNG, JPEG or WebP image with its original extension"
        );
        // Avoid atlas bleed between cells. The source file stays intact.
        let settings = TextureSettings {
            nearest: true,
            mipmaps: false,
            max_edge: Some(2048),
            ..Default::default()
        };
        texture::convert(&data, Platform::Portable, settings).context("Decode image")?;
        self.register(picked, &ext, &data, Import::Image(settings))
    }

    /// Validate embedded geometry, textures and animation before the first
    /// write. Run on a worker so large exports cannot block the UI thread.
    pub fn add_model(&self, name: &str, source: &Path) -> Result<AssetId> {
        let picked = Path::new(name);
        ensure!(
            picked.file_name().and_then(|s| s.to_str()) == Some(name)
                && !name.contains('\\')
                && picked
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("glb")),
            "Choose a single .glb file with embedded textures"
        );
        let data = read_bounded(source, MAX_GLB_BYTES).context("Read GLB (maximum 64 MiB)")?;
        let info = inspect_glb(&data).with_context(|| format!("Inspect {name}"))?;
        ensure!(
            info.first_visible().is_some(),
            "{name} has no visible meshes. Export the mesh with the scene."
        );
        self.register(picked, "glb", &data, Import::Model)
    }

    /// Resolve a registered model from the same project root as Play.
    pub fn model_definition(&self, id: &AssetId) -> Result<ModelInfo> {
        let mut sources = rnkit_game::assets::model_paths(&self.root, &self.assets, [id.clone()])?;
        let path = sources.remove(id).context("Choose a GLB in Project")?;
        let data = read_bounded(&path, MAX_GLB_BYTES)
            .with_context(|| format!("Read {id} at {}", path.display()))?;
        inspect_glb(&data).with_context(|| format!("Inspect {id} at {}", path.display()))
    }

    /// Read and validate an existing manifest texture on the asset worker.
    pub fn sprite_definition(&self, id: AssetId) -> Result<rnkit_game::scene::Sprite2D> {
        self.prepare_sprite(id).map(|(sprite, _)| sprite)
    }
    /// Includes actual converted dimensions so grid edits need no further I/O.
    pub fn prepare_sprite(&self, id: AssetId) -> Result<(rnkit_game::scene::Sprite2D, [u32; 2])> {
        let mut sources =
            rnkit_game::assets::texture_paths(&self.root, &self.assets, [id.clone()])?;
        let (path, settings) = sources.remove(&id).context("Choose an image in Project")?;
        let data = read_bounded(&path, IMAGE_LIMIT)
            .with_context(|| format!("Read {id} at {}", path.display()))?;
        let (payload, bytes) = texture::convert(&data, Platform::Portable, settings)
            .with_context(|| format!("Decode {id} at {}", path.display()))?;
        let rnkit_game::assets::Payload::Rgba8 { width, height, .. } = payload else {
            anyhow::bail!("{id} requires a texture")
        };
        ensure!(
            bytes.len() <= rnkit_game::streaming::LoadingBudget::sprites().frame.bytes,
            "{id} exceeds the preview budget. Set max_edge to 2048 or less."
        );
        let mut sprite = rnkit_game::scene::Sprite2D::new(id);
        sprite.aspect = width as f32 / height as f32;
        Ok((sprite, [width, height]))
    }

    fn register(&self, picked: &Path, ext: &str, data: &[u8], item: Import) -> Result<AssetId> {
        let (prefix, fallback, directory, limit, kind, settings) = match item {
            Import::Image(settings) => (
                "image",
                "sprite",
                "images",
                IMAGE_LIMIT,
                Kind::Texture,
                Some(settings),
            ),
            Import::Clip => (
                "audio",
                "clip",
                "sounds",
                ClipBudget::default().max_file_bytes,
                Kind::Audio,
                None,
            ),
            Import::Model => ("model", "model", "models", MAX_GLB_BYTES, Kind::Glb, None),
        };
        let hash = blake3::hash(data).to_hex();
        let short = &hash[..12];
        let original = picked
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let display = stem(original, false);
        let label = stem(original, true);
        let display = if display.is_empty() {
            fallback
        } else {
            &display
        };
        let base = if label.is_empty() {
            format!("{prefix}.{fallback}-{short}")
        } else {
            format!("{prefix}.{label}")
        };
        let relative = format!("{directory}/{display}-{short}.{ext}");

        // Serialize competing imports, then compare the actual manifest at
        // commit time as external editors may not use our project lock.
        let lock = under(&self.root, Path::new("target/rnkit-studio/asset-import"))?;
        let _guard = FileGuard::try_acquire(lock)?;
        let list = under(&self.root, self.assets.strip_prefix(&self.root)?)?;
        let parent = list.parent().context("Missing asset directory")?;
        let raw = read_optional(&list)?;
        let (mut value, manifest) =
            parse(raw.as_deref().unwrap_or(br#"{"version":1,"assets":[]}"#))?;
        let folder = parent.join(directory);
        fs::create_dir_all(parent)?;
        ensure!(
            parent.canonicalize()?.starts_with(&self.root),
            "Asset directory outside project"
        );
        if !folder.try_exists()? {
            fs::create_dir(&folder)?;
        }
        ensure!(
            fs::symlink_metadata(&folder)?.file_type().is_dir(),
            "Expected a local {directory} directory"
        );
        let destination = folder.join(Path::new(&relative).file_name().unwrap());
        let present = destination.try_exists()?;
        if present {
            ensure!(
                fs::symlink_metadata(&destination)?.file_type().is_file(),
                "Expected a local file at {relative}"
            );
            ensure!(
                read_bounded(&destination, limit)? == data,
                "A different file already exists at {relative}"
            );
        }
        if let Some(existing) = manifest
            .assets
            .iter()
            .find(|a| a.source == Path::new(&relative))
        {
            ensure!(
                present && existing.kind == kind,
                "Resolve the existing asset reference to {relative} before registering this file"
            );
            return Ok(existing.id.clone());
        }
        ensure!(
            manifest.assets.len() < rnkit_game::assets::bundle::MAX_ASSETS,
            "The project's asset list is full"
        );
        let used = |id: &str| manifest.assets.iter().any(|a| a.id.as_str() == id);
        let candidate = if used(&base) {
            format!("{base}-{short}")
        } else {
            base
        };
        ensure!(
            !used(&candidate),
            "Asset ID conflict ({candidate}). Choose a different filename."
        );
        let id = AssetId::new(candidate)?;
        value["assets"]
            .as_array_mut()
            .context("Expected assets list")?
            .push({
                let mut item = json!({"id":id.as_str(),"source":relative,"kind":kind});
                if let Some(settings) = settings {
                    item["texture"] = serde_json::to_value(settings)?;
                }
                item
            });
        let mut bytes = serde_json::to_vec_pretty(&value)?;
        bytes.push(b'\n');
        ensure!(bytes.len() <= MAX_MANIFEST, "Asset list exceeds 8 MiB");
        if !present {
            let mut copy = File::create_new(&destination)?;
            if let Err(err) = copy.write_all(data).and_then(|()| copy.sync_all()) {
                drop(copy);
                let _ = fs::remove_file(&destination);
                return Err(err.into());
            }
        }
        let saved = checked_replace_if(&list, &bytes, MAX_MANIFEST, raw.as_deref(), |b| {
            parse(b)
                .map(|_| ())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        });
        if let Err(err) = saved {
            // A directory flush can fail after a successful rename. Remove
            // only our new bytes and only if the old manifest is still current.
            if !present
                && read_optional(&list).is_ok_and(|v| v == raw)
                && read_bounded(&destination, limit).is_ok_and(|v| v == data)
            {
                let _ = fs::remove_file(&destination);
            }
            return Err(err.into());
        }
        Ok(id)
    }
}
