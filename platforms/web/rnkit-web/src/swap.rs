//! An app's own page transition. Pages on the web change at once otherwise.
use super::*;
use js_sys::{Array, Function, Object, Reflect};
use rnkit_renderer::{Curve, PageMotion, PagePose};
use std::cell::RefCell;

struct Running {
    deck: HtmlElement,
    cover: HtmlElement,
    overflow: String,
    played: RefCell<Vec<JsValue>>,
}
impl Running {
    // Runs again without effect after the pages came to rest.
    fn finish(&self) {
        for animation in self.played.take() {
            if let Ok(cancel) = method(&animation, "cancel") {
                let _ = cancel.call0(&animation);
            }
        }
        if self.cover.parent_node().is_some() {
            self.cover.remove();
            let _ = self.deck.style().set_property("overflow", &self.overflow);
        }
    }
}

/// A copy stands in for the old page, whose own elements are hidden or gone.
pub(super) struct Swap {
    pub deck: ViewId,
    motion: PageMotion,
    back: bool,
    running: Rc<Running>,
}

impl Swap {
    pub fn capture(
        id: ViewId,
        deck: &Element,
        page: &Element,
        motion: PageMotion,
        back: bool,
    ) -> Option<Self> {
        let deck = deck.dyn_ref::<HtmlElement>()?.clone();
        let cover = page.clone_node_with_deep(true).ok()?;
        let cover = cover.dyn_into::<HtmlElement>().ok()?;
        for (name, value) in [
            ("inert", ""),
            ("aria-hidden", "true"),
            ("data-rnkit-cover", ""),
        ] {
            cover.set_attribute(name, value).ok()?;
        }
        cover.style().set_property("pointer-events", "none").ok()?;
        deck.append_child(&cover).ok()?;
        copy(page, &cover);
        let overflow = deck.style().get_property_value("overflow").ok()?;
        deck.style().set_property("overflow", "clip").ok()?;
        let running = Rc::new(Running {
            deck,
            cover,
            overflow,
            played: RefCell::default(),
        });
        Some(Self {
            deck: id,
            motion,
            back,
            running,
        })
    }

    pub fn play(self, page: &Element) -> Result<Playing, JsValue> {
        let run = &self.running;
        if !self.back {
            // The new page moves over the old one.
            run.deck
                .insert_before(&run.cover, run.deck.first_child().as_ref())?;
        }
        let (arrive, leave) = self.motion.poses(self.back);
        let rtl = web_sys::window()
            .and_then(|w| w.get_computed_style(&run.deck).ok().flatten())
            .and_then(|css| css.get_property_value("direction").ok())
            .is_some_and(|direction| direction == "rtl");
        let first = animate(page, arrive, PagePose::REST, &self.motion, rtl)?;
        let last = animate(&run.cover, PagePose::REST, leave, &self.motion, rtl)?;
        let weak = Rc::downgrade(run);
        let done = Closure::once_into_js(move || {
            if let Some(run) = weak.upgrade() {
                run.finish();
            }
        });
        Reflect::set(&last, &"onfinish".into(), &done)?;
        run.played.replace(vec![first, last]);
        Ok(Playing(self.running))
    }
}

/// Keeps a transition alive. Dropping it, as for a faster change, ends it.
pub(super) struct Playing(Rc<Running>);
impl Drop for Playing {
    fn drop(&mut self) {
        self.0.finish()
    }
}

fn method(target: &JsValue, name: &str) -> Result<Function, JsValue> {
    Reflect::get(target, &name.into())?.dyn_into()
}

fn animate(
    element: &Element,
    from: PagePose,
    to: PagePose,
    motion: &PageMotion,
    rtl: bool,
) -> Result<JsValue, JsValue> {
    let object = |entries: &[(&str, JsValue)]| -> Result<Object, JsValue> {
        let object = Object::new();
        for (key, value) in entries {
            Reflect::set(&object, &(*key).into(), value)?;
        }
        Ok(object)
    };
    let side = if rtl { -100.0 } else { 100.0 };
    let frame = |pose: PagePose| {
        let (x, y, scale) = (pose.x * side, pose.y * 100.0, pose.scale);
        object(&[
            (
                "transform",
                format!("translate({x}%, {y}%) scale({scale})").into(),
            ),
            ("opacity", pose.opacity.into()),
        ])
    };
    let custom;
    let easing = match motion.curve() {
        Curve::Linear => "linear",
        Curve::Bezier => {
            let [a, b, c, d] = motion.animation.control_points();
            custom = format!("cubic-bezier({a},{b},{c},{d})");
            custom.as_str()
        }
        Curve::EaseIn => "ease-in",
        Curve::EaseOut => "ease-out",
        Curve::EaseInOut => "ease-in-out",
        Curve::Spring => "cubic-bezier(0.16, 1.26, 0.33, 1)",
    };
    let options = object(&[
        ("duration", motion.animation.duration().into()),
        ("delay", motion.animation.delay().into()),
        ("easing", easing.into()),
        ("fill", "both".into()),
    ])?;
    let frames = Array::of2(&frame(from)?.into(), &frame(to)?.into());
    method(element, "animate")?.call2(element, &frames, &options)
}

// A clone loses drawings, scroll positions and typed text.
fn copy(from: &Element, to: &Element) {
    to.remove_attribute("data-testid").ok();
    to.remove_attribute("id").ok();
    if from.scroll_top() != 0 || from.scroll_left() != 0 {
        to.set_scroll_top(from.scroll_top());
        to.set_scroll_left(from.scroll_left());
    }
    if let (Some(a), Some(b)) = (
        from.dyn_ref::<web_sys::HtmlCanvasElement>(),
        to.dyn_ref::<web_sys::HtmlCanvasElement>(),
    ) && a.width() > 0
        && a.height() > 0
        && let Ok(Some(context)) = b.get_context("2d")
        && let Ok(context) = context.dyn_into::<web_sys::CanvasRenderingContext2d>()
    {
        let _ = context.draw_image_with_html_canvas_element(a, 0.0, 0.0);
    } else if let (Some(a), Some(b)) = (
        from.dyn_ref::<HtmlInputElement>(),
        to.dyn_ref::<HtmlInputElement>(),
    ) {
        b.set_value(&a.value());
    } else if let (Some(a), Some(b)) = (
        from.dyn_ref::<HtmlTextAreaElement>(),
        to.dyn_ref::<HtmlTextAreaElement>(),
    ) {
        b.set_value(&a.value());
    }
    let (a, b) = (from.children(), to.children());
    for i in 0..a.length() {
        if let (Some(a), Some(b)) = (a.item(i), b.item(i)) {
            copy(&a, &b);
        }
    }
}
