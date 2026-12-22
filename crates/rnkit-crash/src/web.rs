//! A page keeps its reports in the storage of the browser.
use crate::{CrashKind, CrashReport, KEPT, message};
use std::cell::{Cell, RefCell};
use wasm_bindgen::{JsCast, closure::Closure};

const KEY: &str = "rnkit.crashes";
thread_local! {
    static VERSION: RefCell<String> = const { RefCell::new(String::new()) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

/// Keep reports from now on. A second call does nothing.
pub fn start(version: &str) {
    if STARTED.replace(true) {
        return;
    }
    VERSION.set(version.to_owned());
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let trace = js_sys::Reflect::get(&js_sys::Error::new(""), &"stack".into())
            .ok()
            .and_then(|stack| stack.as_string());
        add(CrashKind::Panic, message(info), trace.unwrap_or_default());
        before(info);
    }));
    let failed = Closure::<dyn Fn(web_sys::ErrorEvent)>::new(|event: web_sys::ErrorEvent| {
        // A panic ends in a trap, which the browser reports a second time.
        if event.message().contains("unreachable") {
            return;
        }
        let at = format!("{}:{}", event.filename(), event.lineno());
        add(CrashKind::Script, event.message(), at);
    });
    if let Some(window) = web_sys::window() {
        let _ = window
            .add_event_listener_with_callback("error", failed.into_js_value().unchecked_ref());
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
fn save(reports: &[CrashReport]) {
    if let (Some(storage), Ok(body)) = (storage(), serde_json::to_string(reports)) {
        let _ = storage.set_item(KEY, &body);
    }
}
fn add(kind: CrashKind, message: String, trace: String) {
    let time = js_sys::Date::now() as u64;
    let mut all = pending();
    all.push(CrashReport {
        id: format!("{time:016}-{}", all.len()),
        kind,
        message,
        trace,
        version: VERSION.with_borrow(Clone::clone),
        system: "wasm".into(),
        time,
    });
    let old = all.len().saturating_sub(KEPT);
    save(&all[old..]);
}

/// The reports that nobody has forgotten yet, oldest first.
pub fn pending() -> Vec<CrashReport> {
    storage()
        .and_then(|storage| storage.get_item(KEY).ok()?)
        .and_then(|body| serde_json::from_str(&body).ok())
        .unwrap_or_default()
}
/// Remove a report after it was sent.
pub fn forget(id: &str) {
    let mut all = pending();
    all.retain(|report| report.id != id);
    save(&all);
}
