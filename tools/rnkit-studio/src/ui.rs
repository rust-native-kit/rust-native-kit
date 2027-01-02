//! Studio workspace. The game view is a permanent sibling of the optional
//! panels. All edits, including shortcuts, go through the viewport's queue.
use crate::viewport::{Command, Event, Snapshot, TreeRow, Viewport};
use anyhow::{Context, Result, ensure};

use rnkit_game::{
    prelude::{GameHandle, RenderMode, Vec3, game_view},
    scene::{NodeId, Shape, Velocity},
};
use rnkit_studio::{
    Editor, Inspector, PALETTE, Playback, ScreenPreset, ScreenPreview, Tool, ViewMode,
};
use rust_native::prelude::*;
use std::collections::{BTreeSet, VecDeque};
#[path = "ui/actions.rs"]
mod actions;
#[path = "ui/animator.rs"]
mod animator;
#[path = "ui/brain.rs"]
mod brain;
#[path = "ui/chrome.rs"]
mod chrome;
#[path = "ui/components.rs"]
mod components;
#[path = "ui/dock.rs"]
mod dock;
#[path = "ui/form.rs"]
mod form;
#[path = "ui/game.rs"]
mod game;
#[path = "ui/glyph.rs"]
mod glyph;
#[path = "ui/input.rs"]
mod input;
#[path = "ui/inspector.rs"]
mod inspector;
#[path = "ui/keymap.rs"]
mod keymap;
#[path = "ui/layout.rs"]
mod layout;
#[path = "ui/live.rs"]
mod live;
#[path = "ui/outliner.rs"]
mod outliner;
#[path = "ui/parent.rs"]
mod parent;
#[path = "ui/platform.rs"]
mod platform;
#[cfg(feature = "project-runtime")]
#[path = "ui/profiler.rs"]
mod profiler;
#[path = "ui/references.rs"]
mod references;
#[cfg(feature = "window-check")]
#[path = "ui/runtime_check.rs"]
mod runtime_check;
#[cfg_attr(feature = "project-runtime", allow(dead_code))]
#[path = "ui/start.rs"]
mod start;
#[path = "ui/story.rs"]
mod story;
#[path = "ui/terrain.rs"]
mod terrain;
#[path = "ui/tiles.rs"]
mod tiles;
use form::{Form, Triple};
use glyph::{Glyph, dynamic, glyph, shape_icon};

// Surfaces are ordered by elevation. Axis colors are shared with the renderer.
const FRAME: Color = Color::rgb(18, 19, 23);
const WELL: Color = Color::rgb(25, 27, 32);
const PANEL: Color = Color::rgb(34, 36, 42);
const BAR: Color = Color::rgb(41, 44, 51);
const TILE: Color = Color::rgb(53, 57, 66);
const HOVER: Color = Color::rgb(66, 72, 84);
const ACTIVE: Color = Color::rgb(55, 83, 119);
const WARM: Color = Color::rgb(85, 65, 47);
const INK: Color = Color::rgb(235, 238, 244);
const TEXT: Color = Color::rgb(202, 208, 219);
const QUIET: Color = Color::rgb(154, 163, 180);
const MUTED: Color = Color::rgb(110, 119, 135);
const BLUE: Color = Color::rgb(143, 193, 255);
const AMBER: Color = Color::rgb(255, 181, 100);
const MINT: Color = Color::rgb(107, 222, 178);
const DANGER: Color = Color::rgb(255, 132, 129);
const RED_X: Color = Color::rgb(251, 119, 129);
const GREEN_Y: Color = Color::rgb(149, 214, 117);
const BLUE_Z: Color = Color::rgb(112, 171, 255);
type Sender = GameHandle<Command>;
type Check = Box<
    dyn FnOnce(
        State<Snapshot>,
        State<u64>,
        State<String>,
        State<String>,
        rnkit_game::GameView<Viewport>,
    ) -> rnkit_game::GameView<Viewport>,
>;
#[cfg(windows)]
pub fn app() -> impl View {
    app_with(None)
}
#[cfg(all(windows, feature = "project-runtime"))]
pub fn app_linked<S: rnkit_game::GameScene, E: std::fmt::Display + 'static>(
    load: rnkit_studio::linked::Loader<S, E>,
) -> impl View {
    app_with(Some(game::factory(load)))
}
#[cfg(windows)]
fn app_with(factory: Option<game::Factory>) -> impl View {
    use crate::launch::{Options, prepare};
    use clap::Parser;
    fn open(factory: Option<game::Factory>) -> Result<rust_native::Node> {
        let options = Options::try_parse()?;
        ensure!(
            !options.check && !options.build_host,
            "Use the Studio launcher for build and check commands"
        );
        #[cfg(feature = "project-runtime")]
        let play = options.play;
        #[cfg(not(feature = "project-runtime"))]
        let play = false;
        ensure!(
            !play || factory.is_some(),
            "Use --with-game to launch this project"
        );
        // An icon opens it without any arguments.
        if options.start || std::env::args_os().len() == 1 {
            return Ok(start::window(crate::launch::editor).into_node());
        }
        let editor = prepare(options)?.context("Missing Studio project")?;
        let initial = Snapshot::initial(&editor)?;
        Ok(workspace(editor, initial, None, factory, play).into_node())
    }
    open(factory).unwrap_or_else(|e| {
        let message = format!("Unable to open the Studio project\n{e:#}");
        eprintln!("{message}");
        col! {headline("RNKit Studio"), text(message).foreground(DANGER)}
            .padding(24)
            .gap(16)
            .fill_width()
            .fill_height()
            .background(FRAME)
            .into_node()
    })
}
#[cfg(target_os = "macos")]
#[cfg_attr(feature = "project-runtime", allow(dead_code))]
pub fn run(editor: Editor) -> Result<()> {
    run_with_check(editor, None)
}
#[cfg(target_os = "macos")]
#[cfg_attr(feature = "project-runtime", allow(dead_code))]
pub fn run_with_check(editor: Editor, check: Option<Check>) -> Result<()> {
    run_with(editor, check, None, false)
}
#[cfg(all(target_os = "macos", feature = "project-runtime"))]
pub fn run_linked<S: rnkit_game::GameScene, E: std::fmt::Display + 'static>(
    editor: Editor,
    load: rnkit_studio::linked::Loader<S, E>,
    play: bool,
) -> Result<()> {
    run_with(editor, None, Some(game::factory(load)), play)
}
#[cfg(target_os = "macos")]
fn run_with(
    editor: Editor,
    check: Option<Check>,
    factory: Option<game::Factory>,
    play: bool,
) -> Result<()> {
    let initial = Snapshot::initial(&editor)?;
    rust_native::macos::run_with_window(
        "RNKit Studio",
        rust_native::WindowOptions {
            size: Some((1420, 864)),
            min_size: Some((880, 620)),
            ..Default::default()
        },
        move || workspace(editor, initial, check, factory, play),
    )
    .map_err(|e| anyhow::anyhow!("Open Studio window ({e:?})"))?;
    Ok(())
}

/// The views of Studio without a project.
#[cfg(target_os = "macos")]
#[allow(dead_code)]
pub fn start_page(load: start::Open) -> impl View {
    start::window(load)
}

/// Studio without a project.
#[cfg(target_os = "macos")]
#[cfg_attr(feature = "project-runtime", allow(dead_code))]
pub fn run_start(load: start::Open) -> Result<()> {
    rust_native::macos::run_with_window(
        "RNKit Studio",
        rust_native::WindowOptions {
            size: Some(start::SIZE),
            min_size: Some((880, 620)),
            ..Default::default()
        },
        move || start::window(load),
    )
    .map_err(|e| anyhow::anyhow!("Open Studio window ({e:?})"))?;
    Ok(())
}

fn separator() -> impl View {
    view().background(FRAME).width(1).height(19)
}
fn line() -> impl View {
    view().background(FRAME).height(1).fill_width()
}
fn label(value: &'static str) -> Text {
    text(value)
        .font_size(12)
        .foreground(TEXT)
        .text_align(TextAlign::Start)
}
fn headline(value: &'static str) -> Text {
    label(value)
        .font_weight(FontWeight::Semibold)
        .foreground(INK)
}
fn small(value: &'static str) -> Text {
    label(value).foreground(QUIET).font_size(11)
}
fn control(b: Button) -> Button {
    b.padding(0)
        .height(26)
        .background(TILE)
        .foreground(INK)
        .radius(4)
        .hovered(|s| s.background(HOVER))
        .pressed(|s| s.background(ACTIVE))
        .disabled(|s| s.foreground(QUIET).opacity(0.48))
}
fn named(b: Button, title: &'static str) -> Button {
    platform::tip(b.label(title), title)
}
fn caption(title: &'static str) -> Button {
    named(
        control(button(
            text(title).font_size(12).font_weight(FontWeight::Medium),
        )),
        title,
    )
}
fn icon(title: &'static str, symbol: Glyph) -> Button {
    named(
        control(button(glyph(symbol, 16, TEXT)))
            .width(27)
            .background(PANEL),
        title,
    )
}
fn labeled(title: &'static str, symbol: Glyph, tint: Color) -> Button {
    named(
        control(button(
            row! {
                glyph(symbol,15,tint),
                text(title).font_weight(FontWeight::Medium).font_size(12)
            }
            .gap(5),
        )),
        title,
    )
}
fn entry(value: State<String>) -> TextField {
    text_field()
        .value(value)
        .padding(4)
        .font_size(12)
        .foreground(INK)
        .background(WELL)
        .radius(4)
        .height(25)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Project,
    Console,
    Timeline,
}

#[derive(Clone, Copy)]
struct Ui {
    game: game::Slot,
    panels: layout::Panels,
    keys: actions::Keys,
    sender: State<Sender>,
    hover: State<crate::viewport::Hover>,
    snapshot: State<Snapshot>,
    notice: State<String>,
    status: State<String>,
    outliner: outliner::Outliner,
    tick: State<u64>,
    live: State<Option<rnkit_studio::LiveInspection>>,
    collapsed: State<BTreeSet<NodeId>>,
    filter: State<String>,
    prefab: State<usize>,
    asset: State<usize>,
    /// The story file in the Inspector.
    story: State<usize>,
    search: State<String>,
    form: Form,
    tile_fields: tiles::Fields,
    terrain_fields: terrain::Fields,
    maximized: State<bool>,
    dock: State<bool>,
    tab: State<Tab>,
    log: State<VecDeque<String>>,
}
impl Ui {
    /// Only operations that replace the form or consume the document need
    /// to commit it. Camera motion and harmless UI changes leave it alone.
    fn pending(self) -> Result<Option<Inspector>> {
        if !self.selected() {
            return Ok(None);
        }
        let Some(before) = self.snapshot.with(|v| v.form.clone()) else {
            return Ok(None);
        };
        let mut draft = self.form.parse(before.clone())?;
        if let Some(custom) = self.form.custom {
            self.snapshot.with(|s| custom.read(&mut draft, &s.tree))?;
        }
        if draft.parent != before.parent
            && let Some(parent) = draft.parent
        {
            let tree = self.snapshot.with(|s| s.tree.clone());
            let mut next = Some(parent);
            for row in tree.iter().rev() {
                if Some(row.id) != next {
                    continue;
                }
                ensure!(
                    row.id != draft.id,
                    "Parent cannot be a descendant of this object"
                );
                next = row.parent;
                if next.is_none() {
                    break;
                }
            }
            ensure!(next.is_none(), "Parent #{} does not exist", parent.0);
        }
        Ok((draft != before).then_some(draft))
    }
    fn has_pending(self) -> bool {
        !matches!(self.pending(), Ok(None))
    }
    fn reset_form(self) {
        let form = self.snapshot.with(|s| s.form.clone());
        self.form.reset(form.as_ref());
    }
    fn send(self, mut cmd: Command) {
        use Command::*;
        if self.game.active() {
            return;
        }
        if matches!(cmd, Undo | Redo | Recover) && self.has_pending() {
            if matches!(cmd, Undo) {
                self.reset_form();
                self.report("Discarded unapplied inspector changes".into());
            } else {
                self.report("Apply or reset inspector changes first.".into());
            }
            return;
        }
        if matches!(
            cmd,
            Save | Copy
                | Play
                | RunGame
                | Step
                | Seek(_)
                | Visibility
                | Visible(_)
                | Reparent(..)
                | ClearSelection
                | Select(_)
                | Add(..)
                | RequestVisual(..)
                | Preset(_)
                | Tiles(..)
                | Terrain(..)
                | Duplicate
                | ClearTransform(_)
                | DuplicateMove(_)
                | Delete
                | Begin(..)
                | Reveal
                | Export
                | Insert(_)
                | Link(_)
                | Sync
                | Unlink
        ) {
            match self.pending() {
                Ok(Some(draft)) => cmd = WithChanges(Box::new(draft), Box::new(cmd)),
                Ok(None) => {}
                Err(e) => {
                    self.keys.prompt.set(None);
                    self.report(format!("{e:#}"));
                    return;
                }
            }
        }
        self.enqueue(cmd);
    }
    fn enqueue(self, cmd: Command) -> bool {
        if self.game.active() {
            return false;
        }
        if self.sender.with(|h| h.try_send(cmd).is_err()) {
            self.keys.prompt.set(None);
            self.report("Viewport is unavailable or busy. Retry the command.".into());
            false
        } else {
            true
        }
    }
    fn report(self, message: String) {
        self.log.update(|v| {
            if v.len() >= 128 {
                v.pop_front();
            }
            v.push_back(message.clone());
        });
        self.notice.set(message);
    }
    fn editing(self) -> bool {
        self.snapshot.with(|s| s.state == Playback::Editing)
    }
    fn selected(self) -> bool {
        self.snapshot
            .with(|s| s.form.is_some() && s.state == Playback::Editing)
    }
    fn receive(self, event: Event) {
        match event {
            Event::Status(s) => {
                self.status.set_if_changed(s);
            }
            Event::Live(tick, live) => {
                if self.snapshot.with(|s| {
                    s.state == Playback::Playing
                        && live.is_none_or(|v| s.form.as_ref().is_some_and(|p| p.id == v.id))
                }) {
                    // Keep timeline, footer and inspector on one simulation sample.
                    self.tick.set_if_changed(tick);
                    self.live.set_if_changed(live);
                }
            }
            Event::Notice(n) => self.report(n),
            Event::RustBinding(code) => {
                if self.has_pending() {
                    self.report("Apply or reset inspector changes before copying.".into());
                } else {
                    let hint = if code.uses_id {
                        "Copied by ID. Rename same-name siblings for a stable path."
                    } else {
                        "Copied. Paste in ProjectScene::from_document after creating player."
                    };
                    self.report(format!("{hint}  {}", code.declaration));
                    rust_native::device::clipboard::copy(code.declaration);
                }
            }
            Event::Game(doc) => self.game.open(self, doc),
            Event::VisualPrepared(sprite) => {
                if self.has_pending() || !self.editing() || self.game.active() {
                    self.report(
                        "Asset ready. Finish edits and choose Place or Assign again.".into(),
                    );
                } else {
                    self.send(Command::PlaceVisual(sprite));
                }
            }
            Event::AssetAdded(id) => {
                // Show the new entry without touching the draft or selection.
                self.tab.set(Tab::Project);
                self.dock.set(true);
                let index = self.snapshot.with(|s| {
                    s.library
                        .assets
                        .iter()
                        .position(|(key, _)| key == id.as_str())
                        .unwrap_or(0)
                });
                self.search.set(String::new());
                self.asset.set(index);
            }
            Event::Prompt(n) => self.keys.prompt.set(n),
            Event::Snapshot(s) => {
                if self.snapshot.with(|old| old.screen != s.screen) {
                    self.keys.save_screen(s.screen);
                }
                let key = |v: &Snapshot| v.form.as_ref().map(|i| (i.id, i.revision));
                let changed = self.snapshot.with(|v| key(v) != key(&s));
                let selected = self
                    .snapshot
                    .with(|v| v.form.as_ref().map(|i| i.id) != s.form.as_ref().map(|i| i.id));
                if changed
                    || self.snapshot.with(|old| {
                        old.tiles.as_ref().map(|p| p.tile) != s.tiles.as_ref().map(|p| p.tile)
                    })
                {
                    self.tile_fields.reset(s.tiles.as_ref());
                }
                if changed || self.snapshot.with(|old| old.terrain != s.terrain) {
                    self.terrain_fields.reset(s.terrain.as_ref());
                }
                if changed {
                    if matches!(self.keys.popup.get(), Some(actions::Popup::Parent(..))) {
                        self.keys.popup.set(None);
                    }
                    self.form.reset(s.form.as_ref());
                }
                if self.snapshot.with(|v| v.state != s.state) {
                    self.report(
                        match s.state {
                            Playback::Playing => "Play • Running a temporary copy of the scene",
                            Playback::Paused => {
                                "Paused • Step through one simulation tick at a time"
                            }
                            Playback::Editing => "Stopped • Editing the original scene",
                        }
                        .to_string(),
                    );
                }
                self.keys.prompt.set_if_changed(s.prompt.clone());
                self.status.set(s.status.clone());
                self.tick.set_if_changed(s.tick);
                self.live.set_if_changed(s.live);
                let rebuilt = self
                    .snapshot
                    .with(|v| !std::sync::Arc::ptr_eq(&v.tree, &s.tree));
                self.snapshot.set(*s);
                if selected || rebuilt {
                    outliner::sync(self, selected, rebuilt);
                }
            }
        }
    }
}
#[screen]
fn workspace(
    editor: Editor,
    initial: Snapshot,
    check: Option<Check>,
    factory: Option<game::Factory>,
    play: bool,
) -> impl View {
    let mut editor = editor;
    let mut initial = initial;
    #[cfg(feature = "window-check")]
    let factory = factory.or_else(runtime_check::fixture);
    let remember = check.is_none();
    // The WinUI probe runs in a separate executable, without the Mac hook.
    // It must not read or modify the developer's saved panels and keymap.
    #[cfg(windows)]
    let remember = remember && std::env::var_os("RNKIT_STUDIO_WINDOW_REPORT").is_none();
    if remember {
        let screen = ScreenPreview::from_preference(platform::read(actions::SCREEN_KEY));
        editor.rig.screen = screen;
        initial.screen = screen;
    }
    let form = Form::new(initial.form.as_ref(), editor.inspector_catalog());
    let message = if editor.has_draft() {
        "Recovery file available. Restore the draft before making further edits.".to_owned()
    } else {
        format!("Opened {}", initial.source)
    };
    let root = editor.project.root.clone();
    let hover = crate::viewport::Hover::default();
    let viewport =
        game_view(Viewport::with_hover(editor, hover.clone())).render_mode(RenderMode::OnDemand);
    let ui = Ui {
        tile_fields: tiles::Fields::new(initial.tiles.as_ref()),
        terrain_fields: terrain::Fields::new(initial.terrain.as_ref()),
        game: game::Slot::new(factory, root),
        panels: layout::Panels::new(remember),
        keys: actions::Keys::new(remember),
        sender: state(|| viewport.handle()),
        hover: state(|| hover),
        status: state(|| initial.status.clone()),
        tick: state(|| initial.tick),
        live: state(|| initial.live),
        snapshot: state(|| initial),
        log: state(|| VecDeque::from([message.clone()])),
        notice: state(|| message),
        outliner: outliner::Outliner::new(),
        filter: state(String::new),
        collapsed: state(BTreeSet::new),
        asset: state(|| 0),
        story: state(|| 0),
        prefab: state(|| 0),
        search: state(String::new),
        form,
        maximized: state(|| false),
        tab: state(|| Tab::Project),
        dock: state(|| true),
    };
    let viewport = if let Some(check) = check {
        check(ui.snapshot, ui.tick, ui.status, ui.notice, viewport)
    } else {
        viewport
    };
    #[cfg(all(windows, feature = "window-check"))]
    let viewport = input::camera_check::install(viewport, ui);
    let scene = input::bind(viewport, ui)
        .on_event(move |msg| ui.receive(msg))
        .fill_width()
        .fill_height();
    let auto_play = std::cell::Cell::new(play && ui.game.available());
    on_appear(move || {
        if let Some(field) = ui.keys.filter.get() {
            field.blur();
        }
        if auto_play.replace(false) {
            ui.send(Command::RunGame);
        }
    });
    let work = col! {
        chrome::header(ui),
        row!{
            layout::side(ui,true),
            col!{
                chrome::tools(ui),
                scene.grow(1),
                chrome::footer(ui),
                when(move||!ui.maximized.get(),move||dock::panel(ui)).fill_width()
            }.gap(1).fill_height().grow(1),
            layout::side(ui,false)
        }.fill_width().grow(1),
        chrome::status(ui)
    }
    .gap(2)
    .fill_width()
    .fill_height()
    .background(FRAME);
    stack! {work,actions::popup(ui),game::overlay(ui)}.fill()
}
