//! Startup and live replacement of the images used by an authored 2D scene.
//! Shipping builds stream directly from a bundle. Development builds use a
//! single background decoder, and publish a complete replacement as a unit.
use super::*;
use crate::{
    GameScene, SceneRunner, Session,
    assets::{AssetData, AssetId, Payload, Platform},
    host::Stage,
    scene::ScenePlayer,
    sprites::SpriteImages,
};
use bevy::ecs::world::WorldId;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

type Grids = BTreeMap<AssetId, [u32; 2]>;

fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}

impl LoadingBudget {
    /// Allow an entire 2048² RGBA mip chain in one transfer. The aggregate
    /// limits include replacements while the last valid images stay visible.
    pub fn sprites() -> Self {
        use crate::assets::texture::{
            SPRITE_FRAME_BYTES, SPRITE_STAGING_BYTES, SPRITE_STAGING_REQUESTS,
        };
        Self {
            staging: StreamBudget {
                requests: SPRITE_STAGING_REQUESTS,
                bytes: SPRITE_STAGING_BYTES,
            },
            frame: StreamBudget {
                requests: 3,
                bytes: SPRITE_FRAME_BYTES,
            },
            ..Default::default()
        }
    }
}

/// The project-relative manifest may also be an absolute path inside root.
/// Increment revision when the source files change without changing the scene.
pub struct SpriteProject<'a> {
    pub player: &'a ScenePlayer,
    pub root: &'a Path,
    pub manifest: &'a Path,
    pub revision: u64,
}
impl<'a> SpriteProject<'a> {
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

fn check_image(
    id: &AssetId,
    payload: &Payload,
    [cols, rows]: [u32; 2],
    size: usize,
    budget: LoadingBudget,
) -> io::Result<()> {
    let Payload::Rgba8 { width, height, .. } = *payload else {
        return Err(invalid(format!("Sprite {id} needs a texture asset")));
    };
    if width < cols || height < rows {
        return Err(invalid(format!(
            "Sprite {id} needs a {cols}×{rows} grid but the image is {width}×{height} pixels. Reduce the grid or increase the texture size."
        )));
    }
    if size > budget.frame.bytes {
        return Err(invalid(format!(
            "Sprite {id} needs {size} bytes. Lower max_edge or raise the {} byte frame budget.",
            budget.frame.bytes
        )));
    }
    Ok(())
}

/// Install once inside GameScene::install. The bundle and its worker live in
/// the receiving Bevy world. No source paths or decoded CPU copies are kept.
pub fn packed_sprites<S: GameScene>(
    app: &mut App,
    select: fn(&S) -> &ScenePlayer,
    bundle: Bundle<impl Read + Seek + Send + 'static>,
    budget: LoadingBudget,
) -> io::Result<()> {
    let session = app
        .world()
        .get_resource::<Session<SceneRunner<S>>>()
        .ok_or_else(|| invalid("Install packed sprites on a mounted scene"))?;
    let player = select(&session.game.scene);
    let ids = player.sprite_grids();
    let stamp = (player.world().id(), player.sprite_revision);
    // A later level can have sprites even if the first one has none.
    if !bundle
        .index()
        .records()
        .any(|r| matches!(r.payload, Payload::Rgba8 { .. }))
    {
        return ids.keys().next().map_or(Ok(()), |id| {
            Err(invalid(format!("Missing sprite texture {id}")))
        });
    }
    check_grids(bundle.index(), &ids, budget)?;
    let required = ids.keys().map(AssetId::as_str).collect::<Vec<_>>();
    images(app, bundle, &required, budget)?;
    let mut shown = Some(stamp);
    let mut held: BTreeSet<_> = ids.into_keys().collect();
    app.add_systems(
        Update,
        (move |session: Res<Session<SceneRunner<S>>>,
               images: Res<Assets<Image>>,
               mut bank: ResMut<ImageBank>| {
            let player = select(&session.game.scene);
            let stamp = (player.world().id(), player.sprite_revision);
            if shown == Some(stamp) {
                return;
            }
            shown = Some(stamp);
            let ids = player.sprite_grids();
            if let Err(e) = check_grids(bank.index(), &ids, budget) {
                error!("Sprite loading failed. {e}");
                return;
            }
            // Free the previous level first. Both together may not fit.
            held.retain(|id| ids.contains_key(id) || !bank.release(id.as_str()));
            for id in ids.keys() {
                match bank.request(&images, id.as_str()) {
                    Ok(_) => {
                        held.insert(id.clone());
                    }
                    Err(e) => error!("Sprite {id} could not be loaded ({e})"),
                }
            }
            session.game.handle().request_frame();
        })
        .after(Stage::Simulate)
        .before(Stage::Present),
    );
    Ok(())
}

fn check_grids(
    index: &crate::assets::bundle::Index,
    ids: &Grids,
    budget: LoadingBudget,
) -> io::Result<()> {
    for (id, grid) in ids {
        let r = index
            .get(id.as_str())
            .ok_or_else(|| invalid(format!("Missing sprite texture {id}")))?;
        check_image(id, &r.payload, *grid, r.size as usize, budget)?;
    }
    Ok(())
}

/// Development loader for the editor or a linked project. On failure the
/// editor can route a message to its console. Standalone apps exit with an
/// error if the initial set cannot load. Replacements are always atomic.
pub fn project_sprites<S: GameScene>(
    app: &mut App,
    select: fn(&S) -> SpriteProject<'_>,
    budget: LoadingBudget,
    on_error: Option<fn(String) -> S::Command>,
) {
    let session = app.world().resource::<Session<SceneRunner<S>>>();
    let player = select(&session.game.scene).player;
    let initial = player.has_sprites() || player.tilemaps().any(|(_, map)| map.sheet().is_some());
    let mut pending = (initial && observe_renderer(app))
        .then(|| app.world().resource::<RendererStartup>().begin_loading());
    app.init_resource::<SpriteImages>();
    let mut loader = Loader::new(budget);
    let mut first = initial;
    app.add_systems(
        Update,
        (move |session: Res<Session<SceneRunner<S>>>,
               mut images: ResMut<Assets<Image>>,
               mut sprites: ResMut<SpriteImages>,
               mut exit: MessageWriter<AppExit>| {
            let scene = select(&session.game.scene);
            let handle = || session.game.handle();
            let result = loader.update(scene, &mut images, &mut sprites, || {
                let notify = handle();
                move || notify.request_frame()
            });
            match result {
                Ok(Progress::Sleeping) => return,
                Ok(Progress::More) => {
                    handle().request_frame();
                    return;
                }
                Ok(Progress::Ready) => {}
                Err(error) => {
                    let msg = format!("Sprite loading failed. {error}");
                    error!("{msg}");
                    if let Some(command) = on_error {
                        let _ = handle().try_send(command(msg));
                    } else if first {
                        exit.write(AppExit::error());
                    }
                }
            }
            if first {
                pending.take();
                first = false;
            }
        })
        .after(Stage::Simulate)
        .before(Stage::Present),
    );
}

#[derive(PartialEq, Eq)]
struct Request {
    root: PathBuf,
    manifest: PathBuf,
    revision: u64,
    grids: Grids,
}

#[derive(Default)]
struct Upload {
    pending: VecDeque<AssetData>,
    installed: BTreeMap<AssetId, Handle<Image>>,
    metadata: BTreeMap<AssetId, Payload>,
    bytes: usize,
}
impl Request {
    fn same_files(&self, other: &Request) -> bool {
        self.root == other.root
            && self.manifest == other.manifest
            && self.revision == other.revision
    }

    fn decode(
        &self,
        budget: LoadingBudget,
        retained: usize,
        cancel: &AtomicBool,
        mut upload: Upload,
    ) -> io::Result<Upload> {
        if self.grids.len() > budget.staging.requests || budget.frame.requests == 0 {
            return Err(invalid(format!(
                "{} sprite textures need a larger request budget",
                self.grids.len()
            )));
        }
        let files = crate::assets::texture_paths(
            &self.root,
            &self.manifest,
            self.grids
                .keys()
                .filter(|id| !upload.installed.contains_key(*id))
                .cloned(),
        )?;
        for (id, (path, settings)) in files {
            if cancel.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let load = || -> io::Result<_> {
                let bytes = crate::save::read_bounded(
                    &path,
                    budget.staging.bytes.saturating_sub(upload.bytes),
                )?;
                let (payload, bytes) =
                    crate::assets::texture::convert(&bytes, Platform::Portable, settings)?;
                check_image(&id, &payload, self.grids[&id], bytes.len(), budget)?;
                Ok((payload, bytes))
            };
            let (payload, bytes) =
                load().map_err(|e| invalid(format!("{} at {} ({e})", id, path.display())))?;
            upload.bytes = upload.bytes.saturating_add(bytes.len());
            if upload.bytes > budget.staging.bytes
                || upload.bytes.saturating_add(retained) > budget.textures
            {
                return Err(invalid(format!(
                    "Sprite {id} exceeds the texture budget. Lower max_edge or load fewer images at once."
                )));
            }
            upload.metadata.insert(id.clone(), payload.clone());
            upload.pending.push_back(AssetData { id, payload, bytes });
        }
        Ok(upload)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Progress {
    Sleeping,
    More,
    Ready,
}

struct Loader {
    budget: LoadingBudget,
    observed: Option<(WorldId, u64, u64)>,
    requested: Option<Arc<Request>>,
    published: Option<Arc<Request>>,
    metadata: BTreeMap<AssetId, Payload>,
    worker: Option<Worker<Upload>>,
    upload: Option<Upload>,
    retained: usize,
}
impl Loader {
    fn new(budget: LoadingBudget) -> Self {
        Self {
            budget,
            observed: None,
            requested: None,
            published: None,
            metadata: BTreeMap::new(),
            worker: None,
            upload: None,
            retained: 0,
        }
    }
    fn update<W: FnOnce() + Send + 'static>(
        &mut self,
        source: SpriteProject<'_>,
        images: &mut Assets<Image>,
        output: &mut SpriteImages,
        waker: impl FnOnce() -> W,
    ) -> io::Result<Progress> {
        let stamp = (
            source.player.world().id(),
            source.player.sprite_revision,
            source.revision,
        );
        let mut start = false;
        if self.observed != Some(stamp)
            || self
                .requested
                .as_ref()
                .is_some_and(|r| r.root != source.root || r.manifest != source.manifest)
        {
            self.observed = Some(stamp);
            let request = Request {
                root: source.root.to_owned(),
                manifest: source.manifest.to_owned(),
                revision: source.revision,
                grids: source.player.sprite_grids(),
            };
            if self.requested.as_deref() != Some(&request) {
                if let Some(worker) = &self.worker {
                    worker.cancel();
                }
                self.upload = None;
                start = !request.grids.is_empty();
                self.requested = Some(Arc::new(request));
                if !start {
                    output.0.clear();
                    self.metadata.clear();
                    self.published = None;
                    self.retained = 0;
                }
            }
        }
        if let Some(worker) = &self.worker {
            let Some(result) = worker.take() else {
                return Ok(Progress::Sleeping);
            };
            let cancelled = worker.cancelled();
            self.worker = None;
            if cancelled {
                start = self.requested.as_ref().is_some_and(|r| !r.grids.is_empty());
            } else {
                self.upload = Some(result?);
            }
        }
        if start {
            let request = self
                .requested
                .as_ref()
                .expect("started a recorded sprite request");
            // A new scene, a sheet edit or a placement can reuse the GPU
            // allocation of every unchanged ID in this project revision.
            let mut upload = Upload::default();
            if self
                .published
                .as_ref()
                .is_some_and(|last| last.same_files(request))
            {
                for (id, &grid) in &request.grids {
                    if let (Some(payload), Some(handle)) = (self.metadata.get(id), output.0.get(id))
                        && images.contains(handle)
                    {
                        let bytes = payload
                            .texture_bytes()
                            .ok_or_else(|| invalid(format!("Missing texture size for {id}")))?;
                        check_image(id, payload, grid, bytes, self.budget)?;
                        upload.metadata.insert(id.clone(), payload.clone());
                        upload.installed.insert(id.clone(), handle.clone());
                        upload.bytes += bytes;
                    }
                }
            }
            if upload.installed.len() != request.grids.len() {
                // Shared handles occupy the texture budget only once.
                let request = request.clone();
                let budget = self.budget;
                let retained = self.retained.saturating_sub(upload.bytes);
                self.worker = Some(Worker::start(
                    "rnkit-sprite-images",
                    move |cancel| request.decode(budget, retained, cancel, upload),
                    waker(),
                )?);
                return Ok(Progress::Sleeping);
            }
            self.upload = Some(upload);
        }
        let Some(mut upload) = self.upload.take() else {
            return Ok(Progress::Ready);
        };
        let mut remaining = self.budget.frame.bytes;
        for _ in 0..self.budget.frame.requests {
            let Some(asset) = upload.pending.front() else {
                break;
            };
            if asset.bytes.len() > remaining {
                break;
            }
            remaining -= asset.bytes.len();
            let asset = upload.pending.pop_front().unwrap();
            upload
                .installed
                .insert(asset.id.clone(), images.add(asset.into_image()?));
        }
        if !upload.pending.is_empty() {
            self.upload = Some(upload);
            return Ok(Progress::More);
        }
        self.retained = upload.bytes;
        self.metadata = upload.metadata;
        self.published = self.requested.clone();
        output.0 = upload.installed;
        Ok(Progress::Ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        TickRate,
        scene::{SceneDocument, Sprite2D},
    };
    use std::{fs, sync::mpsc, time::Duration};

    fn player(ids: &[&str]) -> ScenePlayer {
        let mut doc = SceneDocument::new("Image checks").unwrap();
        doc.edit(|e| {
            for name in ids {
                let id = e.insert(*name, None)?;
                e.node(id)?
                    .set(Sprite2D::KEY, Sprite2D::new(name.parse().unwrap()))?;
            }
            Ok(())
        })
        .unwrap();
        ScenePlayer::new(&doc, TickRate::HZ_60).unwrap()
    }

    struct Fixture {
        root: tempfile::TempDir,
        loader: Loader,
        images: Assets<Image>,
        active: SpriteImages,
        tx: mpsc::Sender<()>,
        rx: mpsc::Receiver<()>,
    }
    impl Fixture {
        fn new() -> Self {
            let root = tempfile::tempdir().unwrap();
            fs::write(root.path().join("images.json"),r#"{"version":1,"assets":[
                {"id":"a","kind":"texture","source":"a.png","texture":{"mipmaps":false}},
                {"id":"b","kind":"texture","source":"b.png","texture":{"nearest":true,"mipmaps":false}},
                {"id":"bad","kind":"data","source":"a.png"}
            ]}"#).unwrap();
            for name in ["a.png", "b.png"] {
                image::RgbaImage::new(4, 4)
                    .save(root.path().join(name))
                    .unwrap();
            }
            let (tx, rx) = mpsc::channel();
            let mut budget = LoadingBudget::sprites();
            budget.frame.requests = 1;
            budget.frame.bytes = 64;
            Self {
                root,
                loader: Loader::new(budget),
                images: Assets::default(),
                active: SpriteImages::default(),
                tx,
                rx,
            }
        }
        fn update(&mut self, player: &ScenePlayer, rev: u64) -> io::Result<Progress> {
            let request = SpriteProject::new(player, self.root.path(), "images.json").revision(rev);
            self.loader
                .update(request, &mut self.images, &mut self.active, || {
                    let tx = self.tx.clone();
                    move || {
                        let _ = tx.send(());
                    }
                })
        }
        fn wake(&self) {
            self.rx
                .recv_timeout(Duration::from_secs(10))
                .expect("background worker did not wake the parked client");
        }
        fn load(&mut self, player: &ScenePlayer, rev: u64) -> io::Result<()> {
            for _ in 0..12 {
                match self.update(player, rev)? {
                    Progress::Ready => return Ok(()),
                    Progress::More => (),
                    Progress::Sleeping => self.wake(),
                }
            }
            panic!("request did not settle")
        }
    }
    #[test]
    fn atomic_texture_swap_obeys_frame_budget_and_failed_refresh_keeps_previous_images() {
        let mut f = Fixture::new();
        let scene = player(&["a", "b", "a"]);
        f.load(&scene, 0).unwrap();
        assert_eq!(f.active.0.len(), 2);
        assert_eq!(f.loader.retained, 128);
        let a = f.active.0["a"].id();
        assert_eq!(f.update(&scene, 1).unwrap(), Progress::Sleeping);
        f.wake();
        assert_eq!(f.update(&scene, 1).unwrap(), Progress::More);
        assert_eq!(f.active.0["a"].id(), a);
        assert_eq!(f.update(&scene, 1).unwrap(), Progress::Ready);
        let replacement = f.active.0["a"].id();
        assert_ne!(replacement, a);
        fs::write(f.root.path().join("a.png"), b"bad").unwrap();
        assert!(f.load(&scene, 2).unwrap_err().to_string().contains("a.png"));
        assert_eq!(f.active.0["a"].id(), replacement);
        assert_eq!(f.loader.retained, 128);
        assert_eq!(f.update(&scene, 2).unwrap(), Progress::Ready);
        image::RgbaImage::new(4, 4)
            .save(f.root.path().join("a.png"))
            .unwrap();
        f.load(&scene, 3).unwrap();
        assert_ne!(f.active.0["a"].id(), replacement);
        f.load(&player(&[]), 3).unwrap();
        assert!(f.active.0.is_empty() && f.loader.retained == 0 && f.loader.worker.is_none());
    }
    #[test]
    fn sheet_edits_removals_and_single_additions_share_unchanged_textures() {
        let mut f = Fixture::new();
        f.loader.budget.textures = 128;
        let mut scene = player(&["a"]);
        f.load(&scene, 0).unwrap();
        let a = f.active.0["a"].id();
        let id = scene.nodes()[0].id;
        let mut sheet = scene.sprite(id).unwrap().clone();
        // Do not reopen A while changing the grid or adding another image.
        fs::write(f.root.path().join("a.png"), b"invalidated externally").unwrap();
        sheet.columns = 2;
        scene.set_sprite(id, sheet.clone()).unwrap();
        assert_eq!(f.update(&scene, 0).unwrap(), Progress::Ready);
        assert_eq!(a, f.active.0["a"].id());
        sheet.columns = 5;
        scene.set_sprite(id, sheet.clone()).unwrap();
        assert!(f.update(&scene, 0).unwrap_err().to_string().contains("5×1"));
        assert!(f.loader.worker.is_none());
        assert_eq!(a, f.active.0["a"].id());
        let pair = player(&["a", "b"]);
        f.load(&pair, 0).unwrap();
        assert_eq!(a, f.active.0["a"].id());
        assert_eq!(f.loader.retained, 128);
        sheet.columns = 1;
        scene.set_sprite(id, sheet).unwrap();
        assert_eq!(f.update(&scene, 0).unwrap(), Progress::Ready);
        assert_eq!(f.loader.retained, 64);
        assert_eq!(f.active.0.len(), 1);
        // Explicit reload checks the external change and keeps the last good handle.
        assert!(f.load(&scene, 1).unwrap_err().to_string().contains("a.png"));
        assert_eq!(a, f.active.0["a"].id());
    }

    #[test]
    fn ignore_stale_completion_even_if_decoder_has_already_finished() {
        let mut f = Fixture::new();
        let prior = player(&["a"]);
        let current = player(&["b"]);
        assert_eq!(f.update(&prior, 0).unwrap(), Progress::Sleeping);
        f.wake();
        assert_eq!(f.update(&current, 0).unwrap(), Progress::Sleeping);
        assert!(f.active.0.is_empty());
        f.wake();
        assert_eq!(f.update(&current, 0).unwrap(), Progress::Ready);
        assert!(f.active.0.contains_key("b") && !f.active.0.contains_key("a"));
        let unchanged = f.active.0["b"].id();
        f.load(&player(&["b", "b"]), 0).unwrap();
        assert_eq!(f.active.0["b"].id(), unchanged);
    }
    #[test]
    fn reject_non_textures_empty_grids_oversized_uploads_and_overlapping_replacements() {
        let mut f = Fixture::new();
        assert!(
            f.load(&player(&["bad"]), 0)
                .unwrap_err()
                .to_string()
                .contains("texture")
        );
        let mut scene = player(&["b"]);
        let id = scene.nodes()[0].id;
        let mut image = scene.sprite(id).unwrap().clone();
        image.columns = 5;
        scene.set_sprite(id, image.clone()).unwrap();
        assert!(f.load(&scene, 0).unwrap_err().to_string().contains("5×1"));
        image.columns = 2;
        scene.set_sprite(id, image).unwrap();
        f.loader.budget.frame.bytes = 63;
        assert!(
            f.load(&scene, 1)
                .unwrap_err()
                .to_string()
                .contains("64 bytes")
        );
        f.loader.budget.frame.bytes = 64;
        f.loader.budget.textures = 100;
        f.load(&scene, 2).unwrap();
        let old = f.active.0["b"].id();
        assert!(
            f.load(&scene, 3)
                .unwrap_err()
                .to_string()
                .contains("texture budget")
        );
        assert_eq!(f.active.0["b"].id(), old);
    }
}
