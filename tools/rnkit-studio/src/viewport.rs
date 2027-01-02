//! The viewport consumes exactly the public RNKit game API. Play state and
//! presentation stay here. The native controls receive immutable snapshots.
use anyhow::{Result, ensure};
use rnkit_game::{prelude::*, scene::*};
use rnkit_studio::{
    Editor, Inspector, Playback, ScreenPreset, ScreenPreview, Tool, TransformInput, ViewMode,
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Instant,
};

#[path = "viewport/animator.rs"]
mod animator;
#[path = "viewport/assets.rs"]
mod assets;
#[path = "viewport/brain.rs"]
mod brain;
#[path = "viewport/clock.rs"]
mod clock;
#[cfg(test)]
#[path = "viewport/gpu_test.rs"]
mod gpu_test;
#[path = "viewport/joints.rs"]
mod joints;
#[path = "viewport/lights.rs"]
mod lights;
#[path = "viewport/links.rs"]
mod links;
#[path = "viewport/overlay.rs"]
mod overlay;
#[path = "viewport/patrol.rs"]
mod patrol;
#[path = "viewport/sound.rs"]
mod sound;
#[path = "viewport/terrain.rs"]
mod terrain;
#[path = "viewport/tiles.rs"]
mod tiles;

#[derive(Clone)]
pub enum Command {
    Add(Option<Shape>, bool),
    Preset(rnkit_studio::ObjectPreset),
    Tiles(NodeId, rnkit_studio::TileAction),
    Terrain(NodeId, rnkit_studio::TerrainAction),
    /// The whole body is part 0.
    Animator(NodeId, usize, rnkit_studio::AnimatorEdit),
    Script(NodeId, rnkit_studio::ScriptKind, String),
    AddStory,
    /// The ID of the file, the text it had and the new one.
    SaveStory(String, String, String),
    Duplicate,
    ClearTransform(rnkit_studio::TransformProperty),
    Delete,
    Select(NodeId),
    Visibility,
    Visible(NodeId),
    Reparent(NodeId, Option<NodeId>),
    ClearSelection,
    FrameAll,
    Align(Vec3),
    Reveal,
    Begin(Tool, Vec2),
    DuplicateMove(Vec2),
    Transform(TransformInput),
    Cancel,
    ZoomAt(f32, Vec2),
    Pan(Vec2, Vec2),
    Orbit(Vec2),
    Apply(Box<Inspector>),
    WithChanges(Box<Inspector>, Box<Command>),
    Undo,
    Redo,
    Save,
    Copy,
    CopyRust(NodeId, u64),
    Recover,
    Play,
    RunGame,
    Pause,
    Step,
    Seek(u64),
    Stop,
    Mode(ViewMode),
    Tool(Tool),
    Snap,
    Grid,
    Screen(ScreenPreset),
    RotateScreen,
    ScreenGuides,
    Zoom(f32),
    Focus,
    Home,
    Export,
    Insert(PathBuf),
    Link(PathBuf),
    Sync,
    Unlink,
    Refresh,
    Import,
    AddAudio(String, PathBuf),
    AddImage(String, PathBuf),
    AddModel(String, PathBuf),
    RequestVisual(AssetId, Option<NodeId>),
    VisualPrepared(Result<PreparedVisual, String>),
    PlaceVisual(PreparedVisual),
    SpriteError(String),
    ModelError(String),
    Imported(Result<(String, Option<AssetId>), String>),
}
pub enum Event {
    Snapshot(Box<Snapshot>),
    Game(Arc<SceneDocument>),
    Status(String),
    Live(u64, Option<rnkit_studio::LiveInspection>),
    Notice(String),
    RustBinding(rnkit_studio::RustBinding),
    AssetAdded(AssetId),
    VisualPrepared(PreparedVisual),
    Prompt(Option<String>),
}
#[derive(Clone)]
enum Visual {
    Sprite(Sprite2D, [u32; 2]),
    Model(AssetId, Arc<ModelInfo>),
}
#[derive(Clone)]
pub struct PreparedVisual {
    source: Visual,
    assets: u64,
    target: Option<NodeId>,
    selection: Option<NodeId>,
    revision: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRow {
    pub id: NodeId,
    pub name: String,
    pub depth: usize,
    pub parent: Option<NodeId>,
    pub branch: bool,
    pub waypoint: bool,
    pub sprite: bool,
    pub tilemap: bool,
    pub terrain: bool,
    /// Water, grass or a decal.
    pub scenery: bool,
    pub floor: bool,
    pub model: bool,
    pub light: bool,
    pub body: bool,
    pub route: bool,
    pub shape: Option<Shape>,
    pub linked: bool,
    pub visible: bool,
    pub local_visible: bool,
}

#[derive(Default, Clone)]
pub struct Library {
    pub assets: Vec<(String, String)>,
    pub clips: Vec<String>,
    pub images: Vec<String>,
    pub models: Vec<String>,
    pub prefabs: Vec<PathBuf>,
    pub stories: Vec<rnkit_studio::StoryFile>,
}
impl Library {
    fn load(e: &Editor) -> Result<Self> {
        let mut assets = Vec::new();
        let mut clips = Vec::new();
        let mut images = Vec::new();
        let mut models = Vec::new();
        if let Some(manifest) = e.project.manifest()? {
            for item in manifest.assets {
                if item.kind == rnkit_asset_compiler::Kind::Audio {
                    clips.push(item.id.to_string());
                } else if item.kind == rnkit_asset_compiler::Kind::Texture {
                    images.push(item.id.to_string());
                } else if item.kind == rnkit_asset_compiler::Kind::Glb {
                    models.push(item.id.to_string());
                }
                use rnkit_asset_compiler::Kind;
                let kind = match item.kind {
                    Kind::Texture => "Image",
                    Kind::Scene => "Scene",
                    Kind::Prefab => "Prefab",
                    Kind::Tiles => "Tiles",
                    Kind::Glb => "GLB",
                    Kind::Wgsl => "WGSL",
                    Kind::Audio => "Audio",
                    Kind::Font => "Font",
                    Kind::Story => "Story",
                    Kind::Texts => "Texts",
                    Kind::Data => "Data",
                };
                assets.push((
                    item.id.to_string(),
                    format!("{kind}  {}", item.source.display()),
                ));
            }
            assets.sort();
            clips.sort();
            images.sort();
            models.sort();
        }
        Ok(Self {
            clips,
            images,
            models,
            assets,
            prefabs: e.project.prefab_sources()?,
            stories: e.story_files()?,
        })
    }
}
pub struct Snapshot {
    pub title: String,
    pub tree: Arc<[TreeRow]>,
    pub referenced: Arc<std::collections::BTreeSet<AssetId>>,
    pub library: Arc<Library>,
    pub form: Option<Inspector>,
    pub live: Option<rnkit_studio::LiveInspection>,
    pub route_selected: bool,
    pub tiles: Option<rnkit_studio::TilePanel>,
    pub terrain: Option<rnkit_studio::TerrainPanel>,
    pub animator: Option<rnkit_studio::AnimatorPanel>,
    pub scripts: Vec<rnkit_studio::Script>,
    pub state: Playback,
    pub pilot: Option<NodeId>,
    pub pilot_mode: Option<CharacterMode>,
    pub mode: ViewMode,
    pub screen: ScreenPreview,
    pub tool: Tool,
    pub snap: bool,
    pub grid: bool,
    pub linked: bool,
    pub can_link: bool,
    pub undo: bool,
    pub redo: bool,
    pub importing: bool,
    pub dirty: bool,
    pub has_draft: bool,
    pub source: String,
    pub rate: u32,
    pub tick: u64,
    pub status: String,
    pub prompt: Option<String>,
}
impl Snapshot {
    fn build(
        e: &Editor,
        outline: &Outline,
        library: Arc<Library>,
        grid: bool,
        importing: bool,
    ) -> Result<Self> {
        let h = e.history();
        let omitted = e.player().omitted_components().len();
        let suffix = match omitted {
            0 => String::new(),
            1 => "   /   1 component not simulated".to_string(),
            n => format!("   /   {n} components not simulated"),
        };
        Ok(Self {
            title: h.scene().name().to_string(),
            prompt: e.transform_status().map(|s| s.description()),
            tree: outline.rows.clone(),
            referenced: outline.assets.clone(),
            library,
            form: e.inspect()?,
            tiles: e.tile_panel(),
            terrain: e.terrain_panel(),
            animator: e.animator_panel(),
            scripts: e.scripts(),
            live: e.inspect_live(),
            route_selected: e
                .selected()
                .is_some_and(|id| !e.player().waypoints(id).is_empty()),
            state: e.playback(),
            pilot: e.play_character(),
            pilot_mode: e
                .play_character()
                .and_then(|id| e.player().character(id))
                .map(|c| c.settings().mode),
            mode: e.rig.mode,
            screen: e.rig.screen,
            tool: e.tool,
            snap: e.snap,
            grid,
            dirty: h.dirty(),
            has_draft: e.project.recovery.is_file(),
            source: e.project.relative(&e.project.file).display().to_string(),
            rate: e.rate().hz(),
            tick: e.player().ticks(),
            linked: e.linked_source()?.is_some(),
            can_link: !e.project.file.extension().is_some_and(|x| x == "prefab"),
            undo: h.undo_label().is_some(),
            redo: h.redo_label().is_some(),
            importing,
            status: if e.playback() == Playback::Playing {
                format!("Playing   /   {} Hz{suffix}", e.rate().hz())
            } else {
                format!(
                    "{:?}   /   {} Hz   /   tick {}{suffix}",
                    e.playback(),
                    e.rate().hz(),
                    e.player().ticks()
                )
            },
        })
    }
    pub fn initial(e: &Editor) -> Result<Self> {
        Self::build(e, &tree(e)?, Arc::new(Library::default()), true, false)
    }
}
#[derive(Default)]
struct Outline {
    rows: Arc<[TreeRow]>,
    assets: Arc<std::collections::BTreeSet<AssetId>>,
}
fn tree(e: &Editor) -> Result<Outline> {
    let doc = e.history().scene();
    let hierarchy = doc.hierarchy()?;
    // The runtime traverses by depth. The outliner needs contiguous subtrees
    // so collapsing one branch cannot hide a sibling with the same depth.
    let mut children = std::collections::BTreeMap::<Option<NodeId>, Vec<NodeId>>::new();
    for &id in &hierarchy.order {
        children.entry(doc.node(id)?.parent()).or_default().push(id);
    }
    let mut rows = Vec::with_capacity(hierarchy.order.len());
    let mut pending = children.remove(&None).unwrap_or_default();
    pending.reverse();
    while let Some(id) = pending.pop() {
        let s = hierarchy.spatial[&id];
        let node = doc.node(id)?;
        let child = children.remove(&Some(id)).unwrap_or_default();
        rows.push(TreeRow {
            id,
            name: node.name.clone(),
            parent: node.parent(),
            branch: !child.is_empty(),
            sprite: node.components.contains_key(Sprite2D::KEY),
            tilemap: node.components.contains_key(TileMap2D::KEY),
            scenery: [
                rnkit_game::scene::Water3D::KEY,
                rnkit_game::scene::Scatter3D::KEY,
                rnkit_game::scene::Decal3D::KEY,
                rnkit_game::scene::Probe3D::KEY,
            ]
            .iter()
            .any(|key| node.components.contains_key(*key)),
            terrain: node
                .components
                .contains_key(rnkit_game::scene::Terrain::KEY),
            floor: FloorNavigation::accepts(node),
            model: node.components.contains_key(Model3D::KEY),
            body: node.components.contains_key(rnkit_game::scene::Body::KEY),
            light: {
                use rnkit_game::scene::{Ambient2D, Environment, Light2D, Light3D};
                [Light3D::KEY, Light2D::KEY, Environment::KEY, Ambient2D::KEY]
                    .iter()
                    .any(|key| node.components.contains_key(*key))
            },
            waypoint: node.components.contains_key(Waypoint::KEY),
            route: !e.player().waypoints(id).is_empty(),
            depth: s.depth.saturating_sub(1),
            visible: s.visible,
            local_visible: node.visible,
            linked: node.components.contains_key("rnkit.prefab_link"),
            shape: node.read::<Primitive>(Primitive::KEY)?.map(|p| p.shape),
        });
        pending.extend(child.into_iter().rev());
    }
    Ok(Outline {
        rows: rows.into(),
        assets: Arc::new(hierarchy.assets),
    })
}

/// Latest cursor only. High-rate native mouse motion cannot fill the
/// command queue or crowd out a save, undo or pointer release.
#[derive(Default, Clone)]
pub(crate) struct Hover(Arc<Mutex<Option<Vec2>>>);
impl Hover {
    pub(crate) fn put(&self, point: Vec2) -> bool {
        self.0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .replace(point)
            .is_none()
    }
    fn take(&self) -> Option<Vec2> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).take()
    }
}
pub struct Viewport {
    hover: Hover,
    editor: Option<Editor>,
    slot: Arc<Mutex<Option<Editor>>>,
    outline: Outline,
    revision: Option<u64>,
    asset_refresh: u64,
    metadata_changed: bool,
    library: Arc<Library>,
    grid: bool,
    clock: clock::PreviewClock,
    importing: bool,
    previous: Option<(Instant, u64, u64)>,
    shaped: Option<Instant>,
    last_sample: Option<u64>,
    refresh: bool,
    initial_frame: bool,
    start_game: bool,
    sound: sound::Preview,
}
impl Drop for Viewport {
    fn drop(&mut self) {
        if let Some(mut e) = self.editor.take() {
            e.cancel_drag();
            e.stop();
            *self.slot.lock().unwrap_or_else(|p| p.into_inner()) = Some(e);
        }
    }
}
impl Viewport {
    #[cfg(test)]
    pub fn factory(editor: Editor) -> impl Fn() -> Self + Send + Sync + 'static {
        Self::with_hover(editor, Hover::default())
    }
    pub(crate) fn with_hover(
        editor: Editor,
        hover: Hover,
    ) -> impl Fn() -> Self + Send + Sync + 'static {
        let slot = Arc::new(Mutex::new(Some(editor)));
        move || {
            let editor = slot
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .take()
                .expect("only one active Studio mount");
            Self {
                editor: Some(editor),
                hover: hover.clone(),
                slot: slot.clone(),
                outline: Outline::default(),
                revision: None,
                asset_refresh: 0,
                metadata_changed: false,
                library: Arc::default(),
                grid: true,
                clock: Default::default(),
                importing: false,
                previous: None,
                shaped: None,
                last_sample: None,
                refresh: true,
                initial_frame: true,
                start_game: false,
                sound: sound::Preview::default(),
            }
        }
    }
    fn model(&self) -> &Editor {
        self.editor.as_ref().unwrap()
    }
    fn reload(&mut self) -> Result<()> {
        self.load_library()?;
        self.asset_refresh = self.asset_refresh.wrapping_add(1);
        Ok(())
    }
    fn load_library(&mut self) -> Result<()> {
        self.library = Arc::new(Library::load(self.model())?);
        Ok(())
    }
    fn snapshot(&mut self) -> Result<Snapshot> {
        let revision = self.model().history().revision();
        if self.revision != Some(revision) {
            self.outline = tree(self.model())?;
            self.revision = Some(revision);
        }
        Snapshot::build(
            self.model(),
            &self.outline,
            self.library.clone(),
            self.grid,
            self.importing,
        )
    }
    fn apply(&mut self, c: Command, h: &GameHandle<Command>) -> Result<Option<String>> {
        use Command::*;
        let e = self.editor.as_mut().unwrap();
        // A pending form and the operation that needs it share one queue
        // slot. A stale or invalid form cannot trigger a save or selection.
        if let WithChanges(form, command) = c {
            e.apply(*form)?;
            return self.apply(*command, h);
        }
        if let Tiles(id, action) = c {
            e.tile_action(id, action)?;
            return Ok(None);
        }
        if let Terrain(id, action) = c {
            e.terrain_action(id, action)?;
            return Ok(None);
        }
        if let Script(id, kind, text) = c {
            e.edit_script(id, kind, text)?;
            return Ok(None);
        }
        if let Animator(id, part, change) = c {
            e.edit_animator(id, part, change)?;
            return Ok(None);
        }
        if let Transform(event) = c {
            e.transform_input(event)?;
            return Ok(None);
        }
        if !matches!(
            c,
            Imported(_) | VisualPrepared(_) | SpriteError(_) | ModelError(_) | PlaceVisual(_)
        ) {
            e.cancel_drag();
        }
        let mut message = None;
        match c {
            Preset(preset) => {
                e.add_preset(preset)?;
                if preset == rnkit_studio::ObjectPreset::Terrain {
                    message = Some(
                        "Terrain ready. Hold to raise · J dig · K smooth · L flatten · B paint · [ ] size · Esc finish"
                            .into(),
                    );
                }
                if preset == rnkit_studio::ObjectPreset::Tilemap {
                    message = Some(
                        "Tilemap ready. Drag to paint · U box · I pick · D erase · Esc finish"
                            .into(),
                    );
                }
                if matches!(
                    preset,
                    rnkit_studio::ObjectPreset::MakePlayer
                        | rnkit_studio::ObjectPreset::PlayerAndFloor
                ) {
                    message =
                        Some("Player ready. Press Play to control it. Esc stops playback.".into());
                } else if preset == rnkit_studio::ObjectPreset::PlayerOnTiles {
                    message = Some(
                        "Press Play to move. Select the tilemap and press B to paint the ground."
                            .into(),
                    );
                } else if preset == rnkit_studio::ObjectPreset::TouchControls {
                    message=Some("Touch controls ready. Drag the stick in Play or change its position in Edit.".into());
                }
            }
            Add(shape, child) => {
                e.add(shape, child)?;
            }
            Begin(tool, point) => e.begin_transform(tool, point)?,
            DuplicateMove(point) => e.duplicate_and_move(point)?,
            ClearTransform(property) => e.clear_transform(property)?,
            Transform(_) | Tiles(..) | Terrain(..) | Animator(..) | Script(..)
            | WithChanges(..) => {
                unreachable!()
            }
            CopyRust(..) => anyhow::bail!("Finish applying changes before copying."),
            Cancel => {}
            Reveal => {
                let hidden: Vec<_> = e
                    .history()
                    .scene()
                    .nodes()
                    .filter(|(_, n)| !n.visible)
                    .map(|(id, _)| id)
                    .collect();
                e.edit("Reveal hidden objects", move |tx| {
                    for id in hidden {
                        tx.node(id)?.visible = true;
                    }
                    Ok(())
                })?;
            }
            ZoomAt(factor, at) => e.rig.zoom(factor, at),
            Pan(a, b) => e.rig.pan(a, b),
            Orbit(delta) => e.rig.orbit(delta),
            Duplicate => {
                e.duplicate()?;
            }
            Delete => {
                e.delete()?;
            }
            Select(id) => e.select(Some(id))?,
            Apply(form) => {
                e.apply(*form)?;
                message = Some("Applied changes".into());
            }
            Visibility => e.toggle_visibility()?,
            Visible(id) => {
                e.edit("Toggle visibility", |tx| {
                    let node = tx.node(id)?;
                    node.visible = !node.visible;
                    Ok(())
                })?;
            }
            Reparent(child, parent) => {
                ensure!(
                    e.selected() == Some(child),
                    "Selection changed. Choose the parent again."
                );
                if let Err(error) = e.reparent(parent) {
                    if matches!(
                        error.downcast_ref::<SceneError>(),
                        Some(SceneError::Shear(_))
                    ) {
                        return Err(error.context("Cannot keep world pose under this rotation and scale. Enter a parent ID to keep local values instead."));
                    }
                    return Err(error);
                }
            }
            ClearSelection => e.select(None)?,
            Align(direction) => e.rig.align(direction),
            FrameAll => e.frame_all(),
            Undo => e.undo()?,
            Redo => e.redo()?,
            Save => {
                e.save()?;
                message = Some(format!(
                    "Saved {}",
                    e.project.relative(&e.project.file).display()
                ));
            }
            Copy => {
                let path = e
                    .project
                    .file
                    .with_extension(format!("copy-{}.scene", e.history().revision()));
                e.save_copy(&path)?;
                message = Some(format!("Saved {}", e.project.relative(&path).display()));
            }
            Recover => {
                e.recover(&e.project.recovery.clone())?;
                message = Some("Restored draft. Undo to revert.".into());
            }
            Play => e.play()?,
            RunGame => {
                ensure!(
                    e.playback() == Playback::Editing,
                    "Stop scene preview first"
                );
                ensure!(
                    !self.importing,
                    "Finish importing assets before running the game"
                );
                self.start_game = true;
            }
            Pause => e.pause()?,
            Step => {
                e.step(Default::default())?;
                self.sound.stop();
            }
            Seek(tick) => {
                e.seek_preview(tick)?;
                self.sound.stop();
            }
            Stop => {
                e.stop();
                self.sound.stop();
            }
            Mode(mode) => {
                if mode != e.rig.mode {
                    e.finish_painting();
                }
                e.rig.mode = mode;
                if mode == ViewMode::Planar && e.tool == rnkit_studio::Tool::Orbit {
                    e.tool = rnkit_studio::Tool::Move;
                }
            }
            Tool(tool) => {
                e.finish_painting();
                e.tool = tool;
            }
            Snap => e.snap = !e.snap,
            Grid => self.grid = !self.grid,
            Screen(preset) => {
                e.rig.screen.preset = preset;
                e.rig.screen.rotated = false;
                message = Some(format!("Screen   /   {}", e.rig.screen.label()));
            }
            RotateScreen => {
                if e.rig.screen.preset.can_rotate() {
                    e.rig.screen.rotated = !e.rig.screen.rotated;
                    message = Some(format!("Screen   /   {}", e.rig.screen.label()));
                } else {
                    message = Some("Choose a rectangular reference screen to rotate.".into());
                }
            }
            ScreenGuides => {
                if e.rig.screen.preset == ScreenPreset::Free {
                    message = Some("Choose a reference screen to show guides.".into());
                } else {
                    e.rig.screen.guides = !e.rig.screen.guides;
                    message = Some(
                        if e.rig.screen.guides {
                            "Thirds and sample safe area visible"
                        } else {
                            "Screen guides hidden"
                        }
                        .into(),
                    );
                }
            }
            Zoom(factor) => e.rig.zoom(factor, e.rig.size * 0.5),
            Focus => e.focus(),
            Home => {
                e.rig = rnkit_studio::Rig {
                    size: e.rig.size,
                    screen: e.rig.screen,
                    ..rnkit_studio::Rig::new(e.rig.mode)
                };
            }
            Export => {
                let file = e.export_prefab()?;
                message = Some(format!("Saved {}", e.project.relative(&file).display()));
                self.load_library()?;
            }
            Insert(path) => {
                ensure!(
                    self.library.prefabs.contains(&path),
                    "Refresh the prefab library"
                );
                e.add_prefab(&path, None)?;
            }
            Link(path) => {
                ensure!(
                    self.library.prefabs.contains(&path),
                    "Refresh the prefab library"
                );
                e.link_prefab(&path, None)?;
                message = Some(format!("Linked {}", e.project.relative(&path).display()));
            }
            Sync => {
                let delta = e.sync_prefab(ConflictPolicy::Reject)?;
                message = Some(format!(
                    "Synced prefab   /   {} updated   /   {} added   /   {} removed",
                    delta.updated, delta.added, delta.removed
                ));
            }
            Unlink => {
                e.unlink_prefab()?;
                message = Some("Unlinked prefab. Instance edits preserved.".into());
            }
            AddStory => {
                let id = e.add_story()?;
                self.reload()?;
                message = Some(format!("Added story/{id}.story with an example"));
            }
            SaveStory(id, old, text) => {
                e.save_story(&id, &old, &text)?;
                self.reload()?;
                message = Some(format!("Saved {id}"));
            }
            Refresh => {
                self.reload()?;
                message = Some("Library refreshed".into());
            }
            Import | AddAudio(..) | AddImage(..) | AddModel(..) | RequestVisual(..) => {
                ensure!(
                    e.playback() == Playback::Editing,
                    "Stop playback before importing assets"
                );
                ensure!(!self.importing, "An import is already running");
                use assets::Job;
                let job = match c {
                    AddAudio(name, path) => Job::Clip(name, path),
                    AddImage(name, path) => Job::Image(name, path),
                    AddModel(name, path) => Job::Model(name, path),
                    RequestVisual(id, target) => {
                        ensure!(
                            target.is_none() || target == e.selected(),
                            "Selection changed. Select the object and assign again."
                        );
                        Job::Prepare {
                            model: self
                                .library
                                .models
                                .binary_search_by(|x| x.as_str().cmp(id.as_str()))
                                .is_ok(),
                            assets: self.asset_refresh,
                            id,
                            target,
                            selection: e.selected(),
                            revision: e.history().revision(),
                        }
                    }
                    _ => Job::Pack,
                };
                message = Some(
                    if matches!(&job, Job::Prepare { .. }) {
                        "Reading asset…"
                    } else {
                        "Importing assets…"
                    }
                    .into(),
                );
                assets::import(e.project.clone(), job, h)?;
                self.importing = true;
            }
            VisualPrepared(_) => unreachable!("handled in update"),
            PlaceVisual(ready) => {
                ensure!(
                    e.playback() == Playback::Editing
                        && ready.assets == self.asset_refresh
                        && ready.revision == e.history().revision()
                        && ready.selection == e.selected()
                        && !e.manipulating(),
                    "The asset library, scene or selection changed. Choose Place or Assign again."
                );
                let assigning = ready.target.is_some();
                let shape = ready.target.filter(|&id| e.takes_surface(id));
                let hint = match ready.source {
                    Visual::Sprite(sprite, _) if let Some(target) = shape => {
                        let pictures = self.library.assets.iter().map(|(id, _)| id.as_str());
                        match e.place_surface(sprite.image.id, target, pictures)? {
                            1 => "Assigned the image to the surface. Set its size in Inspector.",
                            _ => {
                                "Assigned the image and the others of its material. Set their size in Inspector."
                            }
                        }
                    }
                    Visual::Sprite(sprite, size) => {
                        let id = e.place_image(sprite, size, ready.target)?;
                        if e.player().tilemap(id).is_some() {
                            "Tile sheet assigned. Check columns and rows in Tile palette."
                        } else if assigning {
                            "Assigned image in 2D. Transform and animation preserved."
                        } else {
                            "Placed a 2D sprite. Adjust animation in Inspector."
                        }
                    }
                    Visual::Model(id, _) if e.scatter_model(&id, ready.target)? => {
                        "The model grows over this area. Set how many in Inspector."
                    }
                    Visual::Model(id, info) => {
                        let old = ready
                            .target
                            .and_then(|node| e.player().model(node).map(|m| m.selection()));
                        let node = e.place_model(id, info, ready.target)?;
                        let selected = e.player().model(node).map(|m| m.selection());
                        if e.project.mode == Some(ViewMode::Planar) {
                            "Model visible in Studio 3D. Assign a sprite for the project's 2D camera."
                        } else if old.is_some() && old != selected {
                            "Assigned model. Review the new scene and animation in Inspector."
                        } else if assigning {
                            "Assigned model in 3D. Transform preserved."
                        } else {
                            "Placed a 3D model. Choose a clip in Inspector and press Play."
                        }
                    }
                };
                message = Some(hint.into());
            }
            SpriteError(error) | ModelError(error) => {
                message = Some(error);
            }
            Imported(r) => {
                self.importing = false;
                let (description, added) = r.map_err(anyhow::Error::msg)?;
                message = Some(description);
                if added.is_some() {
                    self.load_library()?;
                } else {
                    self.reload()?;
                }
            }
        }
        Ok(message)
    }
}

impl GameScene for Viewport {
    type Command = Command;
    type Event = Event;
    const TICK_RATE: TickRate = TickRate::HZ_120;
    const QUEUE_LIMIT: usize = 128;
    const OVERLAY: bool = true;
    fn install(app: &mut rnkit_game::bevy::prelude::App) {
        use rnkit_game::bevy::prelude::{IntoScheduleConfigs, Update};
        let hidden = app.world().resource::<FrameControl>().pause_signal();
        app.world_mut()
            .resource_mut::<rnkit_game::Session<SceneRunner<Self>>>()
            .game
            .scene
            .sound
            .hidden = hidden;
        // Several threads only to compare them in the window check.
        #[cfg(all(windows, feature = "window-check"))]
        {
            let compare = std::env::var_os("RNKIT_STUDIO_WINDOW_REPORT").is_some()
                && matches!(
                    std::env::var("RNKIT_STUDIO_CAMERA_MODE").as_deref(),
                    Ok("parallel")
                );
            if compare {
                rnkit_game::host::use_parallel_schedules(app);
            }
        }
        use rnkit_game::streaming::{LoadingBudget, SpriteProject, project_sprites};
        project_sprites::<Self>(
            app,
            |view| {
                let editor = view.model();
                SpriteProject::new(
                    editor.player(),
                    &editor.project.root,
                    &editor.project.assets,
                )
                .revision(view.asset_refresh)
            },
            LoadingBudget::sprites(),
            Some(Command::SpriteError),
        );
        app.add_systems(rnkit_game::bevy::prelude::PostUpdate, sync_image_metadata);
        use rnkit_game::streaming::{ModelProject, project_models};
        if let Err(error) = project_models::<Self>(
            app,
            |view| {
                let editor = view.model();
                ModelProject::new(
                    editor.player(),
                    &editor.project.root,
                    &editor.project.assets,
                )
                .revision(view.asset_refresh)
            },
            Some(Command::ModelError),
        ) {
            eprintln!("RNKit Studio could not mount the model library. {error}");
        } else {
            app.add_systems(rnkit_game::bevy::prelude::PostUpdate, sync_model_metadata);
        }
        install_scene_renderer::<Self>(app);
        app.add_systems(Update, grid_xz.in_set(rnkit_game::host::Stage::Present));
    }
    fn viewport_changed(&mut self, size: Vec2, _: rnkit_game::ui::Insets) {
        let e = self.editor.as_mut().unwrap();
        if e.rig.size != size {
            if e.transform_status().is_some() {
                self.refresh = true;
            }
            e.cancel_drag();
            e.rig.size = size;
        }
        if self.initial_frame && size.min_element() > 2. {
            self.initial_frame = false;
            // Preserve a useful amount of working space in tiny projects.
            if e.player().nodes().len() > 1
                || e.player()
                    .nodes()
                    .iter()
                    .any(|n| n.world.w_axis.truncate().length() > 2.)
            {
                e.frame_all();
                e.rig.distance = e.rig.distance.max(4.);
                e.rig.scale = e.rig.scale.min(160.);
            }
        }
    }
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        let h = ctx.handle();
        let before = self.model().playback();
        let mut changed = std::mem::take(&mut self.metadata_changed) || self.refresh;
        let mut notice = None;
        if self.refresh {
            self.refresh = false;
            if let Err(e) = self.reload() {
                notice = Some(format!("{e:#}"));
            }
        }
        if ctx.resumed {
            self.editor.as_mut().unwrap().cancel_drag();
            changed = true;
        }
        let mut prompt = false;
        let mut reject_pointer = false;
        let mut added = None;
        let mut prepared = None;
        let mut binding = None;
        for action in ctx.commands.by_ref() {
            if let Command::VisualPrepared(result) = action {
                self.importing = false;
                changed = true;
                match result {
                    Ok(sprite) => prepared = Some(sprite),
                    Err(error) => notice = Some(error),
                }
                continue;
            }
            if let Command::CopyRust(id, revision) = action {
                binding = Some((id, revision));
                continue;
            }
            let applying = matches!(action, Command::Apply(_) | Command::WithChanges(..));
            match &action {
                Command::Transform(
                    TransformInput::Cursor(_)
                    | TransformInput::Modifiers { .. }
                    | TransformInput::Character(_)
                    | TransformInput::Backspace
                    | TransformInput::Axis(..),
                ) => prompt = true,
                Command::ZoomAt(..) | Command::Pan(..) | Command::Orbit(..) => {}
                _ => changed = true,
            }
            let imported = match &action {
                Command::Imported(Ok((_, id))) => id.clone(),
                _ => None,
            };
            match self.apply(action, &h) {
                Ok(Some(text)) => {
                    if imported.is_some() {
                        added = imported;
                    }
                    notice = Some(text);
                }
                Err(error) => {
                    reject_pointer |= applying;
                    notice = Some(format!("{error:#}"));
                }
                _ => {}
            }
        }
        let e = self.editor.as_mut().unwrap();
        let now = e.playback();
        if before != now || ctx.resumed || ctx.pointer_stats.resets != 0 {
            self.clock = Default::default();
        }
        if before != now {
            h.release_keys();
            self.previous = None;
            h.set_render_mode(if now == Playback::Playing {
                RenderMode::Display
            } else {
                RenderMode::OnDemand
            });
        }
        if ctx.resumed || ctx.pointer_stats.resets != 0 || reject_pointer {
            e.cancel_drag();
        }
        e.prepare_hud(
            ctx.resumed || ctx.pointer_stats.resets != 0 || before != now || reject_pointer,
        );
        if let Some(point) = self.hover.take() {
            if e.tile_brush().is_some() {
                e.tile_hover(Some(point));
            } else if e.terrain_brush().is_some() {
                e.terrain_hover(Some(point));
            }
        }
        for &p in ctx.pointers.iter().filter(|_| !reject_pointer) {
            changed |= p.phase != Contact::Move;
            if let Err(error) = e.pointer(p) {
                notice = Some(format!("{error:#}"));
                changed = true;
            }
        }
        // The ground keeps changing while the button is held still.
        if e.shaping_stroke() {
            let now = Instant::now();
            let seconds = self
                .shaped
                .replace(now)
                .map_or(0., |last| (now - last).as_secs_f32());
            if let Err(error) = e.shape_terrain(seconds) {
                notice = Some(format!("{error:#}"));
            }
            h.request_frame();
        } else {
            self.shaped = None;
        }
        if let Some(error) = e.warning.take() {
            notice = Some(error);
        }
        let ready = self.sound.update(e).unwrap_or_else(|err| {
            notice = Some(format!("Sound preview unavailable · {err:#}"));
            true
        });
        if now == Playback::Playing && ready {
            let input = if reject_pointer {
                Input::default()
            } else {
                ctx.input_after_ui(e.player().ui())
            };
            self.clock
                .advance(e.rate(), input, |input| e.advance(input));
            if let Some(stats) = h.frame_stats() {
                let time = Instant::now();
                let ticks = e.player().ticks();
                let (last, frames, count) =
                    *self.previous.get_or_insert((time, stats.updates, ticks));
                let seconds = time.duration_since(last).as_secs_f64();
                if seconds >= 0.5 {
                    let hz = (stats.updates - frames) as f64 / seconds;
                    let sim = (ticks - count) as f64 / seconds;
                    ctx.emit(Event::Status(format!(
                        "Playing   /   {hz:.1} updates/s   /   {sim:.1} ticks/s{}",
                        self.sound.status()
                    )));
                    self.previous = Some((time, stats.updates, ticks));
                }
            }
        }
        // Send one small sample per quarter of simulation time, never
        // an inspector rebuild. Picks, seek, pause and step use the full
        // snapshot below and immediately replace the previous sample.
        let bucket = (now == Playback::Playing)
            .then(|| e.player().ticks().saturating_mul(4) / u64::from(e.rate().hz()));
        if !changed && bucket.is_some() && self.last_sample != bucket {
            ctx.emit(Event::Live(e.player().ticks(), e.inspect_live()));
        }
        self.last_sample = bucket;
        if prompt && !changed {
            ctx.emit(Event::Prompt(e.transform_status().map(|v| v.description())));
        }
        if changed {
            match self.snapshot() {
                Ok(snapshot) => ctx.emit(Event::Snapshot(Box::new(snapshot))),
                Err(e) => notice = Some(format!("{e:#}")),
            }
        }
        // Finish the entire input batch before handing over a private copy.
        // Never publish an invalid draft or write the current scene to disk.
        if std::mem::take(&mut self.start_game)
            && notice.is_none()
            && self.model().playback() == Playback::Editing
            && !self.importing
        {
            ctx.emit(Event::Game(Arc::new(
                self.model().history().scene().clone(),
            )));
        }
        if let Some((id, revision)) = binding
            && notice.is_none()
        {
            match self.model().rust_binding(id, revision) {
                Ok(code) => ctx.emit(Event::RustBinding(code)),
                Err(err) => notice = Some(format!("{err:#}")),
            }
        }
        if let Some(id) = added {
            ctx.emit(Event::AssetAdded(id));
        }
        if let Some(sprite) = prepared {
            ctx.emit(Event::VisualPrepared(sprite));
        }
        if let Some(text) = notice {
            eprintln!("RNKit Studio   {text}");
            ctx.emit(Event::Notice(text));
        }
    }
    fn prepare_frame(&mut self, frame: FrameTime) {
        let e = self.editor.as_mut().unwrap();
        let alpha = self.clock.alpha(e.rate(), frame.alpha);
        e.sample(alpha);
    }
    fn present(&self, d: &mut Draw2D, _: FrameTime) {
        let e = self.model();
        let Some(lens) = e.view_lens() else {
            return;
        };
        if e.rig.mode == ViewMode::Planar {
            d.rect(
                Rect::from_corners(Vec2::ZERO, d.size()),
                Ink::srgb_u8(29, 34, 45),
            );
            if self.grid && e.playback() == Playback::Editing && e.tile_brush().is_none() {
                grid_xy(d, e);
            }
            lens.draw_scene_preview(d, e.player(), e.paint_preview());
            lens.draw_lights(d, e.player());
            lens.draw_particles(d, e.player());
        }
        if e.playback() == Playback::Editing {
            patrol::draw(d, e, lens);
            lights::draw(d, e, lens);
        }
        e.player().draw_ui(d);
        if e.playback() != Playback::Editing {
            if e.playback() == Playback::Paused {
                overlay::paused_collider(d, e, lens);
                if let Some(n) = e.selected().and_then(|id| e.player().node(id)) {
                    joints::draw(d, e, lens, n);
                    links::draw(d, e, lens, n);
                }
            }
            if let Some(id) = e.selected() {
                animator::draw(d, e, id);
                brain::draw(d, e, id);
            }
            overlay::screen(d, e);
            return;
        }
        if e.terrain_brush().is_some() {
            terrain::draw(d, e, lens);
            overlay::orientation(d, e);
            overlay::screen(d, e);
            return;
        }
        if e.tile_brush().is_some() {
            tiles::draw(d, e, lens, self.grid);
            overlay::screen(d, e);
            return;
        }
        if let Some(n) = e.selected().and_then(|id| e.player().node(id)).filter(|n| {
            n.visible && (n.primitive.is_some() || e.player().ui().get(n.id.0).is_none())
        }) {
            overlay::selection(d, e, lens, n);
            joints::draw(d, e, lens, n);
            links::draw(d, e, lens, n);
            animator::draw(d, e, n.id);
        }
        overlay::orientation(d, e);
        if let Some(r) = e.selected_hud_rect() {
            let blue = Ink::srgb_u8(114, 191, 255);
            let tr = vec2(r.max.x, r.min.y);
            let bl = vec2(r.min.x, r.max.y);
            for (a, b) in [(r.min, tr), (tr, r.max), (r.max, bl), (bl, r.min)] {
                d.line(a, b, 1.5, blue);
            }
            d.rounded_rect(Rect::from_center_size(r.max, Vec2::splat(10.)), 2., blue);
        }
        if e.player().nodes().is_empty() && e.rig.frame().is_none_or(|f| f.bounds().width() > 288.)
        {
            let c = d.size() * 0.5;
            d.rounded_rect(
                Rect::from_center_size(c, vec2(288., 60.)),
                10.,
                Ink::srgb_u8(21, 26, 36),
            );
            d.text("Add a shape to start", c, 18., Ink::srgb_u8(213, 228, 236));
        }
        overlay::screen(d, e);
    }
}
impl SceneSource for Viewport {
    fn scene_camera(&self) -> SceneCamera {
        self.model().view_camera()
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.model().player().nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(self.model().player())
    }
}

// Read metadata only when a complete library is published, including
// after opening a saved scene or a successful refresh. Keep current drafts.
fn sync_image_metadata(
    mut session: rnkit_game::bevy::prelude::ResMut<Session<SceneRunner<Viewport>>>,
    images: rnkit_game::bevy::prelude::Res<
        rnkit_game::bevy::prelude::Assets<rnkit_game::bevy::prelude::Image>,
    >,
    sprites: rnkit_game::bevy::prelude::Res<rnkit_game::sprites::SpriteImages>,
) {
    if let Some(editor) = session.game.scene.editor.as_mut() {
        editor.sync_selected_image(|id| {
            let image = images.get(sprites.0.get(id)?)?;
            Some([image.width(), image.height()])
        });
    }
}

fn sync_model_metadata(
    mut session: rnkit_game::bevy::prelude::ResMut<Session<SceneRunner<Viewport>>>,
    models: rnkit_game::bevy::prelude::Res<rnkit_game::streaming::ModelLibrary>,
    mut seen: rnkit_game::bevy::prelude::Local<u64>,
) {
    if *seen == models.revision() {
        return;
    }
    *seen = models.revision();
    let view = &mut session.game.scene;
    let editor = view.editor.as_mut().expect("active viewport");
    editor.sync_model_info(|id| models.info(id).cloned().map(Arc::new));
    view.metadata_changed = true;
}

fn grid_xy(d: &mut Draw2D, e: &Editor) {
    let size = d.size();
    let unit = e.rig.scale * e.rig.frame().map_or(1., |f| f.scale());
    let stride = unit * 2f32.powf((13. / unit).log2().ceil());
    let origin = size * 0.5 + vec2(-e.rig.center.x, e.rig.center.y) * unit;
    for (axis, other, len, full, zero, highlight) in [
        (
            Vec2::X,
            Vec2::Y,
            size.x,
            size.y,
            origin.x,
            Ink::srgb_u8(77, 111, 87),
        ),
        (
            Vec2::Y,
            Vec2::X,
            size.y,
            size.x,
            origin.y,
            Ink::srgb_u8(128, 70, 82),
        ),
    ] {
        let mut pos = zero.rem_euclid(stride);
        for _ in 0..1024 {
            if pos > len {
                break;
            }
            let p = axis * (pos.floor() + 0.5);
            let index = ((pos - zero) / stride).round() as i64;
            let color = if index == 0 {
                highlight
            } else if index % 4 == 0 {
                Ink::srgb_u8(53, 62, 77)
            } else {
                Ink::srgb_u8(36, 42, 55)
            };
            d.line(
                p,
                p + other * full,
                if index == 0 { 1.4 } else { 1. },
                color,
            );
            pos += stride;
        }
    }
}
// Use the scene depth buffer, so the work plane is occluded by real geometry.
// World-aligned subdivisions keep their origin as the camera pans. The outer
// part of each line tapers smoothly into the environment at the horizon.
fn grid_xz(
    game: rnkit_game::bevy::prelude::Res<Session<SceneRunner<Viewport>>>,
    mut lines: rnkit_game::bevy::prelude::Gizmos,
) {
    use rnkit_game::bevy::color::Alpha;
    let viewport = &game.game.scene;
    let e = viewport.model();
    if !viewport.grid || e.rig.mode != ViewMode::Spatial || e.playback() != Playback::Editing {
        return;
    }
    let step = 0.25 * 2f32.powf((e.rig.distance / 8.).log2().floor());
    let center = (e.rig.center / step).round() * step;
    let center = vec3(center.x, 0., center.z);
    let extent = step * 92.;
    let bright = e.player().environment().is_some_and(|air| air.sky);
    for (axis, other, axis_color) in [
        (Vec3::X, Vec3::Z, Ink::srgb_u8(73, 107, 157)),
        (Vec3::Z, Vec3::X, Ink::srgb_u8(159, 78, 91)),
    ] {
        for i in -92i32..=92 {
            let p = center + axis * step * i as f32;
            let index = (p.dot(axis) / step).round() as i64;
            let color = if index == 0 {
                axis_color
            } else if index % 16 == 0 {
                Ink::srgb_u8(65, 76, 92)
            } else if index % 4 == 0 {
                Ink::srgb_u8(49, 57, 72)
            } else {
                Ink::srgb_u8(37, 43, 55)
            };
            let fade = if index % 4 != 0 { 0.5 } else { 1. };
            let distance = (1. - (i as f32 / 92.).powi(2)).max(0.).sqrt();
            // Dark lines weigh more in front of a bright sky.
            let weight = if !bright {
                1.
            } else if index == 0 {
                0.8
            } else {
                0.26
            };
            let alpha = (distance * fade * 1.85 - 0.30f32).clamp(0., 1.) * weight;
            let radius = other * extent * distance * fade;
            let mid = radius * 0.35;
            lines.line(p - mid, p + mid, color.with_alpha(alpha));
            for sign in [-1., 1.] {
                lines.line_gradient(
                    p + mid * sign,
                    p + radius * sign,
                    color.with_alpha(alpha),
                    color.with_alpha(0.),
                );
            }
        }
    }
}
