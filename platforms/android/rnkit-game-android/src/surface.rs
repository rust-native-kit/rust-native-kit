use crate::worker::{Worker, close::Close};
use bevy::{
    self,
    prelude::*,
    render::{RenderApp, settings::RenderResources},
    window::{AppLifecycle, ExitCondition, PrimaryWindow, RawHandleWrapper, WindowWrapper},
};
use ndk::native_window::NativeWindow;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use rnkit_android_sdk::{
    Env, Global, Reference,
    android::{
        graphics::SurfaceTexture,
        os::Build_VERSION,
        view::{
            Choreographer, Choreographer_FrameCallback as Tick, Surface, TextureView,
            TextureView_SurfaceTextureListener as Listener,
            TextureView_SurfaceTextureListener_Impl as Callbacks, View,
        },
    },
};
use rust_native::{
    Native,
    android::{native_with_cleanup, watch_pointer},
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{self, Sender},
    },
    time::{Duration, Instant},
};

// The wgpu window wrapper owns the NDK reference, independently of the JNI
// local reference used to construct it.
struct Owner(NativeWindow);
impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}
impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::android())
    }
}

// Returning false from the listener transfers texture release to us. Drop it
// after the render thread has detached the old swapchain, even on early exit.
struct Retired(Global<SurfaceTexture>);
impl Drop for Retired {
    fn drop(&mut self) {
        rnkit_android_sdk::attach(|env| self.0.get(env).release());
    }
}
// Each texture owns a distinct queue. Pending frame callbacks from a
// retired surface can never drain samples from its replacement.
use rnkit_game_input::NativePointers;
type InputQueue = Arc<Mutex<NativePointers>>;
enum Event {
    Attach(NativeWindow, u32, u32, InputQueue),
    Resize(u32, u32),
    Detach(Retired),
    Frame,
    // Keep the final texture's retirement path valid while the renderer
    // drains the GPU. Only a requested shutdown owns this reference.
    Close(Arc<Screen>),
}
type Completion = Close<rust_native::Callback<()>>;
struct CompleteOnExit(Arc<Completion>);
impl Drop for CompleteOnExit {
    fn drop(&mut self) {
        for callback in self.0.finish() {
            callback.call(());
        }
    }
}
struct Screen {
    tx: Sender<Event>,
    close: Arc<Completion>,
    input: Mutex<Option<InputQueue>>,
    active: Arc<AtomicBool>,
    scheduled: AtomicBool,
    queued: Arc<AtomicBool>,
    callback: OnceLock<Global<Tick>>,
    wake: OnceLock<std::task::Waker>,
    display: Option<Global<View>>,
    preferred: AtomicU32,
    /// Pictures since the game is complete.
    shown: AtomicU32,
    timing: Arc<OnceLock<rnkit_gpu::FrameControl>>,
}
impl Screen {
    fn stop(self: &Arc<Self>, callback: Option<rust_native::Callback<()>>) {
        self.active.store(false, Ordering::Release);
        self.input.lock().unwrap_or_else(|e| e.into_inner()).take();
        for callback in self.close.request(callback, || {
            self.tx.send(Event::Close(self.clone())).is_ok()
        }) {
            callback.call(());
        }
    }
    fn start(self: &Arc<Self>, env: Env<'_>) {
        if !self.active.load(Ordering::Acquire) || self.scheduled.swap(true, Ordering::Relaxed) {
            return;
        }
        let Some(choreographer) = Choreographer::get_instance(env) else {
            self.scheduled.store(false, Ordering::Relaxed);
            return;
        };
        let tick = self.callback.get_or_init(|| {
            let weak = Arc::downgrade(self);
            Global::new(Tick::from_fn_local(env, move |this, _| {
                let Some(screen) = weak.upgrade() else { return };
                screen.scheduled.store(false, Ordering::Relaxed);
                if let (Some(view), Some(timing)) = (&screen.display, screen.timing.get()) {
                    // TextureView is composited into an RNKit window. API 35
                    // exposes a rate vote for the actual view hierarchy.
                    let fps = timing.preferred_fps(Instant::now(), 120).unwrap_or(0);
                    if screen.preferred.swap(fps, Ordering::Relaxed) != fps {
                        timing.record_request((fps > 0).then_some(fps));
                        view.get(this.env()).set_requested_frame_rate(if fps == 0 {
                            View::REQUESTED_FRAME_RATE_CATEGORY_DEFAULT
                        } else {
                            fps as f32
                        });
                    }
                }
                // On-demand and paused views stop posting Choreographer
                // callbacks. A coalesced UI signal re-arms this exact mount.
                if let (Some(wake), Some(timing)) = (screen.wake.get(), screen.timing.get())
                    && timing.park_if_idle(wake)
                {
                    return;
                }
                if screen.active.load(Ordering::Acquire)
                    && !screen.queued.swap(true, Ordering::Relaxed)
                    && screen.tx.send(Event::Frame).is_err()
                {
                    return;
                }
                screen.start(this.env());
            }))
        });
        choreographer.post_frame_callback(tick.get(env));
    }
}
/// Nobody sees this, and the system still takes every picture. With zero it
/// would take none, and the game would wait for it forever.
const UNSEEN: f32 = 0.004;
/// The first picture that was certainly drawn after the cover ended.
const WHOLE: u32 = 3;
struct SurfaceListener {
    screen: Weak<Screen>,
    view: Global<View>,
}
impl Callbacks for SurfaceListener {
    fn on_surface_texture_available(
        &self,
        this: &Listener,
        texture: &SurfaceTexture,
        w: i32,
        h: i32,
    ) {
        let Some(screen) = self.screen.upgrade() else {
            return;
        };
        if !screen.close.is_open() {
            return;
        }
        let surface = Surface::new(this.env(), texture);
        // SAFETY: This listener and the Java Surface are local to this JNI
        // invocation. NativeWindow takes a reference before Surface.release.
        let window = unsafe {
            NativeWindow::from_surface(this.env().as_raw().cast(), surface.as_any().as_raw().cast())
        };
        surface.release();
        if let Some(window) = window {
            let input = InputQueue::default();
            *screen.input.lock().unwrap_or_else(|e| e.into_inner()) = Some(input.clone());
            screen.active.store(true, Ordering::Release);
            if screen
                .tx
                .send(Event::Attach(
                    window,
                    w.max(1) as u32,
                    h.max(1) as u32,
                    input,
                ))
                .is_ok()
            {
                crate::pads::attach(self.view.get(this.env()));
                screen.start(this.env());
            } else {
                screen.active.store(false, Ordering::Release);
            }
        }
    }
    fn on_surface_texture_destroyed(&self, _: &Listener, texture: &SurfaceTexture) -> bool {
        let Some(screen) = self.screen.upgrade() else {
            // The worker dropped the last owner after detaching the GPU.
            // Android can now release the texture itself.
            return true;
        };
        screen.active.store(false, Ordering::Release);
        *screen.input.lock().unwrap_or_else(|e| e.into_inner()) = None;
        // If the worker has already closed, the send error immediately drops
        // the retired texture. Otherwise the worker releases it after detach.
        let _ = screen.tx.send(Event::Detach(Retired(texture.global())));
        false
    }
    fn on_surface_texture_size_changed(&self, _: &Listener, _: &SurfaceTexture, w: i32, h: i32) {
        if let Some(screen) = self.screen.upgrade() {
            let _ = screen
                .tx
                .send(Event::Resize(w.max(1) as u32, h.max(1) as u32));
        }
    }
    fn on_surface_texture_updated(&self, this: &Listener, _: &SurfaceTexture) {
        let Some(screen) = self.screen.upgrade() else {
            return;
        };
        if screen.shown.load(Ordering::Relaxed) >= WHOLE
            || screen.timing.get().is_none_or(|t| t.is_covered())
        {
            return;
        }
        // Older pictures can still be on their way.
        if screen.shown.fetch_add(1, Ordering::Relaxed) + 1 == WHOLE {
            let view = self.view.get(this.env());
            if view.get_alpha() == UNSEEN {
                view.set_alpha(1.);
            }
        }
    }
}

struct Game {
    app: App,
    window: Entity,
    timing: rnkit_gpu::FrameControl,
    attached: bool,
    input: Option<InputQueue>,
    samples: NativePointers,
    rate_window: Option<NativeWindow>,
    refresh: crate::DisplayRequest,
}

// A TextureView can disappear while the worker is already drawing. Closing
// stops new ticks immediately, but the current frame also needs a check just
// before presentation. Keep its texture alive through the final GPU submits.
fn guard_presentation(app: &mut App, active: Arc<AtomicBool>) {
    use bevy::ecs as bevy_ecs;
    use bevy::render::{
        Render, RenderSystems,
        render_resource::SurfaceTexture as Frame,
        renderer::{RenderGraph, RenderGraphSystems},
        view::ExtractedWindow,
    };
    #[derive(Default, Resource)]
    struct Skipped(Option<Frame>);

    let cancel = move |mut window: Query<&mut ExtractedWindow>, mut skipped: ResMut<Skipped>| {
        if !active.load(Ordering::Acquire)
            && let Ok(mut window) = window.single_mut()
        {
            skipped.0 = window.swap_chain_texture.take();
        }
    };
    let release = |mut skipped: ResMut<Skipped>| {
        if skipped.0.is_some() {
            skipped.0 = None;
        }
    };
    app.sub_app_mut(RenderApp)
        .init_resource::<Skipped>()
        .add_systems(RenderGraph, cancel.in_set(RenderGraphSystems::Finish))
        .add_systems(Render, release.in_set(RenderSystems::Cleanup));
}

impl Game {
    fn new(
        install: &dyn Fn(&mut App, &Path),
        files: &Path,
        density: f32,
        cached: Option<RenderResources>,
        active: Arc<AtomicBool>,
    ) -> Self {
        let mut app = App::new();
        let mut renderer = rnkit_gpu::android_renderer();
        if let Some(resources) = cached {
            renderer.render_creation = resources.into();
        }
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(renderer)
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::log::LogPlugin>()
                .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
        );
        guard_presentation(&mut app, active);
        let mut view = Window::default();
        view.resolution.set_scale_factor(density);
        let window = app.world_mut().spawn((view, PrimaryWindow)).id();
        app.init_resource::<rnkit_gpu::FrameControl>();
        install(&mut app, files);
        let timing = app.world().resource::<rnkit_gpu::FrameControl>().clone();
        app.finish();
        app.cleanup();
        Self {
            app,
            window,
            timing,
            attached: false,
            input: None,
            samples: NativePointers::default(),
            rate_window: None,
            refresh: Default::default(),
        }
    }
    fn resize(&mut self, w: u32, h: u32) {
        self.timing.request();
        if rnkit_gpu::resize_native_window(
            self.app.world_mut(),
            self.window,
            bevy::math::UVec2::new(w, h),
            None,
        ) {
            self.timing.warm_up(3);
        }
    }
    fn attach(&mut self, window: NativeWindow, w: u32, h: u32, input: InputQueue) {
        self.detach();
        self.input = Some(input);
        self.rate_window = Some(window.clone());
        let owner = WindowWrapper::new(Owner(window));
        let handle = RawHandleWrapper::new(&owner).expect("valid NDK window");
        self.app.world_mut().entity_mut(self.window).insert(handle);
        self.resize(w, h);
        self.app.world_mut().write_message(AppLifecycle::Running);
        self.timing.warm_up(12);
        self.attached = true;
    }
    fn detach(&mut self) {
        if !self.attached {
            return;
        }
        self.attached = false;
        self.input = None;
        self.rate_window = None;
        self.refresh.reset();
        self.timing.reset();
        self.app
            .world_mut()
            .entity_mut(self.window)
            .remove::<RawHandleWrapper>();
        self.app.world_mut().write_message(AppLifecycle::Suspended);
        // Bevy extracts the removal before Android releases the consumer.
        self.update(Duration::ZERO);
        if let Some(device) = self
            .app
            .world()
            .get_resource::<bevy::render::renderer::RenderDevice>()
        {
            // A native surface may be detached without unmounting the game.
            // Drain submitted work before retiring the old texture in either path.
            let _ = device.poll(bevy::render::render_resource::PollType::Wait {
                submission_index: None,
                timeout: Some(Duration::from_secs(2)),
            });
        }
    }
    /// The worker never shares the device with a concurrent view. Retain only
    /// the GPU handles. A new world, surface and pipeline cache belong to each app.
    fn finish(mut self) -> Option<RenderResources> {
        use bevy::render::render_resource::PollType;
        self.detach();
        let world = self.app.get_sub_app(RenderApp)?.world();
        let resources = RenderResources(
            world.get_resource().cloned()?,
            world.get_resource().cloned()?,
            world.get_resource().cloned()?,
            world.get_resource().cloned()?,
            world.get_resource().cloned()?,
        );
        drop(self);
        resources.0.poll(PollType::Poll).ok()?;
        Some(resources)
    }
    fn update(&mut self, dt: Duration) {
        self.app
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(dt));
        self.app.update();
    }
    fn draw(&mut self) {
        let now = Instant::now();
        if let Some(window) = self.rate_window.as_ref() {
            let fps = self.timing.preferred_fps(now, 120);
            if self.refresh.apply(window, fps) == crate::RefreshSupport::Submitted
                && self.timing.stats().requested_fps != fps
            {
                self.timing.record_request(fps);
            }
        }
        if !self.attached {
            return;
        }
        let Some(delta) = self.timing.poll(now) else {
            return;
        };
        if let Some(input) = &self.input {
            // No world mutation or callbacks while the UI thread can be
            // blocked by this lock. Both buffers keep their allocations.
            {
                let mut pending = input.lock().unwrap_or_else(|e| e.into_inner());
                std::mem::swap(&mut *pending, &mut self.samples);
            }
            let stats =
                self.samples
                    .dispatch(self.timing.input_epoch(), self.app.world_mut(), self.window);
            self.timing
                .record_pointer_pressure(stats.omitted_moves, stats.rejected, stats.resets);
        }
        self.update(delta);
    }
}

/// One game world per mounted view. The factory runs on a render thread
/// and receives the activity's private files directory. Use embedded assets.
pub fn game_view(install: impl Fn(&mut App, &Path) + Send + Sync + 'static) -> Native {
    game_view_with_handle(&GameViewHandle::default(), install)
}

/// Attach to one view at a time. The screen owns the game, not the handle.
#[derive(Clone, Default)]
pub struct GameViewHandle(Rc<RefCell<Weak<Screen>>>);

impl GameViewHandle {
    /// Stop drawing and release the swapchain before removing the view.
    /// The callback runs on the RNKit UI thread. The UI never waits on the GPU.
    /// Repeated requests join the same shutdown and each get a completion.
    pub fn close(&self, finished: rust_native::Callback<()>) {
        let screen = self.0.borrow().upgrade();
        if let Some(screen) = screen {
            screen.stop(Some(finished));
        } else {
            finished.call(());
        }
    }
}

/// Use this variant for a panel that the user can explicitly close.
/// Keep it mounted until the callback passed to [GameViewHandle::close] runs.
pub fn game_view_with_handle(
    handle: &GameViewHandle,
    install: impl Fn(&mut App, &Path) + Send + Sync + 'static,
) -> Native {
    let install = Arc::new(install);
    game_view_scoped(handle, move || {
        let install = install.clone();
        (
            move |app: &mut App, files: &Path| install(app, files),
            || {},
        )
    })
}

/// Allocate the mount token on the UI thread. A worker finishing late must
/// never claim the command channel of a newer view.
pub fn game_view_scoped<I, F>(
    handle: &GameViewHandle,
    prepare: impl Fn() -> (I, F) + 'static,
) -> Native
where
    I: Fn(&mut App, &Path) + Send + Sync + 'static,
    F: FnOnce() + 'static,
{
    let handle = handle.clone();
    native_with_cleanup(move |env, context| {
        let view = TextureView::new_context(env, context);
        let raw: &View = view.upcast();
        raw.set_alpha(UNSEEN);
        let density = raw
            .get_resources()
            .and_then(|r| r.get_display_metrics())
            .map_or(1., |m| m.density());
        let folder = context
            .get_files_dir()
            .and_then(|d| d.get_absolute_path())
            .map(|s| PathBuf::from(s.to_string()))
            .expect("private application folder");
        let (tx, rx) = mpsc::channel();
        let queued = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicBool::new(false));
        let display_clock = Arc::new(OnceLock::new());
        let close = Arc::new(Completion::default());
        let screen = Arc::new(Screen {
            close: close.clone(),
            timing: display_clock.clone(),
            preferred: AtomicU32::new(0),
            shown: AtomicU32::new(0),
            display: (Build_VERSION::sdk_int(env) >= 35).then(|| Global::new(raw)),
            tx,
            input: Mutex::default(),
            active: active.clone(),
            scheduled: AtomicBool::new(false),
            queued: queued.clone(),
            callback: OnceLock::new(),
            wake: OnceLock::new(),
        });
        let resume = rnkit_dispatch::is_installed().then(|| {
            let weak = Arc::downgrade(&screen);
            let sub = rnkit_dispatch::Subscription::new(move || {
                if let Some(screen) = weak.upgrade() {
                    rnkit_android_sdk::attach(|env| screen.start(env));
                }
            });
            let _ = screen.wake.set(sub.waker());
            sub
        });
        let slot = handle.0.clone();
        slot.replace(Arc::downgrade(&screen));
        let (init, retire) = prepare();
        let worker = Worker::start(move |cached| {
            let _complete = CompleteOnExit(close);
            let mut closing = None;
            let mut game: Option<Game> = None;
            while let Ok(event) = rx.recv() {
                match event {
                    Event::Attach(window, w, h, input) => {
                        if !active.load(Ordering::Acquire) {
                            continue;
                        }
                        let game = game.get_or_insert_with(|| {
                            Game::new(&init, &folder, density, cached.take(), active.clone())
                        });
                        display_clock.get_or_init(|| game.timing.clone());
                        game.attach(window, w, h, input);
                    }
                    Event::Frame => {
                        queued.store(false, Ordering::Relaxed);
                        if active.load(Ordering::Acquire)
                            && let Some(g) = &mut game
                        {
                            g.draw()
                        }
                    }
                    Event::Resize(w, h) => {
                        if let Some(g) = &mut game {
                            g.resize(w, h)
                        }
                    }
                    Event::Detach(texture) => {
                        if let Some(g) = &mut game {
                            g.detach()
                        }
                        drop(texture);
                    }
                    Event::Close(screen) => {
                        closing = Some(screen);
                        break;
                    }
                }
            }
            if let Some(g) = game {
                *cached = g.finish();
            }
            drop(rx);
            drop(closing);
        });
        // A local listener is revoked with the RNKit view and would return
        // false to a late destruction callback without releasing the texture.
        // The Java proxy must outlive that scope. It must not keep the
        // channel alive until the Java GC eventually collects the view.
        view.set_surface_texture_listener(Listener::implement(
            env,
            SurfaceListener {
                screen: Arc::downgrade(&screen),
                view: Global::new(raw),
            },
        ));
        let heard = Arc::downgrade(&screen);
        crate::pads::watch(env, raw, move || {
            if let Some(screen) = heard.upgrade()
                && let Some(timing) = screen.timing.get()
            {
                timing.request();
            }
        });
        let hearing = Global::new(raw);
        let input = Arc::downgrade(&screen);
        let binding = watch_pointer(raw, true, move |batch| {
            if let Some(screen) = input.upgrade()
                && screen.active.load(Ordering::Acquire)
            {
                let Some(timing) = screen.timing.get() else {
                    return;
                };
                let Some(epoch) = timing.active_input_epoch() else {
                    return;
                };
                let input = screen
                    .input
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                if let Some(queue) = input {
                    let pending = {
                        let mut q = queue.lock().unwrap_or_else(|e| e.into_inner());
                        q.queue(epoch, &batch);
                        q.pending()
                    };
                    if pending {
                        timing.request();
                    }
                }
            }
        });
        (view, move || {
            screen.active.store(false, Ordering::Release);
            rnkit_android_sdk::attach(|env| crate::pads::detach(env, hearing.get(env)));
            retire();
            // A reusable handle can outlive the panel. Release its weak
            // allocation without disconnecting a newer mount of that handle.
            if std::ptr::eq(slot.borrow().as_ptr(), Arc::as_ptr(&screen)) {
                slot.replace(Weak::new());
            }
            drop(resume);
            drop(binding);
            screen.stop(None);
            worker.release();
        })
    })
}
