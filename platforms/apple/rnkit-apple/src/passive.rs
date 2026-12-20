//! The container of an overlay. Where it has neither a child nor a look of its
//! own, a touch belongs to whatever lies below, as on the other platforms.
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel,
};
#[cfg(target_os = "macos")]
use objc2_app_kit::NSView as View;
use objc2_foundation::{MainThreadMarker, NSArray, NSObjectProtocol, NSPoint};
use objc2_quartz_core::CALayer;
#[cfg(target_os = "ios")]
use objc2_ui_kit::UIView as View;

define_class!(
    // SAFETY: The view supports subclassing. The only ivar is a boolean initialized before init.
    #[unsafe(super = View)]
    #[name = "RNKitOverlay"]
    #[ivars = bool]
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
    pub fn create(mtm: MainThreadMarker, passive: bool) -> Retained<View> {
        // SAFETY: Set the flag before the superclass initializer. The view is made on the main thread.
        let view: Retained<Self> =
            unsafe { msg_send![super(Self::alloc(mtm).set_ivars(passive)), init] };
        view.into_super()
    }
    fn passes(&self, found: &View) -> bool {
        if *self.ivars() {
            return true;
        }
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
            let layer: Option<Retained<CALayer>> = msg_send![me, layer];
            let Some(layer) = layer else { return true };
            if layer.backgroundColor().is_some() || layer.borderWidth() > 0. {
                return false;
            }
            // A gradient is the first layer, below the children.
            let gradient = layer
                .sublayers()
                .and_then(|all| all.firstObject())
                .is_some_and(|first| first.respondsToSelector(sel!(startPoint)));
            !gradient
        }
    }
}
