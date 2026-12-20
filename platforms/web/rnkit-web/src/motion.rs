//! CSS owns playback. Updates to unrelated fields leave existing transitions alone.
use rnkit_renderer::{
    Animation, Curve, Motion, MotionProbe, MotionProperty as P, MotionReader, Point,
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CssStyleDeclaration, HtmlElement};

const NAMES: [&str; 5] = [
    "opacity",
    "scale",
    "rotate",
    "--rnkit-motion-x",
    "--rnkit-motion-y",
];

fn register() {
    thread_local! {static REGISTERED: std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
    if REGISTERED.replace(true) {
        return;
    }
    // A second app bundle may already own the registration. Older browsers
    // still display the final offsets if typed custom properties are unavailable.
    let Ok(css) = js_sys::Reflect::get(&js_sys::global(), &"CSS".into()) else {
        return;
    };
    let Some(method) = js_sys::Reflect::get(&css, &"registerProperty".into())
        .ok()
        .and_then(|v| v.dyn_into::<js_sys::Function>().ok())
    else {
        return;
    };
    for name in &NAMES[3..] {
        let options = js_sys::Object::new();
        for (key, value) in [
            ("name", JsValue::from_str(name)),
            ("initialValue", "0px".into()),
            ("syntax", "<length>".into()),
            ("inherits", JsValue::FALSE),
        ] {
            let _ = js_sys::Reflect::set(&options, &key.into(), &value);
        }
        let _ = method.call1(&css, &options);
    }
}

pub(super) struct Transitions {
    rules: [Animation; 5],
    offsets: bool,
    base: String,
    readers: Vec<MotionReader>,
}
impl Transitions {
    pub fn new(element: &HtmlElement) -> Self {
        Self {
            rules: [Animation::instant(); 5],
            readers: Vec::new(),
            offsets: false,
            base: element
                .style()
                .get_property_value("transition")
                .unwrap_or_default(),
        }
    }
    pub fn bind(&mut self, element: &HtmlElement, probe: MotionProbe) {
        let element = element.clone();
        let key = NAMES[probe.property as usize];
        self.readers.push(probe.attach(move || {
            let css = element
                .owner_document()?
                .default_view()?
                .get_computed_style(&element)
                .ok()??;
            let value = css.get_property_value(key).ok()?;
            let scalar = value.split_whitespace().next()?;
            scalar
                .trim_end_matches("px")
                .trim_end_matches("deg")
                .parse()
                .ok()
        }))
    }
    pub fn place(&self, css: &CssStyleDeclaration, p: Point) -> Result<(), JsValue> {
        if self.offsets {
            css.set_property("--rnkit-position-x", &format!("{}px", p.x()))?;
            css.set_property("--rnkit-position-y", &format!("{}px", p.y()))
        } else {
            css.set_property("translate", &format!("{}px {}px", p.x(), p.y()))
        }
    }
    fn prepare_offsets(&mut self, css: &CssStyleDeclaration) -> Result<(), JsValue> {
        if self.offsets {
            return Ok(());
        }
        register();
        let base = css.get_property_value("translate")?;
        let mut values = base.split_whitespace();
        for name in ["--rnkit-position-x", "--rnkit-position-y"] {
            css.set_property(
                name,
                values.next().filter(|v| *v != "none").unwrap_or("0px"),
            )?;
        }
        for name in &NAMES[3..] {
            css.set_property(name, "0px")?
        }
        css.set_property("translate","calc(var(--rnkit-position-x) + var(--rnkit-motion-x)) calc(var(--rnkit-position-y) + var(--rnkit-motion-y))")?;
        self.offsets = true;
        Ok(())
    }
    pub fn apply(&mut self, element: &HtmlElement, m: Motion) -> Result<(), JsValue> {
        let css = element.style();
        let i = m.property as usize;
        if i >= 3 {
            self.prepare_offsets(&css)?
        }
        if self.rules[i] != m.animation {
            self.rules[i] = m.animation;
            let mut parts = Vec::new();
            if !self.base.is_empty() && self.base != "none" {
                parts.push(self.base.clone())
            }
            for (name, rule) in NAMES.iter().zip(self.rules) {
                if rule.is_instant() {
                    continue;
                }
                let custom;
                let ease = match rule.curve() {
                    Curve::Linear => "linear",
                    Curve::Bezier => {
                        let [a, b, c, d] = rule.control_points();
                        custom = format!("cubic-bezier({a},{b},{c},{d})");
                        custom.as_str()
                    }
                    Curve::EaseIn => "ease-in",
                    Curve::EaseOut => "ease-out",
                    Curve::EaseInOut => "ease-in-out",
                    Curve::Spring => "cubic-bezier(0.16, 1.26, 0.33, 1)",
                };
                parts.push(format!(
                    "{name} {}ms {ease} {}ms",
                    rule.duration(),
                    rule.delay()
                ))
            }
            let value = if parts.is_empty() {
                "none".to_owned()
            } else {
                parts.join(", ")
            };
            css.set_property("transition", &value)?;
        }
        let unit = match m.property {
            P::Opacity | P::Scale => "",
            P::Rotation => "deg",
            P::OffsetX | P::OffsetY => "px",
        };
        css.set_property(NAMES[i], &format!("{}{unit}", m.target))
    }
}
