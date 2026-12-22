//! `web/push.js` and its service worker, through the object they leave on the page.
use crate::{PushError, hub};
use js_sys::{Array, Function, Reflect};
use std::cell::Cell;
use wasm_bindgen::prelude::*;

/// None in a page that `rnkit build` did not make.
fn call(name: &str, argument: &JsValue) -> Option<()> {
    let page = Reflect::get(&js_sys::global(), &"rnkitPush".into()).ok()?;
    let function: Function = Reflect::get(&page, &name.into()).ok()?.dyn_into().ok()?;
    function.apply(&page, &Array::of1(argument)).ok()?;
    Some(())
}

pub(crate) fn start() {
    thread_local!(static STARTED: Cell<bool> = const { Cell::new(false) });
    if STARTED.get() {
        return;
    }
    let events = Closure::<dyn Fn(String)>::new(|text: String| hub::report(&text)).into_js_value();
    STARTED.set(call("start", &events).is_some());
}
pub(crate) fn quiet(_: bool) {}
pub(crate) fn register() -> Result<(), PushError> {
    start();
    let key = rust_native::app::var("PUSH_WEB_KEY");
    call("register", &key.map_or(JsValue::NULL, JsValue::from)).ok_or(PushError::Unsupported)
}
pub(crate) fn unregister() {
    call("unregister", &JsValue::UNDEFINED);
}
