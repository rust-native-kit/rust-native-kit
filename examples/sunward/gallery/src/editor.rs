//! Input for the in-game level editor. Commands operate on the document,
//! never on the play session. Toolbar coordinates use the HUD camera.
use super::{
    Studio,
    layout::{Hit, ZOOM, cell_center},
    model::*,
};
use bevy::prelude::*;
use rnkit_game::{Session, level::Level};
use std::time::{Duration, Instant};

const CONFLICT: &str = "File changed. LOAD, then Undo for your version.";
const TILES: &[u8; 7] = b".#*!S=/";
#[derive(Clone, Copy)]
pub struct Stroke {
    id: u64,
    mode: Mode,
    cell: (usize, usize),
    tile: u8,
}

impl Stroke {
    pub fn pointer(self) -> u64 {
        self.id
    }
}
impl Studio {
    pub fn end_stroke(&mut self) {
        if let Some(stroke) = self.stroke.take() {
            self.docs[stroke.mode as usize].end_stroke();
        }
    }
    pub fn start_stroke(&mut self, mode: Mode, id: u64, point: Vec2) {
        self.end_stroke();
        if self.editing
            && self.inspector.is_none()
            && let Some(tile) = self.brush.map(|i| TILES[i])
            && tile != b'S'
            && let Some(cell) = cell_at(mode, point)
        {
            self.docs[mode as usize].begin_stroke();
            self.stroke = Some(Stroke {
                id,
                mode,
                cell,
                tile,
            });
        }
    }
    /// Fill skipped grid cells when input events are farther apart than one
    /// tile. The starting point was already handled by the press command.
    pub fn drag(&mut self, mode: Mode, id: u64, point: Vec2, release: bool) -> bool {
        let Some(stroke) = self.stroke.filter(|s| s.id == id) else {
            return false;
        };
        let Some(cell) = cell_at(mode, point)
            .filter(|_| mode == stroke.mode && self.editing && self.inspector.is_none())
        else {
            self.end_stroke();
            return false;
        };
        if release {
            self.stroke = None;
        } else {
            self.stroke = Some(Stroke { cell, ..stroke });
        }
        let doc = &mut self.docs[mode as usize];
        let steps = stroke
            .cell
            .0
            .abs_diff(cell.0)
            .max(stroke.cell.1.abs_diff(cell.1));
        let start = vec2(stroke.cell.0 as f32, stroke.cell.1 as f32);
        let end = vec2(cell.0 as f32, cell.1 as f32);
        for n in 1..=steps {
            let p = start.lerp(end, n as f32 / steps as f32).round().as_uvec2();
            if let Err(e) = doc.edit(p.x as usize, p.y as usize, stroke.tile) {
                self.status = e;
            }
        }
        if release {
            doc.end_stroke();
        }
        self.cursor = cell;
        steps != 0
    }
    fn disk_level(&self, mode: Mode) -> Result<Option<Level>, String> {
        let path = self.folder.join(mode.file());
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(None);
        }
        let level = Level::load(&path)?;
        if level.size() != (W, H) {
            return Err(format!("Expected {W} x {H}"));
        }
        Ok(Some(level))
    }
    pub fn unsaved(&self, mode: Mode) -> bool {
        self.docs[mode as usize].level() != &self.saved[mode as usize]
    }
    fn reload(&mut self, mode: Mode, explicit: bool) -> bool {
        let i = mode as usize;
        let next = match self.disk_level(mode) {
            Ok(Some(level)) => level,
            Ok(None) => {
                if explicit || self.on_disk[i] {
                    self.status = format!("Missing {}", mode.file());
                }
                return false;
            }
            Err(error) => {
                self.status = format!("Invalid {}. Check the file.", mode.file());
                if explicit {
                    eprintln!("{error}");
                }
                return false;
            }
        };
        if !explicit && self.on_disk[i] && self.saved[i] == next {
            return false;
        }
        let changed = self.docs[i].level() != &next;
        if !explicit && self.unsaved(mode) && changed {
            self.status = CONFLICT.into();
            return false;
        }
        self.on_disk[i] = true;
        self.saved[i] = next.clone();
        if changed {
            self.docs[i].replace(next);
        }
        self.status = format!("Loaded {}", mode.file());
        changed
    }
    fn save(&mut self, mode: Mode) -> Result<(), String> {
        let i = mode as usize;
        let path = self.folder.join(mode.file());
        let current = self.docs[i].level();
        if let Some(file) = self.disk_level(mode)?
            && file != *current
            && (!self.on_disk[i] || file != self.saved[i])
        {
            return Err(CONFLICT.into());
        }
        std::fs::create_dir_all(&self.folder)
            .and_then(|()| current.save(&path))
            .map_err(|e| e.to_string())?;
        self.on_disk[i] = true;
        self.saved[i] = current.clone();
        Ok(())
    }
}

/// Only the active editor reads from disk. Editing, undoing and loading all
/// go through the same document so a bad import never resets a running game.
pub fn reimport(
    mut studio: ResMut<Studio>,
    mut session: ResMut<Session<Board>>,
    mut poll: Local<Option<Instant>>,
) {
    if !studio.editing || poll.is_some_and(|at| at.elapsed() < Duration::from_millis(400)) {
        return;
    }
    *poll = Some(Instant::now());
    let mode = session.game.mode;
    if studio.reload(mode, false) {
        *session = Session::new(studio.board(mode));
        studio.dirty = true;
    }
}

pub fn tools(mode: Mode) -> [&'static str; 11] {
    let (a, b) = if mode == Mode::Harbor {
        ("5 Lift", "6 Spring")
    } else {
        ("5 Steps", "6 Ramp")
    };
    [
        "0 Erase", "1 Block", "2 Shard", "3 Bot", "4 Start", a, b, "Z Undo", "Y Redo", "S Save",
        "X Zoom",
    ]
}
pub fn cell_at(mode: Mode, p: Vec2) -> Option<(usize, usize)> {
    let origin = cell_center(mode, 7, 4);
    let step = cell_center(mode, 8, 5) - origin;
    let grid = (p - origin) / step;
    let x = (grid.x + 7.).round();
    let y = (grid.y + 4.).round();
    ((0. ..W as f32).contains(&x) && (0. ..H as f32).contains(&y))
        .then_some((x as usize, y as usize))
}
fn tune(
    s: &mut Studio,
    mode: Mode,
    keys: &ButtonInput<KeyCode>,
    click: Option<Hit>,
    current: usize,
) -> bool {
    use KeyCode::*;
    let mut row = (current + PROPERTIES.len() + usize::from(keys.just_pressed(ArrowDown))
        - usize::from(keys.just_pressed(ArrowUp)))
        % PROPERTIES.len();
    let mut sign =
        i32::from(keys.just_pressed(ArrowRight)) - i32::from(keys.just_pressed(ArrowLeft));
    if let Some(Hit::Property(i, delta)) = click {
        row = i;
        sign = delta;
    }
    s.inspector = Some(row);
    s.redraw |= current != row;
    if sign == 0 {
        return false;
    }
    let prop = PROPERTIES[row];
    let doc = &mut s.docs[mode as usize];
    let old = prop.value(doc.level());
    let number = (old + sign * prop.step).clamp(prop.min, prop.max);
    if old == number {
        return false;
    }
    if let Err(e) = doc.set_number(prop.key, number) {
        s.status = e;
        return false;
    }
    s.status.clear();
    true
}
pub fn edit(s: &mut Studio, keys: &ButtonInput<KeyCode>, mode: Mode, click: Option<Hit>) -> bool {
    use KeyCode::*;
    let tool = if let Some(Hit::Tool(i)) = click {
        Some(i)
    } else {
        None
    };
    if keys.just_pressed(KeyX) || tool == Some(ZOOM) {
        s.focus = s
            .focus
            .is_none()
            .then(|| cell_center(mode, s.cursor.0, s.cursor.1));
        s.inspector = None;
        s.redraw = true;
        return false;
    }
    if keys.just_pressed(KeyI) || click == Some(Hit::Pause) {
        s.inspector = if s.inspector.is_some() { None } else { Some(0) };
        s.redraw = true;
        return false;
    }
    if let Some(current) = s.inspector {
        if keys.just_pressed(Escape) || click == Some(Hit::Close) || tool.is_some_and(|i| i < 7) {
            s.inspector = None;
            s.redraw = true;
            if let Some(i) = tool {
                s.brush = Some(i);
            }
            return false;
        }
        if tune(s, mode, keys, click, current) {
            return true;
        }
    }
    let point = click.and_then(Hit::point).and_then(|p| cell_at(mode, p));
    let (x, y) = s.cursor;
    if s.inspector.is_none() {
        s.cursor = point.unwrap_or((
            (x + W + usize::from(keys.just_pressed(ArrowRight))
                - usize::from(keys.just_pressed(ArrowLeft)))
                % W,
            (y + H + usize::from(keys.just_pressed(ArrowDown))
                - usize::from(keys.just_pressed(ArrowUp)))
                % H,
        ));
    }
    if let Some(t) = tool.filter(|&i| i < 7) {
        s.brush = (s.brush != Some(t)).then_some(t);
    }
    if s.focus.is_some() && s.cursor != (x, y) && point.is_none() {
        s.focus = Some(cell_center(mode, s.cursor.0, s.cursor.1));
    }
    let selected = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6]
        .iter()
        .position(|k| keys.just_pressed(*k));
    let doc = &mut s.docs[mode as usize];
    if s.inspector.is_none()
        && let Some(i) = selected.or_else(|| point.and(s.brush))
    {
        let tile = TILES[i];
        match doc.edit(s.cursor.0, s.cursor.1, tile) {
            Ok(()) => {
                s.status.clear();
                return true;
            }
            Err(e) => s.status = e,
        }
    }
    if keys.just_pressed(KeyZ) || tool == Some(7) {
        doc.undo();
        s.status.clear();
        return true;
    }
    if keys.just_pressed(KeyY) || tool == Some(8) {
        doc.redo();
        s.status.clear();
        return true;
    }
    if keys.just_pressed(KeyS) || tool == Some(9) {
        s.status = match s.save(mode) {
            Ok(()) => match mode.check_map(s.docs[mode as usize].level()) {
                Ok(()) => format!("Saved {}", mode.file()),
                Err(warning) => format!("Saved. {warning}"),
            },
            Err(e) => e,
        };
    }
    if keys.just_pressed(KeyL) || click == Some(Hit::Reset) {
        return s.reload(mode, true);
    }
    false
}
#[cfg(test)]
mod workflow {
    use super::*;
    #[test]
    fn drag_fills_skipped_cells_and_undo_restores_the_entire_stroke() {
        let directory = tempfile::tempdir().unwrap();
        for mode in [Mode::Grove, Mode::Harbor] {
            let mut s = Studio::open(directory.path().into());
            let i = mode as usize;
            let original = s.docs[i].level().clone();
            s.brush = Some(2);
            s.editing = true;
            let y = if mode == Mode::Grove { -44. } else { -40. };
            let start = vec2(-224., y);
            let finish = vec2(112., y);
            s.start_stroke(mode, 7, start);
            assert!(edit(
                &mut s,
                &ButtonInput::default(),
                mode,
                Some(Hit::World(start))
            ));
            assert!(!s.drag(mode, 8, finish, false));
            assert!(s.drag(mode, 7, finish, true));
            assert!(!s.drag(mode, 7, start, false));
            for x in 3..=9 {
                assert_eq!(s.docs[i].level().at(x, 3), Some(b'*'));
            }
            s.docs[i].undo();
            assert_eq!(s.docs[i].level(), &original);
            s.docs[i].redo();
            assert_eq!(s.docs[i].level().at(8, 3), Some(b'*'));
        }
    }
    #[test]
    fn external_imports_are_undoable_and_cannot_silently_replace_edits() {
        let root = tempfile::tempdir().unwrap();
        let mode = Mode::Grove;
        let mut other = Studio::open(root.path().into());
        let mut local = Studio::open(root.path().into());
        let i = mode as usize;
        other.docs[i].set_number("hearts", 5).unwrap();
        other.save(mode).unwrap();
        assert!(local.reload(mode, false));
        assert_eq!(local.board(mode).hearts, 5);
        local.docs[i].set_number("hearts", 6).unwrap();
        other.docs[i].set_number("hearts", 8).unwrap();
        other.save(mode).unwrap();
        assert!(!local.reload(mode, false));
        assert_eq!(local.board(mode).hearts, 6);
        assert_eq!(local.save(mode).unwrap_err(), CONFLICT);
        assert!(local.reload(mode, true));
        assert_eq!(local.board(mode).hearts, 8);
        local.docs[i].undo();
        assert_eq!(local.board(mode).hearts, 6);
        local.save(mode).unwrap();
        std::fs::write(root.path().join(mode.file()), "broken").unwrap();
        assert!(!local.reload(mode, false));
        assert!(local.save(mode).is_err());
        assert_eq!(local.board(mode).hearts, 6);
    }
    #[test]
    fn author_save_reopen_and_reject_broken_edit() {
        let root = tempfile::tempdir().unwrap();
        let mode = Mode::Grove;
        let mut s = Studio::open(root.path().into());
        s.editing = true;
        let click = |s: &mut Studio, hit| edit(s, &ButtonInput::default(), mode, Some(hit));
        click(&mut s, Hit::Tool(2));
        assert!(click(&mut s, Hit::World(cell_center(mode, 3, 4))));
        assert_eq!(s.board(mode).pickups.len(), 8);
        click(&mut s, Hit::Pause);
        assert!(s.inspector.is_some());
        assert!(click(&mut s, Hit::Property(1, 1)));
        assert_eq!(s.board(mode).hearts, 4);
        click(&mut s, Hit::Tool(7));
        assert_eq!(s.board(mode).hearts, 3);
        click(&mut s, Hit::Tool(8));
        assert_eq!(s.board(mode).hearts, 4);
        click(&mut s, Hit::Tool(9));
        let mut loaded = Studio::open(root.path().into());
        let b = loaded.board(mode);
        assert_eq!(b.hearts, 4);
        assert_eq!(b.pickups.len(), 8);
        std::fs::write(root.path().join(mode.file()), "{broken").unwrap();
        assert!(!click(&mut loaded, Hit::Reset));
        assert_eq!(loaded.board(mode).level, b.level);
        assert!(!loaded.status.is_empty());
    }
}

#[cfg(test)]
mod input_integration {
    use super::*;
    use crate::commands;
    use bevy::{
        input::{
            InputPlugin,
            touch::{TouchInput, TouchPhase},
        },
        window::{AppLifecycle, PrimaryWindow},
    };
    use rnkit_game::host::{self, Stage};
    #[test]
    fn resizing_and_rotating_keeps_the_running_session() {
        use crate::model::Board;
        let dir = tempfile::tempdir().unwrap();
        let studio = Studio::open(dir.path().into());
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .add_message::<AppLifecycle>();
        let entity = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        host::mount(&mut app, studio.board(Mode::Grove))
            .insert_resource(studio)
            .insert_resource(host::StepPerFrame)
            .add_systems(Update, commands.in_set(Stage::Input));
        app.update();
        app.world_mut().resource_mut::<Studio>().dirty = false;
        app.world_mut().resource_mut::<Session<Board>>().game.hearts = 6;
        let start = app.world().resource::<Session<Board>>().ticks;
        for (i, (width, height)) in [(539., 143.), (390., 844.), (844., 390.), (320., 180.)]
            .into_iter()
            .enumerate()
        {
            app.world_mut()
                .get_mut::<Window>(entity)
                .unwrap()
                .resolution
                .set(width, height);
            app.update();
            let s = app.world().resource::<Session<Board>>();
            assert_eq!(s.ticks, start + i as u64 + 1);
            assert_eq!(s.game.hearts, 6);
            let ui = app.world().resource::<Studio>();
            assert_eq!(ui.layout.size, vec2(width, height));
            assert!(!ui.dirty, "a resize must not unload actors");
        }
    }
    #[test]
    fn one_frame_can_contain_edit_brush_three_taps_and_save() {
        let dir = tempfile::tempdir().unwrap();
        let s = Studio::open(dir.path().into());
        let mode = Mode::Grove;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .add_message::<AppLifecycle>();
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: bevy::window::WindowResolution::new(960, 540),
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        host::mount(&mut app, s.board(mode))
            .insert_resource(s)
            .add_systems(Update, commands.in_set(Stage::Input));
        app.update();
        let size = vec2(960., 540.);
        let preview = crate::Layout::new(size, false, false, None);
        let studio = crate::Layout::new(size, false, true, None);
        let tile = |x| studio.scene.world_to_screen(cell_center(mode, x, 3));
        let points = [
            preview.actions[0].center(),
            studio.tools[2].center(),
            tile(3),
            tile(4),
            tile(5),
            studio.tools[9].center(),
        ];
        for point in points {
            for phase in [TouchPhase::Started, TouchPhase::Ended] {
                app.world_mut().write_message(TouchInput {
                    phase,
                    window,
                    position: point,
                    force: None,
                    id: 0,
                });
            }
        }
        app.update();
        let level = rnkit_game::level::Level::load(&dir.path().join(mode.file())).unwrap();
        assert_eq!(level.cells().filter(|(_, _, c)| *c == b'*').count(), 10);
        for x in 3..6 {
            assert_eq!(level.at(x, 3), Some(b'*'));
        }
    }
}
