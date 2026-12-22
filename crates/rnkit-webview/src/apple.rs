//! `WKWebView`, on iOS and macOS alike.
use crate::{Command, Links, WebError, WebEvent, WebSource};
use block2::{DynBlock, RcBlock};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
};
use objc2_core_foundation::CGRect;
use objc2_foundation::{
    NSArray, NSDictionary, NSError, NSJSONSerialization, NSJSONWritingOptions,
    NSKeyValueObservingOptions, NSObject, NSObjectNSKeyValueObserverRegistration, NSObjectProtocol,
    NSString, NSURL, NSURLRequest, ns_string,
};
#[cfg(target_os = "macos")]
use objc2_web_kit::WKWebView;
use objc2_web_kit::{
    WKNavigation, WKNavigationAction, WKNavigationActionPolicy, WKNavigationDelegate,
    WKScriptMessage, WKScriptMessageHandler, WKUserContentController, WKUserScript,
    WKUserScriptInjectionTime, WKWebViewConfiguration,
};
#[cfg(target_os = "ios")]
use rnkit_apple_sdk::WebKit::WKWebView;
#[cfg(target_os = "ios")]
use rust_native::ios as host;
#[cfg(target_os = "macos")]
use rust_native::macos as host;
use rust_native::{Native, NativeEvent, NativeProp};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};
use tokio::sync::oneshot::{Receiver, channel};

const BRIDGE: &str =
    "window.rnkit={postMessage:t=>window.webkit.messageHandlers.rnkit.postMessage(String(t))};";

thread_local! {
    static PAGES: RefCell<HashMap<u64, Retained<WKWebView>>> = RefCell::default();
}

struct Shared {
    links: Links,
    event: NativeEvent<WebEvent>,
    /// The app asked for the next address itself.
    own: Cell<bool>,
    address: RefCell<String>,
    title: RefCell<String>,
}

define_class!(
    // SAFETY: NSObject has no requirements for a subclass, and WebKit calls
    // its delegates on the main thread.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitWebDelegate"]
    #[ivars = Shared]
    struct Delegate;

    // SAFETY: NSObject implements the protocol.
    unsafe impl NSObjectProtocol for Delegate {}
    // SAFETY: Every method of the protocol is optional. The ones below have
    // the selectors and types that WebKit declares.
    unsafe impl WKNavigationDelegate for Delegate {}
    // SAFETY: The method has the declared selector and types.
    unsafe impl WKScriptMessageHandler for Delegate {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn message(&self, _: &WKUserContentController, message: &WKScriptMessage) {
            // SAFETY: WebKit lends a complete message on the main thread.
            let (body, frame) = unsafe { (message.body(), message.frameInfo()) };
            // SAFETY: As above.
            let (main, origin) = unsafe { (frame.isMainFrame(), frame.securityOrigin()) };
            let Some(text) = body.downcast_ref::<NSString>().filter(|_| main) else {
                return;
            };
            // SAFETY: Plain properties of the origin.
            let (scheme, host, port) =
                unsafe { (origin.protocol(), origin.host(), origin.port()) };
            let origin = match (scheme.is_empty() || host.is_empty(), port) {
                (true, _) => "null".to_owned(),
                (_, 0) => format!("{scheme}://{host}"),
                _ => format!("{scheme}://{host}:{port}"),
            };
            let text = text.to_string();
            self.ivars().event.send(WebEvent::Message { text, origin });
        }
    }

    // The declarations of objc2 name the web view of macOS, so the methods
    // of the navigation delegate stand here for both systems.
    impl Delegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            view: &WKWebView,
            action: &WKNavigationAction,
            answer: &DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            // SAFETY: WebKit lends the action on the main thread.
            let (request, frame) = unsafe { (action.request(), action.targetFrame()) };
            let url = request.URL().and_then(|url| url.absoluteString());
            let url = url.map(|url| url.to_string()).unwrap_or_default();
            // SAFETY: A property of the frame.
            let main = frame.as_ref().is_none_or(|frame| unsafe { frame.isMainFrame() });
            let shared = self.ivars();
            if !main || shared.own.replace(false) || shared.links.stays(&url) {
                if frame.is_some() {
                    return answer.call((WKNavigationActionPolicy::Allow,));
                }
                // A link for a new window opens in this one.
                answer.call((WKNavigationActionPolicy::Cancel,));
                // SAFETY: The request came from this view.
                unsafe { view.loadRequest(&request) };
                return;
            }
            answer.call((WKNavigationActionPolicy::Cancel,));
            shared.event.send(WebEvent::Outside(url));
        }

        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn started(&self, view: &WKWebView, _: Option<&WKNavigation>) {
            let url = address(view);
            self.ivars().address.replace(url.clone());
            self.ivars().event.send(WebEvent::Started { url });
        }

        #[unsafe(method(webView:didFinishNavigation:))]
        fn finished(&self, view: &WKWebView, _: Option<&WKNavigation>) {
            // SAFETY: Properties read on the main thread.
            let (back, forward) = unsafe { (view.canGoBack(), view.canGoForward()) };
            let url = address(view);
            self.ivars().event.send(WebEvent::Finished { url, back, forward });
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn failed_early(&self, _: &WKWebView, _: Option<&WKNavigation>, error: &NSError) {
            self.failed(error);
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn failed_late(&self, _: &WKWebView, _: Option<&WKNavigation>, error: &NSError) {
            self.failed(error);
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn ended(&self, view: &WKWebView) {
            self.ivars().event.send(WebEvent::Failed {
                url: address(view),
                message: "the process of the page ended".into(),
            });
        }

        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn observe(
            &self,
            _: Option<&NSString>,
            object: Option<&AnyObject>,
            _: Option<&NSDictionary>,
            _: *mut std::ffi::c_void,
        ) {
            let Some(view) = object.and_then(|object| object.downcast_ref::<WKWebView>()) else {
                return;
            };
            // SAFETY: A property read on the main thread.
            let title = unsafe { view.title() }.map(|title| title.to_string());
            let title = title.unwrap_or_default();
            if !title.is_empty() && self.ivars().title.replace(title.clone()) != title {
                self.ivars().event.send(WebEvent::Title(title));
            }
        }
    }
);

impl Delegate {
    fn new(mtm: MainThreadMarker, links: Links, event: NativeEvent<WebEvent>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Shared {
            links,
            event,
            own: Cell::new(false),
            address: RefCell::default(),
            title: RefCell::default(),
        });
        // SAFETY: The ivars are set and NSObject's init takes no arguments.
        unsafe { msg_send![super(this), init] }
    }
    fn failed(&self, error: &NSError) {
        let domain = error.domain().to_string();
        // Another address took over, or this delegate refused the link.
        if matches!(
            (&*domain, error.code()),
            ("NSURLErrorDomain", -999) | ("WebKitErrorDomain", 102)
        ) {
            return;
        }
        let shared = self.ivars();
        shared.event.send(WebEvent::Failed {
            url: shared.address.borrow().clone(),
            message: error.localizedDescription().to_string(),
        });
    }
}

fn address(view: &WKWebView) -> String {
    // SAFETY: A property read on the main thread.
    let url = unsafe { view.URL() }.and_then(|url| url.absoluteString());
    url.map(|url| url.to_string()).unwrap_or_default()
}

fn load(view: &WKWebView, delegate: &Delegate, source: &WebSource) {
    let shared = delegate.ivars();
    match source {
        WebSource::Url(text) => {
            let Some(url) = NSURL::URLWithString(&NSString::from_str(text)) else {
                shared.event.send(WebEvent::Failed {
                    url: text.clone(),
                    message: "invalid address".into(),
                });
                return;
            };
            shared.own.set(true);
            let request = NSURLRequest::requestWithURL(&url);
            // SAFETY: Called on the main thread.
            unsafe { view.loadRequest(&request) };
        }
        WebSource::Html { html, base } => {
            shared.own.set(true);
            let base = base
                .as_ref()
                .and_then(|base| NSURL::URLWithString(&NSString::from_str(base)));
            // SAFETY: Called on the main thread.
            unsafe { view.loadHTMLString_baseURL(&NSString::from_str(html), base.as_deref()) };
        }
    }
}

pub(crate) fn view(
    source: NativeProp<WebSource>,
    page: u64,
    links: Links,
    event: NativeEvent<WebEvent>,
) -> Native {
    use host::NativeExt;
    thread_local! {
        static DELEGATES: RefCell<HashMap<u64, Retained<Delegate>>> = RefCell::default();
    }
    host::native_with_cleanup(move |mtm| {
        let delegate = Delegate::new(mtm, links.clone(), event.clone());
        // SAFETY: Everything here belongs to the main thread. The controller
        // keeps the delegate, which does not hold the view.
        let (view, controller) = unsafe {
            let configuration = WKWebViewConfiguration::new(mtm);
            #[cfg(target_os = "ios")]
            let _: () = msg_send![&configuration, setAllowsInlineMediaPlayback: true];
            let controller = configuration.userContentController();
            let script = WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                WKUserScript::alloc(mtm),
                &NSString::from_str(BRIDGE),
                WKUserScriptInjectionTime::AtDocumentStart,
                true,
            );
            controller.addUserScript(&script);
            controller.addScriptMessageHandler_name(
                ProtocolObject::from_ref(&*delegate),
                ns_string!("rnkit"),
            );
            let view = WKWebView::initWithFrame_configuration(
                WKWebView::alloc(mtm),
                CGRect::default(),
                &configuration,
            );
            view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            view.setAllowsBackForwardNavigationGestures(true);
            view.addObserver_forKeyPath_options_context(
                &delegate,
                ns_string!("title"),
                NSKeyValueObservingOptions::New,
                std::ptr::null_mut(),
            );
            (view, controller)
        };
        PAGES.with_borrow_mut(|all| all.insert(page, view.clone()));
        DELEGATES.with_borrow_mut(|all| all.insert(page, delegate.clone()));
        let mounted = view.clone();
        (view, move || {
            // SAFETY: The observer was added above and is removed once.
            unsafe {
                mounted.removeObserver_forKeyPath(&delegate, ns_string!("title"));
                mounted.setNavigationDelegate(None);
                mounted.stopLoading();
                controller.removeScriptMessageHandlerForName(ns_string!("rnkit"));
            }
            // A replacement can already stand under the same number.
            let same =
                |known: &Retained<WKWebView>| Retained::as_ptr(known) == Retained::as_ptr(&mounted);
            if PAGES.with_borrow(|all| all.get(&page).is_some_and(same)) {
                PAGES.with_borrow_mut(|all| all.remove(&page));
                DELEGATES.with_borrow_mut(|all| all.remove(&page));
            }
        })
    })
    .bind_native(
        move || source.get(),
        move |view: &WKWebView, source| {
            let delegate = DELEGATES.with_borrow(|all| all.get(&page).cloned());
            if let Some(delegate) = delegate {
                load(view, &delegate, source);
            }
        },
    )
}

fn shown(page: u64) -> Result<Retained<WKWebView>, WebError> {
    PAGES
        .with_borrow(|all| all.get(&page).cloned())
        .ok_or(WebError::NotShown)
}
pub(crate) fn command(page: u64, command: Command) -> Result<(), WebError> {
    let view = shown(page)?;
    // SAFETY: Called on the main thread, where the views are kept.
    unsafe {
        match command {
            Command::Back => drop(view.goBack()),
            Command::Forward => drop(view.goForward()),
            Command::Reload => drop(view.reload()),
            Command::Stop => view.stopLoading(),
        }
    }
    Ok(())
}

fn json(value: Option<&AnyObject>) -> String {
    let Some(value) = value else {
        return "null".into();
    };
    // Inside an array every value of a script is a valid document.
    let list = NSArray::from_slice(&[value]);
    // SAFETY: The object is checked first, which avoids an exception.
    let data = unsafe {
        if !NSJSONSerialization::isValidJSONObject(&list) {
            return "null".into();
        }
        NSJSONSerialization::dataWithJSONObject_options_error(&list, NSJSONWritingOptions(0))
    };
    let text = data
        .ok()
        .and_then(|data| String::from_utf8(data.to_vec()).ok());
    text.as_deref()
        .and_then(|text| text.strip_prefix('[')?.strip_suffix(']'))
        .unwrap_or("null")
        .into()
}

pub(crate) fn evaluate(
    page: u64,
    code: String,
) -> Result<Receiver<Result<String, WebError>>, WebError> {
    let view = shown(page)?;
    let (send, answer) = channel();
    let send = Cell::new(Some(send));
    let done = RcBlock::new(move |value: *mut AnyObject, error: *mut NSError| {
        // SAFETY: WebKit passes objects that live through the call, or null.
        let (value, error) = unsafe { (value.as_ref(), error.as_ref()) };
        let result = match error {
            Some(error) => Err(script_error(error)),
            None => Ok(json(value)),
        };
        if let Some(send) = send.take() {
            let _ = send.send(result);
        }
    });
    // SAFETY: WebKit copies the block and calls it on the main thread.
    unsafe { view.evaluateJavaScript_completionHandler(&NSString::from_str(&code), Some(&done)) };
    Ok(answer)
}
fn script_error(error: &NSError) -> WebError {
    // The description only says that an exception occurred.
    let detail = error
        .userInfo()
        .objectForKey(ns_string!("WKJavaScriptExceptionMessage"));
    let detail = detail.and_then(|text| text.downcast::<NSString>().ok());
    WebError::Script(match detail {
        Some(text) => text.to_string(),
        None => error.localizedDescription().to_string(),
    })
}
