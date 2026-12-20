//! Shared target/action bridge for UIKit and AppKit.
#![cfg(any(target_os = "macos", target_os = "ios"))]
pub mod flex;
pub mod overlay;
mod passive;
use objc2::{
    DefinedClass, MainThreadOnly, Message, define_class, ffi, msg_send,
    rc::Retained,
    runtime::{AnyObject, Sel},
    sel,
};

use objc2_foundation::{MainThreadMarker, NSObject, NSObjectProtocol};
use rnkit_core::ViewId;
use rnkit_platform::EventSink;

/// The bindings for what the SDKs of macOS and iOS declare and the crates
/// of `objc2` leave out. They sit next to those crates: a type that one of
/// them has is the type of that crate, and what it lacks is a trait here.
/// Each framework is a module behind a feature of `rnkit-apple-sdk`.
pub use rnkit_apple_sdk as sdk;

/// The renderer owns a mount. The OS can keep the view alive longer, for
/// example during a transition. Release the attachment while the renderer
/// still retains the view, even when the whole window is dropped at once.
pub struct MountedView<V: Message> {
    pub view: Retained<V>,
    cleanup: Option<Box<dyn FnOnce()>>,
}

impl<V: Message> MountedView<V> {
    pub fn new(view: Retained<V>, cleanup: impl FnOnce() + 'static) -> Self {
        Self {
            view,
            cleanup: Some(Box::new(cleanup)),
        }
    }

    pub fn detach(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}

impl<V: Message> Drop for MountedView<V> {
    fn drop(&mut self) {
        self.detach();
    }
}

pub struct Action {
    sink: EventSink,
    view: ViewId,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. Only Apple UI's main
    // thread owns these targets. All Rust fields live in the managed ivars.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitButtonTarget"]
    #[ivars = Action]
    pub struct ButtonTarget;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for ButtonTarget {}

    impl ButtonTarget {
        // SAFETY: This is the one-object, void-returning action signature.
        #[unsafe(method(rnkitPress:))]
        fn press(&self, _sender:&AnyObject) {
            // The handler may remove this very button and release its target.
            let keep_alive = self.retain();
            let action = keep_alive.ivars();
            action.sink.press(action.view);
        }
    }
);

impl ButtonTarget {
    pub fn new(mtm: MainThreadMarker, sink: EventSink, view: ViewId) -> Retained<Self> {
        let target = Self::alloc(mtm).set_ivars(Action { sink, view });
        // SAFETY: The ivars are initialized and NSObject's init takes no arguments.
        unsafe { msg_send![super(target), init] }
    }
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. Only the main thread
    // owns these targets. The closure lives in the managed ivars.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitActionTarget"]
    #[ivars = Box<dyn Fn(&AnyObject)>]
    pub struct ActionTarget;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for ActionTarget {}

    impl ActionTarget {
        // SAFETY: This is the one-object, void-returning action signature.
        #[unsafe(method(rnkitAction:))]
        fn action(&self, sender: &AnyObject) {
            // The closure may release the control that owns this target.
            let keep_alive = self.retain();
            (keep_alive.ivars())(sender);
        }
    }
);

impl ActionTarget {
    /// A target for the target/action pattern that calls a Rust closure with
    /// the sender. Controls do not retain their targets: see [`Self::keep`].
    pub fn new(mtm: MainThreadMarker, action: impl Fn(&AnyObject) + 'static) -> Retained<Self> {
        let action: Box<dyn Fn(&AnyObject)> = Box::new(action);
        let target = Self::alloc(mtm).set_ivars(action);
        // SAFETY: The ivars are initialized and NSObject's init takes no arguments.
        unsafe { msg_send![super(target), init] }
    }

    /// The selector that this target answers.
    pub fn selector() -> Sel {
        sel!(rnkitAction:)
    }

    /// Makes `owner` hold this target for as long as it lives. Several
    /// targets can be kept by one owner.
    pub fn keep(&self, owner: &NSObject) {
        let owner = std::ptr::from_ref(owner).cast::<AnyObject>().cast_mut();
        let target = std::ptr::from_ref(self).cast::<AnyObject>().cast_mut();
        // SAFETY: Both are live objects. The address of the target is a key
        // that no other association of the owner uses, and the runtime
        // retains the target until the owner is deallocated.
        unsafe {
            ffi::objc_setAssociatedObject(
                owner,
                target.cast_const().cast(),
                target,
                ffi::OBJC_ASSOCIATION_RETAIN_NONATOMIC,
            );
        }
    }
}
