//! Use DOM text and its accessible name even when only part is visible.
use rnkit_renderer::{Position, TextAlign, TextStyle};
use wasm_bindgen::JsValue;
use web_sys::HtmlElement;

pub(super) fn face(
    label: &HtmlElement,
    style: TextStyle,
    previous: Option<TextStyle>,
) -> Result<(), JsValue> {
    let css = label.style();
    if previous.is_none_or(|old| old.size != style.size) {
        css.set_property(
            "font-size",
            &format!("{}rem", f32::from(style.size.max(1)) / 16.),
        )?;
    }
    if previous.is_none_or(|old| old.weight != style.weight) {
        css.set_property("font-weight", &(style.weight as u16).to_string())?;
    }
    Ok(())
}

pub(super) fn apply(
    label: &HtmlElement,
    inner: &HtmlElement,
    style: TextStyle,
    previous: Option<TextStyle>,
) -> Result<(), JsValue> {
    face(label, style, previous)?;
    let css = label.style();
    if previous.is_none_or(|old| old.alignment != style.alignment) {
        css.set_property(
            "text-align",
            match style.alignment {
                TextAlign::Start => "start",
                TextAlign::Center => "center",
                TextAlign::End => "end",
            },
        )?;
    }
    if previous.is_none_or(|old| old.vertical != style.vertical) {
        css.set_property(
            "align-content",
            match style.vertical {
                Position::Start => "start",
                Position::Center => "safe center",
                Position::End => "safe end",
            },
        )?;
    }
    if previous
        .is_none_or(|old| old.most_lines() != style.most_lines() || old.truncate != style.truncate)
    {
        set_lines(inner, style, previous)?;
    }
    Ok(())
}

// Some labels acquire a nested span after their first style update, for
// example on adding a spoken name. Move clipping exactly once. Font and
// horizontal alignment are inherited. The outer box owns vertical alignment.
pub(super) fn move_lines(
    outer: &HtmlElement,
    inner: &HtmlElement,
    previous: Option<TextStyle>,
) -> Result<(), JsValue> {
    let css = outer.style();
    css.remove_property("white-space")?;
    css.remove_property("overflow")?;
    if let Some(style) = previous {
        css.remove_property("overflow-wrap")?;
        css.remove_property("text-overflow")?;
        if style.most_lines() > 1 && style.truncate {
            css.remove_property("-webkit-box-orient")?;
            css.remove_property("-webkit-line-clamp")?;
            css.set_property("display", "block")?;
        } else if style.most_lines() > 1 {
            css.remove_property("max-height")?;
        }
    }
    set_lines(inner, previous.unwrap_or_default(), None)
}

pub(super) fn set_lines(
    inner: &HtmlElement,
    style: TextStyle,
    previous: Option<TextStyle>,
) -> Result<(), JsValue> {
    let css = inner.style();
    let single = style.most_lines() == 1;
    let clipped = style.most_lines() > 0;
    let clamp = style.truncate && style.most_lines() > 1;
    css.set_property("white-space", if single { "nowrap" } else { "pre-wrap" })?;
    css.set_property("overflow-wrap", if single { "normal" } else { "anywhere" })?;
    css.set_property("overflow", if clipped { "hidden" } else { "visible" })?;
    css.set_property(
        "text-overflow",
        if single && style.truncate {
            "ellipsis"
        } else {
            "clip"
        },
    )?;
    // Line limits apply to the line box. Changing the limit must preserve
    // any explicit height on the outer label and clear the previous clamp.
    if clamp {
        css.set_property("display", "-webkit-box")?;
        css.set_property("-webkit-box-orient", "vertical")?;
        css.set_property("-webkit-line-clamp", &style.most_lines().to_string())?;
    } else if previous.is_some_and(|old| old.truncate && old.most_lines() > 1) {
        css.set_property("display", "block")?;
        css.remove_property("-webkit-box-orient")?;
        css.remove_property("-webkit-line-clamp")?;
    }
    if style.most_lines() > 1 && !clamp {
        css.set_property("max-height", &format!("{}lh", style.most_lines()))?;
    } else if previous.is_some_and(|old| old.most_lines() > 1 && !old.truncate) {
        css.remove_property("max-height")?;
    }
    Ok(())
}
