use super::{Action, Attributes, IntoEnabled, IntoText, Node, Prop, SizeExt, SurfaceExt, View};

/// Transient interaction state. An activation is delivered separately through on_press.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct PressState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
}

#[doc(hidden)]
pub struct PressContent {
    pub child: Node,
    pub change: Option<Box<dyn Fn(PressState)>>,
}

#[must_use]
pub struct Pressable {
    label: Prop<String>,
    content: Box<PressContent>,
    attributes: Attributes,
    enabled: Prop<bool>,
    press: Option<Box<dyn Fn()>>,
}

/// One accessible action with custom visual content. Give independent controls
/// their own place next to the action, outside its non-interactive content.
///
/// # Panics
/// Mounting a button, pressable, text field or scroll view inside it panics.
/// Native extensions must also supply non-interactive content.
#[cfg_attr(debug_assertions, track_caller)]
pub fn pressable(label: impl IntoText, content: impl View) -> Pressable {
    Pressable {
        label: label.into_text(),
        content: Box::new(PressContent {
            child: content.into_node(),
            change: None,
        }),
        attributes: Attributes::at_caller(),
        enabled: Prop::Fixed(true),
        press: None,
    }
}

impl Pressable {
    pub fn enabled(mut self, enabled: impl IntoEnabled) -> Self {
        self.enabled = enabled.into_enabled();
        self
    }

    /// Reports only changes. Releasing, cancelling or disabling clears the press.
    pub fn on_interaction(mut self, change: impl Fn(PressState) + 'static) -> Self {
        self.content.change = Some(Box::new(change));
        self
    }

    /// Runs on a completed native activation, including keyboard and accessibility.
    pub fn on_press<A: Action>(mut self, action: impl Fn() -> A + 'static) -> Self {
        self.press = Some(Box::new(move || action().execute()));
        self
    }
}
impl SizeExt for Pressable {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Pressable {}
impl View for Pressable {
    fn into_node(self) -> Node {
        Node::Button {
            title: self.label,
            custom: Some(self.content),
            enabled: self.enabled,
            press: self.press,
            attributes: self.attributes,
        }
    }
}
