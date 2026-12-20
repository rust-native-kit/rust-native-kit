use super::Client;
use rnkit_animation::AnimationClock;
use rnkit_live_protocol::{
    Patch,
    restore::{Capture, Snapshot},
};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[cfg(all(debug_assertions, not(doctest)))]
const INSPECT: &str = "__rnkitInspect";
pub(super) struct Channel {
    #[cfg(all(debug_assertions, not(doctest)))]
    inspect: Closure<dyn Fn(String) -> String>,
    apply: Closure<dyn Fn(String) -> bool>,
    save: Closure<dyn Fn(String) -> bool>,
}
const APPLY: &str = "__rnkitApply";
const SAVE: &str = "__rnkitPrepareRestart";
const KEY: &str = "rnkit-dev:restart";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}
pub(super) fn take(stamp: &str) -> Option<Snapshot> {
    let store = storage()?;
    let body = store.get_item(KEY).ok()??;
    store.remove_item(KEY).ok()?;
    Snapshot::decode(body.as_bytes(), stamp)
}

impl Channel {
    pub(super) fn start(owner: &Rc<Client>, _: AnimationClock) -> Option<Self> {
        // A panic in Wasm only reports an unreachable instruction. Print its
        // message first, for the browser console and for rnkit dev.
        #[cfg(all(debug_assertions, not(doctest)))]
        {
            static HOOK: std::sync::Once = std::sync::Once::new();
            HOOK.call_once(|| {
                std::panic::set_hook(Box::new(|info| {
                    web_sys::console::error_1(&info.to_string().into());
                }));
            });
        }
        let root = Rc::downgrade(owner);
        let apply = Closure::wrap(Box::new(move |json: String| {
            let Some(client) = root.upgrade() else {
                return false;
            };
            if let Some(edit) = rnkit_live_protocol::module::ModuleEdit::decode(json.as_bytes()) {
                return client.module(edit).accepted;
            }
            Patch::decode(json.as_bytes()).is_some_and(|patch| client.accept(patch))
        }) as Box<dyn Fn(String) -> bool>);
        let root = Rc::downgrade(owner);
        let save = Closure::wrap(Box::new(move |next: String| {
            let Some(client) = root.upgrade() else {
                return false;
            };
            let Some(request) = client
                .build
                .borrow()
                .as_ref()
                .and_then(|current| Capture::new(current, &next))
            else {
                return false;
            };
            let Some(json) = client.capture(&request) else {
                return false;
            };
            storage().is_some_and(|s| s.set_item(KEY, &json).is_ok())
        }) as Box<dyn Fn(String) -> bool>);
        #[cfg(all(debug_assertions, not(doctest)))]
        let inspect = {
            let root = Rc::downgrade(owner);
            Closure::wrap(Box::new(move |json: String| {
                let result = || {
                    let client = root.upgrade()?;
                    let build = client.build.borrow();
                    let request = rnkit_inspect_protocol::Probe::decode(json.as_bytes())?;
                    Some(rnkit_inspect::handle(request, build.as_deref()?).encode())
                };
                result().unwrap_or_default()
            }) as Box<dyn Fn(String) -> String>)
        };
        let channel = Self {
            #[cfg(all(debug_assertions, not(doctest)))]
            inspect,
            apply,
            save,
        };
        #[cfg(all(debug_assertions, not(doctest)))]
        if !js_sys::Reflect::set(
            &js_sys::global(),
            &JsValue::from_str(INSPECT),
            channel.inspect.as_ref(),
        )
        .ok()?
        {
            return None;
        }
        for (name, callback) in [(APPLY, &channel.apply), (SAVE, &channel.save)] {
            if !js_sys::Reflect::set(
                &js_sys::global(),
                &JsValue::from_str(name),
                callback.as_ref(),
            )
            .ok()?
            {
                return None;
            }
        }
        Some(channel)
    }
}
impl Drop for Channel {
    fn drop(&mut self) {
        let window = js_sys::global();
        for (name, callback) in [
            (APPLY, self.apply.as_ref()),
            (SAVE, self.save.as_ref()),
            #[cfg(all(debug_assertions, not(doctest)))]
            (INSPECT, self.inspect.as_ref()),
        ] {
            let key = JsValue::from_str(name);
            if js_sys::Reflect::get(&window, &key).is_ok_and(|v| js_sys::Object::is(&v, callback)) {
                let _ = js_sys::Reflect::delete_property(&window, &key);
            }
        }
    }
}
