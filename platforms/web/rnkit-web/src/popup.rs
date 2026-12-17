//! Secondary browser windows share the mounting application's Wasm module.
//! Each owns a separate runtime and DOM. Closing the application ends them.
use super::{Dom, MountPoint};
use rnkit_core::WindowId;
use rnkit_runtime::{Host, WindowError, WindowHandle, WindowLease, WindowRequest};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, Window};

thread_local! {
    static AUXILIARY: RefCell<HashSet<WindowId>> = RefCell::default();
}

pub(super) fn auxiliary() -> bool {
    AUXILIARY.with_borrow(|ids| {
        !ids.is_empty() && ids.contains(&rnkit_navigation::navigation().window_id())
    })
}

struct Popup {
    window: Window,
    host: Host<Dom>,
    _lease: WindowLease,
    hidden: Closure<dyn Fn(Event)>,
}

impl Popup {
    fn release(&self, id: WindowId) {
        AUXILIARY.with_borrow_mut(|ids| ids.remove(&id));
        let _ = self
            .window
            .remove_event_listener_with_callback("pagehide", self.hidden.as_ref().unchecked_ref());
        self.host.close();
    }
}

type Children = Rc<RefCell<HashMap<WindowId, Rc<Popup>>>>;

/// Ownership of auxiliary windows follows the root WebApp, not one particular
/// child. All event callbacks use weak references to this group.
#[doc(hidden)]
#[derive(Default)]
pub struct BrowserWindows(Children);

impl BrowserWindows {
    pub fn install(host: &Host<Dom>) -> Self {
        let group = Self::default();
        if let Some(window) = web_sys::window() {
            Self::bind(&group.0, host, window);
        }
        group
    }

    fn bind(children: &Children, host: &Host<Dom>, parent: Window) {
        let weak = Rc::downgrade(children);
        host.with_runtime(|ui| {
            ui.set_window_opener(move |request| {
                let group = weak.upgrade().ok_or(WindowError::Inactive)?;
                // Browser window chrome and resizing policy belong to the user.
                if request.options().has_resize_limits() {
                    return Err(WindowError::Unsupported);
                }
                let features = request.size.map_or_else(
                    || "popup".to_owned(),
                    |(w, h)| format!("popup,width={w},height={h}"),
                );
                // Call directly from the input event so transient activation
                // is available. Respect popup blocking without mounting a view.
                let child = parent
                    .open_with_url_and_target_and_features("", "_blank", &features)
                    .ok()
                    .flatten()
                    .ok_or(WindowError::Denied)?;
                let result = Self::attach(&group, &child, request);
                if result.is_err() {
                    let _ = child.close();
                }
                result.map_err(|_| WindowError::Denied)
            });
        });
    }

    fn attach(
        children: &Children,
        window: &Window,
        request: WindowRequest,
    ) -> Result<WindowHandle, JsValue> {
        window.set_opener(&JsValue::NULL)?;
        let child = window.document().ok_or(JsValue::NULL)?;
        // Use the Wasm module's realm for creation and JS type checks. The
        // native DOM adopts those elements when attached to the child body.
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or(JsValue::NULL)?;
        child.set_title(request.title.as_deref().unwrap_or(&document.title()));
        if let Some(lang) = document
            .document_element()
            .and_then(|el| el.get_attribute("lang"))
            && let Some(html) = child.document_element()
        {
            html.set_attribute("lang", &lang)?;
        }
        let body = child.body().ok_or(JsValue::NULL)?;
        body.style().set_property("margin", "0")?;
        body.style()
            .set_property("font-family", "system-ui, sans-serif")?;
        let root = document.create_element("main")?;
        root.set_attribute("style", "min-height:100dvh;display:grid;place-items:center")?;
        body.append_child(&root)?;
        let mount = MountPoint { document, root };
        let host = Host::new(|events| mount.connect(events));
        Self::bind(children, &host, window.clone());
        let id = host.with_runtime(|ui| ui.window());
        let weak = Rc::downgrade(children);
        let hidden = Closure::<dyn Fn(Event)>::own_aborting(move |_| {
            if let Some(group) = weak.upgrade() {
                let closed = group.borrow_mut().remove(&id);
                if let Some(popup) = closed {
                    popup.release(id);
                }
            }
        });
        window.add_event_listener_with_callback("pagehide", hidden.as_ref().unchecked_ref())?;
        let focus = window.clone();
        let close = window.clone();
        let lease = WindowLease::new(
            move || focus.closed() == Ok(false) && focus.focus().is_ok(),
            move || close.closed() == Ok(false) && close.close().is_ok(),
        );
        let handle = lease.handle();
        let popup = Rc::new(Popup {
            window: window.clone(),
            host,
            _lease: lease,
            hidden,
        });
        children.borrow_mut().insert(id, popup.clone());
        AUXILIARY.with_borrow_mut(|ids| ids.insert(id));
        popup.host.mount(request.content);
        Ok(handle)
    }
}

impl Drop for BrowserWindows {
    fn drop(&mut self) {
        let entries = self.0.take();
        for (id, popup) in entries {
            popup.release(id);
            let _ = popup.window.close();
        }
    }
}
