//! Opt-in WinUI check host only. Feed this window's ordinary navigation
//! functions. No OS input, screen capture, or changes to the edited document.
use super::*;
use rnkit_game::{
    SceneRunner, Session,
    bevy::{
        input::touch::TouchPhase,
        prelude::{First, IntoScheduleConfigs, Last, Res, ResMut, Update},
        render::{Render, RenderApp, RenderSystems},
    },
    scene::{SceneCamera, SceneSource},
};
use rust_native::windows::{Local, sdk::Microsoft::UI::Xaml::Media::CompositionTarget};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[path = "camera_check/display.rs"]
mod display;
const FRAMES: usize = 240;

#[derive(Default)]
struct Samples {
    sent: usize,
    eye: Option<Vec3>,
    ready: Option<Instant>,
    first: Option<Instant>,
    last: Option<Instant>,
    begin: Option<Instant>,
    previous: Option<Instant>,
    waiting_for_render: bool,
    ended: bool,
    frames: usize,
    display: display::Display,
    drag_step: u32,
    drag_moved: bool,
    notified: bool,
    switched: bool,
    input_cost: Vec<u64>,
    gaps: Vec<u64>,
    app: Vec<u64>,
    extracted: Vec<u64>,
    prepared: Vec<u64>,
    render: Vec<u64>,
    oldest: Vec<u64>,
    latest: Vec<u64>,
}
fn micros(start: Instant, end: Instant) -> u64 {
    end.saturating_duration_since(start).as_micros() as u64
}

fn summary(raw: &[u64]) -> serde_json::Value {
    if raw.is_empty() {
        return serde_json::Value::Null;
    }
    let mut sorted = raw.to_vec();
    sorted.sort_unstable();
    let at = |p: usize| sorted[(sorted.len() * p).div_ceil(100) - 1];
    serde_json::json!([at(50), at(95), at(99), at(100)])
}
impl Samples {
    fn update(&mut self, eye: Vec3) {
        let now = Instant::now();
        self.ready.get_or_insert(now);
        let prev = self.eye.replace(eye);
        if self.ended
            && !self.drag_moved
            && self.drag_step > 1
            && prev.is_some_and(|last| last != eye)
        {
            self.drag_moved = true;
            eprintln!("RNKIT_DRAG started steps={}", self.drag_step);
        }
        if self.sent == 0 || self.ended {
            return;
        }
        self.frames += 1;
        if prev != Some(eye) && self.first.is_some() {
            self.waiting_for_render = true;
            if let Some(t) = self.begin {
                self.app.push(micros(t, now));
            }
        }
    }
    fn mark(&mut self, prepared: bool) {
        if self.waiting_for_render
            && let Some(t) = self.begin
        {
            let elapsed = micros(t, Instant::now());
            if prepared {
                self.prepared.push(elapsed);
            } else {
                self.extracted.push(elapsed);
            }
        }
    }
    fn render(&mut self) {
        if !std::mem::take(&mut self.waiting_for_render) {
            return;
        }
        let now = Instant::now();
        if let Some(t) = self.first.take() {
            self.oldest.push(micros(t, now));
        }
        if let Some(t) = self.last.take() {
            self.latest.push(micros(t, now));
        }
        if let Some(t) = self.previous.replace(now) {
            self.gaps.push(micros(t, now));
        }
        if let Some(t) = self.begin {
            self.render.push(micros(t, now));
        }
    }
    fn report(&self) -> serde_json::Value {
        let seconds = self.gaps.iter().sum::<u64>() as f64 * 1e-6;
        serde_json::json!({
            "probe":std::env::var("RNKIT_STUDIO_CAMERA_MODE").unwrap_or_default(),
            "unit":"us", "quantiles":["p50","p95","p99","max"],
            "callbacks":self.sent,"commands":self.sent*3,"updates":self.frames,
            "camera_frames":self.latest.len(), "motion_hz":(self.gaps.len() as f64 / seconds.max(0.000001)*100.).round()/100.,
            "input":summary(&self.input_cost), "gap":summary(&self.gaps),
            "first_input_to_render":summary(&self.oldest), "latest_input_to_render":summary(&self.latest),
            "first_to_last":summary(&self.app), "first_to_extracted":summary(&self.extracted),
            "first_to_prepared":summary(&self.prepared), "first_to_render_cleanup":summary(&self.render)
        })
    }
}

pub(in crate::ui) fn install(view: Surface, ui: Ui) -> Surface {
    if std::env::var("RNKIT_STUDIO_CHECK_TILES").as_deref() == Ok("1")
        && std::env::var_os("RNKIT_STUDIO_WINDOW_REPORT").is_some()
    {
        // The opt-in host alone owns this input stream. No desktop-wide
        // mouse moves. Exercise collection, projection and one grouped edit.
        use rnkit_game::host;
        let handle = view.handle();
        return view.configure(move |app| {
            let mut sent = false;
            let wake = handle.clone();
            let mut armed = false;
            app.add_systems(Last, move |session: Res<Session<SceneRunner<Viewport>>>| {
                if !armed
                    && session
                        .game
                        .scene
                        .scene_player()
                        .is_some_and(|p| p.has_tilemaps())
                {
                    armed = true;
                    wake.request_frame();
                }
            });
            app.add_systems(
                Update,
                (move |session: Res<Session<SceneRunner<Viewport>>>,
                       mut controls: ResMut<host::Controls>| {
                    if sent
                        || !session
                            .game
                            .scene
                            .scene_player()
                            .is_some_and(|p| p.has_tilemaps())
                    {
                        return;
                    }
                    for (phase, x) in [
                        (TouchPhase::Started, 0.12),
                        (TouchPhase::Moved, 0.52),
                        (TouchPhase::Ended, 0.88),
                    ] {
                        controls.pointers.push(host::Pointer {
                            id: 7106,
                            phase,
                            uv: vec2(x, 0.59),
                        });
                    }
                    eprintln!("RNKIT_TILES local pointer stroke");
                    sent = true;
                })
                .before(host::Stage::Input),
            );
        });
    }
    if std::env::var("RNKIT_STUDIO_CAMERA_CHECK").as_deref() != Ok("1")
        || std::env::var_os("RNKIT_STUDIO_WINDOW_REPORT").is_none()
    {
        return view;
    }
    let test_drag = std::env::var("RNKIT_STUDIO_DRAG_SWITCH").as_deref() == Ok("1");
    let data = Arc::new(Mutex::new(Samples::default()));
    let probe = data.clone();
    let view = view.configure(move |app| {
        if test_drag {
            // Stay in the mounted scene's own input stream. Exercise the
            // ordinary primary drag path while XAML requests a mode change.
            let drag = probe.clone();
            app.add_systems(
                Update,
                (move |mut controls: ResMut<host::Controls>| {
                    let mut state = drag.lock().unwrap();
                    if !state.ended || state.switched || state.drag_step >= 1000 {
                        return;
                    }
                    let i = state.drag_step;
                    controls.pointers.push(host::Pointer {
                        id: 7105,
                        phase: if i == 0 {
                            TouchPhase::Started
                        } else {
                            TouchPhase::Moved
                        },
                        uv: vec2(0.17 + 0.003 * (i % 177) as f32, 0.67),
                    });
                    state.drag_step += 1;
                })
                // PreUpdate cleared the previous frame. The scene collector
                // runs in Stage::Input and must see the synthetic sample
                // before the next PreUpdate clears it again.
                .before(host::Stage::Input),
            );
        }
        let begin = probe.clone();
        let end = probe.clone();
        let extracted = probe.clone();
        let prepared = probe.clone();
        let render = probe.clone();
        app.init_resource::<rnkit_game::windows::PresentationStats>();
        app.add_systems(
            First,
            move |stats: Res<rnkit_game::windows::PresentationStats>| {
                let mut state = begin.lock().unwrap();
                state.begin = Some(Instant::now());
                if !state.ended
                    && state.frames > 0
                    && let Some(sample) = stats.latest
                {
                    state.display.observe(sample);
                }
            },
        );
        app.add_systems(Last, move |session: Res<Session<SceneRunner<Viewport>>>| {
            let mut state = end.lock().unwrap();
            if let SceneCamera::Spatial { pose, .. } = session.game.scene.scene_camera() {
                state.update(pose.eye);
            } else if state.drag_moved && !state.switched {
                state.switched = true;
                let result = if state.drag_step < 1000 {
                    "switched_to_2d"
                } else {
                    "drag_timed_out"
                };
                eprintln!("RNKIT_DRAG {result} steps={}", state.drag_step);
            }
        });
        app.sub_app_mut(RenderApp).add_systems(
            Render,
            (
                (move || {
                    extracted.lock().unwrap().mark(false);
                })
                .before(RenderSystems::ExtractCommands),
                (move || {
                    prepared.lock().unwrap().mark(true);
                })
                .after(RenderSystems::Prepare)
                .before(RenderSystems::Render),
                (move || {
                    render.lock().unwrap().render();
                })
                .in_set(RenderSystems::Cleanup),
            ),
        );
    });
    let handle = view.handle();
    let local = Local::new((rust_native::updater(), ui));
    let ticket = Rc::new(RefCell::new(None));
    let dispose = ticket.clone();
    on_dispose(move || {
        dispose.take();
    });
    on_appear(move || {
        let event = CompositionTarget::Rendering(move |_, _| {
            let Some(owner) = local.try_get() else {
                return;
            };
            let (updater, ui) = &*owner;
            if !updater.is_alive() {
                return;
            }
            let n = {
                let mut d = data.lock().unwrap();
                if d.ended {
                    if !test_drag || d.switched || d.drag_step >= 1000 {
                        return;
                    }
                    // Drive the synthetic gesture at display cadence. An
                    // unbounded request loop inside the game can starve the
                    // XAML dispatcher that delivers the actual 2D click.
                    let notify = d.drag_moved && !d.notified;
                    if notify {
                        d.notified = true;
                    }
                    drop(d);
                    if notify {
                        updater.run(|| ui.report("Camera sequence complete".into()));
                    }
                    handle.request_frame();
                    return;
                }
                if d.ready.is_none_or(|t| t.elapsed() < Duration::from_secs(3)) {
                    return;
                }
                if d.sent >= FRAMES {
                    if d.first.is_some() {
                        return;
                    }
                    d.ended = true;
                    let display = d.display.report();
                    let summary = d.report();
                    drop(d);
                    eprintln!("RNKIT_CAMERA {summary}");
                    eprintln!("RNKIT_DXGI {display}");
                    let accepted = handle
                        .queue_stats()
                        .is_some_and(|v| v.rejected == 0 && v.pending == 0);
                    if accepted && test_drag {
                        updater.run(|| ui.send(Command::Tool(rnkit_studio::Tool::Orbit)));
                        return;
                    }
                    updater.run(|| {
                        ui.report(
                            if accepted {
                                "Camera sequence complete"
                            } else {
                                "Camera queue rejected commands"
                            }
                            .into(),
                        )
                    });
                    return;
                }
                let n = d.sent;
                let now = Instant::now();
                d.first.get_or_insert(now);
                d.last = Some(now);
                d.sent += 1;
                n
            };
            let start = Instant::now();
            let center = vec2(417., 267.);
            let sign = if (n / 30) % 2 == 0 { 1. } else { -1. };
            for _ in 0..3 {
                if n < 120 {
                    updater.run(|| drag(*ui, Nav::Orbit, center, center + vec2(1., 0.25) * sign));
                } else {
                    updater.run(|| ui.send(Command::ZoomAt((sign * 0.012_f32).exp(), center)));
                }
            }
            data.lock()
                .unwrap()
                .input_cost
                .push(micros(start, Instant::now()));
        });
        match event {
            Ok(token) => {
                ticket.replace(Some(token));
            }
            Err(e) => eprintln!("Camera replay unavailable ({e})"),
        }
    });
    view
}
