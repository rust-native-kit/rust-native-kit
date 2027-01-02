//! DOM host. Buttons retain browser keyboard, focus and activation behavior.
#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod history;
mod popup;
#[cfg(all(debug_assertions, not(doctest)))]
mod tools;
pub use history::{Address, History, HistoryBinding};
pub use popup::BrowserWindows;
use rnkit_core::ViewId;
use rnkit_layout::{Axis, Position};
use rnkit_platform::{Edit, EventSink, selection_after};
use rnkit_renderer::{Hook, Kind, Layout, Paint, Renderer};
use rnkit_view::{Native, NativeHook, SizeExt};
use std::{cell::Cell, collections::HashMap, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    Document, Element, Event, EventTarget, HtmlButtonElement, HtmlDialogElement, HtmlElement,
    HtmlInputElement, HtmlTextAreaElement, InputEvent,
};

/// What [`native`] puts in a hook.
struct Create(Box<dyn Fn(&Document) -> Element>);
/// What [`NativeExt::with_native`] puts in a hook.
struct Configure(Box<dyn Fn(&Element)>);

/// Any DOM element as a part of the screen, placed like the built-in
/// controls. The browser sizes it from its content and its own styles.
///
/// `create` runs once for every place the element appears in. A listener
/// attached there must be removed by whoever attached it.
pub fn native<T: Into<Element>>(create: impl Fn(&Document) -> T + 'static) -> Native {
    Native::new(Hook::new(Create(Box::new(move |document| {
        create(document).into()
    }))))
}

/// Calls `handler` for every event of one type on `target`. The browser owns
/// the listener: it is released when `target` is collected.
///
/// # Panics
/// A panic inside `handler` aborts the program.
pub fn listen(target: &EventTarget, kind: &str, handler: impl Fn(Event) + 'static) {
    let handler = Closure::<dyn Fn(Event)>::own_aborting(handler).into_js_value();
    target
        .add_event_listener_with_callback(kind, handler.unchecked_ref())
        .expect("attach an event listener");
}

/// Reach the DOM element behind a view of the kit.
pub trait NativeExt: SizeExt {
    /// Lends the element that the kit created for this view, once, after its
    /// declared properties are set and before its children exist. A property
    /// that the declaration also binds is written again when its state changes.
    ///
    /// # Panics
    /// When the screen is mounted, if the element is not a `T`.
    #[must_use]
    fn with_native<T: JsCast>(mut self, configure: impl Fn(&T) + 'static) -> Self {
        let hook = Configure(Box::new(move |element| configure(cast(element))));
        let hook = NativeHook::Once(Hook::new(hook));
        self.attributes().native.push(hook);
        self
    }

    /// Like [`NativeExt::with_native`], and again whenever `value` changes:
    /// how an element follows state. `value` is read like the text of a
    /// label; `apply` writes it to the element.
    #[must_use]
    fn bind_native<T: JsCast, V: PartialEq + 'static>(
        mut self,
        value: impl Fn() -> V + 'static,
        apply: impl Fn(&T, &V) + 'static,
    ) -> Self {
        let apply = Rc::new(apply);
        let hook = NativeHook::bound(value, move |value| {
            let apply = apply.clone();
            Hook::new(Configure(Box::new(move |element| {
                apply(cast(element), &value)
            })))
        });
        self.attributes().native.push(hook);
        self
    }
}

fn cast<T: JsCast>(element: &Element) -> &T {
    let name = std::any::type_name::<T>();
    let element = element.dyn_ref::<T>();
    element.unwrap_or_else(|| panic!("this element is not a {name}"))
}
impl<V: SizeExt> NativeExt for V {}

/// Resolve the root before building the screen, so setup errors can be
/// reported to the caller without allocating state or modifying its DOM.
pub struct MountPoint {
    document: Document,
    root: Element,
}

impl MountPoint {
    pub fn by_id(id: &str) -> Result<Self, JsValue> {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .ok_or_else(|| JsValue::from_str("a browser document is required"))?;
        let root = document
            .get_element_by_id(id)
            .ok_or_else(|| JsValue::from_str("mount element not found"))?;
        if root.child_element_count() != 0 {
            return Err(JsValue::from_str("mount element already contains controls"));
        }
        image::capture_base(&document);
        base_style(&document)?;
        rnkit_platform::device::install(device::perform);
        // A browser has no thread to sleep on. Its own timer keeps the time.
        rnkit_platform::device::clock::install(device::after);
        Ok(Self { document, root })
    }
    pub fn connect(self, events: EventSink) -> Dom {
        Dom {
            mount: self,
            #[cfg(all(debug_assertions, not(doctest)))]
            tools: Default::default(),
            clicks: Rc::new(Clicks {
                events: events.clone(),
                active: Cell::new(false),
            }),
            events,
            controls: HashMap::new(),
            pointers: HashMap::new(),
            timers: HashMap::new(),
            pages: None,
            swap: None,
            playing: None,
            history: None,
        }
    }
}

/// The finished part of a range input has no style of its own in WebKit.
/// Milliseconds, the unit of a date input.
const DAY: f64 = 86_400_000.;

/// A checkbox sits inside its label. Every other value control is the element.
/// A select has the same `disabled` property as an input.
fn value_field(element: &Element) -> HtmlInputElement {
    element
        .first_element_child()
        .filter(|_| element.tag_name() == "LABEL")
        .unwrap_or_else(|| element.clone())
        .unchecked_into()
}
/// The box around a picker belongs to the picker. The browser then draws the
/// focus ring around the box, opens the list below it and takes a click
/// anywhere inside.
fn widen(frame: &Element, picker: &Element) {
    if !picker.class_list().contains("rnkit-picker") {
        return;
    }
    let frame = frame.unchecked_ref::<HtmlElement>().style();
    let picker = picker.unchecked_ref::<HtmlElement>().style();
    for side in ["padding-inline", "padding-block"] {
        // One `padding` for all sides also fills both of these.
        let space = frame.get_property_value(side).unwrap_or_default();
        if !space.is_empty() {
            if side == "padding-inline" {
                let end = space.split_whitespace().last().unwrap_or("0px");
                let _ = picker.set_property("--rnkit-end", end);
            }
            let _ = picker.set_property(side, &space);
            let _ = frame.set_property(side, "0");
        }
    }
}

/// None while a date input is empty.
fn read_value(spec: rnkit_core::LevelSpec, element: &Element) -> Option<u16> {
    use rnkit_core::LevelSpec;
    let field = value_field(element);
    if field.disabled() {
        return None;
    }
    let number = match spec {
        LevelSpec::Switch | LevelSpec::Checkbox | LevelSpec::Radio => field.checked().into(),
        LevelSpec::Select { .. } => {
            let select = element.unchecked_ref::<web_sys::HtmlSelectElement>();
            return u16::try_from(select.selected_index()).ok();
        }
        LevelSpec::Date => field.value_as_number() / DAY - rnkit_core::FIRST_DAY as f64,
        LevelSpec::Time => field.value_as_number() / 60_000.,
        LevelSpec::Busy { .. } => return None,
        LevelSpec::Slider { .. } | LevelSpec::Progress { .. } => {
            show_position(&field);
            field.value_as_number()
        }
    };
    number.is_finite().then_some(number as u16)
}
fn show_position(field: &HtmlInputElement) {
    let read = |value: String| value.parse::<f64>().unwrap_or(0.);
    let (min, max) = (read(field.min()), read(field.max()));
    let part = if max > min {
        (field.value_as_number() - min) / (max - min)
    } else {
        0.
    };
    let _ = field
        .style()
        .set_property("--rnkit-part", &format!("{part:.5}"));
}

/// Parts of native inputs that inline styles cannot reach. The page's own
/// style sheets come later and win.
fn base_style(document: &Document) -> Result<(), JsValue> {
    const ID: &str = "rnkit-controls";
    if document.get_element_by_id(ID).is_some() {
        return Ok(());
    }
    let sheet = document.create_element("style")?;
    sheet.set_id(ID);
    sheet.set_text_content(Some(include_str!("controls.css")));
    if let Some(head) = document.query_selector("head")? {
        head.insert_before(&sheet, head.first_child().as_ref())?;
    }
    Ok(())
}

#[cfg(feature = "canvas")]
mod canvas;
mod decoration;
mod device;
mod environment;
mod image;
pub use image::image_cache;
mod list;
mod motion;
mod pages;
mod pointer;
mod semantics;
mod swap;
mod typography;
use semantics::Semantics;
struct Control {
    semantics: Semantics,
    motion: Option<Box<motion::Transitions>>,
    _list: Option<list::VirtualList>,
    image: Option<image::Binding>,
    #[cfg(feature = "canvas")]
    canvas: Option<Box<canvas::Binding>>,
    element: Element,
    click: Option<Closure<dyn Fn()>>,
    input: Option<Closure<dyn Fn(Event)>>,
    scroll_axis: Option<Axis>,
    pressable: bool,
    styled: bool,
    level: Option<rnkit_core::LevelSpec>,
}

impl Drop for Control {
    fn drop(&mut self) {
        if let Some(handler) = &self.click {
            self.element
                .remove_event_listener_with_callback("click", handler.as_ref().unchecked_ref())
                .expect("failed to detach click listener");
        }
        if let Some(handler) = &self.input {
            if self.element.is_instance_of::<HtmlInputElement>() {
                self.element
                    .remove_event_listener_with_callback(
                        "keydown",
                        handler.as_ref().unchecked_ref(),
                    )
                    .expect("failed to detach submit listener");
            }
            let names: &[&str] = if self.element.is_instance_of::<HtmlDialogElement>() {
                &["cancel", "close"]
            } else if self.level.is_some() {
                &["input"]
            } else if self.pressable || self.styled {
                PRESS_EVENTS
            } else if self.scroll_axis.is_some() {
                &["scroll"]
            } else {
                &FIELD_EVENTS
            };
            for name in names {
                self.element
                    .remove_event_listener_with_callback(name, handler.as_ref().unchecked_ref())
                    .expect("failed to detach input listener");
            }
        }
        if let Some(dialog) = self.element.dyn_ref::<HtmlDialogElement>()
            && dialog.open()
        {
            dialog.close();
        }
        self.element.remove();
    }
}

const PRESS_EVENTS: &[&str] = &[
    "pointerdown",
    "pointerup",
    "pointercancel",
    "pointerenter",
    "pointerleave",
    "keydown",
    "keyup",
    "focus",
    "blur",
];

fn observe_button(
    element: &Element,
    events: EventSink,
    id: ViewId,
) -> Result<Closure<dyn Fn(Event)>, JsValue> {
    use rnkit_platform::PressChange::*;
    let handler = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
        let kind = event.type_();
        let change = if kind.starts_with("pointer") {
            // The event may come from a secondary window with its own JS
            // constructors. The registered event family selects its interface.
            let pointer = event.unchecked_ref::<web_sys::PointerEvent>();
            if !pointer.is_primary() {
                return;
            }
            match kind.as_str() {
                "pointerdown" if pointer.button() == 0 => Down,
                "pointerup" | "pointercancel" => Up,
                "pointerenter" if pointer.pointer_type() != "touch" => Enter,
                "pointerleave" => {
                    events.interaction(id, Up);
                    Leave
                }
                _ => return,
            }
        } else if matches!(kind.as_str(), "keydown" | "keyup") {
            let key = event.unchecked_ref::<web_sys::KeyboardEvent>();
            if !matches!(key.key().as_str(), "Enter" | " ") {
                return;
            }
            if key.repeat() {
                key.prevent_default();
                return;
            }
            if kind == "keydown" { Down } else { Up }
        } else if kind == "focus" {
            Focus
        } else {
            Blur
        };
        events.interaction(id, change);
    });
    for name in PRESS_EVENTS {
        element.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref())?;
    }
    Ok(handler)
}

const FIELD_EVENTS: [&str; 4] = ["compositionstart", "compositionend", "input", "blur"];

struct Clicks {
    events: EventSink,
    active: Cell<bool>,
}

pub struct Dom {
    #[cfg(all(debug_assertions, not(doctest)))]
    tools: tools::Tools,
    mount: MountPoint,
    clicks: Rc<Clicks>,
    events: EventSink,
    controls: HashMap<ViewId, Control>,
    pointers: HashMap<ViewId, pointer::Binding>,
    timers: HashMap<ViewId, pointer::Timer>,
    pages: Option<Box<pages::Pages>>,
    swap: Option<swap::Swap>,
    playing: Option<swap::Playing>,
    history: Option<history::GuestHistory>,
}

impl Dom {
    fn create_control(
        &self,
        id: ViewId,
        parent: Option<ViewId>,
        kind: Kind,
        layout: Layout,
    ) -> Result<Control, JsValue> {
        if let Kind::Native(create) = &kind {
            #[cfg(feature = "canvas")]
            if let Some(frame) = create.get::<rnkit_canvas::Surface>() {
                let (element, binding) =
                    canvas::Binding::new(&self.mount.document, frame, id, self.events.clone())?;
                return Ok(Control {
                    semantics: Semantics::Native,
                    motion: None,
                    element,
                    canvas: Some(Box::new(binding)),
                    image: None,
                    _list: None,
                    click: None,
                    input: None,
                    pressable: false,
                    styled: false,
                    level: None,
                    scroll_axis: None,
                });
            }
            if let Some(frame) = create.get::<rnkit_image::Frame>() {
                let (element, binding) = image::Binding::new(&self.mount.document, frame)?;
                return Ok(Control {
                    semantics: Semantics::Native,
                    motion: None,
                    element,
                    click: None,
                    input: None,
                    pressable: false,
                    styled: false,
                    level: None,
                    scroll_axis: None,
                    _list: None,
                    #[cfg(feature = "canvas")]
                    canvas: None,
                    image: Some(binding),
                });
            }
            if let Some(source) = create.get::<rnkit_list::Source>() {
                let (element, list) = list::VirtualList::new(&self.mount.document, source)?;
                return Ok(Control {
                    semantics: Semantics::Native,
                    motion: None,
                    element,
                    click: None,
                    input: None,
                    pressable: false,
                    styled: false,
                    level: None,
                    scroll_axis: None,
                    #[cfg(feature = "canvas")]
                    canvas: None,
                    image: None,
                    _list: Some(list),
                });
            }
            let create = create.get::<Create>().expect("a view declared for the DOM");
            let element = (create.0)(&self.mount.document);
            // The element keeps its own styles. Only its place in the stack is set.
            let css = element.unchecked_ref::<HtmlElement>().style();
            css.set_property("flex", "none")?;
            for (key, value) in [
                (
                    if layout.fixed_width {
                        "inline-size"
                    } else {
                        "min-inline-size"
                    },
                    layout.min_width,
                ),
                (
                    if layout.fixed_height {
                        "block-size"
                    } else {
                        "min-block-size"
                    },
                    layout.min_height,
                ),
            ] {
                if value > 0 || matches!(key, "inline-size" | "block-size") {
                    css.set_property(key, &format!("{value}px"))?;
                }
            }
            return Ok(Control {
                semantics: Semantics::Native,
                motion: None,
                #[cfg(feature = "canvas")]
                canvas: None,
                image: None,
                _list: None,
                element,
                click: None,
                input: None,
                pressable: false,
                styled: false,
                level: None,
                scroll_axis: None,
            });
        }
        use rnkit_core::LevelSpec;
        let (tag, styles) = match kind {
            Kind::Presentation(_) => (
                "dialog",
                "padding:0;border:0;border-radius:18px;box-shadow:0 14px 54px #0003;min-width:min(288px,calc(100vw - 24px));max-width:calc(100vw - 24px);max-height:calc(100dvh - 32px);overflow:auto;font:inherit;background:Canvas;color:CanvasText",
            ),
            Kind::Level(LevelSpec::Progress { .. }) => {
                ("progress", "display:block;margin:0;border:0")
            }
            // A browser has no element that turns, so a ring of CSS does.
            Kind::Level(LevelSpec::Busy { .. }) => ("div", "display:block;margin:0"),
            Kind::Level(LevelSpec::Checkbox | LevelSpec::Radio) => (
                "label",
                "display:inline-flex;align-items:center;gap:8px;font-size:1.0625rem",
            ),
            Kind::Level(LevelSpec::Select { .. }) => (
                "select",
                "display:block;margin:0;padding:0;border:0;background:transparent;color:inherit;font:inherit;font-size:1.0625rem",
            ),
            Kind::Level(LevelSpec::Date | LevelSpec::Time) => (
                "input",
                "display:block;margin:0;padding:0;border:0;background:transparent;color:inherit;font:inherit;font-size:1.0625rem",
            ),
            Kind::Level(_) => ("input", "display:block;margin:0"),
            Kind::Scroll(s) => (
                "div",
                if s.axis == Axis::Horizontal {
                    "display:flex;align-items:safe center;overflow:auto hidden"
                } else {
                    "display:flex;flex-direction:column;align-items:safe center;overflow:hidden auto"
                },
            ),
            Kind::Overlay => ("div", "display:grid;isolation:isolate"),
            Kind::Stack(Axis::Vertical) => (
                "div",
                "display:flex;flex-direction:column;align-items:center",
            ),
            Kind::Stack(Axis::Horizontal) => ("div", "display:flex;align-items:center"),
            Kind::Text => (
                "span",
                "display:block;text-align:center;align-content:safe center;white-space:pre-wrap;overflow-wrap:anywhere;font-size:1.0625rem;font-variant-numeric:tabular-nums",
            ),
            Kind::Pressable { .. } => (
                "button",
                "display:flex;align-items:center;justify-content:center;padding:0;border:0;background:transparent;color:inherit;font:inherit;appearance:none;user-select:none;touch-action:manipulation",
            ),
            Kind::Button | Kind::StyledButton { .. } => (
                "button",
                "margin:0;padding:0;border:0;border-radius:0;background:transparent;color:inherit;font:inherit;font-size:1.0625rem;appearance:none;user-select:none;touch-action:manipulation",
            ),
            Kind::TextArea(_) => (
                "textarea",
                "display:block;margin:0;padding:0;border:0;border-radius:0;outline:0;background:transparent;color:inherit;font:inherit;font-size:1.0625rem;appearance:none;resize:none;overflow:auto",
            ),
            Kind::TextField(_) | Kind::SecretField(_) => (
                "input",
                "display:block;margin:0;padding:0;border:0;border-radius:0;outline:0;background:transparent;color:inherit;font:inherit;font-size:1.0625rem;appearance:none",
            ),
            Kind::Native(_) => unreachable!(),
        };
        let semantics = match &kind {
            Kind::Text => Semantics::Text {
                bounded: layout.fixed_height
                    || layout.fill_height
                    || layout.min_height > 0
                    // Growth along a row changes the width only. Keep the
                    // same text node when switching to a multiline style.
                    || (layout.grow > 0 && parent.is_some_and(|id| {
                        matches!(self.controls[&id].semantics, Semantics::Container { vertical: true })
                    })),
                lines: None,
                style: None,
                spoken: None,
            },
            Kind::Overlay | Kind::Stack(_) => Semantics::Container {
                vertical: matches!(kind, Kind::Stack(Axis::Vertical)),
            },
            _ => Semantics::Native,
        };
        let element = self.mount.document.create_element(tag)?;
        let mut css = format!("{styles};box-sizing:border-box;flex:none");
        use std::fmt::Write;
        for (key, value) in [
            (
                if layout.fixed_width {
                    "inline-size"
                } else {
                    "min-inline-size"
                },
                layout.min_width,
            ),
            (
                if layout.fixed_height {
                    "block-size"
                } else {
                    "min-block-size"
                },
                layout.min_height,
            ),
            ("gap", layout.gap),
            ("padding", layout.padding),
        ] {
            if value > 0 || matches!(key, "inline-size" | "block-size") {
                write!(css, ";{key}:{value}px").unwrap();
            }
        }
        if let Kind::Scroll(spec) = &kind {
            element.set_attribute("tabindex", "0")?;
            element.set_attribute(
                "data-rnkit-scroll",
                if spec.axis == Axis::Horizontal {
                    "x"
                } else {
                    "y"
                },
            )?;
            if !layout.fill_width {
                write!(css, ";width:{}px", layout.min_width).unwrap();
            }
            if !layout.fill_height {
                write!(css, ";height:{}px", layout.min_height).unwrap();
            }
            if !spec.indicators {
                css.push_str(";scrollbar-width:none");
            }
        }
        element.set_attribute("style", &css)?;
        let pressable = matches!(kind, Kind::Pressable { .. });
        let styled = matches!(kind, Kind::StyledButton { .. });
        let click = if kind == Kind::Button || pressable || styled {
            let button = element.dyn_ref::<HtmlButtonElement>().expect("HTML button");
            button.set_type("button");
            let clicks = self.clicks.clone();
            let pressed = element.clone();
            let handler = Closure::<dyn Fn()>::own_aborting(move || {
                device::pressed(&pressed);
                let previous = clicks.active.replace(true);
                clicks.events.press(id);
                clicks.active.set(previous);
            });
            button.add_event_listener_with_callback("click", handler.as_ref().unchecked_ref())?;
            Some(handler)
        } else {
            None
        };
        let scroll_axis = match &kind {
            Kind::Scroll(spec) => Some(spec.axis),
            _ => None,
        };
        let level = if let Kind::Level(spec) = kind {
            Some(spec)
        } else {
            None
        };
        let input = if let Kind::Presentation(spec) = kind {
            let sheet = matches!(
                spec.style,
                rnkit_renderer::PresentationStyle::Sheet
                    | rnkit_renderer::PresentationStyle::ConfiguredSheet(_)
            );
            element.set_attribute(
                "data-rnkit-presentation",
                if sheet { "sheet" } else { "modal" },
            )?;
            if sheet {
                let style = element.unchecked_ref::<HtmlElement>().style();
                style.set_property("margin-block", "auto 0")?;
                style.set_property("max-width", "100vw")?;
                style.set_property("width", "min(440px, 100vw)")?;
                style.set_property("border-radius", "18px 18px 0 0")?;
                style.set_property("padding-bottom", "env(safe-area-inset-bottom)")?;
            }
            let events = self.events.clone();
            let handler = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
                if event.type_() == "cancel" {
                    event.prevent_default();
                }
                if spec.dismissible {
                    events.press(id);
                } else if let Some(target) = event.current_target() {
                    let dialog = target.unchecked_ref::<HtmlDialogElement>();
                    if !dialog.open() && dialog.is_connected() {
                        let _ = dialog.show_modal();
                    }
                }
            });
            for name in ["cancel", "close"] {
                element.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref())?;
            }
            Some(handler)
        } else if let Some(spec) = level {
            match spec {
                LevelSpec::Switch => {
                    element.set_attribute("class", "rnkit-switch")?;
                    element.set_attribute("type", "checkbox")?;
                    element.set_attribute("role", "switch")?;
                    element.set_attribute("switch", "")?;
                }
                LevelSpec::Slider { min, max } => {
                    element.set_attribute("class", "rnkit-slider")?;
                    element.set_attribute("type", "range")?;
                    element.set_attribute("max", &max.to_string())?;
                    element.set_attribute("min", &min.to_string())?;
                    element.set_attribute("step", "1")?;
                }
                LevelSpec::Progress { max } => {
                    element.set_attribute("class", "rnkit-progress")?;
                    element.set_attribute("max", &max.to_string())?;
                }
                LevelSpec::Busy { .. } => {
                    element.set_attribute("class", "rnkit-spinner")?;
                    element.set_attribute("role", "progressbar")?;
                    element.set_attribute("aria-busy", "true")?;
                }
                LevelSpec::Checkbox | LevelSpec::Radio => {
                    let radio = spec == LevelSpec::Radio;
                    let mark = self.mount.document.create_element("input")?;
                    mark.set_attribute("type", if radio { "radio" } else { "checkbox" })?;
                    mark.set_attribute("style", "margin:0;inline-size:1.1em;block-size:1.1em;accent-color:var(--rnkit-tint,#636366)")?;
                    let words = self.mount.document.create_element("span")?;
                    element.append_child(&mark)?;
                    element.append_child(&words)?;
                }
                LevelSpec::Select { .. } => element.set_attribute("class", "rnkit-picker")?,
                LevelSpec::Date | LevelSpec::Time => {
                    element.set_attribute("class", "rnkit-picker")?;
                    element.set_attribute("required", "")?;
                    if spec == LevelSpec::Date {
                        element.set_attribute("type", "date")?;
                        element.set_attribute("min", "1900-01-01")?;
                        element.set_attribute("max", "2079-06-06")?;
                    } else {
                        element.set_attribute("type", "time")?;
                    }
                }
            }
            if spec.interactive() {
                let events = self.events.clone();
                let handler = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
                    let Some(target) = event.current_target() else {
                        return;
                    };
                    if event.type_() == "click" {
                        device::show_picker(&target);
                        return;
                    }
                    if matches!(spec, LevelSpec::Date | LevelSpec::Time) {
                        // The state always holds a value. A field left empty
                        // goes back to the last one.
                        let field = value_field(target.unchecked_ref());
                        if !field.value().is_empty() {
                            field.set_default_value(&field.value());
                        } else if event.type_() == "blur" {
                            field.set_value(&field.default_value());
                        }
                    }
                    if event.type_() == "blur" {
                        return;
                    }
                    if let Some(n) = read_value(spec, target.unchecked_ref()) {
                        events.adjust(id, n);
                    }
                });
                element
                    .add_event_listener_with_callback("input", handler.as_ref().unchecked_ref())?;
                if matches!(spec, LevelSpec::Date | LevelSpec::Time) {
                    // By itself only the small symbol opens the calendar.
                    for name in ["click", "blur"] {
                        element.add_event_listener_with_callback(
                            name,
                            handler.as_ref().unchecked_ref(),
                        )?;
                    }
                }
                Some(handler)
            } else {
                None
            }
        } else if matches!(
            kind,
            Kind::Pressable { observe: true } | Kind::StyledButton { observe: true }
        ) {
            Some(observe_button(&element, self.events.clone(), id)?)
        } else if let Kind::Scroll(spec) = &kind
            && spec.observe
        {
            let events = self.events.clone();
            let horizontal = spec.axis == Axis::Horizontal;
            let handler = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
                let Some(target) = event.current_target() else {
                    return;
                };
                let el = target.unchecked_ref::<Element>();
                let (offset, max) = if horizontal {
                    (
                        el.scroll_left().unsigned_abs(),
                        el.scroll_width() - el.client_width(),
                    )
                } else {
                    (
                        el.scroll_top().max(0) as u32,
                        el.scroll_height() - el.client_height(),
                    )
                };
                events.scroll(id, offset, max.max(0) as u32);
            });
            element.add_event_listener_with_callback("scroll", handler.as_ref().unchecked_ref())?;
            Some(handler)
        } else if let Kind::TextField(hint) | Kind::TextArea(hint) | Kind::SecretField(hint) = &kind
        {
            element.set_attribute("placeholder", hint)?;
            if matches!(kind, Kind::SecretField(_)) {
                element.set_attribute("type", "password")?;
            }
            let input = element.clone();
            if layout.min_width > 0
                && let Some(field) = input.dyn_ref::<HtmlInputElement>()
            {
                field.set_size(1);
            }
            let read = move || {
                if let Some(area) = input.dyn_ref::<HtmlTextAreaElement>() {
                    area.value()
                } else {
                    input.unchecked_ref::<HtmlInputElement>().value()
                }
            };
            let events = self.events.clone();
            // A field may miss compositionstart (e.g. when reattached). An
            // input-only composition can end with ordinary input or blur.
            let marked = Cell::new(false);
            let inferred = Cell::new(false);
            let handler = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
                match event.type_().as_str() {
                    "keydown" => {
                        let key = event.unchecked_ref::<web_sys::KeyboardEvent>();
                        // Some IMEs end composition just before keydown and
                        // still identify that event as a processing key.
                        if key.key() == "Enter"
                            && !key.default_prevented()
                            && !key.is_composing()
                            && key.key_code() != 229
                            && !marked.get()
                            && !inferred.get()
                            && !key.meta_key()
                            && !key.alt_key()
                            && !key.ctrl_key()
                        {
                            key.prevent_default();
                            if !key.repeat() {
                                events.press(id);
                            }
                        }
                    }
                    "compositionstart" => {
                        marked.set(true);
                        events.edit(id, Edit::Composing);
                    }
                    "input" if marked.get() => {}
                    "input" if event.unchecked_ref::<InputEvent>().is_composing() => {
                        if !inferred.replace(true) {
                            events.edit(id, Edit::Composing);
                        }
                    }
                    "blur" if !marked.get() && !inferred.get() => {}
                    _ => {
                        marked.set(false);
                        inferred.set(false);
                        events.edit(id, Edit::Commit(read()));
                    }
                }
            });
            for name in FIELD_EVENTS {
                element.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref())?;
            }
            Some(handler)
        } else {
            None
        };
        Ok(Control {
            semantics,
            motion: None,
            #[cfg(feature = "canvas")]
            canvas: None,
            image: None,
            _list: None,
            element,
            click,
            input,
            pressable,
            styled,
            level,
            scroll_axis,
        })
    }
}

impl Renderer for Dom {
    #[cfg(all(debug_assertions, not(doctest)))]
    fn native_class(&self, id: ViewId) -> Option<String> {
        Some(self.controls.get(&id)?.element.local_name())
    }
    fn animation_clock(&self) -> Option<rnkit_renderer::AnimationClock> {
        rnkit_runtime::dispatch::install_browser();
        Some(rnkit_renderer::AnimationClock::new(
            || {
                web_sys::window()
                    .and_then(|w| w.performance())
                    .map_or_else(js_sys::Date::now, |performance| performance.now())
            },
            |ms, tick| {
                Some(Box::new(
                    pointer::Timer::once(web_sys::window()?, ms, move || tick()).ok()?,
                ))
            },
        ))
    }
    fn window_source(&self) -> Option<rnkit_layout::WindowSource> {
        let root = self.mount.root.clone();
        Some(rnkit_layout::WindowSource::new(move |report| {
            environment::Watch::install(root, report)
        }))
    }
    fn create(&mut self, id: ViewId, parent: Option<ViewId>, kind: Kind, layout: Layout) {
        let control = self
            .create_control(id, parent, kind, layout)
            .expect("create native DOM control");
        if layout.grow > 0 {
            let css = control.element.unchecked_ref::<HtmlElement>().style();
            css.set_property("flex", &format!("{} 1 0px", layout.grow))
                .expect("set weighted child");
            if layout.min_width == 0 && !layout.fixed_width {
                css.set_property("min-inline-size", "0")
                    .expect("allow horizontal compression");
            }
            if layout.min_height == 0 && !layout.fixed_height {
                css.set_property("min-block-size", "0")
                    .expect("allow vertical compression");
            }
        }
        if let Some(align) = layout.placement {
            // One shared grid cell. A separate stacking context for each
            // layer keeps a positioned descendant below later siblings.
            let position = |p| match p {
                Position::Start => "start",
                Position::Center => "center",
                Position::End => "end",
            };
            let css = control.element.unchecked_ref::<HtmlElement>().style();
            for (key, value) in [
                ("grid-area", "1 / 1"),
                ("align-self", position(align.vertical())),
                (
                    "justify-self",
                    if align == rnkit_layout::Alignment::TopLeft {
                        "left"
                    } else {
                        position(align.horizontal())
                    },
                ),
                ("z-index", "0"),
            ] {
                css.set_property(key, value).expect("place grid child");
            }
            let edges = layout.insets;
            if edges.word() != 0 {
                css.set_property(
                    "margin-inline",
                    &format!("{}px {}px", edges.start, edges.end),
                )
                .expect("inline insets");
                css.set_property(
                    "margin-block",
                    &format!("{}px {}px", edges.top, edges.bottom),
                )
                .expect("block insets");
            }
        }
        if layout.fill_bits() != 0 {
            let css = control.element.unchecked_ref::<HtmlElement>().style();
            // A grid cell stretches inside its margins, including asymmetric
            // overlay insets. Linear containers use their content box.
            let grid = parent.is_none() || layout.placement.is_some();
            let scroll = parent.and_then(|id| self.controls[&id].scroll_axis);
            for (fill, size, align, min) in [
                (
                    layout.fill_width,
                    "inline-size",
                    "justify-self",
                    layout.min_width,
                ),
                (
                    layout.fill_height,
                    "block-size",
                    "align-self",
                    layout.min_height,
                ),
            ] {
                if fill {
                    if scroll
                        .is_some_and(|axis| (axis == Axis::Horizontal) == (size == "inline-size"))
                    {
                        // The single child fills a short viewport and retains its
                        // intrinsic size when the document needs to scroll.
                        css.set_property("flex", "1 0 auto")
                            .expect("fill scroll viewport");
                        continue;
                    }
                    if min == 0 {
                        css.set_property(&format!("min-{size}"), "0")
                            .expect("allow stretch");
                    }
                    if grid && layout.placement.is_some() {
                        let e = layout.insets;
                        let (limit, first, last) = if size == "inline-size" {
                            (layout.max_width, e.start, e.end)
                        } else {
                            (layout.max_height, e.top, e.bottom)
                        };
                        if limit.is_some() {
                            let margin = u32::from(first) + u32::from(last);
                            css.set_property(size, &format!("calc(100% - {margin}px)"))
                                .expect("bounded track");
                            continue;
                        }
                    }
                    css.set_property(size, if grid { "auto" } else { "100%" })
                        .expect("fill dimension");
                    if grid {
                        css.set_property(align, "stretch")
                            .expect("stretch grid child");
                    }
                }
            }
        }
        let css = control.element.unchecked_ref::<HtmlElement>().style();
        for (axis, limit) in [("width", layout.max_width), ("height", layout.max_height)] {
            if let Some(n) = limit {
                css.set_property(&format!("max-{axis}"), &format!("{n}px"))
                    .expect("limit size");
            }
        }
        if let Some((w, h)) = layout.aspect {
            css.set_property("aspect-ratio", &format!("{w} / {h}"))
                .expect("aspect");
            if layout.fill_height && (layout.fill_width || layout.fixed_width) {
                css.set_property("block-size", "auto")
                    .expect("aspect height");
                css.set_property("align-self", "center")
                    .expect("aspect alignment");
            }
        }
        if layout.fit.is_some() {
            control
                .element
                .set_attribute("data-rnkit-fit", "")
                .expect("fit marker");
            css.set_property("container-type", "size")
                .expect("design viewport");
            css.set_property("grid-template", "minmax(0, 1fr) / minmax(0, 1fr)")
                .expect("fit track");
        }
        if parent.is_some_and(|p| self.controls[&p].element.has_attribute("data-rnkit-fit")) {
            let (w, h) = (layout.min_width, layout.min_height);
            // atan2 cancels the length units even on engines without typed division.
            css.set_property(
                "scale",
                &format!("tan(atan2(min(100cqw, 100cqh * {w} / {h}), {w}px))"),
            )
            .expect("fit design");
        }
        if layout.passive {
            control
                .element
                .set_attribute("inert", "")
                .expect("pass through decoration");
            css.set_property("pointer-events", "none")
                .expect("pointer pass-through");
        }
        if parent.is_some_and(|p| self.controls[&p].pressable) {
            // One action and one accessible name, even for multi-line content.
            control
                .element
                .set_attribute("inert", "")
                .expect("decorative content");
            control
                .element
                .set_attribute("aria-hidden", "true")
                .expect("decorative content");
        }
        let container = parent.map_or(&self.mount.root, |p| &self.controls[&p].element);
        container
            .append_child(&control.element)
            .expect("append child");
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools.created(id, &control.element, &self.events);
        if layout.placement.is_some() {
            widen(container, &control.element);
        }
        self.controls.insert(id, control);
    }
    fn configure(&mut self, id: ViewId, _slot: usize, hook: &Hook) {
        if let Some(update) = hook.get::<rnkit_platform::browser::Update>() {
            if let Err(error) =
                history::GuestHistory::apply(&mut self.history, id, update, &self.events)
            {
                web_sys::console::error_2(&"RNKit browser history".into(), &error);
            }
            return;
        }
        if let Some(size) = hook.get::<rnkit_layout::BoundSize>() {
            let c = self.controls.get_mut(&id).expect("mounted control");
            let css = c.element.unchecked_ref::<HtmlElement>().style();
            css.set_property("width", &format!("{}px", size.width))
                .expect("bound width");
            if let Some(height) = size.height {
                css.set_property("height", &format!("{height}px"))
                    .expect("bound height");
            }
            if let Some(image) = &mut c.image {
                image.resize(size.width, size.height);
            }
            return;
        }
        if let Some(info) = hook.get::<rnkit_renderer::Accessibility>() {
            let control = self.controls.get_mut(&id).expect("mounted control");
            control
                .semantics
                .apply(&self.mount.document, &control.element, info)
                .expect("accessibility attributes");
            return;
        }
        if let Some(settings) = hook.get::<rnkit_renderer::ContentLayout>() {
            use rnkit_renderer::Position;
            let element = &self.controls[&id].element;
            let css = element.unchecked_ref::<HtmlElement>().style();
            let p = settings.padding;
            css.set_property("gap", &format!("{}px", settings.gap))
                .expect("stack spacing");
            css.set_property("padding-inline", &format!("{}px {}px", p.start, p.end))
                .expect("logical insets");
            css.set_property("padding-block", &format!("{}px {}px", p.top, p.bottom))
                .expect("vertical insets");
            if let Some(child) = element.first_element_child() {
                widen(element, &child);
            }
            if settings.align != Position::Center {
                css.set_property(
                    "align-items",
                    if settings.align == Position::Start {
                        "flex-start"
                    } else {
                        "flex-end"
                    },
                )
                .expect("stack alignment");
            }
            return;
        }
        if let Some(layers) = hook.get::<rnkit_renderer::Decoration>() {
            let element = &self.controls[&id].element;
            decoration::apply(element.unchecked_ref::<HtmlElement>(), *layers)
                .expect("container decoration");
            return;
        }
        if let Some(style) = hook.get::<rnkit_renderer::TextStyle>() {
            let control = self.controls.get_mut(&id).expect("mounted label");
            let label = control.element.unchecked_ref::<HtmlElement>();
            if matches!(label.tag_name().as_str(), "INPUT" | "TEXTAREA") {
                typography::face(label, *style, None).expect("editor font");
                return;
            }
            let Semantics::Text {
                bounded,
                style: previous,
                ..
            } = control.semantics
            else {
                return;
            };
            let inner = if style.limit > 1 && bounded {
                control
                    .semantics
                    .line_box(&self.mount.document, &control.element)
                    .expect("label line box")
            } else {
                control.semantics.visible(&control.element)
            };
            typography::apply(label, inner.unchecked_ref(), *style, previous).expect("label style");
            if let Semantics::Text { style: current, .. } = &mut control.semantics {
                *current = Some(*style);
            }
            return;
        }
        // A browser pulls to load its own page again, not a part of it.
        if hook.get::<rnkit_layout::Refreshing>().is_some() {
            return;
        }
        if let Some(font) = hook.get::<rnkit_renderer::Font>() {
            // The inner line box of a label takes all of them over.
            let element = &self.controls[&id].element;
            let style = element.unchecked_ref::<HtmlElement>().style();
            let family = font.family.as_ref().map(|family| {
                let name: String = family
                    .chars()
                    .filter(|c| !matches!(c, '"' | '\\'))
                    .collect();
                format!("\"{name}\", system-ui, sans-serif")
            });
            let height = (font.line_height > 0).then(|| format!("{}px", font.line_height));
            let spacing = (font.letter_spacing != 0)
                .then(|| format!("{}px", f32::from(font.letter_spacing) / 100.0));
            let lines = match font.lines() {
                0 => None,
                1 => Some("underline"),
                2 => Some("line-through"),
                _ => Some("underline line-through"),
            }
            .map(String::from);
            for (name, value) in [
                ("font-family", family),
                ("line-height", height),
                ("letter-spacing", spacing),
                ("text-decoration", lines),
            ] {
                match value {
                    Some(value) => style.set_property(name, &value).expect("font style"),
                    None => drop(style.remove_property(name)),
                }
            }
            return;
        }
        if let Some(&ask) = hook.get::<rnkit_layout::Around>() {
            around(&self.controls[&id].element, ask);
            return;
        }
        if let Some(command) = hook.get::<rnkit_renderer::FieldCommand>() {
            use rnkit_renderer::FieldCommand;
            let element = &self.controls[&id].element;
            let field = element.unchecked_ref::<HtmlElement>();
            match command {
                FieldCommand::EnableSubmit => {
                    if element.is_instance_of::<HtmlInputElement>()
                        && let Some(handler) = &self.controls[&id].input
                    {
                        element
                            .add_event_listener_with_callback(
                                "keydown",
                                handler.as_ref().unchecked_ref(),
                            )
                            .expect("attach submit listener");
                    }
                }
                FieldCommand::Blur => {
                    let _ = field.blur();
                }
                FieldCommand::Tell => {
                    let ends = chosen(element);
                    let focused = element
                        .owner_document()
                        .and_then(|document| document.active_element())
                        .is_some_and(|active| active == *element);
                    let at = ends.filter(|(_, to)| focused || *to > 0);
                    self.events.edit(id, rnkit_platform::Edit::Selected(at));
                }
                FieldCommand::Select(from, to) => {
                    if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
                        let _ = area.set_selection_range(*from, *to);
                    } else if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
                        let _ = input.set_selection_range(*from, *to);
                    }
                }
                FieldCommand::Focus => {
                    let _ = field.focus();
                }
                FieldCommand::SelectAll => {
                    if field.focus().is_ok() {
                        if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
                            area.select();
                        } else if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
                            input.select();
                        }
                    }
                }
            }
            return;
        }
        if let Some(&probe) = hook.get::<rnkit_renderer::MotionProbe>() {
            let control = self.controls.get_mut(&id).expect("missing motion target");
            let element = control.element.unchecked_ref::<HtmlElement>();
            control
                .motion
                .as_mut()
                .expect("initial motion")
                .bind(element, probe);
            return;
        }
        if let Some(&m) = hook.get::<rnkit_renderer::Motion>() {
            let control = self.controls.get_mut(&id).expect("missing motion target");
            let element = control.element.unchecked_ref::<HtmlElement>();
            let transitions = control
                .motion
                .get_or_insert_with(|| Box::new(motion::Transitions::new(element)));
            transitions.apply(element, m).expect("CSS transition");
            return;
        }
        if let Some(switch) = hook.get::<rnkit_renderer::PageSwitch>() {
            // A browser shows the next page at once, so only an app's own
            // transition moves. A faster change ends the one before it.
            if let Some(motion) = switch.transition.motion() {
                self.playing = None;
                let back = switch.kind == rnkit_renderer::VisitKind::Back;
                let element = |id| &self.controls[&id].element;
                let (deck, page) = (element(id), element(switch.from));
                self.swap = swap::Swap::capture(id, deck, page, motion, back);
            }
            return;
        }
        if let Some(page) = hook.get::<rnkit_renderer::PageState>() {
            let pages = self.pages.get_or_insert_with(|| {
                Box::new(pages::Pages::new(&self.mount, self.events.clone()).expect("page keys"))
            });
            pages
                .set(
                    id,
                    &self.controls[&id].element,
                    page,
                    self.clicks.active.get(),
                )
                .expect("page visibility");
            if page.visible
                && let Some(swap) = self.swap.take_if(|swap| swap.deck == page.container)
            {
                self.playing = swap.play(&self.controls[&id].element).ok();
            }
            return;
        }
        if let Some(spec) = hook.get::<rnkit_platform::PointerTarget>() {
            let control = &self.controls[&id];
            let binding = pointer::install(
                &control.element,
                id,
                self.events.clone(),
                None,
                spec.capture,
            )
            .expect("pointer binding");
            self.pointers.insert(id, binding);
            return;
        }
        if let Some(t) = hook.get::<rnkit_platform::GestureTimer>() {
            if let Some(win) = self
                .mount
                .root
                .owner_document()
                .and_then(|doc| doc.default_view())
            {
                let timer = pointer::Timer::schedule(win, id, self.events.clone(), *t)
                    .expect("gesture deadline");
                self.timers.insert(id, timer);
            }
            return;
        }
        #[cfg(feature = "canvas")]
        if let Some(scene) = hook.get::<rnkit_canvas::Scene>() {
            return self.controls[&id]
                .canvas
                .as_ref()
                .expect("canvas control")
                .set(scene);
        }
        if let Some(source) = hook.get::<rnkit_image::Source>() {
            return self
                .controls
                .get_mut(&id)
                .unwrap()
                .image
                .as_mut()
                .unwrap()
                .set(source);
        }
        if let Some(property) = hook.get::<rnkit_view::WebProperty>() {
            use rnkit_view::WebProperty;
            let element = &self.controls[&id].element;
            match property {
                WebProperty::Class(names) => {
                    let tokens = element.class_list();
                    for name in names.split_whitespace() {
                        tokens.add_1(name).expect("DOM class");
                    }
                }
                WebProperty::Toggle(name, enabled) => {
                    element
                        .class_list()
                        .toggle_with_force(name, *enabled)
                        .expect("DOM class");
                }
                WebProperty::Attribute(name, value) => {
                    element.set_attribute(name, value).expect("DOM attribute")
                }
                WebProperty::Css(name, value) => element
                    .unchecked_ref::<HtmlElement>()
                    .style()
                    .set_property(name, value)
                    .expect("CSS property"),
            }
            return;
        }
        let configure = hook
            .get::<Configure>()
            .expect("a closure over a DOM element");
        (configure.0)(&self.controls[&id].element);
    }
    fn scroll_to(&mut self, id: ViewId, target: rnkit_renderer::ScrollTarget) {
        let control = &self.controls[&id];
        let el = &control.element;
        let value = match target {
            rnkit_renderer::ScrollTarget::End => i32::MAX,
            rnkit_renderer::ScrollTarget::Offset(n) => n.min(i32::MAX as u32) as i32,
        };
        if control.scroll_axis == Some(Axis::Horizontal) {
            let rtl = el.matches(":dir(rtl)").unwrap_or(false);
            el.set_scroll_left(if rtl { -value } else { value });
        } else {
            el.set_scroll_top(value);
        }
    }
    fn set_translation(&mut self, id: ViewId, value: rnkit_layout::Point) {
        let element = self.controls[&id].element.unchecked_ref::<HtmlElement>();
        if let Some(motion) = &self.controls[&id].motion {
            motion
                .place(&element.style(), value)
                .expect("CSS placement");
            return;
        }
        element
            .style()
            .set_property("translate", &format!("{}px {}px", value.x(), value.y()))
            .expect("translate overlay child");
    }
    fn set_paint(&mut self, id: ViewId, paint: Paint) {
        let element = &self.controls[&id].element;
        let css = element.unchecked_ref::<HtmlElement>().style();
        if self.controls[&id].level.is_some() {
            if let Some(color) = paint.foreground {
                let color = format!("#{:06x}", color.argb() & 0xffffff);
                css.set_property("accent-color", &color).unwrap();
                css.set_property("--rnkit-tint", &color).unwrap();
            }
            return;
        }
        if self.controls[&id].styled {
            // Removing a property would bring the browser's own button back.
            if paint.background.is_none() {
                css.set_property("background-color", "transparent").unwrap();
                css.set_property("border-radius", "0").unwrap();
            }
            if paint.foreground.is_none() {
                css.set_property("color", "inherit").unwrap();
            }
        }
        if let Some(fill) = paint.background {
            if !self.controls[&id].styled && element.is_instance_of::<HtmlButtonElement>() {
                css.set_property("border", "var(--rnkit-border, none)")
                    .unwrap();
            }
            css.set_property(
                "background-color",
                &format!("var(--rnkit-background, #{:06x})", fill.argb() & 0xffffff),
            )
            .unwrap();
            css.set_property(
                "border-radius",
                &format!("var(--rnkit-radius, {}px)", paint.radius),
            )
            .unwrap();
        }
        if let Some(color) = paint.foreground {
            css.set_property(
                "color",
                &format!("var(--rnkit-foreground, #{:06x})", color.argb() & 0xffffff),
            )
            .unwrap();
        }
    }
    fn set_text(&mut self, id: ViewId, value: &str) {
        let control = &self.controls[&id];
        let element = &control.element;
        if let Some(dialog) = element.dyn_ref::<HtmlDialogElement>() {
            dialog
                .set_attribute("aria-label", value)
                .expect("name dialog");
            let title = if let Some(heading) = dialog.query_selector("[data-rnkit-title]").unwrap()
            {
                heading
            } else {
                let heading = self.mount.document.create_element("h2").unwrap();
                heading.set_attribute("data-rnkit-title", "").unwrap();
                heading
                    .set_attribute("style", "text-align:center;font-size:1.1em;margin:0 0 16px")
                    .unwrap();
                dialog.prepend_with_node_1(&heading).unwrap();
                heading
            };
            title.set_text_content(Some(value));
            return;
        }
        if let Some(rnkit_core::LevelSpec::Checkbox | rnkit_core::LevelSpec::Radio) = control.level
        {
            let words = element.last_element_child().expect("checkbox label");
            words.set_text_content(Some(value));
            return;
        }
        let mut value = value;
        if let Some(rnkit_core::LevelSpec::Select { .. }) = control.level {
            let field = element.unchecked_ref::<web_sys::HtmlSelectElement>();
            let now = field.selected_index();
            let mut parts = value.split(rnkit_core::ITEM_SEPARATOR);
            value = parts.next().unwrap_or_default();
            element.set_text_content(None);
            for item in parts {
                let option = self.mount.document.create_element("option").unwrap();
                option.set_text_content(Some(item));
                element.append_child(&option).expect("add an option");
            }
            field.set_selected_index(now.max(0));
        }
        if control.pressable || control.level.is_some() {
            element
                .set_attribute("aria-label", value)
                .expect("accessible name");
            return;
        }
        if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
            let old = area.value();
            if old == value {
                return;
            }
            let range = area
                .selection_start()
                .ok()
                .flatten()
                .zip(area.selection_end().ok().flatten());
            let y = element.scroll_top();
            area.set_value(value);
            if let Some((a, b)) = range {
                let (a, b) = selection_after(&old, value, a as usize, b as usize);
                let _ = area.set_selection_range(a as u32, b as u32);
            }
            element.set_scroll_top(y);
        } else if let Some(input) = element.dyn_ref::<HtmlInputElement>() {
            let old = input.value();
            if old == value {
                return;
            }
            let range = input
                .selection_start()
                .ok()
                .flatten()
                .zip(input.selection_end().ok().flatten());
            input.set_value(value);
            if let Some((a, b)) = range {
                let (a, b) = selection_after(&old, value, a as usize, b as usize);
                let _ = input.set_selection_range(a as u32, b as u32);
            }
        } else {
            control
                .semantics
                .visible(element)
                .set_text_content(Some(value));
        }
    }
    fn set_level(&mut self, id: ViewId, n: u16) {
        let control = &self.controls[&id];
        let el = &control.element;
        match control.level.unwrap() {
            rnkit_core::LevelSpec::Switch => {
                el.unchecked_ref::<HtmlInputElement>().set_checked(n != 0)
            }
            rnkit_core::LevelSpec::Slider { .. } => {
                let field = el.unchecked_ref::<HtmlInputElement>();
                field.set_value_as_number(n.into());
                show_position(field);
            }
            rnkit_core::LevelSpec::Progress { .. } => {
                el.set_attribute("value", &n.to_string()).unwrap()
            }
            rnkit_core::LevelSpec::Busy { .. } => {}
            rnkit_core::LevelSpec::Checkbox | rnkit_core::LevelSpec::Radio => {
                value_field(el).set_checked(n != 0)
            }
            rnkit_core::LevelSpec::Select { .. } => el
                .unchecked_ref::<web_sys::HtmlSelectElement>()
                .set_selected_index(n.into()),
            rnkit_core::LevelSpec::Date => {
                let field = value_field(el);
                field.set_value_as_number((rnkit_core::FIRST_DAY + i64::from(n)) as f64 * DAY);
                field.set_default_value(&field.value());
            }
            rnkit_core::LevelSpec::Time => {
                let field = value_field(el);
                field.set_value_as_number(f64::from(n) * 60_000.);
                field.set_default_value(&field.value());
            }
        }
    }
    fn set_enabled(&mut self, id: ViewId, enabled: bool) {
        let control = &self.controls[&id];
        if control.level.is_some() {
            value_field(&control.element).set_disabled(!enabled);
            return;
        }
        self.controls[&id]
            .element
            .dyn_ref::<HtmlButtonElement>()
            .expect("expected button")
            .set_disabled(!enabled);
    }
    fn show_presentation(&mut self, id: ViewId) {
        let dialog = self.controls[&id]
            .element
            .unchecked_ref::<HtmlDialogElement>();
        if dialog.show_modal().is_err() {
            self.events.press(id);
        }
    }
    fn remove(&mut self, id: ViewId) {
        if self.history.as_ref().is_some_and(|owner| owner.deck == id) {
            self.history = None;
        }
        if let Some(pages) = &mut self.pages {
            pages.remove(id);
        }
        self.timers.remove(&id);
        self.pointers.remove(&id);
        #[cfg(all(debug_assertions, not(doctest)))]
        self.tools.removed(id);
        self.controls.remove(&id).expect("missing DOM control");
    }
}

/// The two ends of what is chosen in a field, in UTF-16.
fn chosen(element: &Element) -> Option<(u32, u32)> {
    let ends = if let Some(area) = element.dyn_ref::<HtmlTextAreaElement>() {
        [area.selection_start(), area.selection_end()]
    } else {
        let input = element.dyn_ref::<HtmlInputElement>()?;
        [input.selection_start(), input.selection_end()]
    };
    let [from, to] = ends.map(|end| end.ok().flatten());
    from.zip(to)
}

/// What a view asks of the scroll view around it.
fn around(element: &Element, ask: rnkit_layout::Around) {
    use rnkit_layout::Around;
    const HELD: &str = "data-rnkit-held";
    let scroll = |element: &Element| {
        let above = element.parent_element()?;
        above.closest("[data-rnkit-scroll]").ok().flatten()
    };
    match ask {
        // The view has its place after the changes of this turn.
        Around::Show => {
            let element = element.clone();
            let show = Closure::once_into_js(move || {
                let options = web_sys::ScrollIntoViewOptions::new();
                options.set_block(web_sys::ScrollLogicalPosition::Nearest);
                options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
                element.scroll_into_view_with_scroll_into_view_options(&options);
            });
            let window = web_sys::window().expect("window");
            let _ = window.request_animation_frame(show.unchecked_ref());
        }
        Around::Start => {
            if let Some(scroll) = scroll(element) {
                scroll.set_scroll_top(0);
                scroll.set_scroll_left(0);
            }
        }
        Around::Still => {
            if let Some(scroll) = scroll(element) {
                let style = scroll.unchecked_ref::<HtmlElement>().style();
                let before = style.get_property_value("overflow").unwrap_or_default();
                if !scroll.has_attribute(HELD) {
                    let _ = scroll.set_attribute(HELD, &before);
                    let _ = style.set_property("overflow", "hidden");
                }
            }
        }
        Around::Rest => {
            if let Some(scroll) = scroll(element)
                && let Some(before) = scroll.get_attribute(HELD)
            {
                let style = scroll.unchecked_ref::<HtmlElement>().style();
                let _ = style.set_property("overflow", &before);
                let _ = scroll.remove_attribute(HELD);
            }
        }
    }
}
