//! Each mount owns its own keyboard scope. Browser history is managed separately.
use super::*;
use rnkit_renderer::PageState;
use std::cell::RefCell;
use web_sys::{FocusOptions, KeyboardEvent};

struct Target {
    id: ViewId,
    element: Element,
    enabled: bool,
}
pub(super) struct Pages {
    root: Element,
    key: Closure<dyn Fn(KeyboardEvent)>,
    back: Rc<RefCell<Vec<Target>>>,
    restore: HashMap<ViewId, HtmlElement>,
    handoff: bool,
}

impl Pages {
    pub fn new(mount: &MountPoint, events: EventSink) -> Result<Self, JsValue> {
        let root = mount.root.clone();
        let back = Rc::new(RefCell::new(Vec::<Target>::new()));
        let pending = back.clone();
        let key = Closure::new(move |key: KeyboardEvent| {
            if key.key() != "Escape"
                || key.default_prevented()
                || key.is_composing()
                || key.repeat()
                || key.ctrl_key()
                || key.meta_key()
                || key.alt_key()
            {
                return;
            }
            let Some(from) = key.target().and_then(|n| n.dyn_into::<Element>().ok()) else {
                return;
            };
            let dialog = from.closest("dialog").ok().flatten();
            let target = {
                let pages = pending.borrow();
                let mut target: Option<&Target> = None;
                for p in pages.iter().rev() {
                    if p.element.closest("[hidden]").ok().flatten().is_some()
                        || p.element.closest("dialog").ok().flatten() != dialog
                    {
                        continue;
                    }
                    // Prefer a stack under the focused control. A nested stack
                    // consumes Escape before its visible outer detail page.
                    if target.is_none_or(|old| {
                        old.element.contains(Some(&p.element))
                            || (!old.element.contains(Some(&from))
                                && p.element.contains(Some(&from)))
                    }) {
                        target = Some(p);
                    }
                }
                target.map(|t| (t.id, t.enabled))
            };
            if let Some((id, enabled)) = target {
                key.prevent_default();
                key.stop_propagation();
                if enabled {
                    events.press(id);
                }
            }
        });
        root.add_event_listener_with_callback("keydown", key.as_ref().unchecked_ref())?;
        Ok(Self {
            root,
            key,
            back,
            restore: HashMap::new(),
            handoff: false,
        })
    }

    pub fn set(
        &mut self,
        id: ViewId,
        element: &Element,
        page: &PageState,
        clicking: bool,
    ) -> Result<(), JsValue> {
        self.back.borrow_mut().retain(|p| p.id != id);
        let native = element.unchecked_ref::<HtmlElement>();
        let style = native.style();
        if page.visible {
            element.remove_attribute("hidden")?;
            element.remove_attribute("inert")?;
            style.set_property("display", "grid")?;
            if !page.title.is_empty() {
                element.set_attribute("role", "region")?;
                element.set_attribute("aria-label", &page.title)?;
            }
            if page.system_back {
                self.back.borrow_mut().push(Target {
                    id,
                    element: element.clone(),
                    enabled: page.dismissible,
                });
            }
            if self.handoff {
                self.handoff = false;
                let focus = self
                    .restore
                    .remove(&id)
                    .filter(|n| element.contains(Some(n)));
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                if let Some(to) = focus {
                    to.focus_with_options(&options)?;
                } else {
                    native.set_tab_index(-1);
                    native.focus_with_options(&options)?;
                }
            }
        } else {
            if let Some(active) = element
                .owner_document()
                .and_then(|doc| doc.active_element())
            {
                if element.contains(Some(&active))
                    && let Some(from) = active.dyn_ref::<HtmlElement>()
                {
                    self.handoff = true;
                    self.restore.insert(id, from.clone());
                } else if (self.root.contains(Some(&active))
                    && active.is_instance_of::<HtmlButtonElement>())
                    || (clicking && active.tag_name() == "BODY")
                {
                    // Selecting a tab may disable the focused button. WebKit
                    // leaves focus on the body when clicking a button. Only
                    // hand off in response to an action from this mount.
                    self.handoff = true;
                }
            }
            element.set_attribute("inert", "")?;
            element.set_attribute("hidden", "")?;
            style.set_property("display", "none")?;
        }
        Ok(())
    }
    pub fn remove(&mut self, id: ViewId) {
        self.restore.remove(&id);
        self.back.borrow_mut().retain(|p| p.id != id);
    }
}

impl Drop for Pages {
    fn drop(&mut self) {
        let _ = self
            .root
            .remove_event_listener_with_callback("keydown", self.key.as_ref().unchecked_ref());
    }
}
