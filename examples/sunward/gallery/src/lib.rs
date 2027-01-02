//! Two playable games share the same fixed simulation and level editor.
pub use sunward_rules as model;
mod editor;
mod layout;
use layout::{Hit, Layout};
mod online;
mod profile;
#[cfg(feature = "sfx")]
mod sound;
mod strip;
mod view;
use bevy::prelude::*;
use model::*;
use rnkit_game::{
    Session,
    host::{self, Controls, Stage},
    level::{Document, Level},
};
use std::path::PathBuf;
const MOBILE: bool = cfg!(any(target_os = "android", target_os = "ios"));
fn level_folder() -> PathBuf {
    if let Some(folder) = std::env::var_os("RNKIT_LEVELS") {
        return folder.into();
    }
    #[cfg(target_os = "android")]
    if let Some(dir) = bevy::android::ANDROID_APP
        .get()
        .and_then(|a| a.internal_data_path())
    {
        return dir.join("levels");
    }
    #[cfg(target_os = "ios")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join("Documents/levels");
    }
    #[cfg(windows)]
    if !std::path::Path::new("Cargo.toml").is_file()
        && let Some(root) = std::env::var_os("LOCALAPPDATA")
    {
        return PathBuf::from(root)
            .join("RNKit")
            .join(env!("CARGO_PKG_NAME"))
            .join("levels");
    }
    #[cfg(target_os = "macos")]
    if std::env::current_exe()
        .is_ok_and(|p| p.parent().is_some_and(|d| d.ends_with("Contents/MacOS")))
        && let Some(home) = std::env::var_os("HOME")
    {
        return PathBuf::from(home)
            .join("Library/Application Support")
            .join(env!("CARGO_PKG_NAME"))
            .join("levels");
    }
    "levels".into()
}
#[derive(Resource)]
struct Studio {
    brush: Option<usize>,
    stroke: Option<editor::Stroke>,
    inspector: Option<usize>,
    pipelines_ready: bool,
    profile: Option<profile::Playback>,
    online: bool,
    embedded: bool,
    layout: Layout,
    focus: Option<Vec2>,
    redraw: bool,
    cursor: (usize, usize),
    dirty: bool,
    editing: bool,
    status: String,
    docs: [Document; 2],
    saved: [Level; 2],
    on_disk: [bool; 2],
    folder: PathBuf,
}
fn initial_map(mode: Mode) -> Level {
    let bytes: &[u8] = match mode {
        Mode::Harbor => include_bytes!(concat!(env!("OUT_DIR"), "/harbor.json")),
        Mode::Grove => include_bytes!(concat!(env!("OUT_DIR"), "/grove.json")),
    };
    if bytes.is_empty() {
        mode.level()
    } else {
        Level::parse(bytes).expect("validated at build time")
    }
}
impl Studio {
    fn open(folder: PathBuf) -> Self {
        let mut on_disk = [false; 2];
        let saved = [Mode::Harbor, Mode::Grove].map(|mode| {
            let path = folder.join(mode.file());
            if path.exists() {
                match Level::load(&path) {
                    Ok(level) if level.size() == (W, H) => {
                        on_disk[mode as usize] = true;
                        level
                    }
                    _ => {
                        eprintln!("Invalid {}. Loading bundled map.", mode.file());
                        initial_map(mode)
                    }
                }
            } else {
                initial_map(mode)
            }
        });
        Self {
            brush: None,
            stroke: None,
            inspector: None,
            pipelines_ready: false,
            profile: None,
            online: false,
            embedded: false,
            layout: Layout::new(vec2(960., 540.), MOBILE, false, None),
            focus: None,
            redraw: true,
            docs: saved.clone().map(Document::new),
            saved,
            on_disk,
            folder,
            dirty: true,
            editing: false,
            cursor: (7, 4),
            status: String::new(),
        }
    }
    fn layout_for(&mut self, size: Vec2) {
        if self.layout.size != size
            || self.layout.editing != self.editing
            || self.layout.focus != self.focus
        {
            self.end_stroke();
            self.layout = Layout::new(size, MOBILE && !self.embedded, self.editing, self.focus);
            self.redraw = true;
        }
    }
    fn board(&self, mode: Mode) -> Board {
        if let Some(playback) = self.profile
            && !self.editing
            && !self.online
        {
            let level = if playback.authored {
                self.docs[mode as usize].level().clone()
            } else {
                mode.level()
            };
            let mut b = Board::new(mode, level);
            b.replay = true;
            b
        } else {
            Board::new(mode, self.docs[mode as usize].level().clone())
        }
    }
}
fn commands(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session<Board>>,
    mut ctrl: ResMut<Controls>,
    mut studio: ResMut<Studio>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    use bevy::input::touch::TouchPhase;
    // Apply the entire gesture burst before presenting. Reuse the input buffer
    // and rebuild the scene once, even if many tiles changed between frames.
    if ctrl.suspended || keys.get_just_pressed().next().is_some() {
        studio.end_stroke();
    }
    if ctrl.suspended {
        return;
    }
    let Ok(window) = window.single() else { return };
    let size = window.size();
    if !size.is_finite() || size.min_element() < 1. {
        studio.end_stroke();
        return;
    }
    studio.layout_for(size);
    let pointers = std::mem::take(&mut ctrl.pointers);
    let mut pending_keys = true;
    if !pointers.is_empty() {
        let no_keys = ButtonInput::default();
        for p in &pointers {
            let hit = studio.layout.hit(size * p.uv, studio.inspector.is_some());
            let mode = session.game.mode;
            match p.phase {
                TouchPhase::Started => {
                    if let Some(at) = hit.point() {
                        studio.start_stroke(mode, p.id, at);
                    } else {
                        studio.end_stroke();
                    }
                    let input = if pending_keys { &*keys } else { &no_keys };
                    command(input, &mut session, &mut ctrl, &mut studio, Some(hit));
                    studio.layout_for(size);
                    pending_keys = false;
                }
                TouchPhase::Moved | TouchPhase::Ended => {
                    if let Some(at) = hit.point() {
                        if !studio.drag(mode, p.id, at, p.phase == TouchPhase::Ended) {
                            continue;
                        }
                        *session = Session::new(studio.board(mode));
                        studio.dirty = true;
                    } else if studio.stroke.is_some_and(|s| s.pointer() == p.id) {
                        studio.end_stroke();
                    }
                }
                TouchPhase::Canceled => studio.end_stroke(),
            }
        }
    }
    if pending_keys {
        command(&keys, &mut session, &mut ctrl, &mut studio, None);
        studio.layout_for(size);
    }
    ctrl.pointers = pointers;
}
fn command(
    keys: &ButtonInput<KeyCode>,
    session: &mut Session<Board>,
    ctrl: &mut Controls,
    studio: &mut Studio,
    click: Option<Hit>,
) {
    use KeyCode::*;
    if click == Some(Hit::Diagnostics) {
        ctrl.diagnostics = !ctrl.diagnostics;
    }
    if matches!(
        click,
        Some(Hit::Edit | Hit::Switch | Hit::Reset | Hit::Pause | Hit::Tool(_) | Hit::Diagnostics)
    ) {
        ctrl.input = default();
    }
    if studio.online {
        if studio.profile.is_some() {
            // The server still validates these actions and computes every state.
            ctrl.input.direction = Vec2::X;
        }
        ctrl.remote = true;
        ctrl.paused = false;
        if click == Some(Hit::Reset) {
            ctrl.input.reset = true
        }
        return;
    }
    if keys.just_pressed(Tab) || click == Some(Hit::Switch) {
        let mode = session.game.mode.toggle();
        studio.focus = None;
        studio.status.clear();
        *session = Session::new(studio.board(mode));
        studio.dirty = true;
        ctrl.paused = studio.editing;
        ctrl.input = default();
    }
    let mode = session.game.mode;
    if keys.just_pressed(F5) {
        let mut board = Board::new(mode, mode.level());
        board.replay = true;
        *session = Session::new(board);
        studio.dirty = true;
        studio.editing = false;
        studio.focus = None;
        studio.inspector = None;
        ctrl.paused = false;
        ctrl.input = default();
    }
    if !studio.editing && click == Some(Hit::Reset) {
        ctrl.input.reset = true;
        ctrl.paused = false;
    }
    if !studio.editing && click == Some(Hit::Pause) {
        ctrl.paused = !ctrl.paused;
    }
    if keys.just_pressed(F2) || click == Some(Hit::Edit) {
        ctrl.input = default();
        studio.editing = !studio.editing;
        studio.focus = None;
        studio.inspector = None;
        studio.status.clear();
        studio.dirty = true;
        ctrl.paused = false;
        *session = Session::new(studio.board(mode));
    }
    if !studio.editing {
        return;
    }
    ctrl.paused = true;
    if editor::edit(studio, keys, mode, click) {
        *session = Session::new(studio.board(mode));
        studio.dirty = true;
    }
}
fn update_pipelines(
    mut main: ResMut<bevy::render::MainWorld>,
    cache: Res<bevy::render::render_resource::PipelineCache>,
) {
    if let Some(mut studio) = main.get_resource_mut::<Studio>() {
        let ready = cache.waiting_pipelines().next().is_none();
        if studio.pipelines_ready != ready {
            studio.pipelines_ready = ready;
        }
    }
}
pub fn install(app: &mut App, mode: Mode) {
    install_with_levels(app, mode, level_folder());
}
/// Use a private levels folder supplied by the embedding application's host.
pub fn install_with_levels(app: &mut App, mode: Mode, folder: PathBuf) {
    #[cfg(target_os = "android")]
    {
        host::use_single_threaded_schedules(app);
        host::submit_emulator_passes_early(app);
    }
    app.sub_app_mut(bevy::render::RenderApp)
        .add_systems(bevy::render::ExtractSchedule, update_pipelines);
    bevy::asset::embedded_asset!(app, "pip.gltf");
    let mut studio = Studio::open(folder);
    studio.embedded = !app.is_plugin_added::<bevy::winit::WinitPlugin>();
    studio.editing = std::env::args().any(|a| a == "--studio");
    if studio.editing && std::env::args().any(|a| a == "--inspect") {
        studio.inspector = Some(0);
    }
    studio.online = std::env::args().any(|a| a == "--race");
    studio.profile = profile::install(app, !studio.online && !studio.editing);
    let mode = if studio.online {
        studio.editing = false;
        studio.docs[Mode::Grove as usize] = Document::new(Mode::Grove.level());
        online::install(app).expect("bind a local race socket");
        Mode::Grove
    } else {
        mode
    };
    host::mount(app, studio.board(mode))
        .insert_resource(ClearColor(Color::srgb_u8(23, 46, 77)))
        .insert_resource(studio)
        .add_systems(Startup, (view::palette, view::load_player))
        .add_systems(
            Update,
            (editor::reimport, view::reload_art, commands)
                .chain()
                .in_set(Stage::Input),
        )
        .add_systems(
            Update,
            (view::rebuild, (view::animate, view::hud), view::fit_labels)
                .chain()
                .in_set(Stage::Present),
        );
}
pub fn run() -> AppExit {
    let mut app = host::window_with("RNKit   /   Sunward", |window| {
        // A fully occluded second Metal window may stop presenting indefinitely.
        // Place the two local clients apart before creating their swapchains.
        if std::env::args().any(|a| a == "--race")
            && let Ok(seat) = std::env::var("RNKIT_SEAT")
            && matches!(seat.as_str(), "1" | "2")
        {
            window.title.push_str(&format!("   /   Player {seat}"));
            window.resolution.set(620., 388.);
            window.position = bevy::window::WindowPosition::At(IVec2::new(
                if seat == "1" { 12 } else { 652 },
                125,
            ));
        }
    });
    let mode = if std::env::args().any(|a| a == "--3d") {
        Mode::Grove
    } else {
        Mode::Harbor
    };
    install(&mut app, mode);
    #[cfg(feature = "sfx")]
    sound::install(&mut app);
    app.run()
}
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: bevy::android::android_activity::AndroidApp) {
    bevy::android::ANDROID_APP
        .set(app)
        .unwrap_or_else(|_| panic!("Android host already started"));
    run();
}
