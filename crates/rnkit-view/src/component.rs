//! Modifiers on a scoped component apply to its root control without a wrapper.
use super::{Attributes, Boundary, Node, SizeExt, View};

struct Component<F> {
    name: &'static str,
    build: F,
    overrides: Option<Box<Overrides>>,
}

#[derive(Default)]
struct Overrides {
    properties: Attributes,
    reset_width: bool,
    reset_height: bool,
}

impl Overrides {
    fn apply(self, inner: &mut Attributes) {
        let layout = self.properties.layout;
        if self.reset_width || layout.fill_width || layout.fixed_width || layout.min_width != 0 {
            inner.layout.fill_width = layout.fill_width;
            inner.layout.fixed_width = layout.fixed_width;
            inner.layout.min_width = layout.min_width;
        }
        if self.reset_height || layout.fill_height || layout.fixed_height || layout.min_height != 0
        {
            inner.layout.fill_height = layout.fill_height;
            inner.layout.fixed_height = layout.fixed_height;
            inner.layout.min_height = layout.min_height;
        }
        inner.layout.max_width = layout.max_width.or(inner.layout.max_width);
        inner.layout.max_height = layout.max_height.or(inner.layout.max_height);
        inner.layout.aspect = layout.aspect.or(inner.layout.aspect);
        inner.layout.passive |= layout.passive;
        inner.intrinsic |= self.properties.intrinsic;
        inner.native.extend(self.properties.native);
    }
}

impl<F: FnOnce() -> V + 'static, V: View> SizeExt for Component<F> {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self
            .overrides
            .get_or_insert_with(Default::default)
            .properties
    }
    fn min_width(mut self, length: u16) -> Self {
        let o = self.overrides.get_or_insert_with(Default::default);
        o.reset_width = true;
        o.properties.layout.fill_width = false;
        o.properties.layout.fixed_width = false;
        o.properties.layout.min_width = length;
        self
    }
    fn min_height(mut self, length: u16) -> Self {
        let o = self.overrides.get_or_insert_with(Default::default);
        o.reset_height = true;
        o.properties.layout.fill_height = false;
        o.properties.layout.fixed_height = false;
        o.properties.layout.min_height = length;
        self
    }
}

impl<F: FnOnce() -> V + 'static, V: View> View for Component<F> {
    fn into_node(self) -> Node {
        let build = self.build;
        // Unmodified components need only the original deferred builder.
        let build: Box<dyn FnOnce(rnkit_lifecycle::Dismiss) -> Node> = match self.overrides {
            None => Box::new(move |_| build().into_node()),
            Some(overrides) => Box::new(move |_| {
                build()
                    .into_node()
                    .map_attributes(move |attrs| overrides.apply(attrs))
            }),
        };
        Node::Scope {
            kind: Boundary::Component,
            name: self.name,
            build,
        }
    }
}

#[doc(hidden)]
pub fn component<V: View>(name: &'static str, build: impl FnOnce() -> V + 'static) -> impl SizeExt {
    Component {
        name,
        build,
        overrides: None,
    }
}
