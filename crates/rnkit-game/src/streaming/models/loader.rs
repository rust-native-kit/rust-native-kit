use super::super::block_support;
use super::*;
use crate::assets::BlockSupport;
use crate::scene_render::surfaces::{broken_tangents, repair_tangents};
use bevy::render::renderer::RenderDevice;

static SERIAL: AtomicU64 = AtomicU64::new(1);

/// Exactly one Bevy import in flight. Paths contain no user-controlled
/// components and all generations share one directory in the memory source.
struct Import {
    id: Key,
    serial: u64,
    path: PathBuf,
    handle: Handle<Gltf>,
    bytes: usize,
    info: ModelInfo,
    lighter: LighterFile,
}

#[derive(SystemParam)]
struct Resources<'w> {
    server: Option<Res<'w, AssetServer>>,
    registry: Option<Res<'w, EmbeddedAssetRegistry>>,
    gltfs: Option<Res<'w, Assets<Gltf>>>,
    shapes: Option<Res<'w, Assets<GltfMesh>>>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    spawner: Option<ResMut<'w, WorldInstanceSpawner>>,
}
impl Resources<'_> {
    fn begin(&self, pending: input::Pending) -> io::Result<Import> {
        let (Some(server), Some(registry), Some(_)) = (&self.server, &self.registry, &self.gltfs)
        else {
            return Err(invalid(
                "Install the 3D asset and glTF plugins before loading models.",
            ));
        };
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let path = PathBuf::from(format!("rnkit_game/model_{serial}.glb"));
        let bytes = pending.raw.len();
        registry.insert_asset(path.clone(), &path, pending.raw);
        let asset = AssetPath::from_path_buf(path.clone()).with_source("embedded");
        let handle = server
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                // A scene controls its own lens and lighting. Imported cameras
                // must never create additional surfaces or steal the game view.
                settings.load_cameras = false;
                settings.load_lights = false;
                settings.include_source = false;
                settings.convert_coordinates = Some(Default::default());
            })
            .load::<Gltf>(asset);
        Ok(Import {
            id: pending.id,
            serial,
            path,
            handle,
            info: pending.info,
            lighter: pending.lighter,
            bytes,
        })
    }
    fn remove(&self, import: &Import) {
        if let Some(registry) = &self.registry {
            registry.remove_asset(&import.path);
        }
    }
    fn poll(&mut self, import: &Import) -> io::Result<Option<Loaded>> {
        let (Some(server), Some(assets)) = (&self.server, &self.gltfs) else {
            return Err(invalid("3D asset resources were removed while loading"));
        };
        let id = &import.id;
        match server.get_load_states(import.handle.id()) {
            Some((LoadState::Failed(e), _, _))
            | Some((_, DependencyLoadState::Failed(e), _))
            | Some((_, _, RecursiveDependencyLoadState::Failed(e))) => {
                return Err(invalid(format!("Could not load {id} ({e})")));
            }
            Some((LoadState::Loaded, _, RecursiveDependencyLoadState::Loaded)) => {}
            _ => return Ok(None),
        }
        let Some(gltf) = assets.get(&import.handle) else {
            return Ok(None);
        };
        if gltf.scenes.len() != import.info.scenes.len()
            || gltf.animations.len() != import.info.clips.len()
        {
            return Err(invalid(format!(
                "{id}: the renderer did not import all scenes or clips. Check glTF animation support."
            )));
        }
        if let (Some(shapes), Some(meshes)) = (&self.shapes, &mut self.meshes) {
            let parts = gltf.meshes.iter().filter_map(|h| shapes.get(h));
            for part in parts.flat_map(|shape| &shape.primitives) {
                if meshes.get(&part.mesh).is_some_and(broken_tangents)
                    && let Some(mut mesh) = meshes.get_mut(&part.mesh)
                {
                    repair_tangents(&mut mesh);
                }
            }
        }
        Ok(Some(Loaded {
            serial: import.serial,
            bytes: import.bytes,
            info: import.info.clone(),
            scenes: gltf.scenes.clone(),
            animations: gltf.animations.clone(),
            lighter: self.assign(gltf, &import.lighter),
        }))
    }
    /// Find the meshes that the renderer made of the parts of the file. One
    /// with other vertices than in the file is left out.
    fn assign(
        &self,
        gltf: &Gltf,
        file: &LighterFile,
    ) -> HashMap<AssetId<Mesh>, Arc<Vec<LighterMesh>>> {
        let mut result = HashMap::default();
        let (Some(shapes), Some(meshes)) = (&self.shapes, &self.meshes) else {
            return result;
        };
        if file.is_empty() {
            return result;
        }
        for shape in gltf.meshes.iter().filter_map(|h| shapes.get(h)) {
            for p in &shape.primitives {
                if let Some(part) = file.get(shape.index, p.index)
                    && let Some(mesh) = meshes.get(&p.mesh)
                    && mesh.count_vertices() == part.vertices as usize
                    && mesh.indices().is_some()
                {
                    result.insert(p.mesh.id(), Arc::new(part.versions.clone()));
                }
            }
        }
        result
    }
}

enum Progress {
    Idle,
    WaitingForWorker,
    WaitingForAssets,
    Published,
}
#[derive(Default)]
struct Loader {
    observed: Option<(WorldId, u64)>,
    requested: Option<Arc<Request>>,
    published: Option<Origin>,
    restart: bool,
    worker: Option<Worker<Upload>>,
    upload: Option<Upload>,
    import: Option<Import>,
}
impl Loader {
    fn update<W: FnOnce() + Send + 'static>(
        &mut self,
        p: ModelProject<'_>,
        source: &Source,
        resources: &mut Resources<'_>,
        library: &mut ModelLibrary,
        support: BlockSupport,
        waker: impl FnOnce() -> W,
    ) -> io::Result<Progress> {
        let current = (p.player.world().id(), p.player.model_revision);
        if self.observed != Some(current)
            || self
                .requested
                .as_ref()
                .is_none_or(|v| !v.origin.matches(&p))
        {
            self.observed = Some(current);
            let new = Request::new(&p);
            if self.requested.as_deref() != Some(&new) {
                self.requested = Some(Arc::new(new));
                self.restart = true;
                self.upload = None;
                if let Some(worker) = &self.worker {
                    worker.cancel();
                }
                library.error = None;
                library.loading = true;
            }
        }
        if let Some(worker) = &self.worker {
            let Some(result) = worker.take() else {
                return Ok(Progress::WaitingForWorker);
            };
            let cancelled = worker.cancelled();
            self.worker = None;
            if !cancelled {
                self.upload = Some(result?);
            }
        }
        if let Some(import) = self.import.take() {
            let result = resources.poll(&import);
            if matches!(result, Ok(None)) {
                self.import = Some(import);
                return Ok(Progress::WaitingForAssets);
            }
            resources.remove(&import);
            // A new request supersedes both successes and failures of this
            // import. Wait for its read to finish before removing its bytes.
            if let Some(upload) = &mut self.upload
                && let Some(file) = result?
            {
                upload.ready.insert(import.id, Arc::new(file));
            }
        }
        if self.restart {
            self.restart = false;
            let request = self
                .requested
                .as_ref()
                .expect("recorded model request")
                .clone();
            let upload = request.reuse(self.published.as_ref(), library)?;
            if request.needed.len() != upload.ready.len() {
                let source = source.clone();
                self.worker = Some(Worker::start(
                    "rnkit-models",
                    move |cancel| request.read(&source, upload, support, cancel),
                    waker(),
                )?);
                return Ok(Progress::WaitingForWorker);
            }
            self.upload = Some(upload);
        }
        let Some(mut upload) = self.upload.take() else {
            return Ok(Progress::Idle);
        };
        if let Some(pending) = upload.todo.pop_front() {
            self.import = Some(resources.begin(pending)?);
            self.upload = Some(upload);
            return Ok(Progress::WaitingForAssets);
        }
        self.published = self.requested.as_ref().map(|r| r.origin.clone());
        // WorldAssetRoot removal unregisters each entity, but Bevy 0.20
        // retains an empty instance set for every distinct WorldAsset ID.
        // Retire only whole, private GLB generations after a successful
        // replacement. Shared models and the last good upload stay live.
        if let Some(spawner) = resources.spawner.as_deref_mut() {
            for (id, old) in &library.files {
                if upload
                    .ready
                    .get(id)
                    .is_some_and(|next| Arc::ptr_eq(old, next))
                {
                    continue;
                }
                for scene in &old.scenes {
                    spawner.despawn(scene.id());
                }
            }
        }
        library.files = upload.ready;
        library.usage = upload.usage;
        library.revision = library.revision.wrapping_add(1);
        library.loading = false;
        Ok(Progress::Published)
    }
}

pub(super) fn install<S: SceneSource>(
    app: &mut App,
    select: impl for<'a> Fn(&'a S) -> ModelProject<'a> + Send + Sync + 'static,
    source: Source,
    on_error: Option<fn(String) -> S::Command>,
) -> io::Result<()> {
    if app.world().contains_resource::<ModelLibrary>() {
        return Err(invalid(
            "A model library is already installed for this world.",
        ));
    }
    let session = app
        .world()
        .get_resource::<Session<SceneRunner<S>>>()
        .ok_or_else(|| invalid("Install the model library on a mounted scene."))?;
    let first = !select(&session.game.scene)
        .player
        .model_selections()
        .is_empty();
    let mut ticket: Option<LoadingTicket> = (first && observe_renderer(app))
        .then(|| app.world().resource::<RendererStartup>().begin_loading());
    let mut loader = Loader::default();
    app.insert_resource(ModelLibrary {
        loading: first,
        ..default()
    });
    app.add_systems(
        Update,
        (move |session: Res<Session<SceneRunner<S>>>,
               mut resources: Resources,
               mut library: ResMut<ModelLibrary>,
               device: Option<Res<RenderDevice>>,
               mut exit: MessageWriter<AppExit>| {
            let p = select(&session.game.scene);
            let handle = || session.game.handle();
            let state = loader.update(
                p,
                &source,
                &mut resources,
                library.bypass_change_detection(),
                block_support(device.as_deref()),
                || {
                    let h = handle();
                    move || h.request_frame()
                },
            );
            match state {
                Ok(Progress::Idle | Progress::WaitingForWorker) => return,
                Ok(Progress::WaitingForAssets) => {
                    handle().request_frame();
                    return;
                }
                Ok(Progress::Published) => {
                    library.set_changed();
                    handle().request_frame();
                }
                Err(e) => {
                    loader.upload = None;
                    let message = format!("Model loading failed. {e}");
                    library.loading = false;
                    library.error = Some(message.clone());
                    error!("{message}");
                    if let Some(cmd) = on_error {
                        let _ = handle().try_send(cmd(message));
                    } else if library.files.is_empty() {
                        exit.write(AppExit::error());
                    }
                }
            }
            ticket.take();
        })
        .after(Stage::Simulate)
        .before(Stage::Present),
    );
    Ok(())
}
