//! Queue keyboard events only inside this application's own AppKit window.
use super::viewport::Snapshot;
use objc2_app_kit::{
    NSApplication, NSEvent, NSEventModifierFlags as Mods, NSEventType, NSText, NSWindow,
};
use objc2_foundation::NSString;
use rnkit_studio::{Playback, Tool};
use rust_native::prelude::State;

pub fn press(app: &NSApplication, w: &NSWindow, keycode: u16, key: &str, mods: Mods) {
    send(app, w, keycode, key, mods, NSEventType::KeyDown);
}
pub fn release(app: &NSApplication, w: &NSWindow, keycode: u16, key: &str) {
    send(app, w, keycode, key, Mods::empty(), NSEventType::KeyUp);
}
fn send(app: &NSApplication, w: &NSWindow, keycode: u16, key: &str, mods: Mods, kind: NSEventType) {
    let s = NSString::from_str(key);
    let event=NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        kind,Default::default(),mods,0.,w.windowNumber(),None,&s,&s,false,keycode
    ).unwrap();
    app.postEvent_atStart(&event, false);
}

pub const DONE: usize = 101;
pub enum Check {
    Key(u16, &'static str, Mods),
    Button(&'static str),
    Wait,
    Done,
}
#[derive(Default)]
pub struct Sequence {
    base: f32,
    revision: u64,
    size: (f64, f64),
    paused: u64,
}
impl Sequence {
    pub fn next(
        &mut self,
        phase: usize,
        w: &NSWindow,
        state: State<Snapshot>,
        size: (f64, f64),
        exists: impl Fn(&str) -> bool,
    ) -> Check {
        use Check::*;
        let blank = Mods::empty();
        let cmd = Mods::Command;
        let shift = Mods::Shift;
        let responder = w.firstResponder();
        let editor = responder.as_ref().and_then(|r| r.downcast_ref::<NSText>());
        state.with(|s| {
            let position = s.form.as_ref().map(|v| v.position.x).unwrap_or_default();
            let revision = s.form.as_ref().map_or(0, |v| v.revision);
            let active = s.prompt.is_some();
            match phase {
                17 if s.linked => {
                    self.size = size;
                    Button("Ball")
                }
                18 if s.tree.len() == 6 => {
                    self.base = position;
                    self.revision = revision;
                    Key(15, "r", blank)
                }
                19 if s.tool == Tool::Scale => Key(14, "e", blank),
                20 if s.tool == Tool::Rotate => Key(12, "q", blank),
                21 if s.tool == Tool::Pan => Key(13, "w", blank),
                22 if s.tool == Tool::Move => Button("Blender"),
                23 => Key(5, "g", blank),
                24 if active => Key(7, "x", blank),
                25 if active => Key(19, "2", blank),
                26 if active => Key(36, "\r", blank),
                27 if !active
                    && (position - self.base - 2.).abs() < 0.001
                    && revision == self.revision + 1 =>
                {
                    Key(6, "z", Mods::Control)
                }
                28 if (position - self.base).abs() < 0.001 => Key(15, "r", blank),
                29 if active => Key(6, "z", blank),
                30 if active => Key(25, "9", blank),
                31 if active => Key(29, "0", blank),
                32 if active => Key(53, "\u{1b}", blank),
                33 if !active && revision == self.revision => Key(120, "\u{f705}", blank),
                34 if editor.is_some() => Key(5, "g", blank),
                35 if editor.is_some_and(|v| v.string().to_string().ends_with('g')) && !active => {
                    Key(7, "x", blank)
                }
                36 if editor.is_some_and(|v| v.string().to_string().ends_with("gx")) && !active => {
                    w.makeFirstResponder(None);
                    Button("Reset")
                }
                37 => Key(99, "\u{f706}", blank),
                38 if exists("Close commands") => Key(53, "\u{1b}", blank),
                39 if !exists("Close commands") => Key(0, "A", shift),
                40 if exists("Add patrol") && exists("Next command page") => {
                    Key(53, "\u{1b}", blank)
                }
                41 if !exists("Close commands") => Key(45, "n", blank),
                42 if size.0 > self.size.0 + 260. && !exists("Apply changes") => {
                    Key(45, "n", blank)
                }
                43 if (size.0 - self.size.0).abs() < 2. && exists("Apply changes") => {
                    Key(49, " ", Mods::Control)
                }
                44 if size.0 > self.size.0 + 490.
                    && size.1 > self.size.1 + 110.
                    && !exists("Duplicate")
                    && !exists("Apply changes") =>
                {
                    Key(49, " ", Mods::Control)
                }
                45 if (size.0 - self.size.0).abs() < 2.
                    && exists("Duplicate")
                    && exists("Apply changes") =>
                {
                    Button("Timeline")
                }
                46 if exists("Rewind") => Button("Rewind"),
                47 if s.state == Playback::Paused && s.tick == 0 => Button("Advance one tick"),
                48 if s.state == Playback::Paused && s.tick == 1 => Button("Stop"),
                49 if s.state == Playback::Editing => Button("Unity"),
                50 => Key(35, "p", cmd),
                51 if s.state == Playback::Playing => Key(35, "P", cmd | shift),
                52 if s.state == Playback::Paused => {
                    self.paused = s.tick;
                    Key(35, "p", cmd | Mods::Option)
                }
                53 if s.state == Playback::Paused && s.tick == self.paused + 1 => Key(35, "p", cmd),
                54 if s.state == Playback::Editing && s.tick == 0 => Key(17, "t", blank),
                55 if s.tool == Tool::Rect => Key(16, "y", blank),
                56 if s.tool == Tool::Transform => Key(40, "k", cmd),
                57 if exists("Close commands") && editor.is_some() => Key(11, "b", blank),
                58 if editor.is_some() => Key(31, "o", blank),
                59 if editor.is_some() => Key(7, "x", blank),
                60 if exists("Add box") && !exists("Add sphere") => Key(36, "\r", blank),
                61 if s.tree.len() == 7 && !exists("Close commands") => Key(2, "d", cmd),
                62 if s.tree.len() == 8 => Key(6, "z", cmd),
                63 if s.tree.len() == 7 => Key(6, "Z", cmd | shift),
                64 if s.tree.len() == 8 => Button("Console"),
                65 if exists("Clear") => Button("Clear"),
                66 => Button("Project"),
                67 if exists("Refresh") => Key(13, "w", blank),
                68 if s.tool == Tool::Move && s.tree.len() == 8 => {
                    self.revision = revision;
                    Key(120, "\u{f705}", blank)
                }
                69 if editor.is_some() => Key(0, "a", cmd),
                70 if editor.is_some() => Key(51, "\u{7f}", blank),
                71 if editor.is_some_and(|v| v.string().is_empty()) => Key(1, "s", cmd),
                72 if revision == self.revision && s.dirty && editor.is_some() => {
                    Key(5, "g", blank)
                }
                73 if editor.is_some() => Key(7, "x", blank),
                74 if editor.is_some() => Key(26, "7", blank),
                75 if editor.is_some_and(|v| v.string().to_string() == "gx7") => Key(1, "s", cmd),
                76 if revision != self.revision
                    && !s.dirty
                    && s.form.as_ref().is_some_and(|n| n.name == "gx7") =>
                {
                    Key(3, "f", cmd)
                }
                77 if editor.is_some() => Key(20, "#", shift),
                78 if editor.is_some() => Key(18, "1", blank),
                79 if editor.is_some_and(|v| v.string().to_string() == "#1") => {
                    Key(36, "\r", blank)
                }
                80 if s.form.as_ref().is_some_and(|v| v.id.0 == 1) => Button("Clear search"),
                81 if editor.is_none() => Key(125, "\u{f701}", blank),
                82 if s.form.as_ref().is_some_and(|v| v.id.0 == 2) => Key(126, "\u{f700}", blank),
                83 if s.form.as_ref().is_some_and(|v| v.id.0 == 1) => Key(6, "z", cmd),
                84 if s.dirty && !s.tree.iter().any(|n| n.name == "gx7") => {
                    Key(6, "Z", cmd | shift)
                }
                85 if !s.dirty && s.tree.len() == 8 && s.tree.iter().any(|n| n.name == "gx7") => {
                    Button("Blender")
                }
                86 if s.form.is_some() => Key(45, "n", blank),
                87 if !exists("Apply changes") => Key(120, "\u{f705}", blank),
                88 if editor.is_some() && exists("Apply changes") => {
                    w.makeFirstResponder(None);
                    Key(49, " ", Mods::Control)
                }
                89 if !exists("Duplicate") && !exists("Apply changes") => Key(3, "f", cmd),
                90 if editor.is_some() && exists("Duplicate") => Key(20, "#", shift),
                91 if editor.is_some_and(|v| v.string().to_string() == "#") => Key(18, "1", blank),
                92 if editor.is_some_and(|v| v.string().to_string() == "#1") => {
                    Key(36, "\r", blank)
                }
                93 if s.form.as_ref().is_some_and(|v| v.id.0 == 1) => Button("Clear search"),
                94 if editor.is_none() => {
                    self.base = position;
                    self.revision = revision;
                    Key(5, "g", blank)
                }
                95 if active => Key(7, "x", blank),
                96 if active => Key(22, "6", blank),
                97 if active => Key(36, "\r", blank),
                98 if !active
                    && (position - self.base - 6.).abs() < 0.001
                    && revision == self.revision + 1 =>
                {
                    Key(5, "g", Mods::Option)
                }
                99 if position == 0. && revision == self.revision + 2 => Key(6, "z", Mods::Control),
                100 if (position - self.base - 6.).abs() < 0.001
                    && revision == self.revision + 1 =>
                {
                    Key(6, "z", Mods::Control)
                }
                DONE if !s.dirty
                    && revision == self.revision
                    && (position - self.base).abs() < 0.001
                    && s.tree.len() == 8
                    && s.tree.iter().any(|n| n.name == "gx7") =>
                {
                    Done
                }
                _ => Wait,
            }
        })
    }
}
