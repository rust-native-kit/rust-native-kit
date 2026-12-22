//! An `iframe`. The browser keeps a page of another origin closed to the app:
//! only its messages arrive. A page that the app wrote itself carries
//! `shim.js` and can do everything.
use crate::{
    Command, Links, WebError, WebEvent, WebSource,
    links::{insert_head, with_base},
};
use js_sys::{Function, JSON, Object, Reflect};
use rust_native::{
    Native, NativeEvent, NativeProp,
    web::{NativeExt, listen, native},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use tokio::sync::oneshot::{Receiver, Sender, channel};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    AbortController, AddEventListenerOptions, Event, HtmlIFrameElement, MessageEvent, Window,
};

type Answer = Sender<Result<String, WebError>>;
struct Page {
    frame: HtmlIFrameElement,
    links: Links,
    event: NativeEvent<WebEvent>,
    /// The page is one that the app wrote.
    own: Cell<bool>,
    loaded: Cell<bool>,
    address: RefCell<String>,
    next: Cell<u32>,
    running: RefCell<HashMap<u32, Answer>>,
}
thread_local! {
    static PAGES: RefCell<HashMap<u64, Rc<Page>>> = RefCell::default();
}

fn get(object: &JsValue, name: &str) -> Option<JsValue> {
    Reflect::get(object, &name.into())
        .ok()
        .filter(|value| !value.is_undefined() && !value.is_null())
}
fn word(object: &JsValue, name: &str) -> String {
    get(object, name)
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

impl Page {
    fn window(&self) -> Option<Window> {
        self.frame.content_window()
    }
    /// The window of a page from the origin of the app. The browser throws
    /// for any other.
    fn open_window(&self) -> Option<Window> {
        let window = self.window()?;
        let place = Reflect::get(&window, &"location".into()).ok()?;
        Reflect::get(&place, &"href".into()).ok()?;
        Some(window)
    }
    fn load(&self, source: &WebSource) {
        self.running.borrow_mut().clear();
        let url = match source {
            WebSource::Url(url) => {
                self.own.set(false);
                let _ = self.frame.remove_attribute("sandbox");
                let _ = self.frame.remove_attribute("srcdoc");
                self.frame.set_src(url);
                url.clone()
            }
            WebSource::Html { html, base } => {
                self.own.set(true);
                // Without its own origin the page cannot reach into the app.
                let _ = self
                    .frame
                    .set_attribute("sandbox", "allow-scripts allow-forms allow-modals");
                let html = with_base(html, base.as_deref());
                let shim = concat!("<script>", include_str!("shim.js"), "</script>");
                self.frame.set_srcdoc(&insert_head(&html, shim));
                "about:srcdoc".into()
            }
        };
        self.address.replace(url.clone());
        self.event.send(WebEvent::Started { url });
    }
    fn finished(&self) {
        self.loaded.set(true);
        let window = self.open_window().filter(|_| !self.own.get());
        let url = match &window {
            Some(window) => window.location().href().unwrap_or_default(),
            None => self.address.borrow().clone(),
        };
        self.event.send(WebEvent::Finished {
            url,
            back: false,
            forward: false,
        });
        if let Some(document) = window.and_then(|window| window.document()) {
            self.event.send(WebEvent::Title(document.title()));
        }
    }
    fn message(&self, event: &MessageEvent) {
        let data = event.data();
        if let Some(text) = data.as_string() {
            let origin = event.origin();
            self.event.send(WebEvent::Message { text, origin });
            return;
        }
        if !self.own.get() || !data.is_object() {
            return;
        }
        match &*word(&data, "rnkit") {
            "ran" => {
                let id = get(&data, "id").and_then(|id| id.as_f64()).unwrap_or(0.) as u32;
                let waiting = self.running.borrow_mut().remove(&id);
                if let Some(answer) = waiting {
                    let value = word(&data, "value");
                    let ok = get(&data, "ok").is_some_and(|ok| ok.is_truthy());
                    let _ = answer.send(if ok {
                        Ok(value)
                    } else {
                        Err(WebError::Script(value))
                    });
                }
            }
            "title" => {
                let title = word(&data, "text");
                if !title.is_empty() {
                    self.event.send(WebEvent::Title(title));
                }
            }
            "link" => {
                let url = word(&data, "url");
                if self.links.stays(&url) {
                    self.load(&WebSource::Url(url));
                } else {
                    self.event.send(WebEvent::Outside(url));
                }
            }
            _ => {}
        }
    }
}

/// Messages arrive at the window of the app. The listener leaves with the
/// first one after its frame is gone.
fn hear(page: &Rc<Page>) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let ends = AbortController::new()?;
    let options = AddEventListenerOptions::new();
    options.set_signal(&ends.signal());
    let page = page.clone();
    let hear = Closure::<dyn Fn(MessageEvent)>::new(move |event: MessageEvent| {
        if page.loaded.get() && !page.frame.is_connected() {
            return ends.abort();
        }
        let from = event.source().map(JsValue::from);
        let own = page.window().map(JsValue::from);
        if from.is_some() && from == own {
            page.message(&event);
        }
    })
    .into_js_value();
    window.add_event_listener_with_callback_and_add_event_listener_options(
        "message",
        hear.unchecked_ref(),
        &options,
    )
}

pub(crate) fn view(
    source: NativeProp<WebSource>,
    page: u64,
    links: Links,
    event: NativeEvent<WebEvent>,
) -> Native {
    native(move |document| {
        let frame: HtmlIFrameElement = document
            .create_element("iframe")
            .expect("create an iframe")
            .unchecked_into();
        let _ = frame.set_attribute("style", "border:0;width:100%;height:100%;display:block");
        let _ = frame.set_attribute("allow", "fullscreen; clipboard-write");
        let shown = Rc::new(Page {
            frame: frame.clone(),
            links: links.clone(),
            event: event.clone(),
            own: Cell::new(false),
            loaded: Cell::new(false),
            address: RefCell::default(),
            next: Cell::new(0),
            running: RefCell::default(),
        });
        let loaded = Rc::downgrade(&shown);
        listen(&frame, "load", move |_: Event| {
            if let Some(page) = loaded.upgrade() {
                page.finished();
            }
        });
        let _ = hear(&shown);
        PAGES.with_borrow_mut(|all| {
            all.retain(|_, page| !page.loaded.get() || page.frame.is_connected());
            all.insert(page, shown);
        });
        frame
    })
    .bind_native(
        move || source.get(),
        move |_: &HtmlIFrameElement, source| {
            let shown = PAGES.with_borrow(|all| all.get(&page).cloned());
            if let Some(shown) = shown {
                shown.load(source);
            }
        },
    )
}

fn shown(page: u64) -> Result<Rc<Page>, WebError> {
    PAGES
        .with_borrow(|all| all.get(&page).cloned())
        .filter(|page| page.frame.is_connected())
        .ok_or(WebError::NotShown)
}
pub(crate) fn command(page: u64, command: Command) -> Result<(), WebError> {
    let page = shown(page)?;
    if let Command::Reload = command {
        // Another origin starts again at the address that the app gave.
        match page.open_window().filter(|_| !page.own.get()) {
            Some(window) => drop(window.location().reload()),
            None if page.own.get() => page.frame.set_srcdoc(&page.frame.srcdoc()),
            None => page.frame.set_src(&page.address.borrow()),
        }
        return Ok(());
    }
    let window = page.open_window().ok_or(WebError::Unsupported)?;
    let done = match command {
        Command::Back => window.history().and_then(|history| history.back()),
        Command::Forward => window.history().and_then(|history| history.forward()),
        _ => window.stop(),
    };
    done.map_err(|_| WebError::Unsupported)
}
pub(crate) fn evaluate(
    page: u64,
    code: String,
) -> Result<Receiver<Result<String, WebError>>, WebError> {
    let page = shown(page)?;
    let (send, answer) = channel();
    if page.own.get() {
        let window = page.window().ok_or(WebError::NotShown)?;
        let id = page.next.get().wrapping_add(1);
        page.next.set(id);
        let order = Object::new();
        for (name, value) in [
            ("rnkit", JsValue::from("run")),
            ("id", id.into()),
            ("code", code.into()),
        ] {
            let _ = Reflect::set(&order, &name.into(), &value);
        }
        // The page has no origin that could be named here.
        window
            .post_message(&order, "*")
            .map_err(|_| WebError::NotShown)?;
        page.running.borrow_mut().insert(id, send);
        return Ok(answer);
    }
    let window = page.open_window().ok_or(WebError::Unsupported)?;
    let run = Reflect::get(&window, &"eval".into())
        .ok()
        .and_then(|run| run.dyn_into::<Function>().ok())
        .ok_or(WebError::Unsupported)?;
    let result = match run.call1(&window, &code.into()) {
        Ok(value) => Ok(JSON::stringify(&value)
            .ok()
            .and_then(|text| text.as_string())
            .unwrap_or_else(|| "null".into())),
        Err(error) => Err(WebError::Script(
            error
                .dyn_ref::<js_sys::Error>()
                .map_or_else(|| "exception".into(), |error| error.message().into()),
        )),
    };
    let _ = send.send(result);
    Ok(answer)
}
