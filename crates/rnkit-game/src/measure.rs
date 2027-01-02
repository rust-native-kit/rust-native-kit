//! Opt-in timing. No profiling systems are installed until a capture starts.
use crate::{
    Game, Session,
    host::{Controls, Stage},
    inspect::{Frame, Profile, Trace},
};
#[cfg(target_os = "macos")]
use bevy::ecs::system::NonSendMarker;
use bevy::{
    diagnostic::DiagnosticsStore,
    prelude::*,
    render::{diagnostic::RenderDiagnosticsPlugin, renderer::RenderAdapterInfo},
};
use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant},
};

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
mod display;
mod live;
mod motion;
pub use live::{LiveProfiler, ProfileReady};
mod render;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
mod timeline;
/// Draw only the background for an opt-in 2D render baseline. The same
/// simulation, surface, renderer, display requests and input stay active.
#[cfg(feature = "2d")]
#[derive(Resource)]
pub(crate) struct ClearCanvas;
fn power_conditions() -> Option<crate::inspect::PowerConditions> {
    #[cfg(any(target_os = "ios", target_os = "macos"))]
    let (thermal, low_power_mode) = rnkit_game_apple::power_conditions();
    #[cfg(target_os = "android")]
    let (thermal, low_power_mode) = (rnkit_game_android::thermal_status(), None);
    #[cfg(not(any(target_os = "ios", target_os = "macos", target_os = "android")))]
    let (thermal, low_power_mode): (Option<&str>, Option<bool>) = (None, None);
    (thermal.is_some() || low_power_mode.is_some()).then(|| crate::inspect::PowerConditions {
        thermal: thermal.map(str::to_owned),
        low_power_mode,
    })
}

pub struct Capture {
    pub output: PathBuf,
    pub frames: usize,
    pub warmup: usize,
    pub target_hz: u32,
    pub canvas_samples: Option<crate::CanvasSamples>,
    pub gpu: bool,
    /// Enable host-side render thread timing. Never waits on a GPU fence.
    pub render_timing: bool,
    /// Isolate 2D content cost in a QA build. Does not disable 3D cameras.
    pub clear_canvas: bool,
    pub exit: bool,
    /// Read back the game's primary window after measurement and report
    /// whether visible samples changed. Leave disabled for static scenes.
    pub verify_motion: bool,
    name: String,
    request: Option<crate::inspect::CaptureRequest>,
    input: Option<crate::InputScript>,
    start: Instant,
}
impl Capture {
    /// Construct before creating the app to include renderer initialization.
    pub fn new(name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        Self {
            output: path.into(),
            frames: 900,
            warmup: 60,
            target_hz: 60,
            canvas_samples: None,
            gpu: false,
            render_timing: false,
            clear_canvas: false,
            exit: true,
            verify_motion: false,
            name: name.into(),
            request: None,
            input: None,
            start: Instant::now(),
        }
    }
    /// Use a sandbox-local trace for opt-in replay builds. The game keeps
    /// running after the capture so the final state remains inspectable.
    #[cfg(any(target_os = "ios", target_os = "android"))]
    pub fn mobile(name: &str) -> Option<Self> {
        #[cfg(target_os = "ios")]
        let dir = PathBuf::from(std::env::var_os("HOME")?).join("Documents");
        #[cfg(target_os = "android")]
        let dir = bevy::android::ANDROID_APP.get()?.internal_data_path()?;
        let mut config = Self::new(name, dir.join("rnkit-trace.json"));
        // Only explicit QA captures read the optional test override. The
        // shipping game does not perform IO for sampling settings.
        use std::io::Read;
        if let Ok(file) = std::fs::File::open(dir.join("rnkit-canvas-samples.txt")) {
            let mut value = String::new();
            if file.take(8).read_to_string(&mut value).is_ok() {
                config.canvas_samples = value
                    .trim()
                    .parse()
                    .ok()
                    .and_then(crate::CanvasSamples::from_count);
            }
        }
        if let Ok(file) = std::fs::File::open(dir.join("rnkit-render-timing.txt")) {
            let mut text = String::new();
            if file.take(32).read_to_string(&mut text).is_ok() {
                config.render_timing = matches!(text.trim(), "full" | "clear-2d");
                config.clear_canvas = text.trim() == "clear-2d";
            }
        }
        // NativeActivity does not inherit adb shell environment variables.
        // Read an app-private one-shot request only in an opt-in QA build.
        #[cfg(target_os = "android")]
        {
            let file = dir.join("rnkit-capture.json");
            if let Ok(data) = rnkit_game_save::read_bounded(
                &file,
                crate::inspect::CaptureRequest::MAX_RECORDING_REQUEST,
            ) {
                config.apply_request(&data);
                if config.request.is_some() {
                    let _ = std::fs::remove_file(file);
                }
            }
        }
        #[cfg(target_os = "ios")]
        {
            config.environment_request();
        }
        config.frames = 1100;
        config.warmup = 90;
        config.exit = false;
        Some(config)
    }
    /// Optional desktop flags: --profile file.json --frames 900 --warmup 60
    /// --hz 60 --gpu-passes. Unrelated arguments stay available to the game.
    pub fn from_args(name: &str) -> Option<Self> {
        let args: Vec<_> = std::env::args().collect();
        let arg = |key: &str| args.windows(2).find(|a| a[0] == key).map(|a| a[1].as_str());
        let mut cfg = Self::new(name, arg("--profile")?);
        cfg.frames = arg("--frames")
            .and_then(|s| s.parse().ok())
            .unwrap_or(cfg.frames);
        cfg.warmup = arg("--warmup")
            .and_then(|s| s.parse().ok())
            .unwrap_or(cfg.warmup);
        cfg.target_hz = arg("--hz")
            .and_then(|s| s.parse().ok())
            .unwrap_or(cfg.target_hz);
        cfg.canvas_samples = arg("--canvas-samples")
            .and_then(|v| v.parse().ok())
            .and_then(crate::CanvasSamples::from_count);
        cfg.render_timing = args.iter().any(|s| s == "--render-timing");
        cfg.clear_canvas = args.iter().any(|s| s == "--clear-canvas");
        cfg.gpu = args.iter().any(|s| s == "--gpu-passes");
        cfg.verify_motion = args.iter().any(|s| s == "--verify-motion");
        cfg.environment_request();
        Some(cfg)
    }

    fn environment_request(&mut self) {
        if let Ok(data) = std::env::var("RNKIT_CAPTURE_REQUEST") {
            self.apply_request(data.as_bytes());
        }
    }
    fn apply_request(&mut self, data: &[u8]) {
        if let Some((request, motion, input)) =
            crate::inspect::CaptureRequest::parse_with_input(data)
        {
            self.input = input;
            self.request = Some(request);
            self.verify_motion = motion;
        }
    }
    /// Use G = SceneRunner<MyScene> for a GameScene.
    pub fn attach<G: Game>(mut self, app: &mut App) {
        if let Some(request) = &self.request {
            self.frames = request.frames;
            self.warmup = request.warmup;
            self.render_timing = request.render_timing;
            self.gpu = request.gpu_passes;
            self.clear_canvas = false;
            self.canvas_samples = None;
            if let Some(hz) = request.target_hz {
                self.target_hz = hz;
            }
        }
        if self.input.is_some() {
            let mut script = self.input.take();
            app.add_systems(
                PreStartup,
                move |driver: Option<Res<ReadCounters<G>>>, mut session: ResMut<Session<G>>| {
                    if let (Some(set_input), Some(input)) =
                        (driver.as_deref().and_then(|d| d.start), script.take())
                    {
                        set_input(&mut session.game, input);
                    }
                },
            );
        }
        if self.gpu && !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
            app.add_plugins(RenderDiagnosticsPlugin);
        }
        if let Some(samples) = self.canvas_samples {
            app.insert_resource(samples);
        }
        crate::host::observe_renderer(app);
        let timing = if self.render_timing {
            render::attach(app, self.frames)
        } else {
            None
        };
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
        let display = if self.render_timing {
            display::attach(app, self.frames)
        } else {
            None
        };
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
        let timeline = if self.render_timing {
            timeline::attach(app, self.frames)
        } else {
            None
        };
        let clear = cfg!(feature = "2d") && self.clear_canvas;
        #[cfg(feature = "2d")]
        if clear {
            app.insert_resource(ClearCanvas);
        }
        let profile = Profile {
            power_at_start: power_conditions(),
            gpu_requested: self.gpu,
            capture_id: self.request.as_ref().map(|v| v.id.clone()),
            workload: if clear { "clear-2d" } else { "full" }.into(),
            name: self.name.clone(),
            target_hz: self.target_hz.max(1),
            warmup: self.warmup.min(self.frames.saturating_sub(1)),
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            ..Default::default()
        };
        let trace = Trace::new(profile, self.frames);
        let now = Instant::now();
        app.insert_resource(Sampling {
            probe: self.verify_motion.then(motion::Probe::default),
            sealed: false,
            config: self,
            trace,
            timing,
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
            display,
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
            timeline,
            first: now,
            phase: now,
            previous: None,
            frame: Frame::default(),
            press: None,
            discarded: 0,
            gpu_times: HashMap::new(),
            finished: false,
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
            draining: None,
        })
        .add_systems(First, begin.run_if(recording));
        #[cfg(target_os = "macos")]
        app.add_systems(First, count_hidden.after(begin).run_if(recording));
        app.add_systems(
            Update,
            (
                start_sim::<G>.after(Stage::Input).before(Stage::Simulate),
                start_present::<G>
                    .after(Stage::Simulate)
                    .before(Stage::Present),
                stop_present.after(Stage::Present),
            )
                .run_if(recording),
        )
        .add_systems(Last, finish::<G>.run_if(active));
    }
}
#[derive(Resource)]
struct Sampling {
    probe: Option<motion::Probe>,
    sealed: bool,
    timing: Option<render::Buffer>,
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    display: Option<display::Slots>,
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
    timeline: Option<timeline::Marks>,
    config: Capture,
    trace: Trace,
    first: Instant,
    phase: Instant,
    previous: Option<Instant>,
    frame: Frame,
    press: Option<Instant>,
    discarded: u64,
    gpu_times: HashMap<String, Instant>,
    finished: bool,
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
    draining: Option<Instant>,
}
fn us(d: Duration) -> u64 {
    d.as_micros().min(u64::MAX as u128) as u64
}
fn active(s: Res<Sampling>) -> bool {
    !s.finished
}
fn recording(s: Res<Sampling>) -> bool {
    !s.finished && !s.trace.full()
}
/// Whether every window of the game is covered, minimized or on another space.
#[cfg(target_os = "macos")]
fn count_hidden(_main: NonSendMarker, mut s: ResMut<Sampling>) {
    if s.frame.number >= s.trace.profile.warmup as u64
        && let Some(hidden) = rnkit_game_apple::windows_hidden()
    {
        *s.trace.profile.hidden_frames.get_or_insert(0) += usize::from(hidden);
    }
}
fn begin(mut s: ResMut<Sampling>) {
    let now = Instant::now();
    let interval = s
        .previous
        .replace(now)
        .map_or(0, |p| us(now.saturating_duration_since(p)));
    s.first = now;
    s.frame = Frame {
        number: s.trace.frames.len() as u64,
        interval,
        ..Default::default()
    };
}
fn start_sim<G: Game>(mut s: ResMut<Sampling>, controls: Res<Controls>, session: Res<Session<G>>) {
    let now = Instant::now();
    if controls.pressed.is_some()
        || controls.input.action
        || controls.input.secondary
        || controls.input.reset
    {
        s.press.get_or_insert(now);
    }
    s.trace.profile.simulation_hz = Some(session.tick_rate().hz());
    s.frame.tick = session.ticks;
    s.phase = now;
}
fn start_present<G: Game>(mut s: ResMut<Sampling>, session: Res<Session<G>>) {
    let now = Instant::now();
    s.frame.simulation = us(now.duration_since(s.phase));
    s.frame.steps = session.ticks.saturating_sub(s.frame.tick) as u32;
    if s.frame.steps > 0 {
        s.frame.input_to_tick = s.press.take().map(|t| us(now.duration_since(t)));
    }
    let lost = us(session.discarded_time());
    s.frame.dropped = lost.saturating_sub(s.discarded);
    s.discarded = lost;
    s.frame.tick = session.ticks;
    s.phase = now;
}
fn stop_present(mut s: ResMut<Sampling>) {
    s.frame.presentation = us(s.phase.elapsed());
}

/// Installed by the scene runner. The raw Game trait has no dependency on
/// telemetry, and custom games without a reader keep an empty counter map.
#[derive(Resource)]
pub(crate) struct ReadCounters<G: Game> {
    pub read: fn(&G, &mut crate::inspect::Counters) -> Option<crate::InputReport>,
    pub start: Option<fn(&mut G, crate::InputScript)>,
}

fn finish<G: Game>(
    game: Res<Session<G>>,
    reader: Option<Res<ReadCounters<G>>>,
    mut s: ResMut<Sampling>,
    mut commands: Commands,
    controls: Res<Controls>,
    timing: Option<Res<crate::FrameControl>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    device: Option<Res<bevy::render::renderer::RenderDevice>>,
    diagnostics: Option<Res<DiagnosticsStore>>,
    startup: Option<Res<crate::host::RendererStartup>>,
    #[cfg(feature = "2d")] canvas: Query<
        &Msaa,
        (With<Camera2d>, Without<crate::sprites::LightCamera>),
    >,
    #[cfg(all(feature = "2d", feature = "3d"))] scene: Query<&Camera, With<Camera3d>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    if s.finished {
        return;
    }
    if s.trace.full() {
        complete(&mut s, &mut exit, &mut commands, &windows);
        return;
    }
    s.frame.main = us(s.first.elapsed());
    if s.trace.profile.first_update == 0 {
        s.trace.profile.first_update = us(s.config.start.elapsed());
        if s.config.gpu {
            s.trace.profile.gpu_timestamp_queries = device.map(|d| {
                d.features()
                    .contains(rnkit_gpu::wgpu::Features::TIMESTAMP_QUERY)
            });
        }
        if let Some(a) = adapter {
            s.trace.profile.driver = format!("{} {}", a.driver, a.driver_info).trim().into();
            s.trace.profile.device_type = format!("{:?}", a.device_type);
            s.trace.profile.adapter = a.name.clone();
            s.trace.profile.backend = format!("{:?}", a.backend);
        }
    }
    if s.trace.profile.pipelines_ready.is_none()
        && let Some(stamp) = startup.as_deref()
    {
        let at = s.config.start;
        s.trace.profile.loading_submitted = stamp
            .loading_submitted()
            .map(|v| us(v.saturating_duration_since(at)));
        s.trace.profile.first_render = stamp
            .first_render()
            .map(|v| us(v.saturating_duration_since(at)));
        s.trace.profile.pipelines_ready = stamp
            .pipelines_ready()
            .map(|v| us(v.saturating_duration_since(at)));
        s.trace.profile.startup_timeout = stamp.timed_out();
    }
    // Keep initialization visible in the profile, but never consume gameplay
    // samples (or a queued input latency) while the simulation is gated.
    if startup.is_some_and(|mark| mark.blocks_simulation()) {
        s.previous = None;
        s.press = None;
        return;
    }
    if s.trace.profile.gameplay_start.is_none() {
        s.trace.profile.gameplay_start = Some(us(s.config.start.elapsed()));
        if let Some(render) = &s.timing {
            render.start();
        }
    }
    if let Some(f) = timing {
        s.trace.profile.requested_display_hz = f.stats().requested_fps;
    }
    #[cfg(feature = "2d")]
    if let Some(samples) = canvas.iter().next() {
        s.trace.profile.canvas_samples = Some(samples.samples());
    }
    let margins = controls.insets;
    s.trace.profile.safe_area = [margins.left, margins.top, margins.right, margins.bottom];
    if let Ok(w) = windows.single() {
        if s.trace.profile.present_mode.is_empty() {
            s.trace.profile.present_mode = format!("{:?}", w.present_mode);
        }
        let physical = w.resolution.physical_size();
        s.trace.profile.pixels = physical.to_array();
        #[cfg(all(feature = "2d", feature = "3d"))]
        if let Ok(scene) = scene.single()
            && let Some(size) = scene.physical_target_size()
        {
            s.trace.profile.scene_pixels = Some(size.to_array());
        }
    }
    if s.config.gpu
        && s.trace.frames.len() >= s.trace.profile.warmup
        && let Some(diag) = diagnostics
    {
        for d in diag.iter() {
            let path = d.path().as_str();
            if !path.ends_with("elapsed_gpu") {
                continue;
            }
            if let Some(m) = d.measurement()
                && m.value.is_finite()
                && m.value > 0.
                && s.gpu_times.get(path) != Some(&m.time)
            {
                if let Some(t) = s.gpu_times.get_mut(path) {
                    *t = m.time;
                } else if s.gpu_times.len() < 64 {
                    s.gpu_times.insert(path.into(), m.time);
                } else {
                    continue;
                }
                s.trace.gpu_pass(path, (m.value * 1000.).round() as u64);
            }
        }
    }
    let sample = s.frame;
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android", windows))]
    if let Some(marks) = &s.timeline {
        marks.main(s.trace.frames.len(), s.first);
    }
    s.trace.record(sample);
    if s.trace.full() {
        // Snapshot the last measured game state once. The subsequent GPU
        // drain and optional motion checks can advance several more ticks.
        if let Some(read) = reader {
            s.trace.input = (read.read)(&game.game, &mut s.trace.counters);
        }
        complete(&mut s, &mut exit, &mut commands, &windows);
    }
}

fn complete(
    s: &mut Sampling,
    exit: &mut MessageWriter<AppExit>,
    commands: &mut Commands,
    windows: &Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    // Let the final drawable reach the compositor. Never wait on a GPU
    // fence or include drain frames in the main loop samples.
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    if let Some(slots) = &s.display {
        let elapsed = s.draining.get_or_insert_with(Instant::now).elapsed();
        if slots.waiting(elapsed) {
            return;
        }
    }
    // The last measured frame is drawn after this system.
    #[cfg(windows)]
    if s.timeline.is_some() && s.draining.is_none() {
        s.draining = Some(Instant::now());
        return;
    }
    if let Some(timing) = s.timing.take() {
        s.trace.render_cpu = timing.finish();
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
    if let Some(slots) = s.display.take() {
        s.trace.display = slots.snapshot();
        if let Some(marks) = s.timeline.take() {
            s.trace.timeline = marks.finish(s.trace.display.as_ref(), slots.first());
        }
    }
    // Without the times of the display.
    #[cfg(windows)]
    if let Some(marks) = s.timeline.take() {
        s.trace.timeline = marks.finish(None, None);
    }
    if !s.sealed {
        s.trace.profile.power_at_end = power_conditions();
        s.sealed = true;
    }
    if let Some(probe) = &mut s.probe {
        let current = windows
            .single()
            .ok()
            .map(|w| w.resolution.physical_size().to_array());
        let Some(status) = probe.poll(commands, s.trace.profile.pixels, current) else {
            return;
        };
        s.trace.motion = Some(status);
        s.probe = None;
    }
    s.finished = true;
    let status = match s.trace.save(&s.config.output) {
        Ok(()) => {
            let summary = s.trace.summary();
            println!(
                "RNKit {} frames at {:.2} Hz, p95 {} us, p99 {} us, {}",
                summary.interval.samples,
                summary.hz,
                summary.interval.p95,
                summary.interval.p99,
                s.config.output.display()
            );
            AppExit::Success
        }
        Err(e) => {
            eprintln!("RNKit profile {} ({e})", s.config.output.display());
            AppExit::error()
        }
    };
    if s.config.exit {
        exit.write(status);
    }
}

#[cfg(test)]
mod counter_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct Probe {
        steps: u64,
        reads: AtomicUsize,
    }
    impl Game for Probe {
        fn tick(&mut self, _: crate::Input) {
            self.steps += 1;
        }
    }

    #[test]
    fn standalone_capture_reads_scene_counters_only_on_the_last_measured_tick() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("run.json");
        let mut app = App::new();
        app.init_resource::<Controls>()
            .insert_resource(Session::new(Probe::default()))
            .insert_resource(ReadCounters::<Probe> {
                start: None,
                read: |probe, values| {
                    probe.reads.fetch_add(1, Ordering::Relaxed);
                    values.set("Contacts", probe.steps);
                    None
                },
            })
            .configure_sets(
                Update,
                (Stage::Input, Stage::Simulate, Stage::Present).chain(),
            )
            .add_systems(
                Update,
                (|mut session: ResMut<Session<Probe>>| {
                    session.step(crate::Input::default());
                })
                .in_set(Stage::Simulate),
            );
        let mut capture = Capture::new("probe", &file);
        capture.frames = 8;
        capture.warmup = 2;
        capture.exit = false;
        capture.attach::<Probe>(&mut app);
        for _ in 0..12 {
            app.update();
        }
        let trace = Trace::open(&file).unwrap();
        assert_eq!(trace.frames.len(), 8);
        assert_eq!(
            trace.counters.get("Contacts"),
            Some(trace.frames.last().unwrap().tick)
        );
        let game = &app.world().resource::<Session<Probe>>().game;
        assert!(game.steps > trace.frames.last().unwrap().tick);
        assert_eq!(game.reads.load(Ordering::Relaxed), 1);
    }
}
