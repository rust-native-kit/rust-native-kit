use objc2::Message;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{NSApplicationWillTerminateNotification, NSWindowDelegate};
use objc2_foundation::{
    MainThreadMarker, NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol,
};

use rnkit_platform::EventSink;
use std::cell::{Cell, OnceCell};

pub(super) struct Notifications {
    sink: EventSink,
    closed: Cell<bool>,
    on_close: OnceCell<Box<dyn Fn()>>,
}

define_class!(
    // SAFETY: NSObject supports subclassing. AppKit dispatches on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitWindowDelegate"]
    #[ivars = Notifications]
    pub(super) struct WindowDelegate;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for WindowDelegate {}
    // SAFETY: Delegate methods follow the AppKit protocol signatures.
    unsafe impl NSWindowDelegate for WindowDelegate {
        #[unsafe(method(windowWillClose:))]
        fn will_close(&self, _note: &NSNotification) {
            // Removing the host can release its delegate. Keep it alive to
            // the end of this notification, including any nested close.
            let this = self.retain();
            let events = this.ivars();
            if !events.closed.replace(true) {
                events.sink.close();
                if let Some(remove) = events.on_close.get() {
                    remove();
                }
            }
        }
    }
);

impl WindowDelegate {
    pub fn new(mtm: MainThreadMarker, sink: EventSink) -> Retained<Self> {
        let delegate = Self::alloc(mtm).set_ivars(Notifications {
            sink,
            closed: Cell::new(false),
            on_close: OnceCell::new(),
        });
        // SAFETY: The ivars are initialized and NSObject's init takes no arguments.
        let delegate: Retained<Self> = unsafe { msg_send![super(delegate), init] };
        // Quit can bypass windowWillClose and end the process without
        // returning from NSApplication.run. Deliver the same idempotent
        // close to all live roots before AppKit exits.
        // SAFETY: the selector is implemented above, receives one NSNotification
        // on AppKit's main thread, and the renderer removes this observer on drop.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &delegate,
                objc2::sel!(windowWillClose:),
                Some(NSApplicationWillTerminateNotification),
                None,
            );
        }
        delegate
    }

    pub fn on_close(&self, remove: impl Fn() + 'static) {
        assert!(self.ivars().on_close.set(Box::new(remove)).is_ok());
    }

    pub fn closed(&self) -> bool {
        self.ivars().closed.get()
    }

    pub fn stop_observing(&self) {
        // SAFETY: this exact live delegate was registered on the main thread.
        unsafe { NSNotificationCenter::defaultCenter().removeObserver(self) }
    }
}
