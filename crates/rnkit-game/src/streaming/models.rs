//! GLB sources and packed assets use the same preflight and Bevy loader.
//! Bytes never pass through a temporary file or a host-relative URI.
use super::{RendererStartup, observe_renderer, surfaces, worker::Worker};
use crate::{
    SceneRunner, Session,
    assets::{
        AssetData, AssetId as Key, Bundle, LighterFile, LighterMesh, MAX_GLB_BYTES, ModelInfo,
        ModelUsage, Payload, take_lighter,
    },
    host::{LoadingTicket, Stage},
    scene::{ModelSelection, ScenePlayer, SceneSource},
};
use bevy::{
    asset::{
        AssetPath, DependencyLoadState, LoadState, RecursiveDependencyLoadState,
        io::embedded::EmbeddedAssetRegistry,
    },
    ecs::{system::SystemParam, world::WorldId},
    gltf::{GltfLoaderSettings, GltfMesh},
    platform::collections::HashMap,
    prelude::*,
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{self, Read, Seek},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

type ReadAsset = dyn Fn(&Key) -> io::Result<AssetData> + Send + Sync;

mod input;
mod loader;
use input::{Origin, Request, Source, Upload};

fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

/// Files and selection for a development build. Bump revision only after
/// replacing a file or reimporting the manifest, never on a transform edit.
pub struct ModelProject<'a> {
    pub player: &'a ScenePlayer,
    pub root: &'a Path,
    pub manifest: &'a Path,
    pub revision: u64,
}
impl<'a> ModelProject<'a> {
    pub fn new(
        player: &'a ScenePlayer,
        root: &'a (impl AsRef<Path> + ?Sized),
        manifest: &'a (impl AsRef<Path> + ?Sized),
    ) -> Self {
        Self {
            player,
            root: root.as_ref(),
            manifest: manifest.as_ref(),
            revision: 0,
        }
    }
    pub fn revision(mut self, revision: u64) -> Self {
        self.revision = revision;
        self
    }
}

/// One asset set per render world. While a replacement loads or if it
/// fails, users of the previous set can keep rendering.
#[derive(Resource, Default)]
pub struct ModelLibrary {
    files: BTreeMap<Key, Arc<Loaded>>,
    usage: ModelUsage,
    revision: u64,
    loading: bool,
    error: Option<String>,
}
pub(crate) struct Loaded {
    pub serial: u64,
    pub scenes: Vec<Handle<WorldAsset>>,
    pub animations: Vec<Handle<AnimationClip>>,
    pub info: ModelInfo,
    /// Versions from the build by the mesh of the renderer.
    lighter: HashMap<AssetId<Mesh>, Arc<Vec<LighterMesh>>>,
    bytes: usize,
}
impl ModelLibrary {
    pub fn info(&self, id: &Key) -> Option<&ModelInfo> {
        Some(&self.files.get(id)?.info)
    }
    pub fn usage(&self) -> ModelUsage {
        self.usage
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn is_loading(&self) -> bool {
        self.loading
    }
    pub fn last_error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    /// Lighter versions of a mesh that the build made, if it did.
    pub(crate) fn lighter(&self, mesh: AssetId<Mesh>) -> Option<Arc<Vec<LighterMesh>>> {
        self.files
            .values()
            .find_map(|f| f.lighter.get(&mesh).cloned())
    }
    pub(crate) fn get(&self, id: &Key) -> Option<&Loaded> {
        self.files.get(id).map(AsRef::as_ref)
    }
}

/// Install the development model loader once in GameScene::install.
/// Pass a command constructor to show errors inside a live editor.
pub fn project_models<S: SceneSource>(
    app: &mut App,
    select: fn(&S) -> ModelProject<'_>,
    on_error: Option<fn(String) -> S::Command>,
) -> io::Result<()> {
    loader::install(app, select, Source::Project, on_error)?;
    surfaces::install(app, select, surfaces::Source::Project, on_error);
    Ok(())
}

/// Use packaged scene models without resolving a single source path.
/// A missing or mis-typed initial asset fails synchronously.
pub fn packed_models<S: SceneSource>(
    app: &mut App,
    select: fn(&S) -> &ScenePlayer,
    bundle: Bundle<impl Read + Seek + Send + 'static>,
) -> io::Result<()> {
    let session = app
        .world()
        .get_resource::<Session<SceneRunner<S>>>()
        .ok_or_else(|| invalid("Install packed models on a mounted scene"))?;
    let player = select(&session.game.scene);
    // A later level can have models or images even if the first has none.
    let models = bundle.index().records().any(|r| r.payload == Payload::Glb);
    let images = bundle.index().records().any(|r| r.payload.is_image());
    for (id, ..) in player.surface_images() {
        if !bundle
            .index()
            .get(id.as_str())
            .is_some_and(|r| r.payload.is_image())
        {
            return Err(invalid(format!("Missing packed surface image {id}")));
        }
    }
    if models {
        input::check_packed(&bundle, player)?;
    }
    let bundle = Mutex::new(bundle);
    let read: Arc<ReadAsset> = Arc::new(move |key| {
        let mut bundle = bundle
            .lock()
            .map_err(|_| invalid("Asset package reader stopped unexpectedly"))?;
        let record = bundle
            .index()
            .get(key.as_str())
            .ok_or_else(|| invalid(format!("Missing packed asset {key}")))?;
        if record.payload == Payload::Glb
            && (record.size as usize > MAX_GLB_BYTES || record.stored as usize > MAX_GLB_BYTES)
        {
            return Err(invalid(format!(
                "{key} requires an embedded GLB no larger than 64 MiB"
            )));
        }
        bundle.load(key.as_str())
    });
    if models {
        loader::install::<S>(
            app,
            move |game| ModelProject::new(select(game), "", ""),
            Source::Packed(read.clone()),
            None,
        )?;
    }
    if images {
        surfaces::install::<S>(
            app,
            move |game| ModelProject::new(select(game), "", ""),
            surfaces::Source::Packed(read),
            None,
        );
    }
    Ok(())
}
