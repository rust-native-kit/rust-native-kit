//! Most elements have a native name. Generic spans cannot be named with
//! aria-label. Keep the outer label and its styles when the accessible
//! name changes or a separate line box clips the visible content.
use rnkit_renderer::{Accessibility, TextStyle};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, Element};

#[derive(Default)]
pub(super) enum Semantics {
    #[default]
    Native,
    Container {
        vertical: bool,
    },
    Text {
        // Clamping must not change a fixed block's own height.
        bounded: bool,
        style: Option<TextStyle>,
        lines: Option<Element>,
        spoken: Option<Element>,
    },
}

impl Semantics {
    pub(super) fn visible<'a>(&'a self, element: &'a Element) -> &'a Element {
        match self {
            Self::Text {
                lines: Some(inner), ..
            } => inner,
            _ => element,
        }
    }

    pub(super) fn line_box<'a>(
        &'a mut self,
        document: &Document,
        element: &'a Element,
    ) -> Result<&'a Element, JsValue> {
        let Self::Text { lines, style, .. } = self else {
            return Ok(element);
        };
        if lines.is_none() {
            let span = document.create_element("span")?;
            span.set_attribute("style", "display:block")?;
            super::typography::move_lines(element.unchecked_ref(), span.unchecked_ref(), *style)?;
            while let Some(child) = element.first_child() {
                span.append_child(&child)?;
            }
            element.append_child(&span)?;
            *lines = Some(span);
        }
        Ok(lines.as_ref().unwrap())
    }

    fn name_text(
        &mut self,
        document: &Document,
        element: &Element,
        name: &str,
    ) -> Result<(), JsValue> {
        if name.is_empty() {
            if let Self::Text {
                lines,
                spoken,
                bounded,
                style,
            } = self
                && let Some(override_node) = spoken.take()
                && let Some(visible) = lines
            {
                element.remove_child(&override_node)?;
                if *bounded && style.is_some_and(|s| s.most_lines() > 1) {
                    // A height-constrained label still needs its line clamp.
                    visible.remove_attribute("aria-hidden")?;
                } else {
                    // Restore the original text node and its line styles.
                    // The name may have changed after the last style update.
                    while let Some(child) = visible.first_child() {
                        element.insert_before(&child, Some(visible))?;
                    }
                    element.remove_child(visible)?;
                    *lines = None;
                    super::typography::set_lines(
                        element.unchecked_ref(),
                        style.unwrap_or_default(),
                        None,
                    )?;
                }
            }
            return Ok(());
        }
        let visible = self.line_box(document, element)?;
        visible.set_attribute("aria-hidden", "true")?;
        let Self::Text { spoken, .. } = self else {
            unreachable!()
        };
        if let Some(node) = spoken {
            node.set_text_content(Some(name));
            return Ok(());
        }
        let node = document.create_element("span")?;
        node.set_attribute(
            "style",
            "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0;pointer-events:none;user-select:none",
        )?;
        node.set_text_content(Some(name));
        element.append_child(&node)?;
        *spoken = Some(node);
        Ok(())
    }

    pub(super) fn apply(
        &mut self,
        document: &Document,
        element: &Element,
        info: &Accessibility,
    ) -> Result<(), JsValue> {
        if info.heading > 0 {
            element.set_attribute("role", "heading")?;
            element.set_attribute("aria-level", &info.heading.to_string())?;
        }
        if let Some(name) = &info.label {
            if info.heading == 0 && matches!(self, Self::Text { .. }) {
                self.name_text(document, element, name)?;
            } else {
                if matches!(self, Self::Container { .. }) {
                    if name.is_empty() {
                        element.remove_attribute("role")?;
                    } else {
                        element.set_attribute("role", "group")?;
                    }
                }
                attribute(element, "aria-label", name)?;
            }
        }
        if let Some(value) = &info.hint {
            attribute(element, "aria-description", value)?;
        }
        if let Some(value) = &info.identifier {
            attribute(element, "data-testid", value)?;
        }
        Ok(())
    }
}

fn attribute(element: &Element, name: &str, value: &str) -> Result<(), JsValue> {
    if value.is_empty() {
        element.remove_attribute(name)
    } else {
        element.set_attribute(name, value)
    }
}
