//! Images of the surfaces in a 3D scene. They come with the 3D models, from
//! the project folder or the package, and repeat across large objects.
use super::{ModelProject, worker::Worker};
use crate::{
    SceneRunner, Session,
    assets::{AssetData, AssetId as Key, BlockSupport, Payload, Platform, blocks::decode_levels},
    host::{LoadingTicket, RendererStartup, Stage, observe_renderer},
    scene::SceneSource,
};
use bevy::{
    ecs::world::WorldId,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::renderer::RenderDevice,
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

/// Decoded images of one scene, including all smaller versions.
pub(super) const TOTAL_BYTES: usize = 1 << 30;
/// Sent to the graphics card per picture, so that a new level does not halt.
const FRAME_BYTES: usize = 24 << 20;

/// An image, whether it holds colors and whether it keeps hard pixels. The
/// same file can be used in several ways.
type Use = (Key, bool, bool);
type ReadAsset = dyn Fn(&Key) -> io::Result<AssetData> + Send + Sync;

#[derive(Clone)]
pub(super) enum Source {
    Project,
    Packed(Arc<ReadAsset>),
}

fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}

#[derive(Resource, Default)]
pub(crate) struct SurfaceImages {
    files: BTreeMap<Use, (Handle<Image>, usize)>,
    pub revision: u64,
}
impl SurfaceImages {
    pub fn get(&self, id: &Key, color: bool, hard: bool) -> Option<Handle<Image>> {
        // Look up without a clone of the ID for the common small libraries.
        self.files
            .iter()
            .find(|((key, c, h), _)| key == id && (*c, *h) == (color, hard))
            .map(|(_, (handle, _))| handle.clone())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Request {
    root: PathBuf,
    manifest: PathBuf,
    revision: u64,
    images: BTreeSet<Use>,
}
impl Request {
    fn new(p: &ModelProject<'_>) -> Self {
        Self {
            root: p.root.to_owned(),
            manifest: p.manifest.to_owned(),
            revision: p.revision,
            images: p.player.surface_images(),
        }
    }
    fn same_files(&self, other: &Self) -> bool {
        self.root == other.root
            && self.manifest == other.manifest
            && self.revision == other.revision
    }
    /// Decode on several threads. One image of a material easily takes a
    /// tenth of a second, and a scene has dozens.
    fn read(
        &self,
        source: &Source,
        needed: Vec<Use>,
        kept: usize,
        support: BlockSupport,
        cancel: &AtomicBool,
    ) -> io::Result<VecDeque<(Use, AssetData)>> {
        let paths = match source {
            Source::Project => crate::assets::texture_paths(
                &self.root,
                &self.manifest,
                needed
                    .iter()
                    .map(|(id, ..)| id.clone())
                    .collect::<BTreeSet<_>>(),
            )?,
            Source::Packed(_) => BTreeMap::new(),
        };
        let load = |(id, color, _): &Use| -> io::Result<AssetData> {
            let mut data = match source {
                Source::Packed(read) => read(id)?,
                Source::Project => {
                    let (path, settings) = paths
                        .get(id)
                        .cloned()
                        .ok_or_else(|| invalid("Add the image to the project first."))?;
                    let settings = settings.for_surface(*color);
                    let raw = crate::save::read_bounded(&path, 256 << 20)?;
                    let (payload, bytes) =
                        crate::assets::texture::convert(&raw, Platform::Portable, settings)?;
                    AssetData {
                        id: id.clone(),
                        payload,
                        bytes,
                    }
                }
            };
            if let Payload::Blocks {
                width,
                height,
                mips,
                format,
                ..
            } = data.payload
                && !support.reads(format)
            {
                data.bytes = decode_levels(format, &data.bytes, (width, height), mips)
                    .ok_or_else(|| invalid("The compressed image is incomplete."))?;
                data.payload = Payload::Rgba8 {
                    width,
                    height,
                    mips,
                    srgb: *color,
                    nearest: false,
                };
            }
            match &mut data.payload {
                Payload::Rgba8 { srgb, .. } | Payload::Blocks { srgb, .. } => *srgb = *color,
                _ => return Err(invalid("A surface needs an image.")),
            }
            Ok(data)
        };
        let next = AtomicUsize::new(0);
        let total = AtomicUsize::new(kept);
        let results = Mutex::new((0..needed.len()).map(|_| None).collect::<Vec<_>>());
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get().div_ceil(2))
            .min(needed.len())
            .min(6);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    while !cancel.load(Ordering::Acquire)
                        && let i = next.fetch_add(1, Ordering::Relaxed)
                        && let Some(image) = needed.get(i)
                    {
                        let mut result = load(image);
                        if let Ok(data) = &result
                            && total.fetch_add(data.bytes.len(), Ordering::Relaxed)
                                + data.bytes.len()
                                > TOTAL_BYTES
                        {
                            result = Err(invalid(
                                "The surfaces of one scene need more than 1 GB. Set a smaller max_edge for large images.",
                            ));
                        }
                        let failed = result.is_err();
                        results.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(result);
                        if failed {
                            next.store(needed.len(), Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        if cancel.load(Ordering::Acquire) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let results = results.into_inner().unwrap_or_else(|e| e.into_inner());
        let mut ready = VecDeque::new();
        let mut failure = None;
        for (image, result) in needed.into_iter().zip(results) {
            match result {
                Some(Ok(data)) => ready.push_back((image, data)),
                Some(Err(e)) if failure.is_none() => {
                    let place = paths
                        .get(&image.0)
                        .map(|(path, _)| format!(" at {}", path.display()))
                        .unwrap_or_default();
                    failure = Some(invalid(format!("{}{place} ({e})", image.0)));
                }
                _ => {}
            }
        }
        match failure {
            Some(e) => Err(e),
            None => Ok(ready),
        }
    }
}

fn image(data: AssetData, hard: bool) -> io::Result<Image> {
    let mut image = data.into_image()?;
    let linear = ImageSamplerDescriptor::linear();
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..if hard {
            // Still smooth in the distance, where pixels would flicker.
            ImageSamplerDescriptor {
                mag_filter: ImageFilterMode::Nearest,
                ..linear
            }
        } else {
            // Floors stay sharp into the distance.
            ImageSamplerDescriptor {
                anisotropy_clamp: 8,
                ..linear
            }
        }
    });
    Ok(image)
}

#[derive(Default)]
struct Loader {
    observed: Option<(WorldId, u64)>,
    requested: Option<Request>,
    published: Option<Request>,
    worker: Option<Worker<VecDeque<(Use, AssetData)>>>,
    restart: bool,
    upload: Option<VecDeque<(Use, AssetData)>>,
    ready: BTreeMap<Use, (Handle<Image>, usize)>,
}
#[derive(PartialEq)]
enum Progress {
    Idle,
    Waiting,
    More,
    Published,
}
impl Loader {
    fn update<W: FnOnce() + Send + 'static>(
        &mut self,
        p: ModelProject<'_>,
        source: &Source,
        images: &mut Assets<Image>,
        library: &mut SurfaceImages,
        support: BlockSupport,
        waker: impl FnOnce() -> W,
    ) -> io::Result<Progress> {
        let stamp = (p.player.world().id(), p.player.surface_revision);
        if self.observed != Some(stamp)
            || self.requested.as_ref().is_none_or(|r| {
                r.revision != p.revision || r.root != p.root || r.manifest != p.manifest
            })
        {
            self.observed = Some(stamp);
            let next = Request::new(&p);
            if self.requested.as_ref() != Some(&next) {
                self.requested = Some(next);
                self.restart = true;
                self.upload = None;
                self.ready.clear();
                if let Some(worker) = &self.worker {
                    worker.cancel();
                }
            }
        }
        if let Some(worker) = &self.worker {
            let Some(result) = worker.take() else {
                return Ok(Progress::Waiting);
            };
            let cancelled = worker.cancelled();
            self.worker = None;
            if !cancelled {
                self.upload = Some(result?);
            }
        }
        if self.restart {
            self.restart = false;
            let request = self.requested.clone().expect("recorded request");
            if self
                .published
                .as_ref()
                .is_some_and(|old| old.same_files(&request))
            {
                self.ready = library
                    .files
                    .iter()
                    .filter(|(key, _)| request.images.contains(key))
                    .map(|(key, file)| (key.clone(), file.clone()))
                    .collect();
            }
            let needed: Vec<_> = request
                .images
                .iter()
                .filter(|key| !self.ready.contains_key(*key))
                .cloned()
                .collect();
            if needed.is_empty() {
                self.upload = Some(VecDeque::new());
            } else {
                let source = source.clone();
                let kept = self.ready.values().map(|(_, bytes)| bytes).sum();
                self.worker = Some(Worker::start(
                    "rnkit-surfaces",
                    move |cancel| request.read(&source, needed, kept, support, cancel),
                    waker(),
                )?);
                return Ok(Progress::Waiting);
            }
        }
        let Some(mut upload) = self.upload.take() else {
            return Ok(Progress::Idle);
        };
        let mut sent = 0;
        while let Some((_, data)) = upload.front()
            && (sent == 0 || sent + data.bytes.len() <= FRAME_BYTES)
        {
            let (key, data) = upload.pop_front().expect("checked above");
            let bytes = data.bytes.len();
            sent += bytes;
            let hard = key.2;
            self.ready
                .insert(key, (images.add(image(data, hard)?), bytes));
        }
        if !upload.is_empty() {
            self.upload = Some(upload);
            return Ok(Progress::More);
        }
        self.published = self.requested.clone();
        library.files = std::mem::take(&mut self.ready);
        library.revision = library.revision.wrapping_add(1);
        Ok(Progress::Published)
    }
}

pub(super) fn install<S: SceneSource>(
    app: &mut App,
    select: impl for<'a> Fn(&'a S) -> ModelProject<'a> + Send + Sync + 'static,
    source: Source,
    on_error: Option<fn(String) -> S::Command>,
) {
    let session = app.world().resource::<Session<SceneRunner<S>>>();
    let first = select(&session.game.scene).player.has_surfaces();
    let mut ticket: Option<LoadingTicket> = (first && observe_renderer(app))
        .then(|| app.world().resource::<RendererStartup>().begin_loading());
    let mut loader = Loader::default();
    let mut shown = false;
    app.init_resource::<SurfaceImages>();
    app.add_systems(
        Update,
        (move |session: Res<Session<SceneRunner<S>>>,
               images: Option<ResMut<Assets<Image>>>,
               mut library: ResMut<SurfaceImages>,
               device: Option<Res<RenderDevice>>,
               mut exit: MessageWriter<AppExit>| {
            let Some(mut images) = images else { return };
            let handle = || session.game.handle();
            let state = loader.update(
                select(&session.game.scene),
                &source,
                images.bypass_change_detection(),
                library.bypass_change_detection(),
                super::block_support(device.as_deref()),
                || {
                    let h = handle();
                    move || h.request_frame()
                },
            );
            match state {
                Ok(Progress::Idle | Progress::Waiting) => return,
                Ok(Progress::More) => {
                    images.set_changed();
                    handle().request_frame();
                    return;
                }
                Ok(Progress::Published) => {
                    images.set_changed();
                    shown = true;
                    handle().request_frame();
                }
                Err(e) => {
                    let message = format!("Surface images could not be loaded. {e}");
                    error!("{message}");
                    if let Some(command) = on_error {
                        let _ = handle().try_send(command(message));
                    } else if !shown {
                        exit.write(AppExit::error());
                    }
                }
            }
            ticket.take();
        })
        .after(Stage::Simulate)
        .before(Stage::Present),
    );
}
