//! Inspect the actual native labels and controls. Test with a 120 Hz editor
//! and a 60 Hz project, including a failed mount and a restarted world.
use super::{components::Next, viewport::Snapshot};
use anyhow::{Result, ensure};
use objc2_app_kit::{NSTextField, NSView};
use rnkit_game::scene::{NodeId, SceneDocument};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub struct Sequence {
    phase: u8,
    changed: Instant,
    selected: Option<NodeId>,
    paused: u64,
    saved: Vec<u8>,
    keys: u8,
    narrow: bool,
}
fn collect(view: &NSView, text: &mut Vec<String>) {
    if let Some(v) = view.downcast_ref::<NSTextField>() {
        text.push(v.stringValue().to_string());
    }
    let children = view.subviews();
    for i in 0..children.len() {
        collect(&children.objectAtIndex(i), text);
    }
}
impl Sequence {
    pub fn new() -> Self {
        Self {
            phase: if std::env::args().any(|s| s == "--narrow") {
                100
            } else {
                0
            },
            narrow: std::env::args().any(|s| s == "--narrow"),
            changed: Instant::now(),
            selected: None,
            paused: 0,
            saved: Vec::new(),
            keys: if std::env::args_os().any(|s| s == "--pointer-only") {
                2
            } else {
                0
            },
        }
    }
    pub fn pressed(&mut self) {
        self.phase = if self.phase == 102 { 0 } else { self.phase + 1 };
        self.changed = Instant::now();
    }
    pub fn next(
        &mut self,
        state: rust_native::prelude::State<Snapshot>,
        file: &Path,
        root: &NSView,
        notice: &str,
        hittable: impl Fn(&str) -> bool,
    ) -> Result<Next> {
        use Next::*;
        // AppKit can synchronously publish a size or focus change. Never
        // hold a reactive read guard over a native call.
        let (count, dirty, redo, current) = state.with(|s| {
            (
                s.tree.len(),
                s.dirty,
                s.redo,
                s.form.as_ref().map(|item| item.id),
            )
        });
        let mut text = Vec::new();
        collect(root, &mut text);
        let has = |v: &str| text.iter().any(|s| s == v);
        let elapsed = self.changed.elapsed();
        let tick = text
            .iter()
            .find_map(|s| s.strip_prefix("Tick ")?.parse::<u64>().ok());
        let playing = (has("Playing") || has("Replaying"))
            && has("60 Hz simulation")
            && text.iter().any(|s| {
                s.strip_suffix(" events")
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0)
                    > 0
            });
        if (self.phase == 3 && has("Playing") || self.phase == 34 && has("Recording"))
            && self.keys < 2
        {
            use objc2_app_kit::{NSApplication, NSEventModifierFlags};
            let app = NSApplication::sharedApplication(objc2::MainThreadMarker::new().unwrap());
            let window = root.window().unwrap();
            if !window.isKeyWindow() {
                ensure!(
                    elapsed < Duration::from_secs(6),
                    "Keyboard test needs this Studio window in the foreground. For the window layout and button check only, use --runtime --pointer-only"
                );
                return Ok(Wait);
            }
            if self.keys == 1 && elapsed < Duration::from_millis(350) {
                return Ok(Wait);
            }
            if self.keys == 0 {
                self.changed = Instant::now();
                super::keys::press(&app, &window, 2, "d", NSEventModifierFlags::empty());
                super::keys::press(&app, &window, 49, " ", NSEventModifierFlags::empty());
            } else {
                super::keys::release(&app, &window, 2, "d");
                super::keys::release(&app, &window, 49, " ");
            }
            self.keys += 1;
            return Ok(Wait);
        }

        let replaying = text
            .iter()
            .any(|s| s.starts_with("walk ") && s.contains("Loop "));
        let editor = !has("Project game") && count == 2 && dirty;
        ensure!(
            elapsed.as_secs() < 10,
            "Runtime step {} timed out, {tick:?}, {notice}, {:?}",
            self.phase,
            text.iter().rev().take(16).collect::<Vec<_>>()
        );
        let action = match self.phase {
            100 if has("Hierarchy")
                && !has("Inspector")
                && elapsed >= Duration::from_millis(500) =>
            {
                let size = root.bounds().size;
                ensure!(
                    size.width <= 881. && size.height <= 621.,
                    "Expected a narrow window, got {size:?}"
                );
                println!("Narrow {size:?}");
                "Inspector"
            }
            101 if !has("Hierarchy")
                && has("Inspector")
                && elapsed >= Duration::from_millis(680) =>
            {
                // Do not invoke this command or overwrite the user's clipboard.
                ensure!(
                    current.is_some() && hittable("Copy Rust"),
                    "Cannot hit Copy Rust in compact Inspector"
                );
                "Inspector"
            }
            102 if !has("Hierarchy")
                && !has("Inspector")
                && elapsed >= Duration::from_millis(350) =>
            {
                "Hierarchy"
            }
            103 if has("Hierarchy")
                && has("Inspector")
                && redo
                && elapsed >= Duration::from_millis(500) =>
            {
                println!("Restored both sidebars after compact editing");
                return Ok(Done);
            }
            0 if count == 1
                && (!self.narrow
                    || (has("Hierarchy") && elapsed >= Duration::from_millis(680))) =>
            {
                self.saved = std::fs::read(file)?;
                "Ball"
            }
            1 if editor => {
                self.selected = current;
                ensure!(current.is_some(), "Unsaved object was not selected");
                if !self.narrow && !hittable("Copy Rust") {
                    return Ok(Wait);
                }
                "Run game"
            }
            2 if editor && notice.contains("Expected load failure") => "Run game",
            3 if playing => "Profiler",
            4 if has("Live profiler") && text.iter().any(|s| s.contains("Game ticks")) => "120 Hz",
            5 if playing && elapsed >= Duration::from_millis(1560) => "Pause game",
            6 if has("Paused") && elapsed >= Duration::from_millis(610) => "Save trace",
            7 if text.iter().any(|s| s.starts_with("Saved target/")) => {
                let root = file.parent().unwrap().parent().unwrap();
                let path = text
                    .iter()
                    .find_map(|s| s.strip_prefix("Saved target/"))
                    .unwrap();
                let trace = rnkit_game::inspect::Trace::open(root.join("target").join(path))?;
                ensure!(
                    trace.profile.simulation_hz == Some(60) && trace.profile.target_hz == 120,
                    "budget changed simulation or export"
                );
                ensure!(
                    trace.frames.len() > 1 && trace.frames.len() <= 240,
                    "unbounded or missing frames"
                );
                ensure!(trace.counters.get("Game ticks") == tick, "counter mismatch");
                println!(
                    "Live trace frames={} ticks={tick:?} target={} simulation={:?}",
                    trace.frames.len(),
                    trace.profile.target_hz,
                    trace.profile.simulation_hz
                );
                let mut args = std::env::args_os();
                if args.any(|v| v == "--trace-out") {
                    let dest = args.next().ok_or_else(|| {
                        anyhow::anyhow!("Expected a new filename after --trace-out")
                    })?;
                    let out = std::fs::File::create_new(dest)?;
                    serde_json::to_writer(out, &trace)?;
                }
                "Dismiss"
            }
            8 if text.iter().any(|s| s.contains("Game ticks")) => "Counters",
            9 if has("Game ticks") && has(&tick.unwrap_or_default().to_string()) => "Counters",
            10 if has("Main CPU p95") => "Close profiler",
            11 if has("Paused") && elapsed >= Duration::from_millis(400) && tick.is_some() => {
                self.paused = tick.unwrap();
                "Step game"
            }
            12 if has("Paused") && elapsed >= Duration::from_millis(420) => {
                ensure!(
                    tick == Some(self.paused + 1),
                    "Step advanced from {} to {tick:?}",
                    self.paused
                );
                println!("One fixed game tick {} -> {}", self.paused, self.paused + 1);
                "Resume game"
            }
            13 if playing && tick.is_some_and(|t| t > self.paused + 1) => "Restart game",
            14 if playing => "Profiler",
            15 if playing && has("Live profiler") => "Input",
            16 if text.iter().any(|s| s.contains("different-rate.input.json")) => "Replay input",
            17 if has("Playing") && text.iter().any(|s| s.contains("uses 60 ticks/s")) => {
                "Next input"
            }
            18 if text.iter().any(|s| s.contains("walk.input.json")) => "Replay input",
            19 if playing && replaying && has("Live profiler") && tick.is_some_and(|t| t > 30) => {
                "Pause game"
            }
            20 if has("Paused") && replaying && elapsed >= Duration::from_millis(430) => {
                self.paused = tick.unwrap();
                "Step game"
            }
            21 if has("Paused") && replaying && elapsed >= Duration::from_millis(470) => {
                ensure!(
                    tick == Some(self.paused + 1),
                    "Replayed step from {} to {tick:?}",
                    self.paused
                );
                "Save trace"
            }
            22 if text.iter().any(|s| s.starts_with("Saved target/")) => {
                let dir = file.parent().unwrap().parent().unwrap();
                let path = text
                    .iter()
                    .find_map(|s| s.strip_prefix("Saved target/"))
                    .unwrap();
                let trace = rnkit_game::inspect::Trace::open(dir.join("target").join(path))?;
                super::check_input_trace(dir, &trace, self.paused + 1)?;
                let mut args = std::env::args_os();
                if args.any(|v| v == "--replay-out") {
                    let dest = std::path::PathBuf::from(args.next().ok_or_else(|| {
                        anyhow::anyhow!("Expected a new directory after --replay-out")
                    })?);
                    std::fs::create_dir(&dest)?;
                    let source = dir.join("target").join(path);
                    for file in ["frames.json", "input-script.json"] {
                        std::fs::copy(source.with_file_name(file), dest.join(file))?;
                    }
                }
                println!(
                    "Replay, fixed step {} -> {}, verified game counters {:?}",
                    self.paused,
                    self.paused + 1,
                    trace.input
                );
                "Dismiss"
            }
            23 if has("Paused") && replaying => "Resume game",
            24 if playing && replaying && tick.is_some_and(|t| t > self.paused + 1) => {
                "Close profiler"
            }
            25 if playing
                && replaying
                && !has("Live profiler")
                && elapsed >= Duration::from_millis(520) =>
            {
                "Profiler"
            }
            26 if playing
                && replaying
                && has("Live profiler")
                && tick.is_some_and(|t| t > self.paused + 1) =>
            {
                "Restart game"
            }
            27 if playing && replaying && has("Live profiler") => "Input",
            28 if text.iter().any(|s| s.contains("walk.input.json")) => "Live input",
            29 if playing && !replaying && has("Live profiler") => "Close profiler",
            30 if playing && !replaying && !has("Live profiler") => "Stop game",
            31 if editor && notice.starts_with("Project game stopped") => {
                ensure!(current == self.selected, "Stop changed selection");
                "Run game"
            }
            32 if playing => "Input",
            33 if text.iter().any(|s| s.contains("different-rate.input.json")) => {
                if !std::env::args().any(|s| s == "--pointer-only") {
                    self.keys = 0;
                }
                "Record"
            }
            34 if has("Recording")
                && has("REC")
                && tick.is_some_and(|t| t >= 38)
                && elapsed >= Duration::from_millis(650) =>
            {
                "Stop game"
            }
            35 if has("Keep take") => "Keep take",
            36 if has("Recording")
                && !has("Keep take")
                && std::env::args().any(|v| v == "--recover-take") =>
            {
                self.phase = 108;
                self.changed = Instant::now();
                let size = root.bounds().size;
                root.window()
                    .unwrap()
                    .setContentSize(objc2_foundation::NSSize::new(
                        size.width + 42.,
                        size.height + 12.,
                    ));
                return Ok(Wait);
            }
            108 if has("STOP")
                && has("Save part")
                && text.iter().any(|s| s.contains("ticks available")) =>
            {
                self.phase = 36;
                self.paused = tick.unwrap_or(0);
                println!(
                    "Saving interrupted input explicitly through tick {}",
                    self.paused
                );
                "Save part"
            }
            36 if has("Recording") && !has("Keep take") => "Save input",
            37 if has("Paused")
                && has("SAVED")
                && has("Copy test")
                && text
                    .iter()
                    .any(|s| s.contains("Saved checks/take-001.input.json")) =>
            {
                let dir = file.parent().unwrap().parent().unwrap();
                if std::env::args().any(|v| v == "--recover-take") {
                    ensure!(
                        tick == Some(self.paused) && text.iter().any(|s| s.contains("ticks only")),
                        "Expected the last complete tick and a partial save notice, got {tick:?}"
                    );
                }
                ensure!(hittable("Copy test"), "Cannot hit Copy test after saving");
                self.paused = tick.unwrap_or(0);
                super::check_saved_input(
                    dir,
                    self.paused,
                    !std::env::args().any(|s| s == "--pointer-only"),
                )?;
                "Replay take"
            }
            38 if playing
                && text
                    .iter()
                    .any(|s| s.contains("take-001") && s.contains("Finished"))
                && tick.is_some_and(|t| t >= self.paused) =>
            {
                "Stop game"
            }
            39 if editor && notice.starts_with("Project game stopped") => {
                ensure!(current == self.selected, "Reopening changed selection");
                "Undo"
            }
            // Undo keeps the high-water node ID for the next edit. The
            // redo entry and the on-disk document are the invariants here.
            40 if count == 1 && redo => {
                ensure!(
                    std::fs::read(file)? == self.saved,
                    "Game rewrote the original"
                );
                ensure!(
                    SceneDocument::load(file)?.nodes().len() == 1,
                    "Linked game altered the saved scene"
                );
                if self.narrow {
                    self.phase = 103;
                    self.changed = Instant::now();
                    root.window()
                        .unwrap()
                        .setContentSize(objc2_foundation::NSSize::new(1232., 734.));
                    return Ok(Wait);
                }
                return Ok(Done);
            }
            _ => return Ok(Wait),
        };
        Ok(Press(action))
    }
}
