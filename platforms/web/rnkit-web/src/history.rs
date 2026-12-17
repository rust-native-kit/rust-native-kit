//! Browser history is optional. A tab group owns its screens independently
//! of the entries the user can reach with the browser's Back button.
use rnkit_view::{PageVisit, VisitKind};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, Window};

pub use rnkit_platform::browser::{Address, History};

thread_local! {
    static BOUND: Cell<bool> = const { Cell::new(false) };
}

// history.back() completes asynchronously. The screen can already have
// committed another action when popstate acknowledges this parent.
struct Traversal {
    parent: Rc<str>,
    following: VecDeque<PageVisit>,
}

struct Browser {
    traversing: RefCell<Option<Traversal>>,
    window: Window,
    history: web_sys::History,
    mode: History,
    address: Address,
    restore: Box<dyn Fn(&str) -> bool>,
    current: Box<dyn Fn() -> Option<PageVisit>>,
}

fn decoded(path: &str) -> Option<String> {
    rnkit_navigation::decode_path(path).map(|path| path.into_owned())
}

impl Browser {
    fn path(&self) -> Result<Option<String>, JsValue> {
        let location = self.window.location();
        Ok(match self.address {
            Address::Fragment => location.hash()?.strip_prefix('#').and_then(decoded),
            Address::Path => decoded(&location.pathname()?),
        })
    }

    fn url(&self, path: &str) -> Result<String, JsValue> {
        let location = self.window.location();
        let mut url = match self.address {
            Address::Fragment => {
                let mut url = location.href()?;
                if let Some(pos) = url.find('#') {
                    url.truncate(pos);
                }
                url.push('#');
                url
            }
            Address::Path => location.origin()?,
        };
        for part in path[1..].split('/') {
            url.push('/');
            url.push_str(&String::from(js_sys::encode_uri_component(part)));
        }
        if self.address == Address::Path {
            url.push_str(&location.search()?);
            url.push_str(&location.hash()?);
        }
        Ok(url)
    }

    fn changed(&self, event: Event) -> Result<(), JsValue> {
        // When a fragment changes the same traversal also fires hashchange
        // after popstate. That second notification cannot finish the next Back.
        if event.type_() == "hashchange" && self.traversing.borrow().is_some() {
            return Ok(());
        }
        let pending = self.traversing.take();
        if let Some(pending) = pending
            && self.path()?.as_deref() == Some(&*pending.parent)
        {
            for committed in pending.following {
                self.publish(committed)?;
            }
            return Ok(());
        }
        // The user may have navigated somewhere else through the browser.
        self.receive()
    }

    fn receive(&self) -> Result<(), JsValue> {
        let current = (self.current)();
        if let Some(path) = self.path()?
            && (current.as_ref().is_some_and(|v| *v.path == path) || (self.restore)(&path))
        {
            return Ok(());
        }
        // An invalid, unknown or denied link cannot replace a visible screen.
        if let Some(visit) = current {
            self.replace(&visit.path)?;
        }
        Ok(())
    }

    fn replace(&self, path: &str) -> Result<(), JsValue> {
        let state = self.history.state()?;
        let state = if Self::parent(&state).is_some() {
            JsValue::NULL
        } else {
            state
        };
        self.history
            .replace_state_with_url(&state, "", Some(&self.url(path)?))
    }

    fn parent(state: &JsValue) -> Option<String> {
        if !state.is_object() {
            return None;
        }
        js_sys::Reflect::get(state, &"__rnkit_parent_v1".into())
            .ok()?
            .as_string()
    }

    fn publish(&self, visit: PageVisit) -> Result<(), JsValue> {
        if let Some(pending) = self.traversing.borrow_mut().as_mut() {
            pending.following.push_back(visit);
            return Ok(());
        }
        let path = &*visit.path;
        let current = self.path()?;
        if current.as_deref() == Some(path) {
            return Ok(());
        }
        if self.mode == History::Details {
            match visit.kind {
                VisitKind::Push if current.is_some() => {
                    let state = js_sys::Object::new();
                    js_sys::Reflect::set(
                        &state,
                        &"__rnkit_parent_v1".into(),
                        &current.unwrap().into(),
                    )?;
                    return self
                        .history
                        .push_state_with_url(&state, "", Some(&self.url(path)?));
                }
                VisitKind::Back
                    if Self::parent(&self.history.state()?).as_deref() == Some(path)
                        && self.history.length()? > 1 =>
                {
                    // Only follow an entry we created for this exact parent.
                    // A direct link has no recorded parent to traverse.
                    self.history.back()?;
                    self.traversing.replace(Some(Traversal {
                        parent: visit.path,
                        following: VecDeque::new(),
                    }));
                    return Ok(());
                }
                _ => {}
            }
        }
        self.replace(path)
    }
}

fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_2(
            &"RNKit could not synchronize browser history".into(),
            &error,
        );
    }
}

#[doc(hidden)]
pub struct HistoryBinding {
    browser: Rc<Browser>,
    listener: Closure<dyn Fn(Event)>,
    started: Cell<bool>,
}

impl HistoryBinding {
    pub fn new(
        mode: History,
        address: Address,
        current: impl Fn() -> Option<PageVisit> + 'static,
        restore: impl Fn(&str) -> bool + 'static,
    ) -> Result<Self, JsValue> {
        if super::popup::auxiliary() {
            return Err("the mounting document owns browser history".into());
        }
        let window = web_sys::window().ok_or("expected a browser window")?;
        let history = window.history()?;
        if BOUND.with(|bound| bound.replace(true)) {
            return Err("this document already has a browser history binding".into());
        }
        let browser = Rc::new(Browser {
            traversing: RefCell::default(),
            window,
            history,
            mode,
            address,
            restore: Box::new(restore),
            current: Box::new(current),
        });
        let handle = browser.clone();
        let listener =
            Closure::<dyn Fn(Event)>::own_aborting(move |event| report(handle.changed(event)));
        let binding = Self {
            browser,
            listener,
            started: Cell::new(false),
        };
        for name in binding.events() {
            binding.browser.window.add_event_listener_with_callback(
                name,
                binding.listener.as_ref().unchecked_ref(),
            )?;
        }
        Ok(binding)
    }

    fn events(&self) -> &'static [&'static str] {
        match self.browser.address {
            Address::Path => &["popstate"],
            Address::Fragment => &["popstate", "hashchange"],
        }
    }

    /// Called from the owning screen's post-commit effect.
    pub fn sync(&self) {
        let result = if !self.started.replace(true) {
            self.browser.receive()
        } else if let Some(visit) = (self.browser.current)() {
            self.browser.publish(visit)
        } else {
            Ok(())
        };
        report(result);
    }
}

impl Drop for HistoryBinding {
    fn drop(&mut self) {
        for name in self.events() {
            let _ = self
                .browser
                .window
                .remove_event_listener_with_callback(name, self.listener.as_ref().unchecked_ref());
        }
        BOUND.with(|bound| bound.set(false));
    }
}

/// The DOM owns the listeners. A new VM generation gets new view IDs and
/// must resolve the current address before publishing its initial route.
pub(super) struct GuestHistory {
    pub deck: rnkit_core::ViewId,
    visit: Rc<RefCell<Option<PageVisit>>>,
    binding: HistoryBinding,
}

impl GuestHistory {
    pub fn apply(
        slot: &mut Option<Self>,
        deck: rnkit_core::ViewId,
        update: &rnkit_platform::browser::Update,
        events: &rnkit_platform::EventSink,
    ) -> Result<(), JsValue> {
        if slot.is_none() && update.visit.is_some() {
            let visit = Rc::new(RefCell::new(update.visit.clone()));
            let current = visit.clone();
            let sink = events.clone();
            let binding = HistoryBinding::new(
                update.mode,
                update.address,
                move || current.borrow().clone(),
                move |path| {
                    sink.browser_path(deck, path);
                    true
                },
            )?;
            *slot = Some(Self {
                deck,
                visit,
                binding,
            });
        }
        if let Some(owner) = slot {
            if owner.deck != deck {
                return Err("only one tab group can own browser history".into());
            }
            owner.visit.replace(update.visit.clone());
            owner.binding.sync();
        }
        Ok(())
    }
}
