//! A browser owns the mounted tree through the returned WebApp handle.
use crate::{Host, View};
pub use rnkit_web::{Address, History, NativeExt, listen, native, sdk};
use rnkit_web::{Dom, MountPoint};
use wasm_bindgen::prelude::*;

/// Keep this object alive while displaying the UI. JavaScript's generated
/// `free()` method releases the controls, event listeners and state together.
#[wasm_bindgen]
pub struct WebApp {
    host: Host<Dom>,
    _windows: rnkit_web::BrowserWindows,
}

impl Drop for WebApp {
    fn drop(&mut self) {
        self.host.close();
    }
}

pub fn mount<V: View>(id: &str, home: impl FnOnce() -> V) -> Result<WebApp, JsValue> {
    let root = MountPoint::by_id(id)?;
    let host = Host::new(|events| root.connect(events));
    let windows = rnkit_web::BrowserWindows::install(&host);
    host.mount(home());
    Ok(WebApp {
        host,
        _windows: windows,
    })
}

/// Connect the current browser document to one tab group. Call once in the
/// owner screen or component after declaring all links. No listeners or
/// history entries are installed by default. Disposal removes the listeners.
///
/// Unknown addresses fall back to the active linked page. A path assigned to
/// a detail must also be understood by the tab group's `on_link` resolver.
pub fn bind_history<K: Eq + Clone + 'static>(
    tabs: crate::TabsHandle<K>,
    history: History,
    address: Address,
) -> Result<(), JsValue> {
    let binding = rnkit_web::HistoryBinding::new(
        history,
        address,
        move || tabs.visit(),
        move |path| tabs.restore_path(path),
    )?;
    crate::effect(move || binding.sync());
    Ok(())
}
