//! The pull to load again. Android has no such gesture of its own: a layout
//! of AndroidX goes around the scroll view. A small Kotlin class in the
//! extension of this package makes it, and the two sides speak through the
//! interfaces of the platform.
use rnkit_android_sdk::{
    Env, Global, ObjectArray, Reference,
    android::view::View,
    java::{
        lang::{Boolean, Class, Object, Runnable},
        util::function::{BiFunction, Consumer},
    },
};

/// The layout around one scroll view. It is what the parent of the scroll
/// view holds and places.
pub(crate) struct Refresh {
    outer: Global<View>,
}
impl Refresh {
    /// None in a host of its own that left the extension out: the scroll
    /// view then stays as it is, without a pull.
    pub(crate) fn around(env: Env<'_>, scroll: &View, pulled: &Runnable) -> Option<Self> {
        let class = scroll
            .get_context()?
            .get_class_loader()?
            .load_class("dev.rnkit.RnkitRefresh")
            .ok()??;
        let make = class
            .get_constructor(ObjectArray::<Class>::new(env, 0))
            .ok()??
            .new_instance(ObjectArray::<Object>::new(env, 0))
            .ok()??
            .as_any()
            .cast::<BiFunction>()?;
        let outer = make
            .apply(scroll.upcast::<Object>(), pulled.upcast::<Object>())?
            .as_any()
            .cast::<View>()?;
        Some(Self {
            outer: outer.global(),
        })
    }
    pub(crate) fn view<'env>(&'env self, env: Env<'env>) -> &'env View {
        self.outer.get(env)
    }
    /// Show that the content loads, or end it.
    pub(crate) fn show(&self, env: Env<'_>, on: bool) {
        if let (Some(layout), Some(value)) = (
            self.outer.get(env).as_any().cast::<Consumer>(),
            Boolean::value_of_boolean(env, on),
        ) {
            layout.accept(value.upcast::<Object>());
        }
    }
}
