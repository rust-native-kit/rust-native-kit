use super::*;
use crate::assets::{BlockSupport, prepare_images};

#[derive(Clone)]
pub(super) enum Source {
    Project,
    Packed(Arc<ReadAsset>),
}
/// Models that the first scene needs must be in the package.
pub(super) fn check_packed<R: Read + Seek>(
    bundle: &Bundle<R>,
    player: &ScenePlayer,
) -> io::Result<()> {
    let mut usage = ModelUsage::default();
    for key in player.model_selections().keys() {
        let record = bundle
            .index()
            .get(key.as_str())
            .ok_or_else(|| invalid(format!("Missing packed GLB {key}")))?;
        if record.payload != Payload::Glb {
            return Err(invalid(format!("{key} is not a GLB asset")));
        }
        usage
            .check_source(key, record.size as usize)
            .map_err(invalid)?;
        usage.files += 1;
        usage.source_bytes += record.size as usize;
    }
    Ok(())
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Origin {
    root: PathBuf,
    manifest: PathBuf,
    revision: u64,
}
impl Origin {
    pub fn matches(&self, p: &ModelProject<'_>) -> bool {
        self.root == p.root && self.manifest == p.manifest && self.revision == p.revision
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Request {
    pub origin: Origin,
    pub needed: BTreeMap<Key, BTreeSet<ModelSelection>>,
}

pub(super) struct Pending {
    pub id: Key,
    pub raw: Vec<u8>,
    pub info: ModelInfo,
    pub lighter: LighterFile,
}
#[derive(Default)]
pub(super) struct Upload {
    pub todo: VecDeque<Pending>,
    pub ready: BTreeMap<Key, Arc<Loaded>>,
    pub usage: ModelUsage,
}

impl Request {
    pub fn new(p: &ModelProject<'_>) -> Self {
        Self {
            origin: Origin {
                root: p.root.to_owned(),
                manifest: p.manifest.to_owned(),
                revision: p.revision,
            },
            needed: p.player.model_selections(),
        }
    }
    /// Reuse all live handles for unchanged files. A new clip, simulation
    /// world, selected scene or node does not require reading the GLB again.
    pub fn reuse(&self, origin: Option<&Origin>, library: &ModelLibrary) -> io::Result<Upload> {
        let mut upload = Upload::default();
        if self.needed.len() > ModelUsage::MAX_FILES {
            return Err(invalid("Use at most 64 distinct models per scene."));
        }
        if origin == Some(&self.origin) {
            for (id, selections) in &self.needed {
                if let Some(file) = library.files.get(id) {
                    for sel in selections {
                        sel.check(id, &file.info).map_err(invalid)?;
                    }
                    upload
                        .usage
                        .add(id, file.bytes, &file.info)
                        .map_err(invalid)?;
                    upload.ready.insert(id.clone(), file.clone());
                }
            }
        }
        Ok(upload)
    }
    pub fn read(
        &self,
        source: &Source,
        mut upload: Upload,
        support: BlockSupport,
        cancel: &AtomicBool,
    ) -> io::Result<Upload> {
        let paths = match source {
            Source::Project => crate::assets::model_paths(
                &self.origin.root,
                &self.origin.manifest,
                self.needed
                    .keys()
                    .filter(|id| !upload.ready.contains_key(*id))
                    .cloned(),
            )?,
            Source::Packed(_) => BTreeMap::new(),
        };
        for (id, selections) in &self.needed {
            if cancel.load(Ordering::Acquire) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            if upload.ready.contains_key(id) {
                continue;
            }
            let mut load = || -> io::Result<_> {
                let raw = match source {
                    Source::Packed(read) => {
                        let data = read(id)?;
                        if data.payload != Payload::Glb {
                            return Err(invalid("not a GLB asset"));
                        }
                        data.bytes
                    }
                    Source::Project => crate::save::read_bounded(
                        &paths[id],
                        MAX_GLB_BYTES
                            .min(ModelUsage::MAX_SOURCES.saturating_sub(upload.usage.source_bytes)),
                    )?,
                };
                upload.usage.check_source(id, raw.len()).map_err(invalid)?;
                let (raw, lighter) = take_lighter(raw)?;
                let info = crate::assets::inspect_glb(&raw)?;
                for sel in selections {
                    sel.check(id, &info).map_err(invalid)?;
                }
                upload.usage.add(id, raw.len(), &info).map_err(invalid)?;
                let raw = prepare_images(raw, support)?;
                Ok(Pending {
                    id: id.clone(),
                    raw,
                    info,
                    lighter,
                })
            };
            let pending = load().map_err(|error| {
                if let Some(path) = paths.get(id) {
                    invalid(format!("{id} at {} ({error})", path.display()))
                } else {
                    invalid(format!("{id} in bundle ({error})"))
                }
            })?;
            upload.todo.push_back(pending);
        }
        Ok(upload)
    }
}
