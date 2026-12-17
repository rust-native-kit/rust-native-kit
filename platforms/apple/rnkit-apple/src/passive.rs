//! The container of an overlay. Where it has neither a child nor a look of its
//! own, a touch belongs to whatever lies below, as on the other platforms.
use objc2::{define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
#[cfg(target_os = "macos")]
use objc2_app_kit::NSView as View;
use objc2_foundation::{MainThreadMarker, NSArray, NSPoint};
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIView as View;

define_class!(
    // SAFETY: The view supports subclassing. There are no ivars and no Drop.
    #[unsafe(super = View)]
    #[name = "RNKitOverlay"]
    pub(crate) struct Passive;

    impl Passive {
        #[cfg(target_os = "ios")]
        #[unsafe(method_id(hitTest:withEvent:))]
        fn hit(&self, point: NSPoint, event: Option<&AnyObject>) -> Option<Retained<View>> {
            // SAFETY: Same selector, arguments and result as UIView.
            let found: Option<Retained<View>> =
                unsafe { msg_send![super(self), hitTest: point, withEvent: event] };
            found.filter(|view| !self.passes(view))
        }
        #[cfg(target_os = "macos")]
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, point: NSPoint) -> Option<Retained<View>> {
            // SAFETY: Same selector, argument and result as NSView.
            let found: Option<Retained<View>> = unsafe { msg_send![super(self), hitTest: point] };
            found.filter(|view| !self.passes(view))
        }
    }
);

impl Passive {
    pub fn create(mtm: MainThreadMarker) -> Retained<View> {
        // SAFETY: The class has no fields to set. The view is made on the main thread.
        let view: Retained<Self> = unsafe { msg_send![mtm.alloc::<Self>(), init] };
        view.into_super()
    }
    fn passes(&self, found: &View) -> bool {
        let me: &View = self;
        if !std::ptr::eq(me, found) {
            return false;
        }
        // SAFETY: These are plain getters of the view and its layer.
        unsafe {
            let gestures: Option<Retained<NSArray<AnyObject>>> = msg_send![me, gestureRecognizers];
            if gestures.is_some_and(|all| all.count() > 0) {
                return false;
            }
            let layer: Option<Retained<AnyObject>> = msg_send![me, layer];
            let Some(layer) = layer else { return true };
            let fill: *const AnyObject = msg_send![&*layer, backgroundColor];
            let edge: f64 = msg_send![&*layer, borderWidth];
            if !fill.is_null() || edge > 0. {
                return false;
            }
            // A gradient is the first layer, below the children.
            let inside: Option<Retained<NSArray<AnyObject>>> = msg_send![&*layer, sublayers];
            let gradient = inside
                .and_then(|all| all.firstObject())
                .is_some_and(|first| msg_send![&*first, respondsToSelector: sel!(startPoint)]);
            !gradient
        }
    }
}
