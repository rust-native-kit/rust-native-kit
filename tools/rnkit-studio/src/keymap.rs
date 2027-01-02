//! One lookup table drives the command browser, button hints, and keyboard.
//! A profile selects a binding, never a second implementation of a command.
use crate::{ScreenPreset, Tool, TransformProperty};
use rnkit_game::{prelude::Vec3, scene::Shape};

/// Physical modifiers and shortcut labels use the same platform convention.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyboard {
    Mac,
    Windows,
}
impl Keyboard {
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Windows
        }
    }
    fn modifiers(self, mask: u8) -> u8 {
        if self == Self::Windows && mask & CMD != 0 {
            (mask & !CMD) | CTRL
        } else {
            mask
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Profile {
    Unity,
    Blender,
}
impl Profile {
    pub fn title(self) -> &'static str {
        match self {
            Self::Unity => "Unity",
            Self::Blender => "Blender",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    SelectTool(Tool),
    Begin(Tool),
    Clear(TransformProperty),
    Duplicate,
    DuplicateMove,
    Delete,
    ConfirmDelete,
    Hide,
    Show,
    Rename,
    Focus,
    Home,
    All,
    Align(Vec3),
    Add,
    New(Option<Shape>),
    Preset(crate::ObjectPreset),
    Child,
    Save,
    Copy,
    CopyRust,
    Undo,
    Redo,
    Apply,
    Refresh,
    Snap,
    Grid,
    Screen(ScreenPreset),
    RotateScreen,
    ScreenGuides,
    Planar,
    Spatial,
    RunGame,
    TogglePlay,
    PlayPause,
    Pause,
    Stop,
    Step,
    Expand,
    Inspector,
    Hierarchy,
    Search,
    Filter,
    Project,
    Console,
    Timeline,
    ResetLayout,
    SwitchProfile(Profile),
}
use self::Action::*;
use Profile::{Blender, Unity};
pub const CMD: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const CTRL: u8 = 8;
#[derive(Clone, Copy)]
pub struct Shortcut {
    pub action: Action,
    pub title: &'static str,
    pub key: &'static str,
    pub modifiers: u8,
}
impl Shortcut {
    pub fn hint(self) -> String {
        self.hint_for(Keyboard::current())
    }
    pub fn hint_for(self, keyboard: Keyboard) -> String {
        if keyboard == Keyboard::Windows {
            let mut name = String::new();
            for (mask, prefix) in [(CTRL | CMD, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
                if self.modifiers & mask != 0 {
                    name.push_str(prefix);
                }
            }
            name.push_str(if self.key == "↩" { "Enter" } else { self.key });
            return name;
        }
        let mut label = String::new();
        for (mask, symbol) in [(CTRL, "⌃"), (ALT, "⌥"), (SHIFT, "⇧"), (CMD, "⌘")] {
            if self.modifiers & mask != 0 {
                label.push_str(symbol);
            }
        }
        label.push_str(self.key);
        label
    }
}
const fn shortcut(
    action: Action,
    title: &'static str,
    modifiers: u8,
    key: &'static str,
) -> Shortcut {
    Shortcut {
        action,
        title,
        key,
        modifiers,
    }
}
const COMMON: &[Shortcut] = &[
    shortcut(Save, "Save scene", CMD, "S"),
    shortcut(Copy, "Save copy", CMD | SHIFT, "S"),
    shortcut(Undo, "Undo", CMD, "Z"),
    shortcut(Redo, "Redo", CMD | SHIFT, "Z"),
    shortcut(Apply, "Apply inspector changes", CMD, "↩"),
    shortcut(Search, "Search commands", CMD, "K"),
    shortcut(Filter, "Search hierarchy", CMD, "F"),
    shortcut(Rename, "Rename selection", 0, "F2"),
    shortcut(Refresh, "Refresh project", CMD, "R"),
    shortcut(Delete, "Delete selection", 0, "Delete"),
    shortcut(All, "Frame all objects", 0, "Home"),
    shortcut(Stop, "Stop playback", 0, "Esc"),
    shortcut(CopyRust, "Copy Rust binding", 0, ""),
    shortcut(RunGame, "Run game or show setup", 0, "F5"),
    shortcut(Grid, "Toggle grid", 0, ""),
    shortcut(Screen(ScreenPreset::Free), "Screen · Free aspect", 0, ""),
    shortcut(
        Screen(ScreenPreset::Phone),
        "Screen · Phone  390 × 844",
        0,
        "",
    ),
    shortcut(
        Screen(ScreenPreset::Tablet),
        "Screen · Tablet  1024 × 768",
        0,
        "",
    ),
    shortcut(
        Screen(ScreenPreset::Desktop),
        "Screen · Desktop  1152 × 720",
        0,
        "",
    ),
    shortcut(
        Screen(ScreenPreset::Wide),
        "Screen · 16:9  1280 × 720",
        0,
        "",
    ),
    shortcut(
        Screen(ScreenPreset::Square),
        "Screen · Square  720 × 720",
        0,
        "",
    ),
    shortcut(RotateScreen, "Rotate reference screen", 0, ""),
    shortcut(ScreenGuides, "Toggle safe area and thirds", 0, ""),
    shortcut(Planar, "Switch to 2D", 0, ""),
    shortcut(Spatial, "Switch to 3D", 0, ""),
    shortcut(Home, "Reset view", 0, ""),
    shortcut(ResetLayout, "Reset workspace layout", 0, ""),
    shortcut(New(Some(Shape::Box)), "Add box", 0, ""),
    shortcut(New(Some(Shape::Sphere)), "Add sphere", 0, ""),
    shortcut(New(Some(Shape::Cylinder)), "Add cylinder", 0, ""),
    shortcut(New(Some(Shape::Rectangle)), "Add rectangle", 0, ""),
    shortcut(New(Some(Shape::Disc)), "Add disc", 0, ""),
    shortcut(New(None), "Add empty group", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::PlayerAndFloor),
        "Add player and floor",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::PlayerOnTiles),
        "Add 2D player on tiles",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::MakePlayer),
        "Make player from selection",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::TouchControls),
        "Add touch controls",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::Tilemap),
        "Add 2D tilemap",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::Terrain),
        "Add 3D terrain",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::Decal),
        "Add decal on a surface",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::ReflectionProbe),
        "Add reflection probe for a room",
        0,
        "",
    ),
    shortcut(Preset(crate::ObjectPreset::Water), "Add water", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::Grass),
        "Add grass or scattered models",
        0,
        "",
    ),
    shortcut(Preset(crate::ObjectPreset::Patrol), "Add patrol", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::AttachRoute),
        "Add route to selection",
        0,
        "",
    ),
    shortcut(Preset(crate::ObjectPreset::Waypoint), "Add waypoint", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::HudButton),
        "Add HUD button",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::HudPanel),
        "Add HUD panel",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::Dialogue),
        "Add dialogue panel",
        0,
        "",
    ),
    shortcut(Preset(crate::ObjectPreset::Bag), "Add bag panel", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::HudLabel),
        "Add HUD label",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::HudMeter),
        "Add HUD meter",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::Particles),
        "Add particle emitter",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::FixedFloor),
        "Add fixed floor",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::DynamicBall),
        "Add dynamic ball",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::PointLight),
        "Add point light",
        0,
        "",
    ),
    shortcut(
        Preset(crate::ObjectPreset::SpotLight),
        "Add spot light",
        0,
        "",
    ),
    shortcut(Preset(crate::ObjectPreset::Sun), "Add sun", 0, ""),
    shortcut(
        Preset(crate::ObjectPreset::Environment),
        "Add environment and fog",
        0,
        "",
    ),
    shortcut(Child, "Add child group", 0, ""),
    shortcut(SwitchProfile(Unity), "Use Unity shortcuts", 0, ""),
    shortcut(SwitchProfile(Blender), "Use Blender shortcuts", 0, ""),
];
const UNITY: &[Shortcut] = &[
    shortcut(SelectTool(Tool::Pan), "View / Pan", 0, "Q"),
    shortcut(SelectTool(Tool::Move), "Move", 0, "W"),
    shortcut(SelectTool(Tool::Rotate), "Rotate", 0, "E"),
    shortcut(SelectTool(Tool::Scale), "Scale", 0, "R"),
    shortcut(SelectTool(Tool::Rect), "Rect tool", 0, "T"),
    shortcut(SelectTool(Tool::Transform), "Transform tool", 0, "Y"),
    shortcut(Focus, "Frame selected", 0, "F"),
    shortcut(Duplicate, "Duplicate", CMD, "D"),
    shortcut(New(None), "Add empty group", CMD | SHIFT, "N"),
    shortcut(TogglePlay, "Play / Stop", CMD, "P"),
    shortcut(Pause, "Pause / Resume", CMD | SHIFT, "P"),
    shortcut(Step, "Step one tick", CMD | ALT, "P"),
    shortcut(Expand, "Maximize / Restore viewport", SHIFT, "Space"),
    shortcut(Inspector, "Inspector", CMD, "3"),
    shortcut(Hierarchy, "Hierarchy", CMD, "4"),
    shortcut(Project, "Project", CMD, "5"),
    shortcut(Console, "Console", CMD | SHIFT, "C"),
    shortcut(Snap, "Toggle snapping", 0, ""),
    shortcut(Timeline, "Timeline", 0, ""),
];
const BLENDER: &[Shortcut] = &[
    shortcut(Begin(Tool::Move), "Move", 0, "G"),
    shortcut(Begin(Tool::Rotate), "Rotate", 0, "R"),
    shortcut(Begin(Tool::Scale), "Scale", 0, "S"),
    shortcut(
        Clear(TransformProperty::Location),
        "Clear location",
        ALT,
        "G",
    ),
    shortcut(
        Clear(TransformProperty::Rotation),
        "Clear rotation",
        ALT,
        "R",
    ),
    shortcut(Clear(TransformProperty::Scale), "Clear scale", ALT, "S"),
    shortcut(DuplicateMove, "Duplicate and move", SHIFT, "D"),
    shortcut(ConfirmDelete, "Delete with confirmation", 0, "X"),
    shortcut(Hide, "Hide selected", 0, "H"),
    shortcut(Show, "Reveal hidden objects", ALT, "H"),
    shortcut(Focus, "Frame selected", 0, "Num ."),
    shortcut(Align(Vec3::Z), "Front view", 0, "Num 1"),
    shortcut(Align(Vec3::X), "Right view", 0, "Num 3"),
    shortcut(Align(Vec3::Y), "Top view", 0, "Num 7"),
    shortcut(Align(Vec3::NEG_Z), "Back view", CTRL, "Num 1"),
    shortcut(Align(Vec3::NEG_X), "Left view", CTRL, "Num 3"),
    shortcut(Align(Vec3::NEG_Y), "Bottom view", CTRL, "Num 7"),
    shortcut(Snap, "Toggle snapping", SHIFT, "Tab"),
    shortcut(Add, "Add object", SHIFT, "A"),
    shortcut(PlayPause, "Play / Pause", 0, "Space"),
    shortcut(Expand, "Maximize / Restore viewport", CTRL, "Space"),
    shortcut(Inspector, "Toggle inspector", 0, "N"),
    shortcut(Hierarchy, "Toggle tool shelf", 0, "T"),
    shortcut(Search, "Search commands", 0, "F3"),
    shortcut(Stop, "Stop playback", 0, "Esc"),
    shortcut(Step, "Step one tick", 0, ""),
    shortcut(Project, "Project", 0, ""),
    shortcut(Console, "Console", 0, ""),
    shortcut(Timeline, "Timeline", 0, ""),
];
pub fn bindings(profile: Profile) -> impl Iterator<Item = Shortcut> {
    bindings_for(profile, Keyboard::current())
}
pub fn bindings_for(profile: Profile, keyboard: Keyboard) -> impl Iterator<Item = Shortcut> {
    let specific = match profile {
        Unity => UNITY,
        Blender => BLENDER,
    };
    specific
        .iter()
        .chain(
            COMMON
                .iter()
                .filter(move |c| !specific.iter().any(|s| s.action == c.action)),
        )
        .copied()
        .map(move |mut b| {
            b.modifiers = keyboard.modifiers(b.modifiers);
            b
        })
}
pub fn lookup(profile: Profile, key: &str, mods: u8) -> Option<Action> {
    lookup_for(profile, Keyboard::current(), key, mods)
}
pub fn lookup_for(profile: Profile, keyboard: Keyboard, key: &str, mut mods: u8) -> Option<Action> {
    if key.is_empty() {
        return None;
    }
    if mods == keyboard.modifiers(CMD) && key == "K" {
        return Some(Search);
    }
    if keyboard == Keyboard::Mac
        && profile == Blender
        && mods & CTRL != 0
        && mods & CMD == 0
        && matches!(key, "Z" | "S")
    {
        mods = (mods & !CTRL) | CMD;
    }
    bindings_for(profile, keyboard)
        .find(|b| b.key == key && b.modifiers == mods)
        .map(|b| b.action)
}
pub fn hint(profile: Profile, action: Action) -> String {
    bindings(profile)
        .find(|b| b.action == action)
        .map(Shortcut::hint)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn displayed_keys_resolve_without_conflicts_on_both_desktops() {
        for system in [Keyboard::Mac, Keyboard::Windows] {
            for profile in [Unity, Blender] {
                let mut used = std::collections::BTreeSet::new();
                for b in bindings_for(profile, system).filter(|b| !b.key.is_empty()) {
                    assert!(
                        used.insert((b.modifiers, b.key)),
                        "conflict in {profile:?} for {}",
                        b.hint_for(system)
                    );
                    assert_eq!(
                        lookup_for(profile, system, b.key, b.modifiers),
                        Some(b.action)
                    );
                }
                assert_eq!(
                    lookup_for(profile, system, "K", system.modifiers(CMD)),
                    Some(Search)
                );
            }
            assert_eq!(
                lookup_for(Unity, system, "R", 0),
                Some(SelectTool(Tool::Scale))
            );
            assert_eq!(
                lookup_for(Blender, system, "R", 0),
                Some(Begin(Tool::Rotate))
            );
            assert_eq!(lookup_for(Blender, system, "Z", CTRL | SHIFT), Some(Redo));
            assert_eq!(
                lookup_for(Blender, system, "R", ALT),
                Some(Clear(TransformProperty::Rotation))
            );
            assert_eq!(lookup_for(Unity, system, "R", ALT), None);
            assert_eq!(lookup_for(Unity, system, "Q", CMD), None);
        }
    }
    #[test]
    fn shortcut_labels_match_the_platform() {
        let hint = |keyboard, action| {
            bindings_for(Unity, keyboard)
                .find(|b| b.action == action)
                .unwrap()
                .hint_for(keyboard)
        };
        assert_eq!(hint(Keyboard::Mac, Save), "⌘S");
        assert_eq!(hint(Keyboard::Windows, Save), "Ctrl+S");
        assert_eq!(hint(Keyboard::Windows, Copy), "Ctrl+Shift+S");
        assert_eq!(hint(Keyboard::Windows, Apply), "Ctrl+Enter");
        assert_eq!(lookup_for(Blender, Keyboard::Mac, "S", CTRL | CMD), None);
    }
}
