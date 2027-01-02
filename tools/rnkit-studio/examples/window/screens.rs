//! Exercise AppKit hit testing and the real reference screen picker.
//! --review-scene FILE loads a validated, self-contained document into the
//! temporary project. The source project and workspace settings are untouched.
use super::{
    probe::Probe,
    viewport::{Command, Snapshot},
};
use anyhow::{Context, Result, ensure};
use objc2_app_kit::{NSButton, NSView, NSWindow, NSWindowOcclusionState};
use rnkit_game::scene::SceneDocument;
use rnkit_studio::{ScreenPreset, ScreenPreview};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub fn copy_scene(file: &Path) -> Result<bool> {
    let mut args = std::env::args_os();
    if !args.any(|v| v == "--review-scene") {
        return Ok(false);
    }
    let source = args.next().context("--review-scene needs a scene file")?;
    let document = SceneDocument::load(&source)?;
    std::fs::create_dir_all(file.parent().context("No scene folder")?)?;
    document.save(file)?;
    Ok(true)
}

pub enum Next {
    Press(&'static str),
    Wait,
    Done,
}
pub struct Sequence {
    original: Vec<u8>,
    step: usize,
    baseline: Option<(bool, Option<u64>)>,
    after: Option<usize>,
    restore: Restore,
}

enum Restore {
    Initial,
    Minimizing(Instant),
    Hidden(Instant, usize),
    Waiting,
    Restored,
}

impl Sequence {
    pub fn new(file: &Path) -> Result<Self> {
        Ok(Self {
            original: std::fs::read(file)?,
            step: 0,
            baseline: None,
            after: Some(0),
            restore: Restore::Initial,
        })
    }
    pub fn pressed(&mut self, label: &str, ready: usize) {
        // Opening a picker or reading setup instructions changes native
        // controls only. It must not depend on an extra on-demand frame.
        self.after = (!matches!(label, "Reference screen" | "Game setup" | "Back to scene"))
            .then_some(ready);
        self.step += 1;
    }
    pub fn next(
        &mut self,
        state: &Snapshot,
        file: &Path,
        probe: &Probe,
        w: &NSWindow,
        now: Instant,
    ) -> Result<Next> {
        let visible = w.occlusionState().contains(NSWindowOcclusionState::Visible);
        if let Some(after) = self.after {
            if !visible || !probe.presented(after)? {
                return Ok(Next::Wait);
            }
            self.after = None;
        }
        let history = (state.dirty, state.form.as_ref().map(|f| f.revision));
        ensure!(
            *self.baseline.get_or_insert(history) == history,
            "Screen controls changed the editing revision"
        );
        let phone = ScreenPreview {
            preset: ScreenPreset::Phone,
            ..Default::default()
        };
        let landscape = ScreenPreview {
            rotated: true,
            ..phone
        };
        let hidden = ScreenPreview {
            guides: false,
            ..landscape
        };
        let tablet = ScreenPreview {
            preset: ScreenPreset::Tablet,
            ..Default::default()
        };
        let free = ScreenPreview::default();
        let expected = [
            (free, "Game setup"),
            (free, "Back to scene"),
            (free, "Reference screen"),
            (free, "Screen · Phone  390 × 844"),
            (phone, "Frame all"),
            (phone, "Rotate reference screen"),
            (landscape, "Frame all"),
            (landscape, "Toggle safe area and thirds"),
            (hidden, "Toggle safe area and thirds"),
            (landscape, "Reference screen"),
            (landscape, "Screen · Tablet  1024 × 768"),
            (tablet, "Frame all"),
            (tablet, "Reference screen"),
            (tablet, "Screen · Free aspect"),
            (free, "Home"),
        ];
        if let Some(&(before, label)) = expected.get(self.step) {
            if state.screen != before {
                return Ok(Next::Wait);
            }
            return Ok(Next::Press(label));
        }
        match self.restore {
            Restore::Initial => {
                ensure!(state.screen == free, "Free aspect was not restored");
                w.miniaturize(None);
                self.restore = Restore::Minimizing(now);
                return Ok(Next::Wait);
            }
            Restore::Minimizing(at) => {
                if w.isMiniaturized()
                    && !visible
                    && now.duration_since(at) > Duration::from_millis(500)
                {
                    let count = probe.ready();
                    probe.send(Command::Screen(ScreenPreset::Tablet))?;
                    probe.send(Command::RotateScreen)?;
                    self.restore = Restore::Hidden(now, count);
                }
                return Ok(Next::Wait);
            }
            Restore::Hidden(at, count) => {
                if now.duration_since(at) > Duration::from_millis(320) {
                    ensure!(
                        probe.ready() == count,
                        "A minimized viewport acquired a new image"
                    );
                    self.after = Some(count);
                    self.restore = Restore::Waiting;
                    w.deminiaturize(None);
                    w.makeKeyAndOrderFront(None);
                    w.orderFrontRegardless();
                }
                return Ok(Next::Wait);
            }
            Restore::Waiting => {
                if state.screen
                    != (ScreenPreview {
                        rotated: true,
                        ..tablet
                    })
                {
                    return Ok(Next::Wait);
                }
                println!("Passed hidden commands and Metal presentation after restore.");
                self.after = Some(probe.ready());
                probe.send(Command::Screen(ScreenPreset::Free))?;
                self.restore = Restore::Restored;
                return Ok(Next::Wait);
            }
            Restore::Restored if state.screen != free => return Ok(Next::Wait),
            Restore::Restored => {}
        }
        ensure!(
            std::fs::read(file)? == self.original,
            "Screen controls wrote the document"
        );
        Ok(Next::Done)
    }
}

pub fn hittable(root: &NSView, b: &NSButton, title: &str) -> bool {
    if !b.isEnabled() || b.isHiddenOrHasHiddenAncestor() {
        return false;
    }
    let size = b.bounds().size;
    let center = objc2_foundation::NSPoint::new(size.width * 0.5, size.height * 0.5);
    let point = b.convertPoint_toView(center, None);
    if !root.hitTest(point).is_some_and(|v| v.isDescendantOf(b)) {
        eprintln!(
            "Hit test failed for {title} at {point:?}: {:?}",
            root.hitTest(point)
        );
        return false;
    }
    println!("Native button {title} {size:?}");
    true
}

pub fn press(root: &NSView, b: &NSButton, title: &str) -> bool {
    if !hittable(root, b, title) {
        return false;
    }
    if !rust_native::macos::send_button_action(b) {
        rust_native::macos::perform_click(b);
    }
    true
}
