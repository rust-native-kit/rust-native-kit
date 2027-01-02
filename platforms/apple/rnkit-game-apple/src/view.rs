//! Render Bevy directly into a native Apple view. All callbacks and the
//! non-pipelined render schedule run on the RNKit UI thread.
#[path = "display.rs"]
mod display;
use bevy::{
    self,
    prelude::*,
    window::{ExitCondition, PrimaryWindow, RawHandleWrapper, WindowWrapper},
};
use objc2::{DefinedClass, MainThreadOnly, rc::Retained};
use objc2_quartz_core::CAMetalLayer;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use rnkit_game_input::NativePointers;
use rnkit_thread_bound::ThreadBound;
use rust_native::Native;
use std::{
    cell::{Cell, RefCell},
    ptr::NonNull,
    rc::Rc,
    time::Instant,
};
#[cfg(target_os = "macos")]
use {objc2_app_kit::NSView as View, rust_native::macos as ui};
#[cfg(target_os = "ios")]
use {objc2_ui_kit::UIView as View, rust_native::ios as ui};

#[derive(Default)]
struct MetalViewState {
    // The view never owns the application or a callback into the game.
    clock: RefCell<Option<rnkit_gpu::FrameControl>>,
}

// Give wgpu the view's own drawable layer. With a plain view, raw-window-metal
// creates a second layer that observes the first layer's bounds and scale.
// Repeated mounts on both Apple hosts left small native allocations behind.
objc2::define_class!(
    // SAFETY: NSView and UIView allow subclassing. All ivars, observer and
    // view callbacks are confined to the UI thread. Overrides match AppKit.
    #[unsafe(super = View)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitGameMetalView"]
    #[ivars = MetalViewState]
    struct GameMetalView;

    impl GameMetalView {
        #[cfg(target_os = "macos")]
        #[unsafe(method_id(makeBackingLayer))]
        fn make_backing_layer(&self) -> Retained<objc2_quartz_core::CALayer> {
            CAMetalLayer::new().into_super()
        }

        #[cfg(target_os = "macos")]
        #[unsafe(method(viewDidMoveToWindow))]
        fn did_move(&self) {
            // SAFETY: forward the parameterless NSView override once.
            unsafe { let _: () = objc2::msg_send![super(self), viewDidMoveToWindow]; }
            self.observe_window();
        }

        #[cfg(target_os = "macos")]
        #[unsafe(method(viewDidHide))]
        fn did_hide(&self) {
            // SAFETY: forward the parameterless NSView override once.
            unsafe { let _: () = objc2::msg_send![super(self), viewDidHide]; }
            if let Some(clock)=self.ivars().clock.borrow().as_ref(){clock.set_view_hidden(true);}
        }

        #[cfg(target_os = "macos")]
        #[unsafe(method(viewDidUnhide))]
        fn did_unhide(&self) {
            // SAFETY: forward the parameterless NSView override once.
            unsafe { let _: () = objc2::msg_send![super(self), viewDidUnhide]; }
            self.redraw_visible();
        }

        #[cfg(target_os = "macos")]
        #[unsafe(method(rnkitGameOcclusionChanged:))]
        fn occlusion_changed(&self, _note: &objc2_foundation::NSNotification) {
            self.redraw_visible();
        }

        #[cfg(target_os = "macos")]
        #[unsafe(method(rnkitGameFocusLost:))]
        fn focus_lost(&self, _note: &objc2_foundation::NSNotification) {
            if let Some(clock) = self.ivars().clock.borrow().as_ref() {
                clock.cancel_input();
            }
        }

        // Match RNKit Canvas. A user returning to the game can tap a
        // target in the inactive window without losing the first press.
        #[cfg(target_os = "macos")]
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self,_event:Option<&objc2_app_kit::NSEvent>)->bool { true }

        #[cfg(target_os = "ios")]
        #[unsafe(method(didMoveToWindow))]
        fn did_move_ios(&self){
            // SAFETY: forward the parameterless UIView override once.
            unsafe {let _:()=objc2::msg_send![super(self),didMoveToWindow];}
            self.observe_window();
        }

        #[cfg(target_os = "ios")]
        #[unsafe(method(rnkitGameDeactivated:))]
        fn inactive_ios(&self,_notification:&objc2_foundation::NSNotification){
            if let Some(clock)=self.ivars().clock.borrow().as_ref(){clock.set_view_hidden(true);}
        }

        #[cfg(target_os = "ios")]
        #[unsafe(method(rnkitGameActivated:))]
        fn active_ios(&self,_notification:&objc2_foundation::NSNotification){
            if let Some(clock)=self.ivars().clock.borrow().as_ref() && self.window().is_some(){
                clock.set_view_hidden(false);
                clock.warm_up(3);
            }
        }

        #[cfg(target_os = "ios")]
        #[unsafe(method(layerClass))]
        fn layer_class() -> &'static objc2::runtime::AnyClass {
            <CAMetalLayer as objc2::ClassType>::class()
        }
    }
);

#[cfg(target_os = "ios")]
impl GameMetalView {
    fn observe_window(&self) {
        use objc2_foundation::NSNotificationCenter;
        use objc2_ui_kit::{
            UIApplication, UIApplicationDidBecomeActiveNotification as Resume, UIApplicationState,
            UIApplicationWillResignActiveNotification as Pause,
        };
        let center = NSNotificationCenter::defaultCenter();
        let clock = self.ivars().clock.borrow().clone();
        let attached = self.window().is_some() && clock.is_some();
        // SAFETY: both UIApplication lifecycle notifications are delivered on
        // the main thread. Unregister specifically these selectors on detach.
        unsafe {
            for (name, selector) in [
                (Pause, objc2::sel!(rnkitGameDeactivated:)),
                (Resume, objc2::sel!(rnkitGameActivated:)),
            ] {
                center.removeObserver_name_object(self, Some(name), None);
                if attached {
                    center.addObserver_selector_name_object(self, selector, Some(name), None);
                }
            }
        }
        if let Some(clock) = clock {
            let inactive = !attached
                || UIApplication::sharedApplication(self.mtm()).applicationState()
                    != UIApplicationState::Active;
            clock.set_view_hidden(inactive);
        }
    }
}

#[cfg(target_os = "macos")]
impl GameMetalView {
    fn observe_window(&self) {
        use objc2_app_kit::{
            NSWindowDidBecomeKeyNotification as BecameKey,
            NSWindowDidChangeOcclusionStateNotification as Changed,
            NSWindowDidDeminiaturizeNotification as Restored,
            NSWindowDidMiniaturizeNotification as Minimized,
            NSWindowDidResignKeyNotification as LostKey,
        };
        use objc2_foundation::NSNotificationCenter;
        let center = NSNotificationCenter::defaultCenter();
        // SAFETY: AppKit delivers this notification on the main thread.
        // Unsubscribe even when moved to nil. Filter by this specific window
        // and notification only, preserving NSView's own registrations.
        unsafe {
            let visibility = objc2::sel!(rnkitGameOcclusionChanged:);
            for (name, selector) in [
                (Changed, visibility),
                (Restored, visibility),
                (Minimized, visibility),
                (BecameKey, visibility),
                (LostKey, objc2::sel!(rnkitGameFocusLost:)),
            ] {
                center.removeObserver_name_object(self, Some(name), None);
                if self.ivars().clock.borrow().is_some()
                    && let Some(window) = self.window()
                {
                    center.addObserver_selector_name_object(
                        self,
                        selector,
                        Some(name),
                        Some(&window),
                    );
                }
            }
        }
        self.redraw_visible();
    }

    fn visible_on_screen(&self) -> bool {
        !self.isHiddenOrHasHiddenAncestor()
            && self
                .window()
                .is_some_and(|w| w.isVisible() && !w.isMiniaturized())
    }
    fn redraw_visible(&self) {
        use objc2_app_kit::NSWindowOcclusionState;
        // Metal deliberately skips acquisition for occluded windows. A
        // demand-driven game may have parked without ever obtaining a drawable.
        let clock = self.ivars().clock.borrow().clone();
        if let Some(c) = &clock {
            c.set_view_hidden(!self.visible_on_screen());
        }
        if let Some(clock) = clock
            && clock.mode() == rnkit_gpu::RenderMode::OnDemand
            && !self.isHiddenOrHasHiddenAncestor()
            && self
                .window()
                .is_some_and(|w| w.occlusionState().contains(NSWindowOcclusionState::Visible))
        {
            clock.warm_up(3);
        }
    }
}

struct Owner(ThreadBound<Retained<View>>);
impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let view = self.0.try_get().ok_or(HandleError::Unavailable)?;
        let ptr = NonNull::from(&**view).cast();
        #[cfg(target_os = "macos")]
        let raw = raw_window_handle::AppKitWindowHandle::new(ptr);
        #[cfg(target_os = "ios")]
        let raw = raw_window_handle::UiKitWindowHandle::new(ptr);
        // SAFETY: Owner retains the view through the last WindowWrapper clone.
        // The only handle construction site runs on its owning UI thread.
        Ok(unsafe { WindowHandle::borrow_raw(raw.into()) })
    }
}
impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        #[cfg(target_os = "macos")]
        return Ok(DisplayHandle::appkit());
        #[cfg(target_os = "ios")]
        return Ok(DisplayHandle::uikit());
    }
}
// Keep native callbacks off the ECS borrow. The next frame feeds the same
// ordered input stream used by standalone windows, including drag and cancel.
struct Running {
    empty: Empty,
    #[cfg(target_os = "macos")]
    first_display: Option<Retained<GameMetalView>>,
    #[cfg(feature = "present")]
    final_frame: Option<crate::present::FinalFrame>,
    app: App,
    window: Entity,
    size: Rc<Cell<(Vec2, f32)>>,
    touch: Rc<RefCell<NativePointers>>,
    timing: rnkit_gpu::FrameControl,
}
/// Nothing is drawn in a view without a width or a height, which looks like a
/// broken game. Says so once.
#[derive(Default)]
struct Empty {
    since: Option<Instant>,
    said: bool,
}
impl Empty {
    fn wait(&mut self, now: Instant, size: Vec2) {
        let since = *self.since.get_or_insert(now);
        if !self.said && now.duration_since(since).as_secs_f32() > 1. {
            self.said = true;
            eprintln!(
                "game_view has no room, {} x {} points. Give it a size, and a view around it \
                 such as when() as well: when(..).fill_width()",
                size.x, size.y
            );
        }
    }
}

impl Running {
    fn frame(&mut self, now: Instant) {
        // The content is mounted before orderFront. A non-key window may
        // never receive an occlusion notification after isVisible flips.
        // Reconcile on its first visible frame before OnDemand can park.
        // This also covers a custom FrameDriver without a display link.
        #[cfg(target_os = "macos")]
        if self
            .first_display
            .as_ref()
            .is_some_and(|v| v.visible_on_screen())
        {
            self.timing.set_view_hidden(false);
            self.first_display = None;
        }
        let (size, scale) = self.size.get();
        if size.min_element() < 1. || scale <= 0. {
            self.empty.wait(now, size);
            return;
        }
        let Some(epoch) = self.timing.active_input_epoch() else {
            let _ = self.timing.poll(now);
            return;
        };
        if self.touch.borrow().pending() {
            self.timing.request();
        }
        let world = self.app.world_mut();
        let pixels = (size * scale).round().as_uvec2();
        if rnkit_gpu::resize_native_window(world, self.window, pixels, Some(scale)) {
            self.timing.warm_up(3);
        }
        #[cfg(feature = "present")]
        if let Some(watch) = &self.final_frame {
            watch.before_poll(&self.timing);
        }
        let Some(delta) = self.timing.poll(now) else {
            return;
        };
        let stats = self.touch.borrow_mut().dispatch(epoch, world, self.window);
        self.timing
            .record_pointer_pressure(stats.omitted_moves, stats.rejected, stats.resets);
        self.app
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(delta));
        self.app.update();
    }

    fn suspend(&mut self) {
        self.timing.reset();
        self.touch
            .borrow_mut()
            .suspend(self.timing.input_epoch(), self.app.world());
    }
}

// A frame pins only its own game. A callback can close the host and even
// mount a different game before it finishes using the previous world.
struct MountedGame {
    running: RefCell<Running>,
    suspend_pending: Cell<bool>,
}

#[derive(Default)]
struct FrameSlot {
    active: RefCell<Option<Rc<MountedGame>>>,
}

/// Call in an RNKit screen. Install the same rules and presentation systems
/// as in the standalone host. The display clock stops on unmount. On macOS
/// before 14 a local 60 Hz timer provides the same lifetime semantics.
pub fn game_view(
    install: impl Fn(&mut App) + 'static,
    observe: impl Fn(&World) + 'static,
) -> Native {
    game_view_scoped(
        move |app| {
            install(app);
            || {}
        },
        observe,
    )
}

/// Return a cleanup action to invalidate external handles as soon as this
/// view closes, even when the last frame temporarily retains the world.
pub fn game_view_scoped<F: FnOnce() + 'static>(
    install: impl Fn(&mut App) -> F + 'static,
    observe: impl Fn(&World) + 'static,
) -> Native {
    let driver = FrameDriver::default();
    let wake = rust_native::updater();
    let weak = Rc::downgrade(&driver.0);
    let tick = Rc::new(move |now| {
        if let Some(slot) = weak.upgrade() {
            wake.run(|| FrameDriver(slot).frame(now, &observe));
        }
    });
    driver.mount(install, Some(tick))
}

/// Use one driver per native view. The owner can drive it with CADisplayLink
/// or its own display clock. Detaching/reparenting the same RNKit root keeps
/// the world alive. Closing its Host releases the graphics resources.
#[derive(Default, Clone)]
pub struct FrameDriver(Rc<FrameSlot>);
impl FrameDriver {
    fn attach(&self, running: Running) {
        self.0.active.replace(Some(Rc::new(MountedGame {
            running: RefCell::new(running),
            suspend_pending: Cell::new(false),
        })));
    }

    fn detach(&self) {
        // Release the slot borrow before running app and resource destructors.
        drop(self.0.active.take());
        rnkit_thread_bound::collect();
    }

    pub fn frame<T>(&self, now: Instant, observe: impl FnOnce(&World) -> T) -> Option<T> {
        let game = self.0.active.borrow().clone()?;
        let mut running = game.running.try_borrow_mut().ok()?;
        running.frame(now);
        // An update system may have closed its own host.
        if !self
            .0
            .active
            .borrow()
            .as_ref()
            .is_some_and(|g| Rc::ptr_eq(g, &game))
        {
            return None;
        }
        let result = observe(running.app.world());
        if game.suspend_pending.replace(false) {
            running.suspend();
        }
        Some(result)
    }

    /// Stop scheduling frames after this call. The next frame resumes without
    /// advancing through time spent in the background. A request made inside
    /// an active frame takes effect when its observer returns.
    pub fn suspend(&self) {
        if let Some(game) = self.0.active.borrow().as_ref() {
            match game.running.try_borrow_mut() {
                Ok(mut running) => running.suspend(),
                Err(_) => game.suspend_pending.set(true),
            }
        }
    }

    pub fn view(&self, install: impl Fn(&mut App) + 'static) -> Native {
        self.mount(
            move |app| {
                install(app);
                || {}
            },
            None,
        )
    }

    fn mount<F: FnOnce() + 'static>(
        &self,
        install: impl Fn(&mut App) -> F + 'static,
        tick: Option<display::Tick>,
    ) -> Native {
        let slot = self.0.clone();
        ui::native_with_cleanup(move |marker| {
            assert!(
                slot.active.borrow().is_none(),
                "one FrameDriver per mounted view"
            );
            let allocated = GameMetalView::alloc(marker).set_ivars(MetalViewState::default());
            // SAFETY: The main-thread view's ivars are set before superclass init.
            let game: Retained<GameMetalView> = unsafe { objc2::msg_send![super(allocated), init] };
            let view = game.clone().into_super();
            let owner = WindowWrapper::new(Owner(ThreadBound::new(view.clone())));
            let handle = RawHandleWrapper::new(&owner).expect("main-thread view");
            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(WindowPlugin {
                        primary_window: None,
                        exit_condition: ExitCondition::DontExit,
                        ..default()
                    })
                    .disable::<bevy::winit::WinitPlugin>()
                    .disable::<bevy::log::LogPlugin>()
                    .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
            );
            let window = app
                .world_mut()
                .spawn((Window::default(), PrimaryWindow, handle))
                .id();
            app.init_resource::<rnkit_gpu::FrameControl>();
            let retire = install(&mut app);
            let timing = app.world().resource::<rnkit_gpu::FrameControl>().clone();
            #[cfg(feature = "present")]
            let final_frame = crate::present::FinalFrame::attach(&mut app, &timing);
            {
                game.ivars().clock.replace(Some(timing.clone()));
                game.observe_window();
            }
            timing.warm_up(12);
            app.finish();
            app.cleanup();
            let size = Rc::new(Cell::new((Vec2::ZERO, 1.)));
            let touch = Rc::new(RefCell::new(NativePointers::default()));
            let frame_size = size.clone();
            let size_clock = timing.clone();
            let watch = ui::watch_size(&view, move |s, scale| {
                let extent = (vec2(s.width, s.height), scale);
                if frame_size.replace(extent) != extent {
                    size_clock.request();
                }
            });
            let contact = touch.clone();
            let input_clock = timing.clone();
            let pointer = ui::watch_pointer(&view, true, move |batch| {
                if let Some(epoch) = input_clock.active_input_epoch() {
                    let mut queue = contact.borrow_mut();
                    queue.queue(epoch, &batch);
                    if queue.pending() {
                        input_clock.request();
                    }
                }
            });
            let cleanup = FrameDriver(slot.clone());
            cleanup.attach(Running {
                empty: Empty::default(),
                #[cfg(feature = "present")]
                final_frame,
                #[cfg(target_os = "macos")]
                first_display: Some(game.clone()),
                app,
                window,
                size,
                touch,
                timing: timing.clone(),
            });
            let clock = tick
                .as_ref()
                .map(|tick| display::Clock::attach(&view, marker, tick.clone(), timing));
            (view, move || {
                {
                    if let Some(clock) = game.ivars().clock.take() {
                        clock.set_view_hidden(true);
                    }
                    game.observe_window();
                }
                drop(clock);
                retire();
                drop(pointer);
                drop(watch);
                cleanup.detach();
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Weak;

    fn attach(driver: &FrameDriver) -> Weak<Cell<(Vec2, f32)>> {
        // A zero-sized native slot lets us exercise the actual driver on a
        // test thread, without initializing AppKit or a GPU.
        let size = Rc::new(Cell::new((Vec2::ZERO, 1.0)));
        let probe = Rc::downgrade(&size);
        driver.attach(Running {
            empty: Empty::default(),
            #[cfg(feature = "present")]
            final_frame: None,
            #[cfg(target_os = "macos")]
            first_display: None,
            app: App::new(),
            window: Entity::PLACEHOLDER,
            size,
            touch: Rc::default(),
            timing: {
                let c = rnkit_gpu::FrameControl::default();
                let _ = c.poll(Instant::now());
                c
            },
        });
        probe
    }

    #[test]
    fn close_and_remount_during_observation() {
        let driver = FrameDriver::default();
        let old = attach(&driver);
        let now = Instant::now();
        let replacement = driver
            .frame(now, |_| {
                assert!(driver.frame(now, |_| ()).is_none());
                driver.detach();
                assert!(driver.frame(now, |_| ()).is_none());
                // The world borrowed by this callback is valid until it returns.
                assert!(old.upgrade().is_some());
                attach(&driver)
            })
            .unwrap();
        assert!(old.upgrade().is_none());
        assert!(driver.frame(now, |_| ()).is_some());
        driver.detach();
        assert!(replacement.upgrade().is_none());
    }

    #[test]
    fn suspension_inside_a_frame_resets_the_clock() {
        let driver = FrameDriver::default();
        let probe = attach(&driver);
        driver.frame(Instant::now(), |_| driver.suspend()).unwrap();
        assert!(
            driver
                .0
                .active
                .borrow()
                .as_ref()
                .unwrap()
                .running
                .borrow()
                .timing
                .poll(Instant::now() + std::time::Duration::from_millis(5))
                .is_some_and(|elapsed| elapsed.is_zero())
        );
        driver.detach();
        assert!(probe.upgrade().is_none());
    }
}
