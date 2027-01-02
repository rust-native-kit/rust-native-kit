//! Standalone host. Game rules stay usable without a window or GPU.
use bevy::{
    ecs::system::SystemParam,
    input::{
        InputSystems,
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    window::AppLifecycle,
    winit::{UpdateMode, WinitSettings},
};
use rnkit_game_core::{Frames, Game, Input, Session, schedule as simulation};
use std::time::Duration;

#[cfg(any(feature = "2d", feature = "3d"))]
mod curtain;
mod feel;
mod pads;
pub use feel::Felt;
mod keyboard;
mod rate;
pub use rate::DisplayRate;
mod margins;
#[cfg(any(feature = "2d", feature = "3d"))]
pub use curtain::{LoadingTheme, loading_screen};
pub use keyboard::ViewKeyboard;
mod startup;
pub use startup::*;

pub fn window(title: &str) -> App {
    window_with(title, |_| {})
}

/// Run systems within the standard per-frame schedules one after the other.
///
/// Waking workers for hundreds of short systems costs more than it saves, so
/// [`Pacing::Responsive`] windows and game views in an app do this already.
/// The render thread, asset loading and independent game views can still run
/// concurrently. Startup and application-defined schedules are left alone.
pub fn use_single_threaded_schedules(app: &mut App) {
    use_executor(app, |schedule| {
        schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
    });
}
/// Run systems of the standard per-frame schedules on several threads, for a
/// game with long systems of its own that can work side by side. Call after
/// the window or view was set up, and measure both.
pub fn use_parallel_schedules(app: &mut App) {
    use_executor(app, |schedule| {
        schedule.set_executor(bevy::ecs::schedule::MultiThreadedExecutor::new());
    });
}
fn use_executor(app: &mut App, executor: fn(&mut bevy::ecs::schedule::Schedule)) {
    use bevy::{
        app::{SpawnScene, SubApp},
        ecs::schedule::ScheduleLabel,
    };

    let configure = |app: &mut SubApp, label: bevy::ecs::schedule::InternedScheduleLabel| {
        if let Some(schedule) = app.get_schedule_mut(label) {
            executor(schedule);
        }
    };
    let main = app.main_mut();
    configure(main, First.intern());
    configure(main, PreUpdate.intern());
    configure(main, FixedFirst.intern());
    configure(main, FixedPreUpdate.intern());
    configure(main, FixedUpdate.intern());
    configure(main, FixedPostUpdate.intern());
    configure(main, FixedLast.intern());
    configure(main, Update.intern());
    configure(main, SpawnScene.intern());
    configure(main, PostUpdate.intern());
    configure(main, Last.intern());
    // With Apple's pipelined renderer, Bevy dispatches NSView/UIView
    // surface work back to the main thread. A sequential render executor
    // bypasses that dispatch and would construct the layer on a worker.
    #[cfg(all(
        any(target_os = "macos", target_os = "ios"),
        any(feature = "2d", feature = "3d")
    ))]
    if app.is_plugin_added::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>() {
        return;
    }
    #[cfg(any(feature = "2d", feature = "3d"))]
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        configure(render, bevy::render::ExtractSchedule.intern());
        configure(render, bevy::render::Render.intern());
        configure(render, bevy::render::renderer::RenderGraph.intern());
        #[cfg(feature = "2d")]
        configure(render, bevy::core_pipeline::Core2d.intern());
        #[cfg(feature = "3d")]
        configure(render, bevy::core_pipeline::Core3d.intern());
    }
}

/// Use direct draws for the built-in 3D scene camera. Other cameras are
/// unaffected. Insert or remove this resource before startup, since Bevy
/// selects the indirect drawing path when the camera is spawned.
///
/// DirectX and Ranchu Vulkan guests always draw this way, since preparing
/// indirect draws takes far longer there. Other devices let the GPU cull.
#[cfg(feature = "3d")]
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct DirectSceneDrawing;

/// Configure resolution, placement or presentation mode before the OS window opens.
/// On Android's Ranchu Vulkan emulator the standard schedules run systems
/// sequentially to avoid guest worker wakeups. The render thread still
/// runs independently. Games may override executors on the returned app.
pub fn window_with(title: &str, configure: impl FnOnce(&mut Window)) -> App {
    window_paced(title, Pacing::default(), configure)
}

/// How a window trades response for headroom. Compare both with
/// `rnkit game profile --render-stats`, which reports `Input to picture`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pacing {
    /// Prepare the next frame while the last one is being drawn. Best when the
    /// rules and the drawing commands together take most of a frame.
    #[default]
    Overlapped,
    /// Draw every frame right after its rules. Shows the input about one frame
    /// sooner, as long as both fit into a frame. Systems run one after the
    /// other, see [`use_parallel_schedules`].
    Responsive,
}

/// Like [`window_with`], with a choice between response and headroom.
pub fn window_paced(title: &str, pacing: Pacing, configure: impl FnOnce(&mut Window)) -> App {
    let mut app = App::new();
    let mut window = Window {
        title: title.into(),
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        resolution: bevy::window::WindowResolution::new(1152, 720),
        #[cfg(any(target_os = "ios", target_os = "android"))]
        mode: bevy::window::WindowMode::BorderlessFullscreen(
            bevy::window::MonitorSelection::Primary,
        ),
        #[cfg(target_os = "ios")]
        prefers_home_indicator_hidden: true,
        #[cfg(target_os = "ios")]
        prefers_status_bar_hidden: true,
        ..default()
    };
    configure(&mut window);
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window),
        ..default()
    });
    #[cfg(target_os = "android")]
    let plugins = plugins.set(android_renderer());
    #[cfg(any(feature = "2d", feature = "3d"))]
    let plugins = if pacing == Pacing::Responsive {
        plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
    } else {
        plugins.build()
    };
    app.add_plugins(plugins);
    if pacing == Pacing::Responsive {
        use_single_threaded_schedules(&mut app);
    }
    #[cfg(target_os = "ios")]
    let wake = {
        use bevy::winit::{EventLoopProxyWrapper, WinitUserEvent};
        let proxy = (**app.world().resource::<EventLoopProxyWrapper>()).clone();
        move || {
            let _ = proxy.send_event(WinitUserEvent::WakeUp);
        }
    };
    // Begin each frame with a refresh of the display. Drawing as fast as it
    // goes would wait for a free picture instead, at an uneven moment.
    #[cfg(target_os = "ios")]
    let paced = UpdateMode::Reactive {
        wait: Duration::from_millis(100),
        react_to_device_events: false,
        react_to_user_events: true,
        react_to_window_events: false,
    };
    #[cfg(target_os = "ios")]
    app.init_resource::<DisplayRate>()
        .insert_resource(WinitSettings {
            focused_mode: paced,
            unfocused_mode: paced,
        })
        .insert_non_send(rnkit_game_apple::DisplayRequest::new(wake))
        .add_systems(First, enter_scene)
        .add_systems(PreUpdate, ios_refresh);
    #[cfg(target_os = "android")]
    {
        app.add_systems(PreUpdate, android_refresh);
        if on_ranchu_vulkan() {
            use_single_threaded_schedules(&mut app);
            #[cfg(feature = "3d")]
            app.insert_resource(DirectSceneDrawing);
        }
    }
    #[cfg(feature = "audio")]
    rnkit_game_audio::prepare_host(&mut app);
    app
}
/// Ask for the rate of the game, or what `FrameControl` needs of it.
#[cfg(target_os = "ios")]
fn ios_refresh(
    _main: bevy::ecs::system::NonSendMarker,
    timing: Option<Res<rnkit_gpu::FrameControl>>,
    time: Res<Time<Real>>,
    mut wanted: ResMut<DisplayRate>,
    mut rate: bevy::ecs::system::NonSendMut<rnkit_game_apple::DisplayRequest>,
    mut waited: Local<std::time::Duration>,
) {
    // The system changes its mind about the heat slowly.
    *waited += time.delta();
    if *waited >= std::time::Duration::from_secs(1) {
        let next = wanted.after(*waited, rnkit_game_apple::overheating());
        wanted.set_if_neq(next);
        *waited = std::time::Duration::ZERO;
    }
    let most = wanted.current();
    let fps = timing.as_deref().map_or(Some(most), |clock| {
        clock.preferred_fps(std::time::Instant::now(), most)
    });
    if rate.apply(fps)
        && let Some(clock) = timing
    {
        clock.record_request(fps);
    }
}
/// The window of winit is not part of the scene of the app by itself.
#[cfg(target_os = "ios")]
fn enter_scene(
    _main: bevy::ecs::system::NonSendMarker,
    windows: Query<Entity, With<bevy::window::PrimaryWindow>>,
    mut entered: Local<Option<Entity>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if *entered == Some(window) {
        return;
    }
    let shown = bevy::winit::WINIT_WINDOWS.with(|all| {
        let all = all.try_borrow().ok()?;
        let native = all.get_window(window)?;
        Some(rnkit_game_apple::adopt_scene(&**native))
    });
    if shown == Some(true) {
        *entered = Some(window);
    }
}
#[cfg(target_os = "android")]
pub use rnkit_gpu::android_renderer;

#[cfg(any(target_os = "android", test))]
fn ranchu_vulkan(driver: Option<&str>, qemu: Option<&str>) -> bool {
    matches!((driver, qemu), (Some("ranchu"), Some("1")))
}

#[cfg(target_os = "android")]
fn on_ranchu_vulkan() -> bool {
    let props = android_system_properties::AndroidSystemProperties::new();
    ranchu_vulkan(
        props.get("ro.hardware.vulkan").as_deref(),
        props.get("ro.kernel.qemu").as_deref(),
    )
}

#[cfg(target_os = "android")]
fn android_refresh(
    timing: Option<Res<rnkit_gpu::FrameControl>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut previous: Local<Option<Option<u32>>>,
    mut rate: Local<rnkit_game_android::DisplayRequest>,
) {
    // Reissue when an Activity recreates its underlying ANativeWindow.
    if lifecycle.read().count() != 0 {
        *previous = None;
        rate.reset();
    }
    let fps = timing.as_deref().map_or(Some(120), |clock| {
        clock.preferred_fps(std::time::Instant::now(), 120)
    });
    if *previous == Some(fps) {
        return;
    }
    if let Some(window) = bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.native_window())
    {
        let support = rate.apply(&window, fps);
        if support == rnkit_game_android::RefreshSupport::Submitted
            && let Some(clock) = timing
        {
            clock.record_request(fps);
        }
        info!("Android display request {fps:?} • {support:?}");
        *previous = Some(fps);
    }
}

/// Submit completed passes earlier on Android's Ranchu Vulkan emulator.
///
/// Call once after adding the render plugins. The guest retains native
/// command storage based on the number of outstanding command buffers.
/// Physical devices keep Bevy's normal queue submission policy.
#[cfg(all(target_os = "android", any(feature = "2d", feature = "3d")))]
pub fn submit_emulator_passes_early(app: &mut App) {
    use bevy::{
        ecs::schedule::ApplyDeferred,
        render::{RenderApp, renderer::FlushCommands},
    };
    if !on_ranchu_vulkan() {
        return;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    fn submit(mut commands: FlushCommands) {
        commands.flush();
    }
    // The core schedules disable automatic ApplyDeferred. Make completed
    // encoders visible before flushing. Queue submission does not wait for
    // the GPU, and the normal final submit still handles any remaining work.
    #[cfg(feature = "3d")]
    {
        use bevy::core_pipeline::{Core3d, Core3dSystems::*};
        render.add_systems(
            Core3d,
            (
                (ApplyDeferred, submit)
                    .chain()
                    .after(Prepass)
                    .before(MainPass),
                (ApplyDeferred, submit)
                    .chain()
                    .after(MainPass)
                    .before(EarlyPostProcess),
            ),
        );
    }
    #[cfg(feature = "2d")]
    {
        use bevy::core_pipeline::{Core2d, Core2dSystems::*};
        render.add_systems(
            Core2d,
            (
                submit.before(Prepass),
                (ApplyDeferred, submit)
                    .chain()
                    .after(MainPass)
                    .before(EarlyPostProcess),
            ),
        );
    }
}

/// Replace these bindings per game or mutate the resource on a settings screen.
#[derive(Resource, Clone)]
pub struct Bindings {
    pub up: [KeyCode; 2],
    pub down: [KeyCode; 2],
    pub left: [KeyCode; 2],
    pub right: [KeyCode; 2],
    pub action: [KeyCode; 2],
    pub secondary: [KeyCode; 2],
    pub reset: KeyCode,
    pub pause: KeyCode,
    pub stick_dead_zone: f32,
}
impl Default for Bindings {
    fn default() -> Self {
        use KeyCode::*;
        Self {
            up: [KeyW, ArrowUp],
            down: [KeyS, ArrowDown],
            left: [KeyA, ArrowLeft],
            right: [KeyD, ArrowRight],
            action: [Space, Enter],
            secondary: [ShiftLeft, KeyJ],
            reset: KeyR,
            pause: KeyP,
            stick_dead_zone: 0.2,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    pub id: u64,
    pub phase: TouchPhase,
    pub uv: Vec2,
}
#[derive(Resource, Default)]
pub struct Controls {
    /// Safe-area margins relative to this view, in logical points.
    pub insets: rnkit_game_ui::Insets,
    /// Host-injected inputs for a native view. Cleared after each frame.
    pub external: Option<(Input, Option<Vec2>)>,
    pub input: Input,
    /// Input without tap zones or a virtual stick. This lets a HUD claim a
    /// pointer without swallowing a simultaneous keyboard or pad action.
    pub device_input: Option<Input>,
    /// Touch currently supplying the virtual stick direction, if any.
    pub direction_pointer: Option<u64>,
    /// Coordinates relative to the top left of the window, in 0..1.
    pub pressed: Option<Vec2>,
    /// Touch and mouse samples in arrival order. The first press is also
    /// exposed through `pressed` for games with a single action per frame.
    pub pointers: Vec<Pointer>,
    /// A server provides authoritative snapshots instead of local ticks.
    pub remote: bool,
    pub suspended: bool,
    pub paused: bool,
    pub diagnostics: bool,
}
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum Stage {
    Input,
    Simulate,
    Present,
}
/// Sample the same simulation workload on displays with different refresh
/// rates. Leave the real clock untouched for interval measurements.
#[derive(Resource)]
pub struct StepPerFrame;

pub fn mount<G: Game>(app: &mut App, game: G) -> &mut App {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    app.add_systems(PreUpdate, margins::read.before(read_input));
    #[cfg(any(target_os = "ios", target_os = "android"))]
    app.init_resource::<pads::Pads>()
        .add_systems(PreUpdate, pads::read.before(InputSystems));
    #[cfg(any(target_vendor = "apple", target_os = "android"))]
    app.add_systems(PostUpdate, pads::shake.after(feel::play));
    simulation::install(app, game);
    app.add_message::<Felt>()
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .add_systems(PostUpdate, feel::play);
    app.init_resource::<Frames>()
        .init_resource::<Controls>()
        .init_resource::<Bindings>()
        .configure_sets(
            Update,
            (Stage::Input, Stage::Simulate, Stage::Present).chain(),
        )
        .add_systems(PreUpdate, cancel_stale_input::<G>.before(InputSystems))
        .add_systems(PreUpdate, read_input.after(InputSystems))
        .add_systems(
            Update,
            (advance::<G>, simulation::run::<G>)
                .chain()
                .in_set(Stage::Simulate),
        )
}

fn cancel_stale_input<G: Game>(
    timing: Option<Res<rnkit_gpu::FrameControl>>,
    mut previous: Local<u64>,
    mut session: ResMut<Session<G>>,
    mut touches: ResMut<Touches>,
) {
    let Some(timing) = timing else {
        return;
    };
    let epoch = timing.input_epoch();
    if *previous != epoch {
        *previous = epoch;
        session.cancel_input();
        touches.reset_all();
    }
}

fn advance<G: Game>(
    time: Res<Time<Real>>,
    startup: Option<Res<RendererStartup>>,
    controls: Res<Controls>,
    mut session: ResMut<Session<G>>,
    mut frames: ResMut<Frames>,
    settings: Option<ResMut<WinitSettings>>,
    mut idle: Local<Idle>,
    exact: Option<Res<StepPerFrame>>,
    request: Option<ResMut<simulation::TickRequest>>,
    timing: Option<Res<rnkit_gpu::FrameControl>>,
) {
    if startup.is_some_and(|r| r.blocks_simulation()) {
        session.pause(true);
        return;
    }
    let paused = controls.paused || controls.suspended;
    let resuming = idle.frames > 0 && !paused;
    idle.update(paused, settings);
    if session.paused() != paused || resuming {
        session.pause(paused);
        if !paused && !controls.remote {
            // A demand-driven surface can otherwise go idle with a command
            // still waiting for the first resumed tick.
            if let Some(timing) = timing.as_deref() {
                timing.request();
            }
            session.advance(Duration::ZERO, controls.input);
        }
        return;
    }
    if !paused {
        frames.record(time.delta());
        if !controls.remote {
            // An on-demand frame can follow a long pause. Its elapsed time
            // is zero, but a queued input still needs a simulation tick.
            let step = exact.is_some()
                || timing.is_some_and(|t| t.mode() == rnkit_gpu::RenderMode::OnDemand);
            if let Some(mut plan) = request {
                if step {
                    plan.step(controls.input);
                } else {
                    plan.advance(time.delta(), controls.input);
                }
            } else if step {
                session.step(controls.input);
            } else {
                session.advance(time.delta(), controls.input);
            }
        }
    }
}

// A new play session may replace a paused one in the very same frame.
// Keep the event-loop state outside Session and restore the caller's policy.
#[derive(Default)]
struct Idle {
    frames: u8,
    previous: Option<WinitSettings>,
}
impl Idle {
    fn update(&mut self, paused: bool, settings: Option<ResMut<WinitSettings>>) {
        self.frames = if paused {
            self.frames.saturating_add(1)
        } else {
            0
        };
        let Some(mut settings) = settings else { return };
        if self.frames == 24 {
            self.previous = Some(settings.clone());
            let idle = UpdateMode::reactive_low_power(Duration::from_millis(500));
            settings.focused_mode = idle;
            settings.unfocused_mode = idle;
        } else if !paused && let Some(original) = self.previous.take() {
            *settings = original;
        }
    }
}
/// Keep taps in arrival order. Touches::iter_just_pressed is a set, so two
/// presses between slow frames (e.g. select brush, then paint) can be lost.
impl Controls {
    fn pointer(&mut self, id: u64, phase: TouchPhase, uv: Vec2) {
        if uv.is_finite() {
            if phase == TouchPhase::Started {
                self.pressed.get_or_insert(uv);
            }
            self.pointers.push(Pointer { id, phase, uv });
        }
    }
}
#[derive(SystemParam)]
struct Devices<'w, 's> {
    window: Query<'w, 's, &'static Window, With<bevy::window::PrimaryWindow>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: ResMut<'w, Touches>,
    events: MessageReader<'w, 's, TouchInput>,
    pad: Query<'w, 's, &'static Gamepad>,
}
fn read_input(
    mut devices: Devices,
    bindings: Res<Bindings>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut controls: ResMut<Controls>,
    #[cfg(feature = "audio")] audio: Option<Res<rnkit_game_audio::Audio>>,
) {
    for event in lifecycle.read() {
        controls.suspended = !matches!(event, AppLifecycle::Running | AppLifecycle::WillResume);
        #[cfg(feature = "audio")]
        if let Some(audio) = &audio {
            audio.set_lifecycle_paused(controls.suspended);
        }
    }
    controls.pressed = None;
    controls.pointers.clear();
    controls.input = Input::default();
    controls.device_input = None;
    controls.direction_pointer = None;
    if controls.suspended {
        // A mobile OS can suspend between finger down and finger up without
        // sending the release. A held direction must not leak into the resume.
        devices.touches.reset_all();
        devices.events.clear();
        controls.external = None;
        return;
    }
    if let Some((input, press)) = controls.external.take() {
        controls.input = input;
        if let Some(p) = press {
            controls.pointer(0, TouchPhase::Started, p);
            controls.pointer(0, TouchPhase::Ended, p);
        }
        return;
    }
    let Ok(window) = devices.window.single() else {
        return;
    };
    let keys = &devices.keys;
    let mouse = &devices.mouse;
    let size = window.size().max(Vec2::ONE);
    let key = |pair: [KeyCode; 2]| f32::from(u8::from(keys.any_pressed(pair)));
    let mut direction = Vec2::new(
        key(bindings.right) - key(bindings.left),
        key(bindings.down) - key(bindings.up),
    );
    let mut input = Input {
        action: keys.any_just_pressed(bindings.action),
        secondary: keys.any_just_pressed(bindings.secondary)
            || mouse.just_pressed(MouseButton::Right),
        reset: keys.just_pressed(bindings.reset),
        ..default()
    };
    let mut taps = Input::default();
    let mut touch_down = false;
    for event in devices.events.read() {
        let point = event.position / size;
        controls.pointer(event.id, event.phase, point);
        if event.phase == TouchPhase::Started {
            taps.tap(point);
            touch_down = true;
        }
    }
    let left = MouseButton::Left;
    if !touch_down && let Some(p) = window.cursor_position().map(|p| p / size) {
        if mouse.just_pressed(left) {
            controls.pointer(u64::MAX, TouchPhase::Started, p);
            taps.tap(p);
        } else if mouse.pressed(left) {
            controls.pointer(u64::MAX, TouchPhase::Moved, p);
        }
        if mouse.just_released(left) {
            controls.pointer(u64::MAX, TouchPhase::Ended, p);
        }
    } else if mouse.just_released(left) {
        controls.pointer(u64::MAX, TouchPhase::Canceled, Vec2::ZERO);
    }
    // A platform can provide gamepad events via Bevy's input resources.
    for pad in &devices.pad {
        let stick = pad.left_stick();
        let dpad = pad.dpad();
        let axis = if dpad.length_squared() > 0.01 {
            dpad
        } else {
            stick
        };
        if axis.length_squared() > bindings.stick_dead_zone.clamp(0., 0.95).powi(2) {
            direction = axis * vec2(1., -1.);
        }
        input.action |= pad.just_pressed(GamepadButton::South);
        input.secondary |= pad.just_pressed(GamepadButton::West);
        input.reset |= pad.just_pressed(GamepadButton::North);
        if pad.just_pressed(GamepadButton::Start) {
            controls.paused = !controls.paused;
        }
    }
    controls.device_input = Some(Input { direction, ..input });
    input.action |= taps.action;
    input.secondary |= taps.secondary;
    for t in devices.touches.iter() {
        if t.start_position().x < size.x * 0.55 {
            controls.direction_pointer = Some(t.id());
            let delta = t.position() - t.start_position();
            direction = if delta.length() > 5. {
                (delta / (size.min_element() * 0.09)).clamp_length_max(1.)
            } else {
                Vec2::ZERO
            };
        }
    }
    if keys.just_pressed(bindings.pause) {
        controls.paused = !controls.paused
    }
    if keys.just_pressed(KeyCode::F3) {
        controls.diagnostics = !controls.diagnostics;
    }
    input.direction = direction;
    controls.input = input;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_window_policy_requires_both_guest_and_driver_evidence() {
        for driver in [None, Some("ranchu"), Some("other")] {
            for qemu in [None, Some("0"), Some("1")] {
                assert_eq!(
                    ranchu_vulkan(driver, qemu),
                    driver == Some("ranchu") && qemu == Some("1")
                );
            }
        }
    }

    #[test]
    fn preserve_touch_order() {
        let mut q = Controls::default();
        q.pointer(0, TouchPhase::Started, vec2(0.25, 0.93));
        q.pointer(0, TouchPhase::Started, vec2(0.16, 0.4));
        q.pointer(0, TouchPhase::Started, Vec2::NAN);
        assert_eq!(q.pressed, Some(vec2(0.25, 0.93)));
        assert_eq!(q.pointers.len(), 2);
        assert_eq!(q.pointers[1].uv, vec2(0.16, 0.4));
    }
    struct Counter;
    impl Game for Counter {
        fn tick(&mut self, _: Input) {}
    }
    #[test]
    fn cancel_and_background_remove_active_fingers() {
        use bevy::{input::InputPlugin, window::PrimaryWindow};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, InputPlugin))
            .add_message::<AppLifecycle>();
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        mount(&mut app, Counter);
        app.update();
        let contact = |phase, x| TouchInput {
            phase,
            window,
            id: 4,
            position: vec2(x, 60.),
            force: None,
        };
        for cancel in [true, false] {
            app.world_mut()
                .write_message(contact(TouchPhase::Started, 10.));
            app.update();
            app.world_mut()
                .write_message(contact(TouchPhase::Moved, 240.));
            app.update();
            assert!(app.world().resource::<Controls>().input.direction.x > 0.);
            if cancel {
                app.world_mut()
                    .write_message(contact(TouchPhase::Canceled, 240.));
            } else {
                app.world_mut().write_message(AppLifecycle::WillSuspend);
                app.update();
                app.world_mut().write_message(AppLifecycle::Running);
            }
            app.update();
            assert_eq!(app.world().resource::<Controls>().input, Input::default());
            assert_eq!(app.world().resource::<Touches>().iter().count(), 0);
        }
    }
    #[test]
    fn replacing_a_paused_session_wakes_the_host_without_time_debt() {
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default())
            .insert_resource(Session::new(Counter))
            .insert_resource(WinitSettings::game())
            .init_resource::<Frames>()
            .insert_resource(Controls {
                paused: true,
                ..default()
            })
            .add_systems(Update, advance::<Counter>);
        for _ in 0..30 {
            app.update();
        }
        assert_ne!(
            app.world().resource::<WinitSettings>().focused_mode,
            UpdateMode::Continuous
        );
        app.world_mut().resource_mut::<Controls>().paused = false;
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_secs(5));
        app.insert_resource(Session::new(Counter));
        app.update();
        assert_eq!(
            app.world().resource::<WinitSettings>().focused_mode,
            UpdateMode::Continuous
        );
        assert_eq!(app.world().resource::<Session<Counter>>().ticks, 0);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(17));
        app.update();
        assert_eq!(app.world().resource::<Session<Counter>>().ticks, 1);
    }
}
