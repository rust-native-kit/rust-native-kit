//! `android.webkit.WebView`. AndroidX brings the messages of the page.
use crate::{Command, Links, WebError, WebEvent, WebSource};
use rnkit_android_sdk::{
    Env, Global, Null, ObjectArray, Reference,
    android::{
        view::View,
        webkit::{ValueCallback, WebChromeClient, WebSettings, WebView, WebViewClient},
    },
    attach, extend_local,
    java::{
        lang::{Class, Object, String as JavaString},
        util::function::{BiConsumer, BiFunction},
    },
};
use rust_native::{
    Native, NativeEvent, NativeProp,
    android::{NativeExt, native_with_cleanup},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use tokio::sync::oneshot::{Receiver, channel};

struct Shared {
    links: Links,
    event: NativeEvent<WebEvent>,
    /// Android also reports the end of a page that failed.
    failed: Cell<bool>,
}
thread_local! {
    static PAGES: RefCell<HashMap<u64, Rc<Global<WebView>>>> = RefCell::default();
}

fn text(value: Option<&JavaString>) -> String {
    value.map(ToString::to_string).unwrap_or_default()
}

fn client<'env>(env: Env<'env>, shared: Rc<Shared>) -> &'env WebViewClient {
    extend_local::<WebViewClient, Rc<Shared>>(env, |class| {
        class.on_page_started(|shared, _, _, url, _| {
            shared.failed.set(false);
            shared.event.send(WebEvent::Started { url: text(url) });
        });
        class.on_page_finished(|shared, _, view, url| {
            if let Some(view) = view
                && !shared.failed.get()
            {
                shared.event.send(WebEvent::Finished {
                    url: text(url),
                    back: view.can_go_back(),
                    forward: view.can_go_forward(),
                });
            }
        });
        class.on_received_error_web_view_web_resource_request_web_resource_error(
            |shared, _, _, request, error| {
                let Some(request) = request.filter(|request| request.is_for_main_frame()) else {
                    return;
                };
                shared.failed.set(true);
                shared.event.send(WebEvent::Failed {
                    url: request
                        .get_url()
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                    message: error
                        .and_then(|error| error.get_description())
                        .map(ToString::to_string)
                        .unwrap_or_default(),
                });
            },
        );
        class.should_override_url_loading_web_view_web_resource_request(|shared, _, _, request| {
            let Some(request) = request.filter(|request| request.is_for_main_frame()) else {
                return false;
            };
            let url = request
                .get_url()
                .map(ToString::to_string)
                .unwrap_or_default();
            let leaves = !shared.links.stays(&url);
            if leaves {
                shared.event.send(WebEvent::Outside(url));
            }
            leaves
        });
        // Without an answer Android ends the app together with the page.
        class.on_render_process_gone(|shared, _, view, _| {
            shared.event.send(WebEvent::Failed {
                url: view.map(|view| text(view.get_url())).unwrap_or_default(),
                message: "the process of the page ended".into(),
            });
            true
        });
    })
    .new(env, shared)
}

/// Android never pauses a web view by itself: sound and timers would go on
/// behind other apps.
fn create<'env>(
    env: Env<'env>,
    context: &rnkit_android_sdk::android::content::Context,
) -> &'env WebView {
    extend_local::<WebView, ()>(env, |class| {
        class.on_window_visibility_changed(|_, this, visibility| {
            this.above().on_window_visibility_changed(visibility);
            if visibility == View::VISIBLE {
                this.object().on_resume();
            } else {
                this.object().on_pause();
            }
        });
    })
    .new_context(env, (), context)
}

fn listen(env: Env<'_>, view: &WebView, shared: Rc<Shared>) -> Option<()> {
    let class = view
        .get_context()?
        .get_class_loader()?
        .load_class("dev.rnkit.webview.RnkitWebMessages")
        .ok()??;
    let bridge = class
        .get_constructor(ObjectArray::<Class>::new(env, 0))
        .ok()??
        .new_instance(ObjectArray::<Object>::new(env, 0))
        .ok()??
        .as_any()
        .cast::<BiFunction>()?;
    let receive = BiConsumer::from_fn_local(env, move |_, message, origin| {
        shared.event.send(WebEvent::Message {
            text: message.map(ToString::to_string).unwrap_or_default(),
            origin: origin.map(ToString::to_string).unwrap_or_default(),
        });
    });
    bridge.apply(view.upcast::<Object>(), receive.upcast::<Object>())?;
    Some(())
}

pub(crate) fn view(
    source: NativeProp<WebSource>,
    page: u64,
    links: Links,
    event: NativeEvent<WebEvent>,
) -> Native {
    native_with_cleanup(move |env, context| {
        let shared = Rc::new(Shared {
            links: links.clone(),
            event: event.clone(),
            failed: Cell::new(false),
        });
        let view = create(env, context);
        let settings: &WebSettings = view.get_settings();
        settings.set_java_script_enabled(true);
        settings.set_dom_storage_enabled(true);
        settings.set_allow_file_access(false);
        view.set_web_view_client(client(env, shared.clone()));
        let title = extend_local::<WebChromeClient, Rc<Shared>>(env, |class| {
            class.on_received_title(|shared, _, _, title| {
                shared.event.send(WebEvent::Title(text(title)));
            });
        });
        view.set_web_chrome_client(title.new(env, shared.clone()));
        let _ = listen(env, view, shared);
        let mounted = Rc::new(view.global());
        PAGES.with_borrow_mut(|all| all.insert(page, mounted.clone()));
        (view, move || {
            // A new Activity can already show the page under the same number.
            if PAGES.with_borrow(|all| all.get(&page).is_some_and(|now| Rc::ptr_eq(now, &mounted)))
            {
                PAGES.with_borrow_mut(|all| all.remove(&page));
            }
            attach(|env| {
                let view = mounted.get(env);
                view.stop_loading();
                view.set_web_chrome_client(Null);
                // Android wants a view out of the window before it ends.
                if let Some(parent) = view
                    .get_parent()
                    .and_then(|parent| parent.cast::<rnkit_android_sdk::android::view::ViewGroup>())
                {
                    parent.remove_view(view);
                }
                view.destroy();
            });
        })
    })
    .bind_native(
        move || source.get(),
        |view: &WebView, source| match source {
            WebSource::Url(url) => view.load_url(url),
            WebSource::Html { html, base } => match base {
                Some(base) => view.load_data_with_base_url(base, html, "text/html", "utf-8", Null),
                None => view.load_data_with_base_url(Null, html, "text/html", "utf-8", Null),
            },
        },
    )
}

fn shown(page: u64) -> Result<Rc<Global<WebView>>, WebError> {
    PAGES
        .with_borrow(|all| all.get(&page).cloned())
        .ok_or(WebError::NotShown)
}
pub(crate) fn command(page: u64, command: Command) -> Result<(), WebError> {
    let mounted = shown(page)?;
    attach(|env| {
        let view = mounted.get(env);
        match command {
            Command::Back => view.go_back(),
            Command::Forward => view.go_forward(),
            Command::Reload => view.reload(),
            Command::Stop => view.stop_loading(),
        }
    });
    Ok(())
}
pub(crate) fn evaluate(
    page: u64,
    code: String,
) -> Result<Receiver<Result<String, WebError>>, WebError> {
    let mounted = shown(page)?;
    let (send, answer) = channel();
    let send = Cell::new(Some(send));
    attach(|env| {
        let done = ValueCallback::from_fn_local(env, move |_, value| {
            if let Some(send) = send.take() {
                let value = value.map_or_else(|| "null".into(), ToString::to_string);
                let _ = send.send(Ok(value));
            }
        });
        mounted.get(env).evaluate_javascript(&code, done);
    });
    Ok(answer)
}
