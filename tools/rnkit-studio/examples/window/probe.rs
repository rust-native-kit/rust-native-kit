//! A real surface must be acquired again after restoring a parked editor.
//! With --pixels, also verify what AppKit composites for this window. This
//! tests content, independently of whether the panel showed that image.
use super::viewport::{Command, Viewport};
use anyhow::{Context, Result, ensure};
use objc2::rc::Weak;
use objc2_app_kit::{NSView, NSWindow, NSWindowOcclusionState};
use rnkit_game::{
    GameHandle, GameView,
    bevy::{
        prelude::{Image, IntoScheduleConfigs, Query, Res, With},
        render::{
            Render, RenderApp, RenderSystems, render_resource::PipelineCache,
            view::window::ExtractedWindow,
        },
        window::PrimaryWindow,
    },
};
use rnkit_studio::Inspector;
use rust_native::macos::NativeExt;
use std::{cell::RefCell, rc::Rc};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

enum Stage {
    Initial,
    Minimized(Instant),
    Restored,
    Moved,
    Finished,
}
pub struct Probe {
    handle: GameHandle<Command>,
    ready: Arc<AtomicU64>,
    displayed: Arc<[AtomicU64]>,
    last: u64,
    stable: Option<(Instant, u64)>,
    stage: Stage,
    pixels: bool,
    origin: Option<f64>,
    surface: Rc<RefCell<Option<Weak<NSView>>>>,
}
impl Probe {
    pub fn install(view: GameView<Viewport>, screens: bool) -> (GameView<Viewport>, Self) {
        let probe = Self {
            handle: view.handle(),
            ready: Default::default(),
            // Observe existing drawables only. A readback or forced redraw
            // would mask a missing wake-up in an OnDemand viewport.
            displayed: (0..if screens { 512 } else { 0 })
                .map(|_| AtomicU64::new(u64::MAX - 1))
                .collect(),
            last: 0,
            stable: None,
            stage: Stage::Initial,
            pixels: std::env::args().any(|a| a == "--pixels"),
            origin: None,
            surface: Default::default(),
        };
        let surface = probe.surface.clone();
        let view = view.with_native(move |v: &NSView| {
            *surface.borrow_mut() = Some(Weak::new(v));
        });
        let ready = probe.ready.clone();
        let displayed = probe.displayed.clone();
        let view = view.configure(move |app| {
            let count = ready.clone();
            let displayed = displayed.clone();
            let acquired = move |windows: Query<&ExtractedWindow, With<PrimaryWindow>>,
                                 queue: Res<rnkit_game::bevy::render::renderer::RenderQueue>,
                                 cache: Res<PipelineCache>| {
                if let Ok(window) = windows.single()
                    && let Some(image) = window.swap_chain_texture.as_ref()
                    && cache.pipelines().next().is_some()
                    && cache.waiting_pipelines().next().is_none()
                {
                    let n = count.fetch_add(1, Ordering::Release) as usize;
                    if n < displayed.len()
                        && !rnkit_game::apple::observe_presentation(
                            Some(&image.texture),
                            &queue,
                            displayed.clone(),
                            n,
                        )
                    {
                        displayed[n].store(u64::MAX, Ordering::Release);
                    }
                }
            };
            app.sub_app_mut(RenderApp).add_systems(
                Render,
                acquired
                    .after(RenderSystems::PrepareViews)
                    .before(RenderSystems::Render),
            );
        });
        (view, probe)
    }

    pub fn surface_size(&self) -> (f64, f64) {
        let v = self
            .surface
            .borrow()
            .as_ref()
            .and_then(Weak::load)
            .expect("GameView remains mounted");
        (v.bounds().size.width, v.bounds().size.height)
    }
    pub fn describe(&self, w: &NSWindow) {
        let stats = self.handle.frame_stats().unwrap_or_default();
        let (updates, retries) = (stats.updates, stats.presentation_retries);
        let acquired = self.ready.load(Ordering::Acquire);
        let visible = w.occlusionState().contains(NSWindowOcclusionState::Visible);
        let (mut submitted, mut skipped, mut pending) = (0, 0, 0);
        for v in self.displayed.iter().take(acquired as usize) {
            match v.load(Ordering::Acquire) {
                0 => skipped += 1,
                n if n >= u64::MAX - 1 => pending += 1,
                _ => submitted += 1,
            }
        }
        println!(
            "Viewport key={} visible={visible} updates={updates} ready={acquired} displayed={submitted} skipped={skipped} pending={pending} retries={retries}",
            w.isKeyWindow()
        );
    }
    pub fn ready(&self) -> usize {
        self.ready.load(Ordering::Acquire) as usize
    }
    pub fn presented(&self, since: usize) -> Result<bool> {
        let end = self.ready();
        ensure!(
            end <= self.displayed.len(),
            "Studio presentation sample budget exhausted"
        );
        for slot in &self.displayed[since..end] {
            let time = slot.load(Ordering::Acquire);
            ensure!(
                time != u64::MAX,
                "This build lacks Metal presentation timestamps"
            );
            if time > 0 && time < u64::MAX - 1 {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn send(&self, command: Command) -> Result<()> {
        ensure!(self.handle.send(command).is_ok(), "Viewport disconnected");
        Ok(())
    }
    pub fn advance(
        &mut self,
        now: Instant,
        w: &NSWindow,
        form: impl FnOnce() -> Option<Inspector>,
    ) -> Result<bool> {
        if matches!(self.stage, Stage::Finished) {
            return Ok(true);
        }
        let visible = w.occlusionState().contains(NSWindowOcclusionState::Visible);
        if let Stage::Minimized(at) = self.stage {
            if w.isMiniaturized() && !visible && now.duration_since(at) > Duration::from_millis(500)
            {
                self.last = self.ready.load(Ordering::Acquire);
                self.stage = Stage::Restored;
                w.deminiaturize(None);
                w.makeKeyAndOrderFront(None);
                w.orderFrontRegardless();
            }
            return Ok(false);
        }
        let n = self.ready.load(Ordering::Acquire);
        let Some(stats) = self.handle.frame_stats() else {
            return Ok(false);
        };
        if !visible || n <= self.last {
            return Ok(false);
        }
        let (at, updates) = *self.stable.get_or_insert((now, stats.updates));
        if stats.updates != updates {
            self.stable = None;
            return Ok(false);
        }
        if now.duration_since(at) < Duration::from_millis(650) {
            return Ok(false);
        }
        let x = if self.pixels {
            Some(cube_center(w)?)
        } else {
            None
        };
        println!("Viewport parked at {updates} updates, {n} ready images, cube x {x:?}");
        self.stable = None;
        self.last = n;
        match self.stage {
            Stage::Initial if !self.pixels && std::env::args().any(|s| s == "--keys") => {
                self.stage = Stage::Finished;
                return Ok(true);
            }
            Stage::Initial => {
                self.origin = x;
                self.stage = Stage::Minimized(now);
                w.miniaturize(None);
            }
            Stage::Restored => {
                if let (Some(a), Some(b)) = (self.origin, x) {
                    ensure!((a - b).abs() < 0.03, "restoring a window moved the scene");
                }
                let mut form = form().context("missing cube inspector")?;
                form.position.x = 2.;
                ensure!(
                    self.handle.send(Command::Apply(Box::new(form))).is_ok(),
                    "viewport unavailable"
                );
                self.stage = Stage::Moved;
            }
            Stage::Moved => {
                let field = form().context("no selection after edit")?;
                println!(
                    "Inspector revision {} position {:?}",
                    field.revision, field.position
                );
                ensure!(
                    (field.position.x - 2.).abs() < 0.00001,
                    "inspector did not update (x = {})",
                    field.position.x
                );
                if let (Some(a), Some(b)) = (self.origin, x) {
                    ensure!(b - a > 0.05, "viewport still shows the stale cube");
                }
                self.stage = Stage::Finished;
            }
            Stage::Minimized(_) | Stage::Finished => unreachable!(),
        }
        Ok(false)
    }
}

// This check is opt-in. Only capture the test's own window and delete
// the temporary image immediately. A denied capture fails the pixel check.
fn cube_center(window: &NSWindow) -> Result<f64> {
    use rnkit_game::bevy::{
        asset::RenderAssetUsages,
        image::{CompressedImageFormats, ImageSampler, ImageType},
    };
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("viewport.png");
    let id = window.windowNumber();
    ensure!(id > 0, "window missing");
    let status = std::process::Command::new("/usr/sbin/screencapture")
        .args(["-o", "-x", "-l", &id.to_string()])
        .arg(&path)
        .status()?;
    ensure!(
        status.success(),
        "could not capture the Studio check window"
    );
    let image = Image::from_buffer(
        &std::fs::read(path)?,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::MAIN_WORLD,
    )?;
    let (width, height) = (image.width() as usize, image.height() as usize);
    let data = image.data.context("missing capture pixels")?;
    ensure!(
        width > 0 && height > 0 && data.len() == width * height * 4,
        "expected an RGBA capture"
    );
    let mut sum = 0usize;
    let mut count = 0usize;
    // Skip the controls, swatches and inspector. Measure the horizontal
    // centroid of the teal material with some tolerance for color profiles.
    for y in height / 4..height * 4 / 5 {
        for x in width / 4..width * 3 / 4 {
            let offset = (y * width + x) * 4;
            let [r, g, b, _] = data[offset..offset + 4] else {
                unreachable!()
            };
            if g > 110 && b > 100 && g.saturating_sub(r) > 32 {
                count += 1;
                sum += x;
            }
        }
    }
    ensure!(
        count > width * height / 1500,
        "missing 3D cube in the window"
    );
    Ok(sum as f64 / count as f64 / width as f64)
}

impl Probe {
    /// Post to this test's own AppKit surface, without using the user's
    /// mouse, global accessibility or any window belonging to another app.
    pub(super) fn tile_stroke(&self, w: &NSWindow, points: &[(f64, f64)]) -> Result<()> {
        use objc2_app_kit::{
            NSApplication, NSEvent, NSEventModifierFlags as Mods, NSEventType as Kind,
        };
        use objc2_foundation::NSPoint;
        let view = self
            .surface
            .borrow()
            .as_ref()
            .and_then(Weak::load)
            .context("unmounted GameView")?;
        ensure!(
            view.window()
                .is_some_and(|v| v.windowNumber() == w.windowNumber())
                && w.isKeyWindow(),
            "Expected the game view in this test's focused window"
        );
        let app = NSApplication::sharedApplication(objc2::MainThreadMarker::new().unwrap());
        let size = view.bounds().size;
        for (i, &(x, y)) in points.iter().enumerate() {
            let pt = NSPoint::new(
                x * size.width,
                (if view.isFlipped() { y } else { 1. - y }) * size.height,
            );
            let point = view.convertPoint_toView(pt, None);
            ensure!(
                w.contentView()
                    .and_then(|r| r.hitTest(point))
                    .is_some_and(|v| v.isDescendantOf(&view)),
                "A panel covers the brush at {point:?} in {size:?}"
            );
            let phase = if i == 0 {
                Kind::LeftMouseDown
            } else if i + 1 == points.len() {
                Kind::LeftMouseUp
            } else {
                Kind::LeftMouseDragged
            };
            let event=NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                phase,point,Mods::empty(),0.,w.windowNumber(),None,i as isize+1,1,if i+1==points.len(){0.}else{1.}
            ).context("create brush event")?;
            app.postEvent_atStart(&event, false);
        }
        println!("Window-local stroke {:?}, view {:?}", points, size);
        Ok(())
    }
}
