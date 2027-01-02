//! RNKit Studio's document model. The native host is optional. Scripts and
//! CI can use the same edit, picking, recovery and preview operations.
// The normal RNKit Windows host calls app() on its XAML dispatcher.
// The project checker and ordinary games never link this UI.
#[cfg(any(all(windows, feature = "desktop"), feature = "project-runtime"))]
extern crate self as rnkit_studio;
#[cfg(any(all(windows, feature = "desktop"), feature = "project-runtime"))]
#[cfg_attr(not(feature = "desktop"), allow(dead_code))]
mod launch;
#[cfg(feature = "project-runtime")]
pub mod linked;
#[cfg(all(target_os = "macos", feature = "desktop", feature = "project-runtime"))]
mod macos_launch;
#[cfg(all(
    feature = "desktop",
    any(windows, all(target_os = "macos", feature = "project-runtime"))
))]
mod ui;
#[cfg(all(
    feature = "desktop",
    any(windows, all(target_os = "macos", feature = "project-runtime"))
))]
mod viewport;
#[cfg(all(windows, feature = "desktop", feature = "project-runtime"))]
#[allow(dead_code)] // Only the prebuilt companion host is used from the library.
mod windows_launch;
#[cfg(all(windows, feature = "desktop"))]
pub use ui::app;
// With this feature the linked library already owns the Mac UI. Share
// that implementation with the regular Studio binary in a combined build.
#[cfg(all(target_os = "macos", feature = "desktop", feature = "project-runtime"))]
#[doc(hidden)]
pub use ui::run as run_mac_editor;

mod binding;
pub use binding::RustBinding;
mod animator;
mod camera;
mod components;
mod gesture;
mod handles;
mod hud;
mod inspection;
pub mod start;
pub use animator::{AnimatorEdit, AnimatorPanel, PartPanel, StateLine, TransitionLine};
mod light;
pub use inspection::{LiveBody, LiveInspection, LiveModel, LivePatrol};
mod patrol;
mod patrol_preview;
pub use hud::ObjectPreset;
pub use patrol_preview::{FloorLeg, FloorPreview, PatrolLeg, PatrolPreview};
mod character;
pub mod keymap;
mod model;
mod screen;
mod script;
pub use script::{CutBar, Script, ScriptKind, StoryFile, check_story, cut_bars, move_cut};
mod sprite;
mod surface;
mod terrain;
mod tiles;
pub use terrain::{TerrainAction, TerrainBrush, TerrainPanel};
pub use tiles::{MapKind, TileAction, TileBrush, TilePanel, TileShelf};
mod transform;
pub use handles::{PlaneHandle, RectHandle, RotationRing};
pub use transform::{Axis, TransformInput, TransformStatus};
mod prefabs;
mod project;
mod recovery;
use anyhow::{Context, Result, bail, ensure};
pub use camera::{Rig, ViewMode};
pub use gesture::Tool;
pub use project::Project;
use rnkit_game::{
    bevy::math::{EulerRot, Quat},
    prelude::*,
    scene::*,
};
pub use screen::{ScreenPreset, ScreenPreview};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformProperty {
    Location,
    Rotation,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Playback {
    Editing,
    Playing,
    Paused,
}

/// One inspector submit is one history entry. The captured ID and revision
/// protect a delayed UI callback from modifying a newly selected object.
#[derive(Clone, Debug, PartialEq)]
pub struct Inspector {
    pub id: NodeId,
    pub revision: u64,
    pub name: String,
    pub position: Vec3,
    pub degrees: Vec3,
    pub scale: Vec3,
    pub primitive: Option<Primitive>,
    pub velocity: Option<Velocity>,
    pub sound: Option<SoundSource>,
    pub sprite_image: Option<AssetId>,
    pub model_asset: Option<AssetId>,
    model_info: Option<std::sync::Arc<rnkit_game::assets::ModelInfo>>,
    pub listener: bool,
    pub parent: Option<NodeId>,
    pub visible: bool,
    components: Option<components::Components>,
    body_space: BodySpace,
    character_body: Body,
    default_character: Character,
    patrol_note: Option<String>,
}

pub struct Editor {
    pub project: Project,
    history: SceneHistory,
    registry: ComponentRegistry,
    inspector_catalog: std::sync::Arc<ComponentCatalog>,
    editing: ScenePlayer,
    guides: patrol_preview::Guides,
    image_sizes: std::collections::BTreeMap<AssetId, [u32; 2]>,
    model_files: std::collections::BTreeMap<AssetId, std::sync::Arc<rnkit_game::assets::ModelInfo>>,
    live: Option<ScenePlayer>,
    saved_rig: Option<Rig>,
    // Browsing the hierarchy while playing must not modify the authored
    // selection or any undo/redo entry.
    preview_selection: Option<NodeId>,
    state: Playback,
    rate: TickRate,
    pub rig: Rig,
    pub tool: Tool,
    pub snap: bool,
    paint: tiles::Paint,
    shaping: terrain::Shaping,
    drag: Option<gesture::Drag>,
    hud_drag: Option<hud::HudDrag>,
    transform: Option<transform::Session>,
    recovery: Option<recovery::Recovery>,
    pub warning: Option<String>,
}
impl Editor {
    pub fn open(project: Project, mode: ViewMode, rate: TickRate) -> Result<Self> {
        let mut history = project.history()?;
        let first = history.scene().roots().next();
        history.select(first)?;
        let mut registry = ComponentRegistry::builtins();
        registry.set_catalog(project.catalog.clone())?;
        let inspector_catalog = std::sync::Arc::new(project.catalog.with_builtins()?);
        let editing = ScenePlayer::load(history.scene(), rate, &registry, true)?;
        Ok(Self {
            project,
            registry,
            inspector_catalog,
            history,
            editing,
            guides: Default::default(),
            image_sizes: Default::default(),
            model_files: Default::default(),
            live: None,
            saved_rig: None,
            preview_selection: None,
            state: Playback::Editing,
            rate,
            rig: Rig::new(mode),
            tool: Tool::Move,
            snap: true,
            paint: Default::default(),
            shaping: Default::default(),
            drag: None,
            hud_drag: None,
            transform: None,
            recovery: None,
            warning: None,
        })
    }
    /// Includes engine-owned component forms as well as the project catalog.
    pub fn inspector_catalog(&self) -> &ComponentCatalog {
        &self.inspector_catalog
    }
    pub fn history(&self) -> &SceneHistory {
        &self.history
    }
    /// Older sessions can leave a completed recovery file alongside a
    /// regular save. Only advertise it when its document actually differs.
    pub fn has_draft(&self) -> bool {
        self.project.recovery.is_file()
            && SceneDocument::load(&self.project.recovery)
                .map_or(true, |doc| &doc != self.history.scene())
    }
    pub fn selected(&self) -> Option<NodeId> {
        if self.live.is_some() {
            self.preview_selection
        } else {
            self.history.selected()
        }
    }
    pub fn playback(&self) -> Playback {
        self.state
    }
    pub fn player(&self) -> &ScenePlayer {
        self.live.as_ref().unwrap_or(&self.editing)
    }
    /// Controls are scoped to the active play world. A 3D pilot never
    /// steals editing shortcuts in a 2D preview.
    pub fn play_character(&self) -> Option<NodeId> {
        self.live.as_ref()?.local_character(match self.rig.mode {
            ViewMode::Planar => BodySpace::Planar,
            ViewMode::Spatial => BodySpace::Spatial,
        })
    }
    pub fn view_camera(&self) -> SceneCamera {
        let camera = self.rig.camera();
        self.live
            .as_ref()
            .map_or(camera, |p| p.follow_camera(camera))
    }
    pub fn view_lens(&self) -> Option<SceneLens> {
        if self.live.is_none() {
            self.rig.lens()
        } else {
            self.view_camera().lens(self.rig.size)
        }
    }
    fn begin_preview(&mut self, player: &ScenePlayer) {
        if player.physics_stats().is_some_and(|s| s.characters > 0) {
            self.saved_rig = Some(self.rig);
        }
        self.preview_selection = self.history.selected();
        self.history.start_play();
    }
    pub fn rate(&self) -> TickRate {
        self.rate
    }
    pub fn sample(&mut self, alpha: f32) {
        if let Some(live) = self.live.as_mut() {
            live.interpolate(if self.state == Playback::Playing {
                alpha
            } else {
                1.
            });
        }
    }
    fn require_edit(&self) -> Result<()> {
        ensure!(
            self.state == Playback::Editing,
            "Stop playback before editing"
        );
        Ok(())
    }
    fn id(&self) -> Result<NodeId> {
        self.selected().context("Select a node first")
    }
    pub fn select(&mut self, id: Option<NodeId>) -> Result<()> {
        self.cancel_drag();
        if let Some(live) = &self.live {
            if let Some(id) = id {
                self.history.scene().node(id)?;
                ensure!(live.node(id).is_some(), "Not present in the preview");
            }
            self.preview_selection = id;
        } else {
            if self.selected() != id {
                self.finish_painting();
            }
            self.history.select(id)?;
        }
        Ok(())
    }
    /// Original authoring data for the active selection, including when
    /// browsing a read-only preview. Runtime poses live in player().
    pub fn inspect(&self) -> Result<Option<Inspector>> {
        let Some(id) = self.selected() else {
            return Ok(None);
        };
        let n = self.history.scene().node(id)?;
        let (x, y, z) = n.local.rotation.to_euler(EulerRot::XYZ);
        let body_space = self
            .editing
            .body(id)
            .map(|b| b.settings().space)
            .unwrap_or_else(|| {
                if self.rig.mode == ViewMode::Planar
                    || n.components.contains_key(TileMap2D::KEY)
                    || n.components.contains_key(Sprite2D::KEY)
                        && !n.components.contains_key(Model3D::KEY)
                {
                    BodySpace::Planar
                } else {
                    BodySpace::Spatial
                }
            });
        let character = character::character(body_space);
        Ok(Some(Inspector {
            id,
            patrol_note: self.patrol_note(),
            revision: self.history.revision(),
            body_space,
            character_body: self.fit_character(id, body_space),
            default_character: if self
                .editing
                .local_character(body_space)
                .is_some_and(|other| other != id)
            {
                character.scripted()
            } else {
                character
            },
            name: n.name.clone(),
            position: n.local.translation,
            degrees: vec3(x, y, z) * 180. / std::f32::consts::PI,
            scale: n.local.scale,
            primitive: n.read(Primitive::KEY)?,
            sprite_image: self
                .editing
                .sprite(id)
                .map(|sprite| sprite.image.id.clone()),
            model_asset: self.editing.model(id).map(|model| model.asset.id.clone()),
            model_info: self
                .editing
                .model(id)
                .and_then(|model| self.model_files.get(&model.asset.id))
                .cloned(),
            velocity: n.read(Velocity::KEY)?,
            sound: n.read(SoundSource::KEY)?,
            listener: n.components.contains_key(SoundListener::KEY),
            parent: n.parent(),
            visible: n.visible,
            components: components::Components::capture(&self.inspector_catalog, n),
        }))
    }
    pub fn apply(&mut self, p: Inspector) -> Result<()> {
        ensure!(
            Some(p.id) == self.selected() && p.revision == self.history.revision(),
            "Inspector selection has changed"
        );
        ensure!(
            p.degrees.is_finite() && p.position.is_finite() && p.scale.is_finite(),
            "Enter finite numbers"
        );
        let original = self.inspect()?.context("Select an object first")?;
        if p == original {
            return Ok(());
        }
        if p.sound != original.sound
            && let Some(src) = &p.sound
        {
            src.validate().map_err(anyhow::Error::msg)?;
            self.project
                .sound_paths(std::iter::once(src.clip.id.clone()))?;
        }
        let grid_size = p
            .sprite_image
            .as_ref()
            .and_then(|id| self.image_sizes.get(id))
            .copied();
        let old_listener = self.editing.sound_listener();
        let angles = p.degrees * std::f32::consts::PI / 180.;
        let points = self.bake_collision(&original, &p)?;
        self.edit("Edit properties", |e| {
            p.apply_components(&original, e)?;
            if let Some(mesh) = points {
                let node = e.node(p.id)?;
                let (size, center) = mesh.extent();
                for key in [Body::KEY, rnkit_game::scene::Collider::KEY] {
                    if let Some(shape) = node.components.get_mut(key) {
                        let flat = shape.get("space").and_then(|v| v.as_str()) != Some("3d");
                        shape["size"] = serde_json::to_value(size)?;
                        shape["offset"] = serde_json::to_value(if key == Body::KEY && flat {
                            center.with_z(0.)
                        } else {
                            center
                        })?;
                    }
                }
                node.set(rnkit_game::scene::CollisionMesh::KEY, mesh)?;
            }
            let shape = |key| p.field_value(key, "shape").and_then(|v| v.as_str());
            if !matches!(
                shape(Body::KEY).or_else(|| shape(rnkit_game::scene::Collider::KEY)),
                Some("hull" | "mesh")
            ) {
                let node = e.node(p.id)?;
                node.components
                    .remove(rnkit_game::scene::CollisionMesh::KEY);
            }
            original.bind_model_changes(&p, e)?;
            if let Some(size) = grid_size
                && ["columns", "rows"].iter().any(|key| {
                    original.field_value(Sprite2D::KEY, key) != p.field_value(Sprite2D::KEY, key)
                })
                && let Some(s) = e.node(p.id)?.read::<Sprite2D>(Sprite2D::KEY)?
            {
                sprite::check_grid(&s.image.id, size, s.columns, s.rows)
                    .map_err(|msg| SceneError::Component(p.id, msg))?;
            }
            if p.listener
                && let Some(other) = old_listener
                && other != p.id
            {
                e.node(other)?.components.remove(SoundListener::KEY);
            }
            let node = e.node(p.id)?;
            node.name = p.name;
            node.local = LocalTransform {
                translation: p.position,
                scale: p.scale,
                // Round-tripping Euler angles may change the quaternion even
                // when the user edited only the name or a material.
                rotation: if p.degrees == original.degrees {
                    node.local.rotation
                } else {
                    Quat::from_euler(EulerRot::XYZ, angles.x, angles.y, angles.z)
                },
            };
            node.visible = p.visible;
            if let Some(shape) = p.primitive {
                node.set(Primitive::KEY, shape)?;
            } else {
                node.components.remove(Primitive::KEY);
            }
            if let Some(velocity) = p.velocity {
                node.set(Velocity::KEY, velocity)?;
            } else {
                node.components.remove(Velocity::KEY);
            }
            if let Some(source) = p.sound {
                node.set(SoundSource::KEY, source)?;
            } else {
                node.components.remove(SoundSource::KEY);
            }
            if p.listener {
                node.set(SoundListener::KEY, SoundListener {})?;
            } else {
                node.components.remove(SoundListener::KEY);
            }
            e.reparent(p.id, p.parent, Preserve::Local)
        })
    }
    fn queue_recovery(&mut self) {
        if self.recovery.is_none() {
            match recovery::Recovery::open(&self.project.recovery) {
                Ok(queue) => self.recovery = Some(queue),
                Err(e) => {
                    self.warning = Some(format!("Recovery unavailable ({e})"));
                    return;
                }
            }
        }
        self.recovery.as_ref().unwrap().submit(self.history.scene());
    }
    pub fn flush_recovery(&self) -> Result<()> {
        if let Some(r) = &self.recovery {
            r.flush()?;
        }
        Ok(())
    }
    /// Validate both document invariants and the playable component schema
    /// before committing any mutation or clearing the redo history.
    pub fn edit<T>(
        &mut self,
        label: &str,
        op: impl FnOnce(&mut Edit) -> SceneResult<T>,
    ) -> Result<T> {
        self.require_edit()?;
        self.cancel_drag();
        let rate = self.rate;
        let before = self.history.revision();
        let (value, world) = self.history.edit(label, |e| {
            let value = op(e)?;
            let world = ScenePlayer::load(e.document(), rate, &self.registry, true)?;
            Ok((value, world))
        })?;
        if self.history.revision() != before {
            self.editing = world;
            self.queue_recovery();
        }
        Ok(value)
    }
    pub fn add(&mut self, shape: Option<Shape>, child: bool) -> Result<NodeId> {
        let parent = if child { Some(self.id()?) } else { None };
        let name = shape.map_or_else(|| "Group".into(), |s| format!("{s:?}"));
        let n = self.history.scene().nodes().len();
        let color = PALETTE[n % PALETTE.len()];
        let origin = if parent.is_some() {
            Vec3::ZERO
        } else {
            self.rig.center
        };
        let offset = match (n + 1) % 5 {
            0 => 2.,
            1 => 0.,
            2 => 1.,
            3 => -1.,
            _ => -2.,
        };
        self.edit("Create node", |e| {
            let id = e.insert(format!("{name} {}", n + 1), parent)?;
            let node = e.node(id)?;
            node.local.translation = origin + Vec3::X * (offset * 1.25);
            if let Some(shape) = shape {
                node.set(Primitive::KEY, Primitive::new(shape, color))?;
            }
            e.select(Some(id));
            Ok(id)
        })
    }
    pub fn duplicate(&mut self) -> Result<NodeId> {
        let id = self.id()?;
        self.edit("Duplicate", |e| {
            let new = character::duplicate(e, id)?;
            let node = e.node(new)?;
            node.name.push_str(" copy");
            node.local.translation.x += 1.25;
            Ok(new)
        })
    }
    pub fn delete(&mut self) -> Result<usize> {
        let id = self.id()?;
        self.edit("Delete subtree", |e| e.delete(id))
    }
    pub fn reparent(&mut self, parent: Option<NodeId>) -> Result<()> {
        let id = self.id()?;
        self.edit("Change parent", |e| e.reparent(id, parent, Preserve::World))
    }
    pub fn transform(&mut self, id: NodeId, local: LocalTransform) -> Result<()> {
        self.edit("Transform", |e| {
            e.node(id)?.local = local;
            Ok(())
        })
    }
    /// Clear one local channel without decomposing the world matrix, changing
    /// ancestry, or rewriting the other two channels through Euler angles.
    pub fn clear_transform(&mut self, property: TransformProperty) -> Result<()> {
        let id = self.id()?;
        let label = match property {
            TransformProperty::Location => "Clear location",
            TransformProperty::Rotation => "Clear rotation",
            TransformProperty::Scale => "Clear scale",
        };
        self.edit(label, |e| {
            let local = &mut e.node(id)?.local;
            match property {
                TransformProperty::Location => local.translation = Vec3::ZERO,
                TransformProperty::Rotation => local.rotation = Quat::IDENTITY,
                TransformProperty::Scale => local.scale = Vec3::ONE,
            }
            Ok(())
        })
    }
    pub fn toggle_visibility(&mut self) -> Result<()> {
        let id = self.id()?;
        self.edit("Toggle visibility", |e| {
            let n = e.node(id)?;
            n.visible = !n.visible;
            Ok(())
        })
    }
    pub fn undo(&mut self) -> Result<()> {
        self.swap(false)
    }
    pub fn redo(&mut self) -> Result<()> {
        self.swap(true)
    }
    fn swap(&mut self, redo: bool) -> Result<()> {
        self.require_edit()?;
        self.cancel_drag();
        if redo {
            self.history.redo()?;
        } else {
            self.history.undo()?;
        }
        self.editing = ScenePlayer::load(self.history.scene(), self.rate, &self.registry, true)?;
        self.queue_recovery();
        Ok(())
    }
    pub fn save(&mut self) -> Result<()> {
        self.require_edit()?;
        self.cancel_drag();
        self.project.verify_catalog()?;
        self.project.validate_document(self.history.scene())?;
        self.history.save(&self.project.file)?;
        Ok(())
    }
    pub fn save_copy(&self, path: &Path) -> Result<()> {
        self.require_edit()?;
        self.project.verify_catalog()?;
        self.project.validate_document(self.history.scene())?;
        SceneHistory::new(self.history.scene().clone())?.save(path)?;
        Ok(())
    }
    pub fn recover(&mut self, path: &Path) -> Result<()> {
        self.require_edit()?;
        self.cancel_drag();
        self.flush_recovery()?;
        let draft = SceneDocument::load(path)?;
        self.project.validate_document(&draft)?;
        let player = ScenePlayer::load(&draft, self.rate, &self.registry, true)?;
        self.history.restore(draft)?;
        self.editing = player;
        self.queue_recovery();
        Ok(())
    }
    pub fn export_prefab(&self) -> Result<PathBuf> {
        self.require_edit()?;
        let id = self.id()?;
        let path = self.project.prefab_path(id)?;
        self.project
            .export_new(&path, &Prefab::capture(self.history.scene(), id)?)?;
        Ok(path)
    }
    pub fn add_prefab(&mut self, path: &Path, parent: Option<NodeId>) -> Result<NodeId> {
        let prefab = Prefab::load(path)?;
        self.edit("Instantiate prefab", |e| {
            let instance = e.instantiate(&prefab, parent)?;
            e.node(instance.root)?.local.translation.x += 1.25;
            Ok(instance.root)
        })
    }
    pub fn play(&mut self) -> Result<()> {
        self.cancel_drag();
        if self.live.is_none() {
            let player = ScenePlayer::load(self.history.scene(), self.rate, &self.registry, true)?;
            self.begin_preview(&player);
            if self.warning.is_none() {
                self.warning = self.player_warning(&player)?;
            }
            self.live = Some(player);
        }
        self.state = Playback::Playing;
        Ok(())
    }
    pub fn pause(&mut self) -> Result<()> {
        let Some(live) = self.live.as_mut() else {
            bail!("Start playback first");
        };
        if self.state == Playback::Playing && !live.ui().is_empty() {
            // A button can arrive between two preview ticks. Pausing cancels
            // uncommitted edges and held sticks before the first Step.
            let mut ui = live.ui_mut();
            ui.begin_tick();
            ui.cancel_all();
        }
        self.state = Playback::Paused;
        live.interpolate(1.);
        Ok(())
    }
    pub fn advance(&mut self, input: Input) {
        if self.state == Playback::Playing
            && let Some(live) = self.live.as_mut()
        {
            live.step(input);
        }
    }
    pub fn step(&mut self, input: Input) -> Result<()> {
        if self.live.is_none() {
            self.play()?;
        }
        self.pause()?;
        if let Some(live) = self.live.as_mut() {
            live.step(input);
        }
        Ok(())
    }
    /// Rebuild the first five seconds from the authored scene, using neutral
    /// input. Never use the current preview as a baseline. A rejected seek
    /// leaves the document, live world, and playback state untouched.
    pub fn seek_preview(&mut self, tick: u64) -> Result<()> {
        let limit = u64::from(self.rate.hz()) * 5;
        ensure!(tick <= limit, "Preview range is 0–{limit} ticks");
        let nodes = self.history.scene().nodes().len() as u64;
        ensure!(
            nodes.saturating_mul(tick) <= 250_000,
            "This preview is too large to seek interactively. Use playback or step."
        );
        let mut live = ScenePlayer::load(self.history.scene(), self.rate, &self.registry, true)?;
        for _ in 0..tick {
            live.step(Input::default());
        }
        live.interpolate(1.);
        self.cancel_drag();
        if self.live.is_none() {
            self.begin_preview(&live);
        }
        self.live = Some(live);
        self.state = Playback::Paused;
        Ok(())
    }
    pub fn stop(&mut self) {
        if let Some(original) = self.saved_rig.take() {
            self.cancel_drag();
            self.rig = Rig {
                size: self.rig.size,
                screen: self.rig.screen,
                ..original
            };
        }
        self.live = None;
        self.preview_selection = None;
        self.history.stop_play();
        self.state = Playback::Editing;
    }
}
pub const PALETTE: [[u8; 3]; 8] = [
    [73, 198, 182],
    [124, 152, 255],
    [244, 150, 98],
    [225, 184, 94],
    [180, 137, 243],
    [250, 112, 133],
    [104, 142, 175],
    [203, 212, 222],
];
