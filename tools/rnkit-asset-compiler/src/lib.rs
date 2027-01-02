//! Deterministic, incremental target builds. Authoring paths never become
//! runtime handles. Workers only read sources and write immutable cache files.
use rnkit_game_assets::{
    AssetId, Bundle, Platform,
    bundle::{self, Catalog, Compression, PAYLOAD_LIMIT, Payload, Record},
};
use rnkit_game_save::{FileGuard, atomic_write, atomic_write_with, read_bounded, unique_json};
use rnkit_game_scene::{ComponentCatalog, Prefab, SceneDocument, ScenePhysicsSummary, SurfaceUse};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
    thread,
};
mod convert;
mod models;
pub use models::check_scene_models;
#[cfg(test)]
mod tests;
pub use rnkit_game_assets::TextureSettings;
mod texture;
pub use texture::{SceneSprites, check_scene_sprites, check_scene_surfaces};

const CONVERTER: &str = "rnkit-asset-compiler/5";
const MANIFEST_LIMIT: usize = 4 * 1024 * 1024;
fn invalid(msg: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.into())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: u32,
    pub assets: Vec<Asset>,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Texture,
    Scene,
    Prefab,
    Tiles,
    Glb,
    Wgsl,
    Audio,
    Font,
    /// Dialogue, items and quests.
    Story,
    /// The sentences of one language, such as `texts.en`.
    Texts,
    Data,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub id: AssetId,
    pub source: PathBuf,
    pub kind: Kind,
    #[serde(default)]
    pub dependencies: Vec<AssetId>,
    #[serde(default)]
    pub texture: Option<TextureSettings>,
    #[serde(default = "yes")]
    pub compress: bool,
}
fn yes() -> bool {
    true
}
#[derive(Debug, Clone)]
pub struct Options {
    pub platform: Platform,
    pub output: PathBuf,
    pub cache: PathBuf,
    pub jobs: usize,
}
impl Options {
    pub fn new(platform: Platform, output: impl Into<PathBuf>) -> Self {
        let output = output.into();
        let cache = output
            .parent()
            .unwrap_or(Path::new("."))
            .join(".rnkit-cache");
        Self {
            platform,
            output,
            cache,
            jobs: 2,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub platform: Platform,
    pub records: usize,
    /// Authored HUD nodes in scenes and prefabs, including cache hits.
    pub widgets: usize,
    /// Scenes with an exit that draws something before the next level.
    pub curtains: usize,
    /// Number of authored rigid bodies, planar then spatial. Includes all
    /// packaged scenes and prefabs, even when their encoded bytes are reused.
    pub bodies: [usize; 2],
    /// Authored controllers in all scenes and prefabs, planar then spatial.
    pub characters: [usize; 2],
    /// Only the entry scene is expected to have a floor for local players.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_physics: Option<ScenePhysicsSummary>,
    /// Authored model instances, including prefabs that share the same GLB.
    pub models: usize,
    pub converted: Vec<AssetId>,
    pub reused: Vec<AssetId>,
    pub packaged: u64,
    pub decoded: u64,
    pub unchanged: bool,
}
struct Task {
    exits: BTreeSet<AssetId>,
    widgets: usize,
    curtain: bool,
    physics: ScenePhysicsSummary,
    models: models::Uses,
    sprite_grid: Option<[u32; 2]>,
    /// An image of 3D surfaces only, and whether it holds only bumps.
    surface: Option<bool>,
    entry_sprite: bool,
    spec: Asset,
    file: PathBuf,
    source_hash: blake3::Hash,
    key: String,
}
fn digest(
    platform: Platform,
    spec: &Asset,
    surface: Option<bool>,
    source: blake3::Hash,
    known: &BTreeMap<AssetId, String>,
) -> io::Result<String> {
    let mut hash = blake3::Hasher::new();
    hash.update(CONVERTER.as_bytes());
    // Exclude the author's path and worker count. Moving a source with the
    // same logical ID is not a change in packaged content.
    let options = (
        &spec.id,
        platform,
        spec.kind,
        spec.texture,
        surface,
        spec.compress,
    );
    hash.update(&serde_json::to_vec(&options)?);
    hash.update(source.as_bytes());
    for id in &spec.dependencies {
        hash.update(known[id].as_bytes());
    }
    Ok(hash.finalize().to_hex().to_string())
}
/// Decoded short clips for one scene. This excludes separately streamed tracks.
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub struct SceneClips {
    pub count: usize,
    pub pcm_bytes: usize,
}

/// Apply the SDK's default bank limits without opening a device, creating a
/// Bevy application or materializing a bank of decoded samples.
pub fn check_scene_clips(files: &BTreeMap<AssetId, PathBuf>) -> io::Result<SceneClips> {
    let mut budget = rnkit_game_assets::ClipBudget::default();
    let initial = budget.pcm_bytes_left;
    for (id, path) in files {
        budget.check_file(path).map_err(|e| {
            let frames = budget.max_frames_per_clip;
            let input = budget.max_file_bytes;
            let bytes = budget.pcm_bytes_left;
            let slots = budget.clips_left;
            invalid(format!(
                "Scene audio {id} ({e}). Each short clip allows {frames} frames and \
                 {input} file bytes. Remaining bank capacity is {slots} clips and \
                 {bytes} PCM bytes. Use a streamed track for longer files."
            ))
        })?;
    }
    Ok(SceneClips {
        count: files.len(),
        pcm_bytes: initial - budget.pcm_bytes_left,
    })
}

#[derive(Default)]
struct EntryAssets {
    clips: BTreeSet<AssetId>,
    sprites: BTreeSet<AssetId>,
}

fn dependencies(
    spec: &mut Asset,
    data: &[u8],
    components: &ComponentCatalog,
    entry: Option<&mut EntryAssets>,
    sprites: &mut BTreeMap<AssetId, [u32; 2]>,
    surfaces: &mut BTreeMap<AssetId, SurfaceUse>,
) -> io::Result<(
    (usize, bool),
    ScenePhysicsSummary,
    models::Uses,
    BTreeSet<AssetId>,
)> {
    let mut exits = BTreeSet::new();
    let mut models = models::Uses::default();
    let mut widgets = 0;
    let mut curtain = false;
    let mut physics = ScenePhysicsSummary::default();
    let mut unique: BTreeSet<_> = spec.dependencies.iter().cloned().collect();
    if unique.len() != spec.dependencies.len() {
        return Err(invalid("repeated dependency"));
    }
    if spec.kind == Kind::Data
        && spec
            .source
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rntiles"))
    {
        // File-backed windows need seekable, individually checked blocks.
        // Validate on a warm cache too, before replacing the published bundle.
        let mut archive = rnkit_game_scene::TileArchive::read(io::Cursor::new(data))?;
        archive.verify_all()?;
        spec.compress = false;
        if let Some(sheet) = archive.layout().sheet() {
            let id = sheet.image.id.clone();
            let grid = sprites.entry(id.clone()).or_default();
            grid[0] = grid[0].max(u32::from(sheet.columns));
            grid[1] = grid[1].max(u32::from(sheet.rows));
            unique.insert(id);
        }
    }
    if matches!(spec.kind, Kind::Prefab | Kind::Scene) {
        let scene = SceneDocument::parse(data).map_err(|e| invalid(e.to_string()))?;
        exits = scene.level_exits().map_err(|e| invalid(e.to_string()))?;
        models = models::Uses::read(&scene)?;
        physics = scene
            .physics_summary()
            .map_err(|e| invalid(e.to_string()))?;
        curtain = scene.has_level_curtain();
        widgets = scene
            .nodes()
            .filter(|(_, node)| {
                node.components
                    .contains_key(rnkit_game_scene::WidgetData::KEY)
            })
            .count();
        components
            .validate(&scene)
            .map_err(|e| invalid(e.to_string()))?;
        let grids = scene.sprite_grids().map_err(|e| invalid(e.to_string()))?;
        if let Some(entry) = entry
            && spec.kind == Kind::Scene
        {
            entry
                .clips
                .extend(scene.sound_clips().map_err(|e| invalid(e.to_string()))?);
            entry.sprites.extend(grids.keys().cloned());
        }
        for (id, used) in scene.surface_images().map_err(|e| invalid(e.to_string()))? {
            surfaces.entry(id).or_default().merge(used);
        }
        for (id, [cols, rows]) in grids {
            let grid = sprites.entry(id).or_default();
            grid[0] = grid[0].max(cols);
            grid[1] = grid[1].max(rows);
        }
        unique.extend(
            scene
                .hierarchy()
                .map_err(|e| invalid(e.to_string()))?
                .assets,
        );
        if spec.kind == Kind::Prefab {
            Prefab::from_scene(scene).map_err(|e| invalid(e.to_string()))?;
        }
    }
    spec.dependencies = unique.into_iter().collect();
    Ok(((widgets, curtain), physics, models, exits))
}

fn plan(
    path: &Path,
    options: &Options,
    manifest_bytes: &[u8],
    project: &Path,
    components: &ComponentCatalog,
    entry: Option<&str>,
) -> io::Result<(Vec<Task>, SceneClips)> {
    let mut initial = EntryAssets::default();
    let mut sprites = BTreeMap::new();
    let mut surfaces = BTreeMap::new();
    let manifest: Manifest = serde_json::from_value(unique_json(manifest_bytes)?)?;
    if manifest.version != 1 || manifest.assets.len() > bundle::MAX_ASSETS {
        return Err(invalid("unsupported manifest version or too many assets"));
    }
    let path = path.canonicalize()?;
    if !path.starts_with(project) {
        return Err(invalid("manifest outside the project"));
    }
    let file_name = options
        .output
        .file_name()
        .ok_or_else(|| invalid("output requires a file name"))?;
    let dir = options.output.parent().unwrap_or(Path::new("."));
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    // Reserve the catalog even in projects that haven't added one. Avoid
    // creating a directory there or overwriting the definitions with a bundle.
    let catalog = project.join(ComponentCatalog::FILE_NAME);
    for location in [&options.output, &options.cache] {
        for part in location.ancestors() {
            if let Some(name) = part.file_name()
                && name.eq_ignore_ascii_case(std::ffi::OsStr::new(ComponentCatalog::FILE_NAME))
                && let Some(parent) = part.parent()
                && parent.join(".").canonicalize()? == project
            {
                return Err(invalid("component catalog overlaps output or cache"));
            }
        }
    }
    fs::create_dir_all(dir)?;
    fs::create_dir_all(&options.cache)?;
    let cache = options.cache.canonicalize()?;
    let output = dir.canonicalize()?.join(file_name);
    if output.starts_with(&cache) || fs::symlink_metadata(&output).is_ok_and(|m| !m.is_file()) {
        return Err(invalid(
            "output must be a regular file outside the reserved cache",
        ));
    }
    // A case-insensitive volume may resolve a pre-existing file under a
    // different spelling. Compare with the resolved name as well.
    let output = output.canonicalize().unwrap_or(output);
    let mut lock_name = output.as_os_str().to_owned();
    lock_name.push(".lock");
    let lock = PathBuf::from(lock_name);
    let overlaps = |p: &Path| p == output || p == lock || p.starts_with(&cache);
    if overlaps(&path) {
        return Err(invalid("manifest overlaps output or cache"));
    }
    if overlaps(&catalog) {
        return Err(invalid("component catalog overlaps output or cache"));
    }
    let root = path
        .parent()
        .ok_or_else(|| invalid("manifest requires a parent directory"))?;
    let mut items = BTreeMap::new();
    let mut stories = BTreeMap::<String, String>::new();
    for mut spec in manifest.assets {
        if spec.source.is_absolute() {
            return Err(invalid(format!(
                "{} requires a relative source path",
                spec.id
            )));
        }
        if spec.kind != Kind::Texture && spec.texture.is_some() {
            return Err(invalid(format!(
                "{} has texture settings for a non-texture",
                spec.id
            )));
        }
        let file = root
            .join(&spec.source)
            .canonicalize()
            .map_err(|e| invalid(format!("{} {} ({e})", spec.id, spec.source.display())))?;
        if !file.starts_with(root) || file == path || overlaps(&file) {
            return Err(invalid(format!(
                "{} points outside the project or overlaps the output",
                spec.id
            )));
        }
        let bytes = read_bounded(
            &file,
            if spec.kind == Kind::Glb {
                rnkit_game_assets::MAX_GLB_BYTES
            } else {
                PAYLOAD_LIMIT
            },
        )
        .map_err(|e| invalid(format!("{} ({e})", file.display())))?;
        // Every packaged scene can be opened while playing, so the sounds of
        // all levels share one bank and each one has to fit.
        let check = entry.is_some();
        let ((widgets, curtain), physics, models, exits) = dependencies(
            &mut spec,
            &bytes,
            components,
            check.then_some(&mut initial),
            &mut sprites,
            &mut surfaces,
        )
        .map_err(|e| invalid(format!("{} {} ({e})", spec.id, file.display())))?;
        if spec.kind == Kind::Story {
            let text = String::from_utf8(bytes.to_vec())
                .map_err(|_| invalid(format!("{} {} is not text", spec.id, file.display())))?;
            stories.insert(spec.id.to_string(), text);
        }
        let id = spec.id.clone();
        let task = Task {
            exits,
            widgets,
            curtain,
            physics,
            models,
            sprite_grid: None,
            surface: None,
            entry_sprite: false,
            spec,
            file,
            source_hash: blake3::hash(&bytes),
            key: String::new(),
        };
        if items.insert(id.clone(), task).is_some() {
            return Err(invalid(format!("duplicate asset ID {id}")));
        }
    }
    let parts = stories
        .iter()
        .map(|(id, text)| (id.as_str(), text.as_str()));
    let story = rnkit_game_story::Story::parse_files(parts).map_err(|e| invalid(e.to_string()))?;
    for icon in story.icons() {
        let id = AssetId::new(icon)
            .map_err(|e| invalid(format!("The icon {icon:?} of an item is no asset ID ({e})")))?;
        sprites.entry(id).or_insert([1, 1]);
    }
    if let Some(name) = entry {
        let id =
            AssetId::new(name).map_err(|e| invalid(format!("Invalid entry scene {name} ({e})")))?;
        if !items.get(&id).is_some_and(|t| t.spec.kind == Kind::Scene) {
            return Err(invalid(format!("Expected a scene asset named {name}")));
        }
    }
    for task in items.values() {
        for next in &task.exits {
            if !items.get(next).is_some_and(|t| t.spec.kind == Kind::Scene) {
                return Err(invalid(format!(
                    "{} leads to level {next}. Add that scene to the asset manifest.",
                    task.spec.id
                )));
            }
        }
        task.models
            .check_kinds(&items)
            .map_err(|e| invalid(format!("{} at {} ({e})", task.spec.id, task.file.display())))?;
    }
    for (id, used) in surfaces {
        let Some(task) = items.get_mut(&id).filter(|t| t.spec.kind == Kind::Texture) else {
            return Err(invalid(format!(
                "Surface image {id} is missing. Register it as a texture in the asset manifest."
            )));
        };
        // Sheets of sprites keep the settings that avoid bleeding.
        if !sprites.contains_key(&id) {
            let settings = task.spec.texture.unwrap_or_default();
            task.spec.texture = Some(settings.for_surface(used.color));
            task.surface = Some(used.only_normal());
        }
    }
    for (id, grid) in sprites {
        let task = items.get_mut(&id).ok_or_else(|| {
            invalid(format!(
                "Missing sprite texture {id}. Register the image in the asset manifest."
            ))
        })?;
        if task.spec.kind != Kind::Texture {
            return Err(invalid(format!("Sprite {id} requires a texture asset")));
        }
        task.sprite_grid = Some(grid);
        task.entry_sprite = initial.sprites.contains(&id);
    }
    let order = bundle::dependency_order(
        items
            .iter()
            .map(|(k, t)| (k, t.spec.dependencies.as_slice())),
    )?;
    let mut files = BTreeMap::new();
    for id in initial.clips {
        let task = items
            .get(&id)
            .ok_or_else(|| invalid(format!("Missing scene audio {id}")))?;
        if task.spec.kind != Kind::Audio {
            return Err(invalid(format!("{id} is not an audio asset")));
        }
        files.insert(id, task.file.clone());
    }
    let usage = check_scene_clips(&files)?;
    let mut keys = BTreeMap::new();
    let mut tasks = Vec::with_capacity(order.len());
    for id in order {
        let mut task = items.remove(&id).unwrap();
        task.key = digest(
            options.platform,
            &task.spec,
            task.surface,
            task.source_hash,
            &keys,
        )?;
        keys.insert(id, task.key.clone());
        tasks.push(task);
    }
    Ok((tasks, usage))
}

#[derive(Serialize, Deserialize)]
struct CacheRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    model: Option<rnkit_game_assets::ModelInfo>,
    record: Record,
    checksum: u32,
}
fn seal(r: &Record, model: Option<&rnkit_game_assets::ModelInfo>) -> io::Result<u32> {
    if let Some(info) = model {
        return Ok(crc32fast::hash(&serde_json::to_vec(&(r, info))?));
    }
    Ok(crc32fast::hash(&serde_json::to_vec(r)?))
}
struct Artifact {
    model: Option<rnkit_game_assets::ModelInfo>,
    record: Record,
    packed: PathBuf,
    cached: bool,
}

// Committed outputs were decoded and verified before the atomic replace.
// Validate their exact header and stored checksums, without decompressing
// every image twice on an unchanged development build.
fn current(path: &Path, header: &[u8], table: &Catalog) -> io::Result<bool> {
    let mut file = fs::File::open(path)?;
    let mut previous = vec![0; header.len()];
    file.read_exact(&mut previous)?;
    if previous != header {
        return Ok(false);
    }
    let mut buf = vec![0; 128 * 1024];
    for r in &table.records {
        let mut checksum = crc32fast::Hasher::new();
        let mut left = r.stored as usize;
        while left != 0 {
            let count = left.min(buf.len());
            file.read_exact(&mut buf[..count])?;
            checksum.update(&buf[..count]);
            left -= count;
        }
        if checksum.finalize() != r.stored_checksum {
            return Ok(false);
        }
    }
    Ok(file.read(&mut buf[..1])? == 0)
}
fn convert_task(task: &Task, options: &Options) -> io::Result<Artifact> {
    let spec = &task.spec;
    let packed = options.cache.join(format!("{}.bin", task.key));
    let meta = options.cache.join(format!("{}.json", task.key));
    if let Ok(raw) = read_bounded(&meta, MANIFEST_LIMIT)
        && let Ok(CacheRecord {
            record,
            checksum,
            model,
        }) = serde_json::from_slice::<CacheRecord>(&raw)
        && model.is_some() == (spec.kind == Kind::Glb)
        && matches!(record.payload, Payload::Glb) == model.is_some()
        && seal(&record, model.as_ref())? == checksum
        && record.offset == 0
        && record.id == spec.id
        && record.dependencies == spec.dependencies
        && record.fingerprint == task.key
        && record.validate().is_ok()
        && let Ok(data) = read_bounded(&packed, record.stored as usize)
        && data.len() == record.stored as usize
        && crc32fast::hash(&data) == record.stored_checksum
    {
        return Ok(Artifact {
            model,
            record,
            packed,
            cached: true,
        });
    }
    let input = read_bounded(&task.file, PAYLOAD_LIMIT)?;
    if blake3::hash(&input) != task.source_hash {
        return Err(invalid("source changed during import"));
    }
    let model = (spec.kind == Kind::Glb)
        .then(|| rnkit_game_assets::inspect_glb(&input))
        .transpose()?;
    let (payload, bytes) = convert::process(spec, task.surface, options.platform, input)?;
    if bytes.len() > PAYLOAD_LIMIT {
        return Err(invalid("decoded asset exceeds 256 MiB"));
    }
    let checksum = crc32fast::hash(&bytes);
    let size = bytes.len() as u32;
    let (codec, data) = if spec.compress && bytes.len() > 127 {
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(&bytes)?;
        let compressed = encoder.finish()?;
        if compressed.len() < bytes.len() {
            (Compression::Zlib, compressed)
        } else {
            (Compression::Raw, bytes)
        }
    } else {
        (Compression::Raw, bytes)
    };
    let record = Record {
        id: spec.id.clone(),
        fingerprint: task.key.clone(),
        dependencies: spec.dependencies.clone(),
        payload,
        offset: 0,
        stored: data.len() as u32,
        size,
        codec,
        checksum,
        stored_checksum: crc32fast::hash(&data),
    };
    record.validate()?;
    atomic_write(&packed, &data)?;
    atomic_write(
        &meta,
        &serde_json::to_vec(&CacheRecord {
            checksum: seal(&record, model.as_ref())?,
            model: model.clone(),
            record: record.clone(),
        })?,
    )?;
    Ok(Artifact {
        model,
        record,
        packed,
        cached: false,
    })
}

pub fn build(manifest: impl AsRef<Path>, options: &Options) -> io::Result<Report> {
    build_inner(None, manifest.as_ref(), options, None).map(|(report, _)| report)
}

/// Entry-point projects with built-in scene playback check their sprite images and short clips
/// before committing the output. Other importers retain custom audio policies.
pub fn build_for_scene(
    manifest: impl AsRef<Path>,
    options: &Options,
    entry: &str,
) -> io::Result<(Report, SceneClips)> {
    build_inner(None, manifest.as_ref(), options, Some(entry))
}

/// Validate against the project root's optional component definitions even
/// when the manifest lives in a subdirectory. Source paths are still relative
/// to the manifest. Pass an entry scene to enforce its sprite and audio limits.
pub fn build_project(
    root: impl AsRef<Path>,
    manifest: impl AsRef<Path>,
    options: &Options,
    entry: Option<&str>,
) -> io::Result<(Report, SceneClips)> {
    build_inner(Some(root.as_ref()), manifest.as_ref(), options, entry)
}

fn build_inner(
    root: Option<&Path>,
    manifest: &Path,
    options: &Options,
    entry: Option<&str>,
) -> io::Result<(Report, SceneClips)> {
    if !(1..=8).contains(&options.jobs) {
        return Err(invalid("expected 1 through 8 conversion workers"));
    }
    let snapshot = read_bounded(manifest, MANIFEST_LIMIT)?;
    let project = match root {
        Some(root) => root.canonicalize()?,
        None => manifest
            .canonicalize()?
            .parent()
            .ok_or_else(|| invalid("manifest requires a parent directory"))?
            .to_owned(),
    };
    let read_components = || {
        ComponentCatalog::from_project(&project)
            .map_err(|e| invalid(format!("{} ({e})", ComponentCatalog::FILE_NAME)))
    };
    let components = read_components()?;
    let (tasks, clips) = plan(manifest, options, &snapshot, &project, &components, entry)?;
    let _lock = FileGuard::try_acquire(&options.output)?;
    let artifacts = thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in tasks.chunks(tasks.len().div_ceil(options.jobs).max(1)) {
            handles.push(scope.spawn(move || {
                chunk
                    .iter()
                    .map(|t| {
                        convert_task(t, options).map_err(|e| {
                            invalid(format!("{} {} ({e})", t.spec.id, t.file.display()))
                        })
                    })
                    .collect::<io::Result<Vec<_>>>()
            }));
        }
        let mut results = Vec::with_capacity(tasks.len());
        for worker in handles {
            results.extend(
                worker
                    .join()
                    .map_err(|_| invalid("asset worker panicked"))??,
            );
        }
        Ok::<_, io::Error>(results)
    })?;
    let models: BTreeMap<_, _> = artifacts
        .iter()
        .filter_map(|a| {
            a.model
                .as_ref()
                .map(|v| (&a.record.id, (a.record.size as usize, v)))
        })
        .collect();
    for task in &tasks {
        task.models
            .check_build(&models)
            .map_err(|e| invalid(format!("{} at {} ({e})", task.spec.id, task.file.display())))?;
    }
    let mut report = Report {
        models: tasks.iter().map(|t| t.models.nodes).sum(),
        platform: options.platform,
        records: artifacts.len(),
        widgets: tasks.iter().map(|t| t.widgets).sum(),
        curtains: tasks.iter().filter(|t| t.curtain).count(),
        bodies: std::array::from_fn(|i| tasks.iter().map(|task| task.physics.bodies[i]).sum()),
        characters: std::array::from_fn(|i| {
            tasks.iter().map(|task| task.physics.characters[i]).sum()
        }),
        entry_physics: entry.and_then(|id| {
            tasks
                .iter()
                .find(|t| t.spec.id.as_str() == id)
                .map(|task| task.physics)
        }),
        converted: vec![],
        reused: vec![],
        decoded: 0,
        packaged: 0,
        unchanged: false,
    };
    let mut records = Vec::with_capacity(artifacts.len());
    let mut offset = 0;
    let mut sprites = SceneSprites::default();
    for (task, art) in tasks.iter().zip(&artifacts) {
        let mut record = art.record.clone();
        texture::check_grid(task.sprite_grid, &record, options.platform)?;
        if task.entry_sprite {
            sprites.add(&record.id, record.size as usize, record.peak_bytes())?;
        }
        if art.cached {
            report.reused.push(record.id.clone());
        } else {
            report.converted.push(record.id.clone());
        }
        record.offset = offset;
        offset += u64::from(record.stored);
        report.decoded += u64::from(record.size);
        records.push(record);
    }
    let table = Catalog {
        platform: options.platform,
        version: bundle::VERSION,
        records,
    };
    // Never publish an index for a source snapshot that changed mid-build.
    if read_bounded(manifest, MANIFEST_LIMIT)? != snapshot {
        return Err(invalid("manifest changed during build"));
    }
    if read_components()? != components {
        return Err(invalid("component catalog changed during build"));
    }
    for task in &tasks {
        if blake3::hash(&read_bounded(&task.file, PAYLOAD_LIMIT)?) != task.source_hash {
            return Err(invalid(format!(
                "{} changed during build",
                task.file.display()
            )));
        }
    }
    let mut header = Vec::new();
    table.write_header(&mut header)?;
    report.packaged = offset + header.len() as u64;
    if current(&options.output, &header, &table).unwrap_or(false) {
        report.unchanged = true;
        return Ok((report, clips));
    }
    atomic_write_with(
        &options.output,
        |file| {
            file.write_all(&header)?;
            for art in &artifacts {
                let actual = io::copy(&mut fs::File::open(&art.packed)?, file)?;
                if actual != u64::from(art.record.stored) {
                    return Err(invalid("cached asset changed while packing"));
                }
            }
            Ok(())
        },
        |file| Bundle::read(BufReader::new(file))?.verify_all(),
    )?;
    Ok((report, clips))
}
