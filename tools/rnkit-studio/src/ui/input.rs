//! Editor commands are scoped to this window. Native fields handle caret
//! movement, marked text and clipboard shortcuts before scene commands.
use super::*;
use super::{
    actions::Popup,
    keymap::{self, ALT, Action as A, CTRL, Profile, SHIFT},
};
use rnkit_game::prelude::{Vec2, vec2};
use rnkit_studio::{Axis, TransformInput as Input};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
type Surface = rnkit_game::GameView<Viewport>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nav {
    Pan,
    Orbit,
    Zoom,
}
#[cfg(target_os = "macos")]
#[derive(Default)]
struct Mouse {
    capture: Cell<Option<(Nav, Vec2)>>,
    move_preference: Cell<Option<bool>>,
}

#[cfg(target_os = "macos")]
const PRIMARY: u8 = keymap::CMD;
#[cfg(windows)]
const PRIMARY: u8 = CTRL;

#[cfg(all(windows, feature = "window-check"))]
#[path = "input/camera_check.rs"]
pub(super) mod camera_check;
#[cfg(target_os = "macos")]
#[path = "input/apple.rs"]
mod native;
#[cfg(windows)]
#[path = "input/windows.rs"]
mod native;
pub(super) use native::bind;

// Reserve the game's default movement keys only while a player is live.
// Project-runtime games keep their separate, fully remappable keyboard.
fn preview_key(ui: Ui, name: &str, mods: u8, editing: bool, pressed: bool, repeat: bool) -> bool {
    if !matches!(
        name,
        "A" | "D" | "W" | "S" | "Up" | "Down" | "Left" | "Right" | "Space" | "↩" | "Shift" | "J"
    ) || !ui
        .snapshot
        .with(|s| s.state == Playback::Playing && s.pilot.is_some())
    {
        return false;
    }
    let blocked = editing || ui.keys.popup.get().is_some() || mods & (PRIMARY | CTRL | ALT) != 0;
    if pressed && blocked {
        return false;
    }
    let Some(code) = keymap::game_key(name) else {
        return false;
    };
    if !repeat {
        ui.sender.with(|h| h.send_key(code, pressed));
    }
    !blocked
}

fn modal_key(key: &str, mods: u8) -> Option<Input> {
    match key {
        "X" => Some(Input::Axis(Axis::X, mods & SHIFT != 0)),
        "Y" => Some(Input::Axis(Axis::Y, mods & SHIFT != 0)),
        "Z" => Some(Input::Axis(Axis::Z, mods & SHIFT != 0)),
        "↩" | "Space" => Some(Input::Confirm),
        "Esc" => Some(Input::Cancel),
        "Delete" | "Backspace" => Some(Input::Backspace),
        v => v
            .strip_prefix("Num ")
            .unwrap_or(v)
            .chars()
            .next()
            .filter(|v| v.is_ascii_digit() || matches!(v, '.' | '-'))
            .map(Input::Character),
    }
}
fn dispatch_key(
    ui: Ui,
    key: &str,
    point: Vec2,
    mods: u8,
    editing: bool,
    repeat: bool,
    text_shortcut: impl Fn() -> bool,
) -> bool {
    let k = ui.keys;
    if let Some(pop) = k.popup.get() {
        match key {
            "Esc" => {
                k.popup.set(None);
                return true;
            }
            _ if pop == Popup::GameSetup => {
                if key == "↩" {
                    k.popup.set(None);
                }
                return true;
            }
            "Up" | "Down" => {
                k.cycle(key == "Down");
                return true;
            }
            "↩" if pop == Popup::Remove || !editing => {
                ui.choose();
                return true;
            }
            _ if pop == Popup::Remove => return true,
            _ => return text_shortcut(),
        }
    }
    if editing {
        if key == "S"
            && matches!(
                keymap::lookup(k.profile.get(), key, mods),
                Some(A::Save | A::Copy)
            )
        {
            ui.dispatch(if mods & SHIFT != 0 { A::Copy } else { A::Save });
            return true;
        }
        if key == "↩" && mods == PRIMARY {
            ui.dispatch(A::Apply);
            return true;
        }
        return text_shortcut();
    }
    if k.prompt.with(Option::is_some) {
        if let Some(input) = modal_key(key, mods) {
            if matches!(input, Input::Confirm | Input::Cancel) {
                k.prompt.set(None);
            }
            ui.send(Command::Transform(input));
            return true;
        }
        return mods & PRIMARY == 0;
    }
    if !ui.game.active()
        && mods == 0
        && (tiles::shortcut(ui, key, repeat) || terrain::shortcut(ui, key, repeat))
    {
        return true;
    }
    if mods == 0 && matches!(key, "Up" | "Down" | "Left" | "Right") && outliner::navigate(ui, key) {
        return true;
    }
    let profile = k.profile.get();
    let action = match (key, mods) {
        ("Backspace", 0) if profile == Profile::Unity => Some(A::Delete),
        ("Esc", 0) if ui.maximized.get() && ui.editing() => Some(A::Expand),
        _ => keymap::lookup(profile, key, mods),
    };
    let Some(action) = action else {
        return false;
    };
    if repeat && !matches!(action, A::Step | A::Undo | A::Redo) {
        return true;
    }
    k.cursor.set(point);
    ui.dispatch(action);
    true
}

#[derive(Clone, Copy)]
enum MouseButton {
    Left,
    Middle,
    Right,
}

fn navigation(profile: Profile, mode: ViewMode, button: MouseButton, mods: u8) -> Option<Nav> {
    let orbit = if mode == ViewMode::Planar {
        Nav::Pan
    } else {
        Nav::Orbit
    };
    match (profile, button) {
        (Profile::Unity, MouseButton::Left) if mods & ALT != 0 => Some(orbit),
        (Profile::Unity, MouseButton::Right) if mods & ALT != 0 => Some(Nav::Zoom),
        (Profile::Unity, MouseButton::Middle) => Some(Nav::Pan),
        (Profile::Blender, MouseButton::Middle) if mods & SHIFT != 0 => Some(Nav::Pan),
        (Profile::Blender, MouseButton::Middle) if mods & CTRL != 0 => Some(Nav::Zoom),
        (Profile::Blender, MouseButton::Middle) => Some(orbit),
        _ => None,
    }
}
fn apply_before_pick(ui: Ui) -> bool {
    match ui.pending() {
        Ok(Some(draft)) => !ui.enqueue(Command::Apply(Box::new(draft))),
        Ok(None) => false,
        Err(e) => {
            ui.report(format!("{e:#}"));
            true
        }
    }
}
fn drag(ui: Ui, nav: Nav, previous: Vec2, point: Vec2) {
    let delta = point - previous;
    if delta.is_finite() {
        ui.send(match nav {
            Nav::Pan => Command::Pan(previous, point),
            Nav::Orbit => Command::Orbit(delta),
            Nav::Zoom => Command::ZoomAt(
                ((delta.x - delta.y) * 0.009).exp().clamp(0.25, 4.),
                previous,
            ),
        });
    }
}

#[test]
fn camera_gestures_leave_unmodified_picking_to_the_view() {
    use MouseButton::*;
    use Profile::*;
    use ViewMode::*;
    assert_eq!(navigation(Unity, Spatial, Left, 0), None);
    assert_eq!(navigation(Blender, Spatial, Left, 0), None);
    assert_eq!(navigation(Unity, Spatial, Left, ALT), Some(Nav::Orbit));
    assert_eq!(navigation(Unity, Planar, Left, ALT), Some(Nav::Pan));
    assert_eq!(navigation(Unity, Spatial, Right, ALT), Some(Nav::Zoom));
    assert_eq!(navigation(Unity, Spatial, Middle, 0), Some(Nav::Pan));
    assert_eq!(navigation(Blender, Spatial, Middle, 0), Some(Nav::Orbit));
    assert_eq!(navigation(Blender, Spatial, Middle, SHIFT), Some(Nav::Pan));
    assert_eq!(navigation(Blender, Spatial, Middle, CTRL), Some(Nav::Zoom));
}
