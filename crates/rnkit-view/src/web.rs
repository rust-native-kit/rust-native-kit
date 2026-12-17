//! Portable declarations. The closure runs only for browser builds.
use super::{Hook, NativeHook};

#[doc(hidden)]
pub enum WebProperty {
    Class(String),
    Toggle(String, bool),
    Attribute(String, String),
    Css(String, String),
}

#[derive(Default)]
pub struct WebOptions {
    pub(crate) hooks: Vec<NativeHook>,
}

impl WebOptions {
    /// Append whitespace-separated classes to the real element.
    pub fn class(mut self, names: impl Into<String>) -> Self {
        self.hooks
            .push(NativeHook::Once(Hook::new(WebProperty::Class(
                names.into(),
            ))));
        self
    }

    /// Toggle one class token without replacing other, externally managed classes.
    pub fn class_if(mut self, name: impl Into<String>, read: impl Fn() -> bool + 'static) -> Self {
        let name = name.into();
        assert!(
            !name.is_empty() && !name.chars().any(char::is_whitespace),
            "expected one class token"
        );
        self.hooks.push(NativeHook::bound(read, move |enabled| {
            Hook::new(WebProperty::Toggle(name.clone(), *enabled))
        }));
        self
    }

    /// Set a trusted attribute on the browser element.
    pub fn attr(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.hooks
            .push(NativeHook::Once(Hook::new(WebProperty::Attribute(
                name.into(),
                value.into(),
            ))));
        self
    }

    /// Bind a string attribute, for example an accessible label or data attribute.
    pub fn attr_by<T: Into<String> + PartialEq + Clone + 'static>(
        self,
        name: impl Into<String>,
        read: impl Fn() -> T + 'static,
    ) -> Self {
        self.bind(name.into(), read, WebProperty::Attribute)
    }

    /// Set an inline property, including custom properties such as --accent.
    pub fn css(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.hooks.push(NativeHook::Once(Hook::new(WebProperty::Css(
            name.into(),
            value.into(),
        ))));
        self
    }

    /// Subscribe just this property to a changing value.
    pub fn css_by<T: Into<String> + PartialEq + Clone + 'static>(
        self,
        name: impl Into<String>,
        read: impl Fn() -> T + 'static,
    ) -> Self {
        self.bind(name.into(), read, WebProperty::Css)
    }

    fn bind<T: Into<String> + PartialEq + Clone + 'static>(
        mut self,
        name: String,
        read: impl Fn() -> T + 'static,
        property: fn(String, String) -> WebProperty,
    ) -> Self {
        self.hooks.push(NativeHook::bound(read, move |value| {
            Hook::new(property(name.clone(), (*value).clone().into()))
        }));
        self
    }
}
