//! WinUI composition drives one app while the control is loaded. Every
//! subscription holds a weak mount. Commands can wake a parked frame clock.
mod visibility;
use crate::surface::Surface;
use bevy::{
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game_input::NativePointers;
use rnkit_gpu::FrameControl;
use rust_native::{
    Native,
    windows::{
        self, Local,
        sdk::Microsoft::UI::{
            Dispatching::{DispatcherQueue, DispatcherQueueHandler},
            Xaml::{
                Controls::SwapChainPanel, FrameworkElement, Media::CompositionTarget, XamlRoot,
            },
        },
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    sync::Arc,
    task::{Wake, Waker},
    time::Instant,
};
use windows_core::{EventRevoker, Interface, Result};

/// The retirement closure also runs if native setup fails after opening
/// the gameplay route.
struct Retire(Option<Box<dyn FnOnce()>>);
impl Drop for Retire {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}

struct Running {
    surface: Surface,
    app: App,
    window: Entity,
    extent: (UVec2, f32),
}
struct Mount {
    panel: SwapChainPanel,
    queue: DispatcherQueue,
    clock: FrameControl,
    game: RefCell<Running>,
    pointers: RefCell<NativePointers>,
    pointer_events: RefCell<Vec<EventRevoker>>,
    rendering: RefCell<Option<EventRevoker>>,
    attached: Cell<bool>,
    active: Cell<bool>,
    root: RefCell<Option<(XamlRoot, EventRevoker)>>,
    focus: RefCell<Option<visibility::Focus>>,
    pending_cancel: Cell<bool>,
    closed: Cell<bool>,
    failed: Cell<bool>,
}
struct Request {
    queue: DispatcherQueue,
    target: Arc<Local<Weak<Mount>>>,
}
impl Wake for Request {
    fn wake(self: Arc<Self>) {
        // Only the agile queue and a ticket to a weak UI reference cross
        // threads. Construct the non-Send delegate on the calling thread.
        let target = self.target.clone();
        let callback = DispatcherQueueHandler::new(move || {
            if let Some(m) = live(&target) {
                m.arm()?;
            }
            Ok(())
        });
        let _ = self.queue.TryEnqueue(&callback);
    }
}
fn local(mount: &Rc<Mount>) -> Local<Weak<Mount>> {
    Local::new(Rc::downgrade(mount))
}
fn live(weak: &Local<Weak<Mount>>) -> Option<Rc<Mount>> {
    weak.try_get()?.upgrade().filter(|s| !s.closed.get())
}
impl Mount {
    fn arm(self: &Rc<Self>) -> Result<()> {
        if !self.active.get() || self.closed.get() || self.rendering.borrow().is_some() {
            return Ok(());
        }
        let weak = local(self);
        let token = CompositionTarget::Rendering(move |_, _| {
            if let Some(m) = live(&weak) {
                m.tick();
            }
        })?;
        self.rendering.replace(Some(token));
        Ok(())
    }
    fn refresh(self: &Rc<Self>) {
        self.clock.request();
        if let Err(e) = self.arm() {
            eprintln!("RNKit frame registration failed ({e})");
        }
    }
    fn extent(&self) -> Result<(Vec2, Vec2)> {
        Ok((
            vec2(
                self.panel.ActualWidth()? as f32,
                self.panel.ActualHeight()? as f32,
            ),
            vec2(
                self.panel.CompositionScaleX()?,
                self.panel.CompositionScaleY()?,
            ),
        ))
    }
    fn tick(self: &Rc<Self>) {
        if self.closed.get() || !self.active.get() {
            return;
        }
        let Ok(mut game) = self.game.try_borrow_mut() else {
            return;
        };
        let frame = self.frame(&mut game);
        drop(game);
        if let Err(e) = frame {
            if !self.failed.replace(true) {
                eprintln!("RNKit WinUI game frame failed ({e})");
            }
            self.rendering.take();
            return;
        }
        self.failed.set(false);
        if !self.active.get() || self.closed.get() {
            return;
        }
        if matches!(
            self.clock.mode(),
            rnkit_gpu::RenderMode::Paused | rnkit_gpu::RenderMode::OnDemand
        ) {
            let weak = local(self);
            let wake = Waker::from(Arc::new(Request {
                queue: self.queue.clone(),
                target: Arc::new(weak),
            }));
            if self.clock.park_if_idle(&wake) {
                self.rendering.take();
            }
        }
    }
    fn frame(&self, g: &mut Running) -> Result<()> {
        let now = Instant::now();
        if self.pending_cancel.replace(false) {
            self.pointers
                .borrow_mut()
                .suspend(self.clock.input_epoch(), g.app.world());
        }
        let Some(epoch) = self.clock.active_input_epoch() else {
            let _ = self.clock.poll(now);
            return Ok(());
        };
        let (size, scale) = self.extent()?;
        if !visibility::drawable(size, scale) {
            self.suspend();
            return Ok(());
        }
        let (pixels, density) = crate::surface::render_extent(size, scale);
        if g.extent != (pixels, density) {
            self.clock.request();
            g.extent = (pixels, density);
            let id = g.window;
            if rnkit_gpu::resize_native_window(g.app.world_mut(), id, pixels, Some(density)) {
                self.clock.warm_up(3);
            }
        }
        if self.pointers.borrow().pending() {
            self.clock.request();
        }
        let Some(elapsed) = self.clock.poll(now) else {
            return Ok(());
        };
        g.surface.resize(&mut g.app, pixels, density)?;
        let stats = self
            .pointers
            .borrow_mut()
            .dispatch(epoch, g.app.world_mut(), g.window);
        self.clock
            .record_pointer_pressure(stats.omitted_moves, stats.rejected, stats.resets);
        g.app
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(elapsed));
        g.app.update();
        if self.active.get()
            && !self.closed.get()
            && !self.clock.is_covered()
            && !g.surface.present(&mut g.app)?
        {
            self.clock.request();
        }
        Ok(())
    }
    // Attach after with_native hooks. A surrounding editor may consume
    // navigation on the same element before it becomes a game pointer.
    fn attach(self: &Rc<Self>) -> Result<()> {
        if self.attached.get() || self.closed.get() {
            return Ok(());
        }
        let element = self.panel.cast::<FrameworkElement>()?;
        let weak = Rc::downgrade(self);
        let events = windows::watch_pointer(&element, true, move |batch| {
            if let Some(m) = weak.upgrade()
                && m.active.get()
                && !m.closed.get()
                && let Some(epoch) = m.clock.active_input_epoch()
            {
                m.pointers.borrow_mut().queue(epoch, &batch);
                if m.pointers.borrow().pending() {
                    m.refresh();
                }
            }
        })?;
        self.pointer_events.replace(events);
        self.attached.set(true);
        self.sync_visibility();
        Ok(())
    }
    fn subscribe(self: &Rc<Self>) -> Result<Vec<EventRevoker>> {
        let mut events = Vec::with_capacity(5);
        let weak = local(self);
        events.push(self.panel.Loaded(move |_, _| {
            if let Some(m) = live(&weak)
                && let Err(e) = m.attach()
            {
                eprintln!("RNKit WinUI game input failed ({e})");
            }
        })?);
        let weak = local(self);
        events.push(self.panel.Unloaded(move |_, _| {
            if let Some(m) = live(&weak) {
                m.unload();
            }
        })?);
        let weak = local(self);
        events.push(self.panel.SizeChanged(move |_, _| {
            if let Some(m) = live(&weak) {
                m.sync_visibility();
            }
        })?);
        let weak = local(self);
        events.push(self.panel.CompositionScaleChanged(move |_, _| {
            if let Some(m) = live(&weak) {
                m.sync_visibility();
            }
        })?);
        let weak = local(self);
        events.push(self.panel.LostFocus(move |_, _| {
            if let Some(m) = live(&weak)
                && m.active.get()
            {
                m.clock.reset();
                m.refresh();
            }
        })?);
        if self.panel.IsLoaded()? {
            self.attach()?;
        }
        Ok(events)
    }
}

pub fn game_view_scoped<D: FnOnce() + 'static>(
    install: impl Fn(&mut App) -> D + 'static,
) -> Native {
    windows::native_with_cleanup(move || {
        let panel = SwapChainPanel::new()?;
        let queue = DispatcherQueue::GetForCurrentThread()?;
        let mut app = App::new();
        let gpu = WgpuSettings {
            backends: Some(wgpu::Backends::DX12),
            ..default()
        };
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: gpu.into(),
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::log::LogPlugin>()
                .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
        );
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.init_resource::<FrameControl>();
        let retire = Retire(Some(Box::new(install(&mut app))));
        let clock = app.world().resource::<FrameControl>().clone();
        clock.set_view_hidden(true);
        clock.warm_up(12);
        app.finish();
        app.cleanup();
        let surface = Surface::new(&panel, &mut app)?;
        let mount = Rc::new(Mount {
            panel: panel.clone(),
            queue,
            clock,
            game: RefCell::new(Running {
                surface,
                app,
                window,
                extent: (UVec2::ZERO, 1.),
            }),
            pointers: RefCell::default(),
            pointer_events: RefCell::default(),
            rendering: RefCell::default(),
            attached: Cell::new(false),
            active: Cell::new(false),
            root: RefCell::default(),
            focus: RefCell::default(),
            closed: Cell::new(false),
            pending_cancel: Cell::new(false),
            failed: Cell::new(false),
        });
        let events = mount.subscribe()?;
        let unwatch = mount.watch_visibility()?;
        Ok((panel, move || {
            mount.closed.set(true);
            drop(retire);
            mount.unload();
            unwatch();
            drop(events);
            drop(mount);
        }))
    })
}
