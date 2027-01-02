//! Tool and development-build asset resolution. Runtime packages use the
//! bundle index and do not depend on project directories or asset tools.

use super::AssetId;
use rnkit_game_save::{read_bounded, unique_json};
use serde::Deserialize;

use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Manifest {
    version: u32,
    assets: Vec<Item>,
}
#[derive(Deserialize)]
struct Item {
    id: AssetId,
    kind: String,
    source: PathBuf,
    #[serde(default)]
    texture: Option<crate::TextureSettings>,
}
fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

/// Resolve stable audio IDs under the manifest directory. The manifest
/// itself must be inside the project. No filesystem work for silent scenes.
pub fn sound_paths(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    ids: impl IntoIterator<Item = AssetId>,
) -> io::Result<BTreeMap<AssetId, PathBuf>> {
    sources(
        project.as_ref(),
        manifest.as_ref(),
        ids,
        "audio",
        "audio clip",
        |source, _| source,
    )
}

/// Resolve GLB assets against the same project boundary as images and sounds.
pub fn model_paths(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    ids: impl IntoIterator<Item = AssetId>,
) -> io::Result<BTreeMap<AssetId, PathBuf>> {
    sources(
        project.as_ref(),
        manifest.as_ref(),
        ids,
        "glb",
        "GLB model",
        |source, _| source,
    )
}

/// Resolve only required textures and preserve their exact build settings.
pub fn texture_paths(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    ids: impl IntoIterator<Item = AssetId>,
) -> io::Result<BTreeMap<AssetId, (PathBuf, crate::TextureSettings)>> {
    sources(
        project.as_ref(),
        manifest.as_ref(),
        ids,
        "texture",
        "texture",
        |source, settings| (source, settings.unwrap_or_default()),
    )
}

/// The font of a project, if its list has a `font` asset with this ID.
pub fn font_path(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    id: &str,
) -> io::Result<Option<PathBuf>> {
    let project = project.as_ref().canonicalize()?;
    let (_, doc) = open(&project, manifest.as_ref(), "font")?;
    let Some(asset) = doc.assets.into_iter().find(|a| a.id.as_str() == id) else {
        return Ok(None);
    };
    sources(
        &project,
        manifest.as_ref(),
        [asset.id],
        "font",
        "font",
        |source, _| source,
    )
    .map(|files| files.into_values().next())
}

/// Every asset of kind `scene`, by its stable ID.
pub fn scene_paths(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
) -> io::Result<BTreeMap<AssetId, PathBuf>> {
    kind_paths(project, manifest, "scene")
}
/// Every asset of one kind, by its stable ID.
pub fn kind_paths(
    project: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    kind: &str,
) -> io::Result<BTreeMap<AssetId, PathBuf>> {
    let project = project.as_ref().canonicalize()?;
    let (_, doc) = open(&project, manifest.as_ref(), kind)?;
    let ids: Vec<_> = doc
        .assets
        .into_iter()
        .filter(|asset| asset.kind == kind)
        .map(|asset| asset.id)
        .collect();
    sources(&project, manifest.as_ref(), ids, kind, kind, |source, _| {
        source
    })
}

fn open(project: &Path, manifest: &Path, kind: &str) -> io::Result<(PathBuf, Manifest)> {
    let file = project
        .join(manifest)
        .canonicalize()
        .map_err(|e| io::Error::new(e.kind(), format!("Open {kind} asset manifest ({e})")))?;
    if !file.starts_with(project) {
        return Err(invalid("Manifest is outside the project"));
    }
    let data = read_bounded(&file, 8 << 20)?;
    let doc: Manifest = serde_json::from_value(unique_json(&data)?)?;
    if doc.version != 1 {
        return Err(invalid("Unsupported asset manifest version"));
    }
    Ok((file, doc))
}

fn sources<T>(
    project: &Path,
    manifest: &Path,
    ids: impl IntoIterator<Item = AssetId>,
    kind: &str,
    label: &str,
    bind: impl Fn(PathBuf, Option<crate::TextureSettings>) -> T,
) -> io::Result<BTreeMap<AssetId, T>> {
    let ids: BTreeSet<_> = ids.into_iter().collect();
    let mut paths = BTreeMap::new();
    if ids.is_empty() {
        return Ok(paths);
    }
    let project = project.canonicalize()?;
    let (file, doc) = open(&project, manifest, kind)?;
    let root = file
        .parent()
        .ok_or_else(|| invalid("Missing manifest directory"))?;
    for asset in doc.assets {
        if !ids.contains(&asset.id) {
            continue;
        }
        if asset.kind != kind {
            let article = if kind == "audio" { "an" } else { "a" };
            return Err(invalid(format!("{} is not {article} {label}", asset.id)));
        }
        if !asset.source.is_relative() {
            return Err(invalid(format!("{} needs a relative path", asset.id)));
        }
        let source = root
            .join(&asset.source)
            .canonicalize()
            .map_err(|e| io::Error::new(e.kind(), format!("Open {label} {} ({e})", asset.id)))?;
        if !source.starts_with(root) || source == file || !source.is_file() {
            return Err(invalid(format!("Invalid {kind} path for {}", asset.id)));
        }
        if paths
            .insert(asset.id.clone(), bind(source, asset.texture))
            .is_some()
        {
            return Err(invalid(format!("Duplicate {kind} ID {}", asset.id)));
        }
    }
    for id in ids {
        if !paths.contains_key(&id) {
            return Err(invalid(format!(
                "No {label} named {id} in the asset manifest"
            )));
        }
    }
    Ok(paths)
}
