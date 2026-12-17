//! DOM input bindings shared by groups and optional vector surfaces.
use rnkit_core::ViewId;
use rnkit_platform::{
    EventSink, GestureTimer, PointerBatch, PointerEvent, PointerKind as Kind, PointerPhase as Phase,
};
use std::cell::Cell;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Element, HtmlElement, PointerEvent as Native, Window};

pub(super) struct Timer {
    window: Window,
    handle: i32,
    _callback: Closure<dyn Fn()>,
}
impl Timer {
    pub fn schedule(
        window: Window,
        id: ViewId,
        events: EventSink,
        timer: GestureTimer,
    ) -> Result<Self, JsValue> {
        Self::once(window, timer.after_ms, move || {
            events.pointer(id, PointerBatch::Timer(timer.token))
        })
    }
    pub fn once(window: Window, ms: u32, tick: impl Fn() + 'static) -> Result<Self, JsValue> {
        let callback = Closure::<dyn Fn()>::new(tick);
        let handle = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            ms.min(i32::MAX as u32) as i32,
        )?;
        Ok(Self {
            window,
            handle,
            _callback: callback,
        })
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        self.window.clear_timeout_with_handle(self.handle)
    }
}

pub(super) struct Binding {
    target: Element,
    listener: Closure<dyn Fn(Native)>,
}
impl Drop for Binding {
    fn drop(&mut self) {
        for name in NAMES {
            let _ = self
                .target
                .remove_event_listener_with_callback(name, self.listener.as_ref().unchecked_ref());
        }
    }
}
// The stable MouseEvent getters in web-sys return i32. Preserve subpixel
// pen coordinates and browser zoom without rounding every point.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends=Native, typescript_type="PointerEvent")]
    type Coords;
    #[wasm_bindgen(method,getter,js_name=clientX)]
    fn precise_x(this: &Coords) -> f64;
    #[wasm_bindgen(method,getter,js_name=clientY)]
    fn precise_y(this: &Coords) -> f64;
}

const NAMES: [&str; 5] = [
    "pointerdown",
    "pointermove",
    "pointerup",
    "pointercancel",
    "lostpointercapture",
];

pub fn install(
    canvas: &Element,
    view: ViewId,
    events: EventSink,
    logical: Option<(f64, f64)>,
    capture: bool,
) -> Result<Binding, JsValue> {
    canvas.set_attribute("data-rnkit-input", "")?;
    let style = canvas.unchecked_ref::<HtmlElement>().style();
    if capture {
        style.set_property("touch-action", "none")?;
        style.set_property("user-select", "none")?;
        style.set_property("-webkit-user-select", "none")?;
    }
    let target = canvas.clone();
    let coalescing = Cell::new(None);
    let listener = Closure::<dyn Fn(Native)>::new(move |e: Native| {
        let phase = match e.type_().as_str() {
            "pointerdown" => {
                // A nested editor, button or gesture surface owns its stream.
                if let Some(child) = e.target().and_then(|t| t.dyn_into::<Element>().ok())
                    && let Ok(Some(owner)) = child.closest(
                        "button,input,textarea,select,a[href],[data-rnkit-input],[role=button]",
                    )
                    && owner != target
                {
                    return;
                }
                let _ = target.set_pointer_capture(e.pointer_id());
                Phase::Down
            }
            "pointermove" if e.buttons() == 0 => Phase::Hover,
            "pointermove" => Phase::Move,
            "pointerup" => Phase::Up,
            _ => Phase::Cancel,
        };
        let bounds = target.get_bounding_client_rect();
        if bounds.width() <= 0. || bounds.height() <= 0. {
            return;
        }
        let (left, top) = (bounds.left(), bounds.top());
        let (dx, dy) = logical.map_or_else(
            || {
                (
                    target.unchecked_ref::<HtmlElement>().offset_width() as f64 / bounds.width(),
                    target.unchecked_ref::<HtmlElement>().offset_height() as f64 / bounds.height(),
                )
            },
            |(w, h)| (w / bounds.width(), h / bounds.height()),
        );
        let device = match e.pointer_type().as_str() {
            "touch" => Kind::Touch,
            "mouse" => Kind::Mouse,
            "pen" => Kind::Pen,
            _ => Kind::Unknown,
        };
        let sample = |p: &Native| {
            let precise = p.unchecked_ref::<Coords>();
            let mut point = PointerEvent::new(
                p.pointer_id() as u64,
                device,
                phase,
                ((precise.precise_x() - left) * dx) as f32,
                ((precise.precise_y() - top) * dy) as f32,
                p.time_stamp(),
            )
            .with_buttons(p.buttons().into());
            if device == Kind::Pen {
                point = point
                    .with_pressure(p.pressure())
                    .with_tilt(p.tilt_x() as f32, p.tilt_y() as f32);
            } else if device == Kind::Touch {
                point = point.with_pressure(p.pressure());
            }
            point
        };
        if phase == Phase::Move
            && coalescing.get().unwrap_or_else(|| {
                let supported = js_sys::Reflect::get(&e, &JsValue::from_str("getCoalescedEvents"))
                    .is_ok_and(|method| method.is_function());
                coalescing.set(Some(supported));
                supported
            })
        {
            let samples = e.get_coalesced_events();
            if samples.length() > 1 {
                let all = samples
                    .iter()
                    .map(|value| sample(value.unchecked_ref()))
                    .collect::<Vec<_>>();
                events.pointer(view, all);
                return;
            }
            if samples.length() == 1 {
                events.pointer(view, sample(samples.get(0).unchecked_ref()));
                return;
            }
        }
        events.pointer(view, sample(&e));
    });
    for name in NAMES {
        canvas.add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())?;
    }
    Ok(Binding {
        target: canvas.clone(),
        listener,
    })
}
