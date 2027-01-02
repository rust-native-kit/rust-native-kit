//! Studio project paths. An ordinary Cargo package works without an editor
//! manifest. Merely opening an untitled view creates no files.
use anyhow::{Context, Result, ensure};
use rnkit_asset_compiler::{Manifest, Options};
use rnkit_game::{
    assets::Platform,
    save::{read_bounded, unique_json},
    scene::*,
};
use std::{
    fs,
    path::{Component, Path, PathBuf},
    sync::Arc,
};

#[cfg(feature = "desktop")]
mod add_audio;

#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    pub file: PathBuf,
    pub assets: PathBuf,
    pub recovery: PathBuf,
    pub mode: Option<super::ViewMode>,
    pub rate: Option<rnkit_game::TickRate>,
    pub(crate) catalog: Arc<ComponentCatalog>,
}

pub(crate) fn under(root: &Path, path: &Path) -> Result<PathBuf> {
    ensure!(
        !path.as_os_str().is_empty()
            && path
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        "Expected a local project path, got {}",
        path.display()
    );
    let file = root.join(path);
    let parent = file
        .ancestors()
        .find(|p| p.exists())
        .context("No project directory")?
        .canonicalize()?;
    ensure!(
        parent.starts_with(root),
        "Project path points outside its directory"
    );
    Ok(file)
}
impl Project {
    fn read_catalog(root: &Path) -> Result<ComponentCatalog> {
        ComponentCatalog::from_project(root)
            .with_context(|| format!("Read {}", root.join(ComponentCatalog::FILE_NAME).display()))
    }
    /// The same immutable definitions are used for all edits and previews.
    pub fn catalog(&self) -> &ComponentCatalog {
        &self.catalog
    }
    pub(crate) fn verify_catalog(&self) -> Result<()> {
        ensure!(
            Self::read_catalog(&self.root)? == *self.catalog,
            "{} changed on disk. Reopen the project before saving.",
            ComponentCatalog::FILE_NAME,
        );
        Ok(())
    }
    /// Use a portable path in the workspace status bar.
    pub fn relative<'a>(&self, path: &'a Path) -> &'a Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }
    pub fn open(location: impl AsRef<Path>) -> Result<Self> {
        let location = std::path::absolute(location)?;
        let explicit = location
            .extension()
            .is_some_and(|e| e == "scene" || e == "prefab")
            && !location.is_dir();
        let container = if location.extension().is_some_and(|e| e == "prefab") {
            "prefabs"
        } else {
            "scenes"
        };
        let root = if explicit || location.is_file() {
            ensure!(
                explicit
                    || location
                        .file_name()
                        .is_some_and(|n| n == "game.json" || n == "Cargo.toml"),
                "Select a project directory, Cargo.toml, game.json, a .scene or a .prefab file"
            );
            let dir = location.parent().context("No parent directory")?;
            if explicit && dir.file_name().is_some_and(|s| s == container) {
                dir.parent().context("No project directory")?
            } else {
                dir
            }
        } else {
            &location
        };
        let root = root
            .canonicalize()
            .with_context(|| format!("Project directory {}", root.display()))?;
        ensure!(root.is_dir(), "Expected a project directory");
        let scene = if explicit {
            let name = location.file_name().context("Missing scene filename")?;
            if location
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|s| s == container)
            {
                PathBuf::from(container).join(name)
            } else {
                PathBuf::from(name)
            }
        } else {
            PathBuf::from("scenes/main.scene")
        };
        let file = under(&root, &scene)?;
        let config = under(&root, Path::new("game.json"))?;
        let (mut mode, mut rate) = (None, None);
        let manifest = if config.exists() {
            let value = unique_json(&read_bounded(&config, 256 << 10)?)?;
            if let Some(d) = value.get("dimension") {
                mode = Some(match d.as_str() {
                    Some("2d") => super::ViewMode::Planar,
                    Some("3d") => super::ViewMode::Spatial,
                    _ => anyhow::bail!("Expected dimension 2d or 3d in game.json"),
                });
            }
            if let Some(hz) = value.get("simulation_hz") {
                rate = Some(match hz.as_u64() {
                    Some(60) => rnkit_game::TickRate::HZ_60,
                    Some(120) => rnkit_game::TickRate::HZ_120,
                    _ => anyhow::bail!("Expected simulation_hz of 60 or 120 in game.json"),
                });
            }
            value
                .get("assets")
                .and_then(|v| v.as_str())
                .unwrap_or("assets.json")
                .to_string()
        } else {
            String::from("assets.json")
        };
        let assets = under(&root, Path::new(&manifest))?;
        let recovery = under(
            &root,
            &scene.with_extension(if container == "prefabs" {
                "prefab.recovery"
            } else {
                "scene.recovery"
            }),
        )?;
        Ok(Self {
            catalog: Arc::new(Self::read_catalog(&root)?),
            root,
            file,
            assets,
            recovery,
            mode,
            rate,
        })
    }

    pub fn history(&self) -> Result<SceneHistory> {
        if self.file.try_exists()? {
            let history = SceneHistory::open(&self.file)
                .with_context(|| format!("Open {}", self.file.display()))?;
            self.validate_document(history.scene())?;
            return Ok(history);
        }
        let name = self
            .file
            .file_stem()
            .context("Missing scene name")?
            .to_string_lossy();
        Ok(SceneHistory::new(SceneDocument::new(name)?)?)
    }

    pub fn manifest(&self) -> Result<Option<Manifest>> {
        if !self.assets.try_exists()? {
            return Ok(None);
        }
        let raw = read_bounded(&self.assets, 8 << 20)?;
        let manifest: Manifest = serde_json::from_value(unique_json(&raw)?)?;
        ensure!(manifest.version == 1, "Unsupported asset manifest version");
        Ok(Some(manifest))
    }
    /// Resolve only referenced sound assets, relative to the manifest directory.
    /// A silent project never reads a manifest here or opens an audio device.
    pub fn sound_paths(
        &self,
        ids: impl IntoIterator<Item = AssetId>,
    ) -> Result<std::collections::BTreeMap<AssetId, PathBuf>> {
        Ok(rnkit_game::assets::sound_paths(
            &self.root,
            &self.assets,
            ids,
        )?)
    }
    /// Check the short audio that a Studio Play session would prepare. Runs
    /// in CI without linking the device graph, GPU or interactive window.
    pub fn check_audio(&self, scene: &SceneDocument) -> Result<rnkit_asset_compiler::SceneClips> {
        let files = self.sound_paths(scene.sound_clips()?)?;
        Ok(rnkit_asset_compiler::check_scene_clips(&files)?)
    }
    /// Decode each referenced image once, checking the same grid and transfer
    /// limits as the development player. Never opens a graphics device.
    pub fn check_sprites(
        &self,
        scene: &SceneDocument,
    ) -> Result<rnkit_asset_compiler::SceneSprites> {
        Ok(rnkit_asset_compiler::check_scene_sprites(
            &self.root,
            &self.assets,
            scene,
            true,
        )?)
    }
    /// Validate every referenced GLB scene and clip before a headless preview.
    pub fn check_models(&self, scene: &SceneDocument) -> Result<rnkit_game::assets::ModelUsage> {
        rnkit_asset_compiler::check_scene_surfaces(&self.root, &self.assets, scene)?;
        Ok(rnkit_asset_compiler::check_scene_models(
            &self.root,
            &self.assets,
            scene,
            true,
        )?)
    }

    pub fn compile_assets(&self, platform: Platform) -> Result<String> {
        ensure!(self.assets.is_file(), "Missing {}", self.assets.display());
        let folder = under(&self.root, Path::new("target/rnkit-studio"))?;
        let options = Options::new(platform, folder.join(format!("{platform:?}.rnp")));
        self.verify_catalog()?;
        let (report, _) =
            rnkit_asset_compiler::build_project(&self.root, &self.assets, &options, None)?;
        Ok(format!(
            "{} assets  /  {} rebuilt  /  {} cached  /  {} KiB",
            report.records,
            report.converted.len(),
            report.reused.len(),
            report.packaged.div_ceil(1024)
        ))
    }

    pub fn prefab_path(&self, id: NodeId) -> Result<PathBuf> {
        let name = self
            .file
            .file_stem()
            .context("Scene name")?
            .to_string_lossy();
        under(
            &self.root,
            &PathBuf::from("prefabs").join(format!("{name}-{}.prefab", id.0)),
        )
    }
    pub fn prefabs(&self) -> Result<Vec<PathBuf>> {
        let mut result = Vec::new();
        let dir = under(&self.root, Path::new("prefabs"))?;
        if dir.try_exists()? {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                if entry.file_type()?.is_file()
                    && entry.path().extension().is_some_and(|x| x == "prefab")
                {
                    result.push(entry.path());
                }
            }
        }
        result.sort();
        Ok(result)
    }
}
