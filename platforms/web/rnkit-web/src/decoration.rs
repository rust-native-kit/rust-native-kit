//! Inset stroke and gradient live on the same DOM element as the content.
use rnkit_renderer::{Decoration, GradientDirection};
use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

pub(super) fn apply(node: &HtmlElement, layers: Decoration) -> Result<(), JsValue> {
    let css = node.style();
    css.set_property("border-radius", &format!("{}px", layers.radius))?;
    let fill = if let Some(g) = layers.gradient {
        let side = match g.direction {
            GradientDirection::Down => "bottom",
            GradientDirection::Right => "right",
            GradientDirection::DownRight => "bottom right",
            GradientDirection::UpRight => "top right",
        };
        format!(
            "linear-gradient(to {side}, #{:06x}, #{:06x})",
            g.from.argb() & 0xffffff,
            g.to.argb() & 0xffffff
        )
    } else if let Some(c) = layers.fill {
        format!("#{:06x}", c.argb() & 0xffffff)
    } else {
        "transparent".into()
    };
    css.set_property("background", &fill)?;
    css.set_property("overflow", if layers.clip { "clip" } else { "visible" })?;
    // The stroke's space already belongs to the logical padding. An inset
    // shadow keeps the content box and CSS border measurements unchanged.
    let mut effects = String::new();
    if let Some((width, color)) = layers.border {
        effects = format!("inset 0 0 0 {width}px #{:06x}", color.argb() & 0xffffff);
    }
    if layers.elevation > 0 {
        use std::fmt::Write;
        let z = f32::from(layers.elevation);
        if !effects.is_empty() {
            effects.push_str(", ");
        }
        write!(effects, "0 {}px {}px rgba(0, 0, 0, 0.18)", z * 0.5, z * 1.6).unwrap();
    }
    css.set_property(
        "box-shadow",
        if effects.is_empty() { "none" } else { &effects },
    )
}
