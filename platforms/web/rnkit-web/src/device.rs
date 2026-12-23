//! System features through standard browser APIs. A missing one answers
//! `Unsupported`, as on a page without HTTPS.
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use rnkit_platform::device::{Connection, Date, Permission, Reply, Request, Response};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Document, Element, Event, HtmlElement, HtmlInputElement, Window};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(run: &Function, ms: i32) -> i32;
}

type Once = Rc<RefCell<Option<Reply>>>;
fn answer(reply: &Once, response: Response) {
    // Several events can end one dialog. Only the first counts.
    let reply = reply.borrow_mut().take();
    if let Some(reply) = reply {
        reply(response);
    }
}
fn page() -> Option<(Window, Document)> {
    let window = web_sys::window()?;
    let document = window.document()?;
    Some((window, document))
}
fn get(object: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(object, &name.into())
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}
/// `object.name(...args)`, when the browser has it.
fn call(object: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let function = get(object, name)?.dyn_into::<Function>().ok()?;
    function
        .apply(object, &args.iter().cloned().collect::<Array>())
        .ok()
}
fn options(entries: &[(&str, JsValue)]) -> JsValue {
    let object = Object::new();
    for (name, value) in entries {
        let _ = Reflect::set(&object, &(*name).into(), value);
    }
    object.into()
}
fn then(
    promise: Option<JsValue>,
    reply: Reply,
    ok: impl FnOnce(JsValue) -> Response + 'static,
    failed: Response,
) {
    let Some(promise) = promise.and_then(|p| p.dyn_into::<Promise>().ok()) else {
        return reply(Response::Unsupported);
    };
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    let other = reply.clone();
    let resolved = Closure::once_into_js(move |value: JsValue| answer(&reply, ok(value)));
    let rejected = Closure::once_into_js(move |_: JsValue| answer(&other, failed));
    let _ = call(&promise, "then", &[resolved, rejected]);
}
fn listen(target: &Element, name: &str, run: impl FnOnce(Event) + 'static) {
    let handler = Closure::once_into_js(run);
    let _ = target.add_event_listener_with_callback(name, handler.unchecked_ref());
}
fn later(ms: i32, run: impl FnOnce() + 'static) {
    set_timeout(Closure::once_into_js(run).unchecked_ref(), ms);
}
/// The clock of the kit in a browser.
pub(crate) fn after(ms: u32, done: Box<dyn FnOnce()>) {
    later(i32::try_from(ms).unwrap_or(i32::MAX), done);
}

/// Open the calendar or the clock of a field, where the browser allows it.
pub(super) fn show_picker(field: &JsValue) {
    call(field, "showPicker", &[]);
}

pub(super) fn perform(request: Request, reply: Reply) {
    let Some((window, document)) = page() else {
        return reply(Response::Unsupported);
    };
    let navigator: JsValue = window.navigator().into();
    let storage = || window.local_storage().ok().flatten();
    match request {
        Request::Copy(text) => {
            let write =
                get(&navigator, "clipboard").and_then(|c| call(&c, "writeText", &[text.into()]));
            then(write, reply, |_| Response::Done, Response::Denied);
        }
        Request::Paste => {
            let read = get(&navigator, "clipboard").and_then(|c| call(&c, "readText", &[]));
            then(
                read,
                reply,
                |v| v.as_string().map_or(Response::Nothing, Response::Text),
                Response::Denied,
            );
        }
        Request::Open(url) => {
            // Only addresses, never script in this page.
            let scheme = url.split(':').next().unwrap_or_default().to_lowercase();
            if matches!(scheme.as_str(), "javascript" | "data" | "vbscript") {
                return reply(Response::Nothing);
            }
            let _ = window.open_with_url_and_target_and_features(&url, "_blank", "noopener");
            reply(Response::Done);
        }
        Request::Share(text) => {
            let key = if text.starts_with("http") {
                "url"
            } else {
                "text"
            };
            let share = call(&navigator, "share", &[options(&[(key, text.into())])]);
            then(share, reply, |_| Response::Done, Response::Nothing);
        }
        Request::Save { secure: true, .. }
        | Request::Load { secure: true, .. }
        | Request::Remove { secure: true, .. } => reply(Response::Unsupported),
        Request::Save { key, value, .. } => {
            let saved =
                storage().is_some_and(|s| s.set_item(&format!("rnkit.{key}"), &value).is_ok());
            reply(if saved {
                Response::Done
            } else {
                Response::Denied
            });
        }
        Request::Load { key, .. } => reply(
            storage()
                .and_then(|s| s.get_item(&format!("rnkit.{key}")).ok().flatten())
                .map_or(Response::Nothing, Response::Text),
        ),
        Request::Remove { key, .. } => {
            if let Some(storage) = storage() {
                let _ = storage.remove_item(&format!("rnkit.{key}"));
            }
            reply(Response::Done);
        }
        Request::Choose {
            title,
            items,
            selected,
        } => choose(&document, &title, &items, selected, reply),
        Request::PickDate(date) => ask(&document, "date", &date.to_string(), reply, |text| {
            let mut parts = text.split('-');
            let year = parts.next()?.parse().ok()?;
            let month = parts.next()?.parse().ok()?;
            let day = parts.next()?.parse().ok()?;
            Some(Response::Date(Date::new(year, month, day)))
        }),
        Request::PickTime(n) => ask(
            &document,
            "time",
            &format!("{:02}:{:02}", n / 60, n % 60),
            reply,
            |text| {
                let (hour, minute) = text.split_once(':')?;
                let minute: u16 = minute.get(..2)?.parse().ok()?;
                Some(Response::Minutes(hour.parse::<u16>().ok()? * 60 + minute))
            },
        ),
        Request::Toast(text) => {
            toast(&document, &text);
            reply(Response::Done);
        }
        Request::Notify { title, body } => {
            let show = move || {
                let Some(class) = web_sys::window()
                    .and_then(|w| get(&w, "Notification"))
                    .and_then(|c| c.dyn_into::<Function>().ok())
                else {
                    return Response::Unsupported;
                };
                let args = Array::of2(&title.into(), &options(&[("body", body.into())]));
                // Phones only allow notifications from a service worker.
                match Reflect::construct(&class, &args) {
                    Ok(_) => Response::Done,
                    Err(_) => Response::Unsupported,
                }
            };
            notifications(
                &window,
                Box::new(move |r| reply(if r == Response::Done { show() } else { r })),
            );
        }
        // A page has no files of its own whose path it could name.
        Request::PickFile { copy: true, .. } => reply(Response::Unsupported),
        Request::PickFile { types, .. } => file(&document, Some(&types), reply),
        Request::TakePhoto => file(&document, None, reply),
        Request::Allow(Permission::Notifications) => notifications(&window, reply),
        Request::Allow(Permission::Location) => locate(
            &navigator,
            Box::new(move |r| {
                reply(match r {
                    Response::Point { .. } => Response::Done,
                    other => other,
                })
            }),
        ),
        // The browser asks when the camera opens.
        Request::Allow(Permission::Camera | Permission::Photos) => reply(Response::Done),
        Request::Allow(Permission::Microphone) => {
            let sound = get(&navigator, "mediaDevices").and_then(|media| {
                call(
                    &media,
                    "getUserMedia",
                    &[options(&[("audio", true.into())])],
                )
            });
            then(
                sound,
                reply,
                |stream| {
                    // Only the question was wanted, not the recording.
                    if let Some(tracks) = call(&stream, "getTracks", &[]) {
                        for track in Array::from(&tracks) {
                            call(&track, "stop", &[]);
                        }
                    }
                    Response::Done
                },
                Response::Denied,
            );
        }
        Request::Allow(_) => reply(Response::Unsupported),
        // A person picks each picture, and no permission stands before that.
        Request::Allowed(Permission::Photos) => reply(Response::Done),
        Request::Allowed(permission) => {
            let name = match permission {
                Permission::Notifications => "notifications",
                Permission::Location => "geolocation",
                Permission::Microphone => "microphone",
                Permission::Camera => "camera",
                _ => return reply(Response::Unsupported),
            };
            let state = get(&navigator, "permissions")
                .and_then(|p| call(&p, "query", &[options(&[("name", name.into())])]));
            then(
                state,
                reply,
                |status| match get(&status, "state").and_then(|s| s.as_string()).as_deref() {
                    Some("granted") => Response::Done,
                    Some("denied") => Response::Denied,
                    _ => Response::Nothing,
                },
                // Some browsers do not know every name.
                Response::Unsupported,
            );
        }
        Request::Awake(on) => awake(&navigator, on, reply),
        Request::Connection(known) => {
            watch_connection(&window);
            rnkit_platform::device::network::wait(known, reply);
        }
        // Without a server a page can only show one while it is open.
        Request::Notice { after_ms: 1.., .. } => reply(Response::Unsupported),
        Request::Notice {
            id,
            title,
            body,
            link,
            ..
        } => notifications(
            &window,
            Box::new(move |r| {
                reply(if r == Response::Done {
                    notice(&id, &title, &body, link)
                } else {
                    r
                })
            }),
        ),
        Request::CancelNotice(id) => {
            if let Some(shown) = NOTICES.with_borrow_mut(|all| all.remove(&id)) {
                call(&shown, "close", &[]);
            }
            reply(Response::Done);
        }
        Request::Locate => locate(&navigator, reply),
        Request::Appearance { dark } => {
            let scheme = if dark { "dark" } else { "light" };
            let root = document
                .document_element()
                .and_then(|root| root.dyn_into::<HtmlElement>().ok());
            if let Some(root) = root {
                let _ = root.style().set_property("color-scheme", scheme);
            }
            reply(Response::Done);
        }
        // The kit keeps the time itself and never asks a platform to wait.
        Request::Authenticate(_)
        | Request::Haptic { .. }
        | Request::StatusBar { .. }
        | Request::Splash { .. }
        | Request::Settings
        | Request::Wait(_)
        | Request::Hush(_) => reply(Response::Unsupported),
    }
}

thread_local! {
    static NOTICES: RefCell<HashMap<String, JsValue>> = RefCell::default();
    static AWAKE: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    static KEEP_AWAKE: Cell<bool> = const { Cell::new(false) };
    static WATCHING: Cell<bool> = const { Cell::new(false) };
}

fn notice(id: &str, title: &str, body: &str, link: Option<String>) -> Response {
    let class = web_sys::window()
        .and_then(|w| get(&w, "Notification"))
        .and_then(|c| c.dyn_into::<Function>().ok());
    let args = Array::of2(
        &title.into(),
        &options(&[("body", body.into()), ("tag", id.into())]),
    );
    // Phones only allow notifications from a service worker.
    let Some(shown) = class.and_then(|class| Reflect::construct(&class, &args).ok()) else {
        return Response::Unsupported;
    };
    let press = Closure::once_into_js(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let _ = window.focus();
        if let Some(link) = link.filter(|link| link.starts_with("http") || link.starts_with('/')) {
            let _ = window.location().set_href(&link);
        }
    });
    let _ = Reflect::set(&shown, &"onclick".into(), &press);
    NOTICES.with_borrow_mut(|all| all.insert(id.to_owned(), shown));
    Response::Done
}

/// The browser lets the lock go with every change to another tab, so it is
/// taken again when the page comes back.
fn awake(navigator: &JsValue, on: bool, reply: Reply) {
    thread_local!(static LISTENING: Cell<bool> = const { Cell::new(false) });
    KEEP_AWAKE.set(on);
    if !on {
        if let Some(lock) = AWAKE.take() {
            call(&lock, "release", &[]);
        }
        return reply(Response::Done);
    }
    if !LISTENING.replace(true)
        && let Some((window, document)) = page()
    {
        let navigator: JsValue = window.navigator().into();
        let again = Closure::<dyn Fn()>::new(move || {
            let visible = page().is_some_and(|(_, document)| !document.hidden());
            if visible && KEEP_AWAKE.get() {
                lock(&navigator, Box::new(|_| {}));
            }
        });
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            again.into_js_value().unchecked_ref(),
        );
    }
    lock(navigator, reply);
}
fn lock(navigator: &JsValue, reply: Reply) {
    let asked =
        get(navigator, "wakeLock").and_then(|lock| call(&lock, "request", &["screen".into()]));
    then(
        asked,
        reply,
        |lock| {
            if KEEP_AWAKE.get() {
                AWAKE.set(Some(lock));
            } else {
                call(&lock, "release", &[]);
            }
            Response::Done
        },
        Response::Denied,
    );
}

fn watch_connection(window: &Window) {
    if WATCHING.replace(true) {
        return;
    }
    let read = || {
        let Some(navigator) = web_sys::window().map(|w| JsValue::from(w.navigator())) else {
            return;
        };
        let online = get(&navigator, "onLine").and_then(|v| v.as_bool());
        // Only some browsers name the kind.
        let kind = get(&navigator, "connection")
            .and_then(|c| get(&c, "type"))
            .and_then(|t| t.as_string());
        rnkit_platform::device::network::changed(match (online, kind.as_deref()) {
            (Some(false), _) => Connection::Offline,
            (_, Some("wifi")) => Connection::Wifi,
            (_, Some("cellular")) => Connection::Cellular,
            (_, Some("ethernet")) => Connection::Wired,
            _ => Connection::Other,
        });
    };
    let changed = Closure::<dyn Fn()>::new(read).into_js_value();
    for name in ["online", "offline"] {
        let _ = window.add_event_listener_with_callback(name, changed.unchecked_ref());
    }
    read();
}

fn notifications(window: &Window, reply: Reply) {
    let request =
        get(window, "Notification").and_then(|class| call(&class, "requestPermission", &[]));
    then(
        request,
        reply,
        |v| match v.as_string().as_deref() {
            Some("granted") => Response::Done,
            _ => Response::Denied,
        },
        Response::Denied,
    );
}

fn locate(navigator: &JsValue, reply: Reply) {
    let Some(service) = get(navigator, "geolocation") else {
        return reply(Response::Unsupported);
    };
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    let other = reply.clone();
    let found = Closure::once_into_js(move |place: JsValue| {
        let number = |name| get(&place, "coords").and_then(|c| get(&c, name)?.as_f64());
        answer(
            &reply,
            match (number("latitude"), number("longitude")) {
                (Some(latitude), Some(longitude)) => Response::Point {
                    latitude,
                    longitude,
                },
                _ => Response::Nothing,
            },
        );
    });
    let failed = Closure::once_into_js(move |error: JsValue| {
        let denied = get(&error, "code").and_then(|c| c.as_f64()) == Some(1.);
        answer(
            &other,
            if denied {
                Response::Denied
            } else {
                Response::Nothing
            },
        );
    });
    let _ = call(&service, "getCurrentPosition", &[found, failed]);
}

const PANEL: &str = "padding:8px;border:0;border-radius:14px;background:Canvas;color:CanvasText;box-shadow:0 14px 54px #0003;font:inherit;min-width:220px;max-width:calc(100vw - 48px);max-height:70vh;overflow:auto";
const ROW: &str = "display:block;width:100%;padding:11px 14px;border:0;border-radius:8px;background:transparent;color:inherit;font:inherit;font-size:1.0625rem;text-align:start;cursor:pointer";

thread_local! {
    static PRESSED: RefCell<Option<Element>> = const { RefCell::new(None) };
}
/// Menus open next to the control that was pressed last.
pub(super) fn pressed(element: &Element) {
    PRESSED.set(Some(element.clone()));
}
/// Put a panel of about `height` below the control, or above it when there is
/// more room. The browser centers a panel that nothing was pressed for.
fn beside(dialog: &Element, height: f64) {
    let Some(control) = PRESSED.take().filter(|element| element.is_connected()) else {
        return;
    };
    let Some(window) = web_sys::window() else {
        return;
    };
    let size = |value: Result<JsValue, JsValue>| value.ok().and_then(|v| v.as_f64());
    let (Some(width), Some(tall)) = (size(window.inner_width()), size(window.inner_height()))
    else {
        return;
    };
    let rect = control.get_bounding_client_rect();
    let (below, above) = (tall - rect.bottom(), rect.top());
    let (edge, room) = if below < height + 16. && above > below {
        (format!("bottom:{}px;top:auto", below + 4.), above)
    } else {
        (format!("top:{}px;bottom:auto", rect.bottom() + 4.), below)
    };
    let least = rect.width().max(220.);
    let left = rect.left().min(width - least - 8.).max(8.);
    let _ = dialog.set_attribute(
        "style",
        &format!(
            "{PANEL};position:fixed;margin:0;right:auto;left:{left}px;{edge};box-sizing:border-box;min-width:{least}px;max-height:{}px",
            (room - 12.).max(80.)
        ),
    );
}

/// A modal element of the browser. It keeps the focus and closes on Escape.
fn panel(document: &Document, reply: &Once) -> Option<Element> {
    let dialog = document.create_element("dialog").ok()?;
    dialog.set_attribute("style", PANEL).ok()?;
    let (closed, other) = (dialog.clone(), reply.clone());
    listen(&dialog, "close", move |_| {
        closed.remove();
        answer(&other, Response::Nothing);
    });
    document.body()?.append_child(&dialog).ok()?;
    Some(dialog)
}
fn open(dialog: &Element) {
    // A press outside the panel lands on the dialog element itself.
    let inner = dialog.clone();
    let close = Closure::<dyn Fn(Event)>::new(move |event: Event| {
        if event.target().as_deref() == Some(inner.unchecked_ref()) {
            let _ = call(&inner, "close", &[]);
        }
    });
    let _ = dialog.add_event_listener_with_callback("click", close.as_ref().unchecked_ref());
    close.forget();
    let _ = call(dialog, "showModal", &[]);
}

fn choose(document: &Document, title: &str, items: &[String], selected: Option<u16>, reply: Reply) {
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    let Some(dialog) = panel(document, &reply) else {
        return answer(&reply, Response::Unsupported);
    };
    let _ = dialog.set_attribute("aria-label", title);
    for (index, item) in items.iter().enumerate() {
        let Ok(row) = document.create_element("button") else {
            continue;
        };
        let chosen = selected.map(usize::from) == Some(index);
        row.set_text_content(Some(item));
        let weight = if chosen { ";font-weight:600" } else { "" };
        let _ = row.set_attribute("style", &format!("{ROW}{weight}"));
        if chosen {
            let _ = row.set_attribute("autofocus", "");
            let _ = row.set_attribute("aria-current", "true");
        }
        let (panel, reply) = (dialog.clone(), reply.clone());
        listen(&row, "click", move |_| {
            answer(&reply, Response::Index(index as u16));
            let _ = call(&panel, "close", &[]);
        });
        let _ = dialog.append_child(&row);
    }
    beside(&dialog, items.len() as f64 * 44. + 16.);
    open(&dialog);
}

/// The browser's own date or time input, with a button that confirms it.
fn ask(
    document: &Document,
    kind: &str,
    start: &str,
    reply: Reply,
    read: fn(&str) -> Option<Response>,
) {
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    let parts = || {
        let dialog = panel(document, &reply)?;
        let input: HtmlInputElement = document.create_element("input").ok()?.dyn_into().ok()?;
        input.set_type(kind);
        input.set_value(start);
        input
            .set_attribute("style", &format!("{ROW};cursor:auto"))
            .ok()?;
        let confirm = document.create_element("button").ok()?;
        confirm.set_text_content(Some("OK"));
        confirm
            .set_attribute("style", &format!("{ROW};text-align:center;font-weight:600"))
            .ok()?;
        dialog.append_child(&input).ok()?;
        dialog.append_child(&confirm).ok()?;
        Some((dialog, input, confirm))
    };
    let Some((dialog, input, confirm)) = parts() else {
        return answer(&reply, Response::Unsupported);
    };
    let (panel, done) = (dialog.clone(), reply.clone());
    listen(&confirm, "click", move |_| {
        answer(&done, read(&input.value()).unwrap_or(Response::Nothing));
        let _ = call(&panel, "close", &[]);
    });
    beside(&dialog, 108.);
    open(&dialog);
}

fn toast(document: &Document, text: &str) {
    let (Ok(label), Some(body)) = (document.create_element("div"), document.body()) else {
        return;
    };
    label.set_text_content(Some(text));
    let _ = label.set_attribute("role", "status");
    let _ = label.set_attribute("style", "position:fixed;z-index:2147483000;inset:auto 20px 64px;margin:auto;width:fit-content;max-width:calc(100vw - 40px);padding:10px 18px;border-radius:20px;background:#212121f0;color:#fff;font:15px/1.35 system-ui;pointer-events:none;transition:opacity .2s");
    let _ = body.append_child(&label);
    later(2000, move || {
        let _ = label
            .unchecked_ref::<HtmlElement>()
            .style()
            .set_property("opacity", "0");
        later(220, move || label.remove());
    });
}

/// One file of these kinds, or a new picture.
fn file(document: &Document, types: Option<&[String]>, reply: Reply) {
    let Some(input) = document
        .create_element("input")
        .ok()
        .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
    else {
        return reply(Response::Unsupported);
    };
    input.set_type("file");
    if let Some(types) = types {
        // An ending has a dot here, a kind such as `image/*` has none.
        let types = types.iter().map(|name| match name.contains('/') {
            true => name.clone(),
            false => format!(".{name}"),
        });
        input.set_accept(&types.collect::<Vec<_>>().join(","));
    } else {
        input.set_accept("image/*");
        let _ = input.set_attribute("capture", "environment");
    }
    let reply: Once = Rc::new(RefCell::new(Some(reply)));
    let other = reply.clone();
    listen(&input, "cancel", move |_| answer(&other, Response::Nothing));
    let field = input.clone();
    listen(&input, "change", move |_| {
        let picked = get(&field, "files").and_then(|files| get(&files, "0"));
        let Some(picked) = picked else {
            return answer(&reply, Response::Nothing);
        };
        let name = get(&picked, "name")
            .and_then(|n| n.as_string())
            .unwrap_or_default();
        let Some(reply) = reply.borrow_mut().take() else {
            return;
        };
        then(
            call(&picked, "arrayBuffer", &[]),
            reply,
            move |data| Response::File {
                name,
                bytes: Uint8Array::new(&data).to_vec(),
            },
            Response::Nothing,
        );
    });
    input.click();
}
