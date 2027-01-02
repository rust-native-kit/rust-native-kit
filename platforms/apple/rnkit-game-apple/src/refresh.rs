//! Ask iOS for the refresh rate of a standalone game. Without a request a
//! ProMotion display stays at 60 Hz for a Metal layer.
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_foundation::{NSObject, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};

define_class!(
    // SAFETY: NSObject supports subclassing. The function is set at the start
    // and only called on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitGameRefreshTarget"]
    #[ivars = Box<dyn Fn()>]
    struct Target;

    impl Target {
        #[unsafe(method(refresh:))]
        fn refresh(&self, _link: &AnyObject) {
            (self.ivars())();
        }
    }
);

/// Keeps the request alive and tells every refresh. Use it on the main thread.
pub struct DisplayRequest {
    tick: Option<Box<dyn Fn()>>,
    link: Option<Retained<CADisplayLink>>,
    asked: Option<Option<u32>>,
}
impl DisplayRequest {
    /// `tick` is called at the start of every refresh that was asked for.
    pub fn new(tick: impl Fn() + 'static) -> Self {
        Self {
            tick: Some(Box::new(tick)),
            link: None,
            asked: None,
        }
    }
    /// Ask for pictures per second, or leave the choice to the system with
    /// None. True if this was a new request.
    pub fn apply(&mut self, fps: Option<u32>) -> bool {
        let Some(main) = MainThreadMarker::new() else {
            return false;
        };
        if self.asked == Some(fps) {
            return false;
        }
        self.asked = Some(fps);
        let tick = &mut self.tick;
        let link = self.link.get_or_insert_with(|| {
            let tick = tick.take().unwrap_or_else(|| Box::new(|| {}));
            // SAFETY: a new object with its function. The link keeps its
            // target, and calls an existing method on this thread.
            unsafe {
                let target = Target::alloc(main).set_ivars(tick);
                let target: Retained<Target> = msg_send![super(target), init];
                let link = CADisplayLink::displayLinkWithTarget_selector(&target, sel!(refresh:));
                link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes);
                link
            }
        });
        let range = fps.map_or(CAFrameRateRange::new(0., 0., 0.), |fps| {
            let fps = fps.max(1) as f32;
            CAFrameRateRange::new(fps.min(30.), fps, fps)
        });
        link.setPreferredFrameRateRange(range);
        // Nothing to ask for, nothing to wake up for.
        link.setPaused(fps.is_none());
        true
    }
}
impl Drop for DisplayRequest {
    fn drop(&mut self) {
        if let Some(link) = self.link.take() {
            link.invalidate();
        }
    }
}
