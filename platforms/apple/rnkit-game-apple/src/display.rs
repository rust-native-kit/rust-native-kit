//! One system display link per automatically driven game view.
use super::View;
use objc2::{
    DefinedClass, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
#[cfg(target_os = "macos")]
use objc2_foundation::NSTimer;
use objc2_foundation::{MainThreadMarker, NSObject, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};
use rnkit_gpu::FrameControl;
#[cfg(target_os = "macos")]
use std::cell::Cell;
use std::{cell::RefCell, rc::Rc, time::Instant};

pub(super) type Tick = Rc<dyn Fn(Instant)>;

struct LinkState {
    tick: RefCell<Option<Tick>>,
    timing: FrameControl,
    wake: std::cell::OnceCell<std::task::Waker>,
    #[cfg(target_os = "ios")]
    maximum: u32,
    #[cfg(target_os = "macos")]
    view: objc2::rc::Weak<View>,
    /// When it was looked at, and its pictures per second.
    #[cfg(target_os = "macos")]
    screen: Cell<(Option<Instant>, u32)>,
    preferred: std::cell::Cell<Option<u32>>,
    /// When the heat was last looked at, and until when a hot phone rests.
    #[cfg(target_os = "ios")]
    heat: std::cell::Cell<(Option<Instant>, Option<Instant>)>,
}
impl LinkState {
    /// 60 on a hot phone and for a minute after it, as for a standalone game.
    #[cfg(target_os = "ios")]
    fn allowed(&self, now: Instant) -> u32 {
        use std::time::Duration;
        let (looked, mut rest) = self.heat.get();
        if looked.is_none_or(|at| now.duration_since(at) >= Duration::from_secs(1)) {
            if crate::overheating() {
                rest = Some(now + Duration::from_secs(60));
            }
            self.heat.set((Some(now), rest));
        }
        if rest.is_some_and(|until| now < until) {
            60
        } else {
            u32::MAX
        }
    }
    /// A window can move to a screen that is faster or slower.
    #[cfg(target_os = "macos")]
    fn screen_maximum(&self, now: Instant) -> u32 {
        let (looked, known) = self.screen.get();
        if looked.is_some_and(|at| now.duration_since(at) < std::time::Duration::from_secs(1)) {
            return known;
        }
        let screen = self.view.load().and_then(|v| v.window()?.screen());
        let found = match screen {
            Some(screen) if objc2::available!(macos = 12.0) => {
                screen.maximumFramesPerSecond().clamp(1, 1000) as u32
            }
            _ => known,
        };
        self.screen.set((Some(now), found));
        found
    }
    fn update(&self, link: &CADisplayLink, now: Instant) {
        #[cfg(target_os = "ios")]
        let maximum = self.maximum.min(self.allowed(now));
        #[cfg(not(target_os = "ios"))]
        let maximum = self.screen_maximum(now);
        let requested = self.timing.preferred_fps(now, maximum);
        if self.preferred.replace(requested) == requested {
            return;
        }
        let range = match requested {
            Some(fps) => {
                let preferred = fps.max(1) as f32;
                CAFrameRateRange::new(preferred.min(30.), preferred, preferred)
            }
            None => CAFrameRateRange::new(0., 0., 0.),
        };
        link.setPreferredFrameRateRange(range);
        self.timing.record_request(requested);
    }
}
fn maximum(marker: MainThreadMarker) -> u32 {
    #[cfg(target_os = "ios")]
    #[allow(deprecated)]
    let value = objc2_ui_kit::UIScreen::mainScreen(marker).maximumFramesPerSecond();
    #[cfg(target_os = "macos")]
    let value = if objc2::available!(macos = 12.0) {
        objc2_app_kit::NSScreen::mainScreen(marker).map_or(120, |s| s.maximumFramesPerSecond())
    } else {
        60
    };
    value.clamp(1, 1000) as u32
}

define_class!(
    // SAFETY: NSObject supports subclassing. The callback and its captures
    // are initialized on the UI thread and only used on the main run loop.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitGameFrameTarget"]
    #[ivars = LinkState]
    struct FrameTarget;

    impl FrameTarget {
        #[unsafe(method(gameFrame:))]
        fn game_frame(&self, sender: &AnyObject) {
            // The callback can remove its own view and invalidate its link.
            let this = self.retain();
            let state=this.ivars();
            let now=Instant::now();
            if objc2::available!(macos=14.0,ios=15.0) && let Some(link)=sender.downcast_ref::<CADisplayLink>(){
                state.update(link,now);
            }
            let tick = state.tick.borrow().clone();
            if let Some(tick) = tick {
                tick(now);
            }
            // Only the UI thread can resume a link. If the game requested
            // another frame from inside its tick, registration returns false.
            if state.tick.borrow().is_some()
                && let Some(wake)=state.wake.get()
                && let Some(link)=sender.downcast_ref::<CADisplayLink>()
                && state.timing.park_if_idle(wake)
            { link.setPaused(true); }
        }
    }
);

enum Source {
    Display(Retained<CADisplayLink>),
    #[cfg(target_os = "macos")]
    Timer(Retained<NSTimer>),
}

pub(super) struct Clock {
    source: Source,
    _resume: Option<rnkit_dispatch::Subscription>,
    target: Retained<FrameTarget>,
}

impl Clock {
    pub(super) fn attach(
        view: &View,
        marker: MainThreadMarker,
        tick: Tick,
        timing: FrameControl,
    ) -> Self {
        let target = FrameTarget::alloc(marker).set_ivars(LinkState {
            tick: RefCell::new(Some(tick)),
            timing,
            wake: Default::default(),
            #[cfg(target_os = "ios")]
            maximum: maximum(marker),
            #[cfg(target_os = "macos")]
            view: objc2::rc::Weak::new(view),
            #[cfg(target_os = "macos")]
            screen: Cell::new((None, maximum(marker))),
            preferred: Default::default(),
            #[cfg(target_os = "ios")]
            heat: Default::default(),
        });
        // SAFETY: The ivars are initialized and NSObject provides init.
        let target: Retained<FrameTarget> = unsafe { msg_send![super(target), init] };
        let action = sel!(gameFrame:);
        // Older macOS versions don't have view-bound display links. Keep
        // the fallback timer bound to the same mount, even inside a screen
        // that stays alive while the game is hidden.
        #[cfg(target_os = "macos")]
        let link = {
            if !objc2::available!(macos = 14.0) {
                // SAFETY: The selector takes the sending object and no user
                // info. Both the timer and the run loop are main-thread only.
                let timer = unsafe {
                    let timer = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
                        1.0 / 60.0,
                        &target,
                        action,
                        None,
                        true,
                    );
                    NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
                    timer
                };
                return Self {
                    source: Source::Timer(timer),
                    _resume: None,
                    target,
                };
            }
            // SAFETY: The factory retains the target with its single-argument
            // gameFrame: selector. The view follows its current screen.
            unsafe { view.displayLinkWithTarget_selector(&target, action) }
        };
        #[cfg(target_os = "ios")]
        let link = {
            let _ = view;
            // SAFETY: Same target and selector as the AppKit factory.
            unsafe { CADisplayLink::displayLinkWithTarget_selector(&target, action) }
        };
        if objc2::available!(macos = 14.0, ios = 15.0) {
            target.ivars().update(&link, Instant::now());
        }
        let resume = rnkit_dispatch::is_installed().then(|| {
            let clock = link.clone();
            let signal = rnkit_dispatch::Subscription::new(move || clock.setPaused(false));
            let _ = target.ivars().wake.set(signal.waker());
            signal
        });
        // SAFETY: The marker guarantees main-thread access. Common modes
        // keep frames arriving while the user is dragging or resizing.
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        Self {
            source: Source::Display(link),
            _resume: resume,
            target,
        }
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        // Core Animation can retain the target through the current display
        // callback batch. Release the application's captures synchronously
        // and make any callback already in that batch a no-op.
        let tick = self.target.ivars().tick.borrow_mut().take();
        match &self.source {
            Source::Display(link) => link.invalidate(),
            #[cfg(target_os = "macos")]
            Source::Timer(timer) => timer.invalidate(),
        }
        drop(tick);
    }
}
