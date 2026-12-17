use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, runtime::ProtocolObject,
    sel,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSMenu, NSMenuItem,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSObject, NSObjectProtocol, NSURL, ns_string};
use std::cell::OnceCell;

type UrlReceiver = Box<dyn Fn(&str) -> bool>;

define_class!(
    // SAFETY: NSObject subclass with main-thread affinity.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitApplicationDelegate"]
    #[ivars = OnceCell<UrlReceiver>]
    struct Delegate;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for Delegate {}
    // SAFETY: Signature matches the AppKit application delegate protocol.
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            if let Some(receive) = self.ivars().get() {
                for i in 0..urls.count() {
                    if let Some(value) = urls.objectAtIndex(i).absoluteString() {
                        receive(&value.to_string());
                    }
                }
            }
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn terminate_on_close(&self, _app: &NSApplication) -> bool {
            true
        }
    }
);

/// Standalone application loop. Embedded hosts can just construct AppKit.
pub struct Application {
    app: Retained<NSApplication>,
    delegate: Retained<Delegate>,
}

impl Application {
    pub fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("run AppKit on the main thread");
        let app = NSApplication::sharedApplication(mtm);
        app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
        let delegate = Delegate::alloc(mtm).set_ivars(OnceCell::new());
        // SAFETY: The main-thread delegate has initialized its Rust ivar and inherits NSObject.init.
        let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
        app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        let bar = NSMenu::new(mtm);
        let item = NSMenuItem::new(mtm);
        let menu = NSMenu::new(mtm);
        // SAFETY: Both actions use AppKit's standard responder chain selectors.
        unsafe {
            menu.addItemWithTitle_action_keyEquivalent(
                ns_string!("Close Window"),
                Some(sel!(performClose:)),
                ns_string!("w"),
            );
            menu.addItemWithTitle_action_keyEquivalent(
                ns_string!("Quit"),
                Some(sel!(terminate:)),
                ns_string!("q"),
            );
        }
        item.setSubmenu(Some(&menu));
        bar.addItem(&item);
        app.setMainMenu(Some(&bar));
        Self { app, delegate }
    }
    /// Install once before running the application. A multi-window host can
    /// choose a different window for each URL.
    pub fn on_open_url(&self, receive: impl Fn(&str) -> bool + 'static) {
        assert!(
            self.delegate.ivars().set(Box::new(receive)).is_ok(),
            "a URL receiver is already installed"
        );
    }

    pub fn run(&self) {
        self.app.activate();
        self.app.run();
    }
}

impl Default for Application {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Application {
    fn drop(&mut self) {
        self.app.setDelegate(None);
    }
}
