//! `WebView2` of WinUI. Its engine starts after the control, so the page
//! waits until the engine is there.
use crate::{Command, Links, WebError, WebEvent, WebSource, links::with_base};
use rnkit_windows_sdk::Microsoft::{
    UI::Xaml::Controls::WebView2,
    Web::WebView2::Core::{CoreWebView2, CoreWebView2Environment},
};
use rust_native::{
    Native, NativeEvent, NativeProp,
    dispatch::Subscription,
    windows::{NativeExt, native, on_event},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
};
use tokio::sync::oneshot::{Receiver, channel};
use windows_core::{HSTRING, Interface, Result, Weak};

const BRIDGE: &str = "if(window===window.top)window.rnkit={postMessage:t=>window.chrome.webview.postMessage(String(t))};";

struct Shared {
    links: Links,
    event: NativeEvent<WebEvent>,
    ready: Cell<bool>,
    waiting: RefCell<Option<WebSource>>,
    own: Cell<bool>,
    address: RefCell<String>,
}
thread_local! {
    // The renderer owns the view. Letting go of it ends the engine.
    static PAGES: RefCell<HashMap<u64, Weak<WebView2>>> = RefCell::default();
    static WAITING: RefCell<HashMap<u64, Subscription>> = RefCell::default();
}

/// Run `then` on this thread with an answer that may come from another one.
fn on_ui<T: Send + 'static>(then: impl FnOnce(T) + 'static) -> impl FnOnce(T) + Send + 'static {
    let slot = Arc::new(Mutex::new(None));
    let filled = slot.clone();
    let then = RefCell::new(Some(then));
    let key = WAITING.with_borrow(|all| all.keys().max().map_or(1, |n| n + 1));
    let subscription = Subscription::new(move || {
        let value = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(value) = value
            && let Some(then) = then.take()
        {
            let done = WAITING.with_borrow_mut(|all| all.remove(&key));
            then(value);
            drop(done);
        }
    });
    let waker = subscription.waker();
    WAITING.with_borrow_mut(|all| all.insert(key, subscription));
    move |value| {
        *filled.lock().unwrap_or_else(|e| e.into_inner()) = Some(value);
        waker.wake();
    }
}

/// Cookies and caches. The default lies next to the program, where an
/// installed app cannot write.
fn folder() -> Option<PathBuf> {
    let mut hash = DefaultHasher::new();
    match std::env::var_os("RNKIT_APP_ID") {
        Some(id) => id.hash(&mut hash),
        None => std::env::current_exe().ok()?.hash(&mut hash),
    }
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(
        base.join("rnkit")
            .join(format!("{:016x}", hash.finish()))
            .join("WebView2"),
    )
}

fn start(view: &WebView2, shared: Rc<Shared>) -> Result<()> {
    let weak = view.downgrade()?;
    let event = shared.event.clone();
    let failed = move |error: windows_core::Error| {
        event.send(WebEvent::Failed {
            url: String::new(),
            message: format!("WebView2 did not start: {error}"),
        });
    };
    let ready = shared.clone();
    on_event(
        view,
        WebView2::CoreWebView2Initialized,
        move |view, args| {
            if let Some(args) = args
                && let Ok(error) = args.Exception()
                && error.is_err()
            {
                return;
            }
            if let Ok(core) = view.CoreWebView2() {
                let _ = connect(view, &core, ready.clone());
            }
        },
    )?;
    let path = HSTRING::from(folder().unwrap_or_default().as_os_str());
    CoreWebView2Environment::CreateWithOptionsAsync(&HSTRING::new(), &path, None)?.when(on_ui(
        move |environment: Result<CoreWebView2Environment>| {
            let started = environment.and_then(|environment| {
                let Some(view) = weak.upgrade() else {
                    return Ok(());
                };
                let failed = failed.clone();
                view.EnsureCoreWebView2WithEnvironmentAsync(&environment)?
                    .when(on_ui(move |done: Result<()>| {
                        if let Err(error) = done {
                            failed(error);
                        }
                    }))
            });
            if let Err(error) = started {
                failed(error);
            }
        },
    ))
}

fn connect(view: &WebView2, core: &CoreWebView2, shared: Rc<Shared>) -> Result<()> {
    let at = shared.clone();
    on_event(core, CoreWebView2::NavigationStarting, move |_, args| {
        let Some(args) = args else { return };
        let url = args
            .Uri()
            .map(|url| url.to_string_lossy())
            .unwrap_or_default();
        if !at.own.replace(false) && !at.links.stays(&url) {
            if args.SetCancel(true).is_ok() {
                at.event.send(WebEvent::Outside(url));
            }
            return;
        }
        at.address.replace(url.clone());
        at.event.send(WebEvent::Started { url });
    })?;
    let at = shared.clone();
    on_event(
        core,
        CoreWebView2::NavigationCompleted,
        move |core, args| {
            use rnkit_windows_sdk::Microsoft::Web::WebView2::Core::CoreWebView2WebErrorStatus as Status;
            let Some(args) = args else { return };
            let url = core
                .Source()
                .map(|url| url.to_string_lossy())
                .unwrap_or_default();
            if args.IsSuccess().unwrap_or(false) {
                at.event.send(WebEvent::Finished {
                    url,
                    back: core.CanGoBack().unwrap_or(false),
                    forward: core.CanGoForward().unwrap_or(false),
                });
                return;
            }
            let status = args.WebErrorStatus().unwrap_or(Status::Unknown);
            if status != Status::OperationCanceled {
                at.event.send(WebEvent::Failed {
                    url: at.address.borrow().clone(),
                    message: format!("WebView2 error {}", status.0),
                });
            }
        },
    )?;
    let at = shared.clone();
    on_event(core, CoreWebView2::DocumentTitleChanged, move |core, _| {
        if let Ok(title) = core.DocumentTitle() {
            at.event.send(WebEvent::Title(title.to_string_lossy()));
        }
    })?;
    let at = shared.clone();
    on_event(core, CoreWebView2::WebMessageReceived, move |_, args| {
        let Some(args) = args else { return };
        if let Ok(text) = args.TryGetWebMessageAsString() {
            let source = args
                .Source()
                .map(|url| url.to_string_lossy())
                .unwrap_or_default();
            at.event.send(WebEvent::Message {
                text: text.to_string_lossy(),
                origin: origin(&source),
            });
        }
    })?;
    let at = shared.clone();
    on_event(core, CoreWebView2::NewWindowRequested, move |core, args| {
        let Some(args) = args else { return };
        // A link for a new window opens in this one.
        let _ = args.SetHandled(true);
        if let Ok(url) = args.Uri() {
            if at.links.stays(&url.to_string_lossy()) {
                let _ = core.Navigate(&url);
            } else {
                at.event.send(WebEvent::Outside(url.to_string_lossy()));
            }
        }
    })?;
    let at = shared.clone();
    on_event(core, CoreWebView2::ProcessFailed, move |_, _| {
        at.event.send(WebEvent::Failed {
            url: at.address.borrow().clone(),
            message: "the process of the page ended".into(),
        });
    })?;
    // The first page must already find the bridge.
    let weak = view.downgrade()?;
    core.AddScriptToExecuteOnDocumentCreatedAsync(&HSTRING::from(BRIDGE))?
        .when(on_ui(move |_: Result<HSTRING>| {
            shared.ready.set(true);
            let waiting = shared.waiting.take();
            if let Some(view) = weak.upgrade()
                && let Some(source) = waiting
                && let Ok(core) = view.CoreWebView2()
            {
                load(&core, &shared, &source);
            }
        }))
}

fn origin(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return "null".into();
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    format!("{scheme}://{}", &rest[..end])
}

fn load(core: &CoreWebView2, shared: &Shared, source: &WebSource) {
    shared.own.set(true);
    let (url, loaded) = match source {
        WebSource::Url(url) => (url.clone(), core.Navigate(&HSTRING::from(url))),
        WebSource::Html { html, base } => {
            let html = with_base(html, base.as_deref());
            (String::new(), core.NavigateToString(&HSTRING::from(html)))
        }
    };
    if let Err(error) = loaded {
        shared.own.set(false);
        shared.event.send(WebEvent::Failed {
            url,
            message: error.message().to_string(),
        });
    }
}

pub(crate) fn view(
    source: NativeProp<WebSource>,
    page: u64,
    links: Links,
    event: NativeEvent<WebEvent>,
) -> Native {
    let current = Rc::<RefCell<Option<Rc<Shared>>>>::default();
    let made = current.clone();
    native(move || {
        let shared = Rc::new(Shared {
            links: links.clone(),
            event: event.clone(),
            ready: Cell::new(false),
            waiting: RefCell::default(),
            own: Cell::new(false),
            address: RefCell::default(),
        });
        let view = WebView2::new()?;
        PAGES.with_borrow_mut(|all| {
            all.retain(|_, view| view.upgrade().is_some());
            all.insert(page, view.downgrade()?);
            Ok::<_, windows_core::Error>(())
        })?;
        made.replace(Some(shared.clone()));
        start(&view, shared)?;
        Ok(view)
    })
    .bind_native(
        move || source.get(),
        move |view: &WebView2, source| {
            let shared = current.borrow().clone();
            let Some(shared) = shared else { return Ok(()) };
            if shared.ready.get() {
                load(&view.CoreWebView2()?, &shared, source);
            } else {
                shared.waiting.replace(Some(source.clone()));
            }
            Ok(())
        },
    )
}

fn shown(page: u64) -> std::result::Result<CoreWebView2, WebError> {
    PAGES
        .with_borrow(|all| all.get(&page).and_then(Weak::upgrade))
        .and_then(|view| view.CoreWebView2().ok())
        .ok_or(WebError::NotShown)
}
pub(crate) fn command(page: u64, command: Command) -> std::result::Result<(), WebError> {
    let core = shown(page)?;
    match command {
        Command::Back => core.GoBack(),
        Command::Forward => core.GoForward(),
        Command::Reload => core.Reload(),
        Command::Stop => core.Stop(),
    }
    .map_err(|_| WebError::NotShown)
}
pub(crate) fn evaluate(
    page: u64,
    code: String,
) -> std::result::Result<Receiver<std::result::Result<String, WebError>>, WebError> {
    let core = shown(page)?;
    let (send, answer) = channel();
    let script = HSTRING::from(code);
    let error = |error: windows_core::Error| WebError::Script(error.message().to_string());
    // An older engine only runs a script without saying what went wrong.
    match core.ExecuteScriptWithResultAsync(&script) {
        Ok(running) => running.when(move |result| {
            let result = result.and_then(|result| {
                if result.Succeeded()? {
                    return Ok(Ok(result.ResultAsJson()?.to_string_lossy()));
                }
                Ok(Err(WebError::Script(
                    result.Exception()?.Message()?.to_string_lossy(),
                )))
            });
            let _ = send.send(result.unwrap_or_else(|e| Err(error(e))));
        }),
        Err(_) => core.ExecuteScriptAsync(&script).and_then(|running| {
            running.when(move |result| {
                let _ = send.send(result.map(|text| text.to_string_lossy()).map_err(error));
            })
        }),
    }
    .map_err(error)?;
    Ok(answer)
}
