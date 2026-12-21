use super::Prop;
use super::{Attributes, IntoLength, Node, SizeExt, SurfaceExt, View};
use rnkit_layout::{Alignment, Insets, Point};

/// One direct child of an overlay. Placement is metadata on the child's
/// first real control, even when the declaration crosses component scopes.
pub struct Layer {
    #[doc(hidden)]
    pub node: Node,
    #[doc(hidden)]
    pub placement: Option<Alignment>,
    #[doc(hidden)]
    pub insets: Insets,
    #[doc(hidden)]
    pub translation: Option<Prop<Point>>,
}

impl<V: View> From<V> for Layer {
    fn from(view: V) -> Self {
        Self {
            node: view.into_node(),
            placement: None,
            insets: Insets::default(),
            translation: None,
        }
    }
}

impl Layer {
    pub(crate) fn at(mut self, placement: Alignment) -> Self {
        self.placement = Some(placement);
        self
    }

    pub fn inset(self) -> InsetLayer {
        InsetLayer(self)
    }

    /// Add a physical translation. Positive x is right and positive y is down.
    #[must_use]
    pub fn offset(mut self, x: impl Into<f64>, y: impl Into<f64>) -> Self {
        let delta = Point::new(x, y);
        self.translation = Some(match self.translation {
            None => Prop::Fixed(delta),
            Some(Prop::Fixed(previous)) => Prop::Fixed(previous + delta),
            Some(Prop::Dynamic(read)) => Prop::Dynamic(Box::new(move || read() + delta)),
        });
        self
    }

    #[must_use]
    pub fn offset_by<P: Into<Point>>(mut self, read: impl Fn() -> P + 'static) -> Self {
        let previous = self.translation.take();
        self.translation = Some(Prop::Dynamic(Box::new(move || {
            let delta = read().into();
            match &previous {
                None => delta,
                Some(Prop::Fixed(p)) => *p + delta,
                Some(Prop::Dynamic(f)) => f() + delta,
            }
        })));
        self
    }
}

/// Edge selection after `.inset()`. Repeated edges replace the previous value.
#[must_use]
pub struct InsetLayer(Layer);

impl From<InsetLayer> for Layer {
    fn from(value: InsetLayer) -> Self {
        value.0
    }
}

impl InsetLayer {
    pub fn start(mut self, length: u16) -> Self {
        self.0.insets.start = length;
        self
    }
    pub fn top(mut self, length: u16) -> Self {
        self.0.insets.top = length;
        self
    }
    pub fn end(mut self, length: u16) -> Self {
        self.0.insets.end = length;
        self
    }
    pub fn bottom(mut self, length: u16) -> Self {
        self.0.insets.bottom = length;
        self
    }

    #[must_use]
    pub fn offset(self, x: impl Into<f64>, y: impl Into<f64>) -> Layer {
        self.0.offset(x, y)
    }
    #[must_use]
    pub fn offset_by<P: Into<Point>>(self, read: impl Fn() -> P + 'static) -> Layer {
        self.0.offset_by(read)
    }
}

/// A native container that measures its children together in the same space.
/// Later children paint in front. The default alignment is center.
#[must_use]
pub struct Overlay {
    children: Vec<Layer>,
    alignment: Alignment,
    attributes: Attributes,
}

/// Center a design of the given size in a bounded parent. Scale its entire
/// subtree together without making the original design size a layout minimum.
/// Put padding on the parent and apply motion to the content.
#[cfg_attr(debug_assertions, track_caller)]
pub fn fit_box(width: u16, height: u16, content: impl View) -> Overlay {
    assert!(
        width > 0 && height > 0,
        "fit_box needs a positive design size"
    );
    let child = Overlay::new(vec![content.into()]).dimensions(width, height);
    let mut outer = Overlay::new(vec![child.into()]).fill();
    outer.attributes.layout.fit = Some((width, height));
    outer
}

impl Overlay {
    #[doc(hidden)]
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new(children: Vec<Layer>) -> Self {
        Self {
            children,
            alignment: Alignment::Center,
            attributes: Attributes::at_caller(),
        }
    }

    /// On the window's outermost stack, let the software keyboard cover the
    /// bottom of the page instead of resizing it. The default is false.
    /// Keep editable controls above the keyboard when enabling this.
    #[must_use = "return the configured root stack to apply the keyboard setting"]
    pub fn keyboard_overlay(mut self, enabled: impl Fn() -> bool + 'static) -> Self {
        if !cfg!(any(
            target_os = "ios",
            target_os = "android",
            rnkit_vm_guest
        )) {
            return self;
        }
        self.attributes
            .native
            .push(crate::attributes::NativeHook::bound(enabled, |enabled| {
                rnkit_core::Hook::new(rnkit_layout::KeyboardOverlay(*enabled))
            }));
        self
    }

    /// Default placement for all children without an explicit `at`.
    pub fn align(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Inset all layers without replacing them when the bound value changes.
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.set_padding(value.into_length());
        self
    }

    pub fn child(mut self, child: impl Into<Layer>) -> Self {
        self.children.push(child.into());
        self
    }
}

impl SizeExt for Overlay {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}

impl SurfaceExt for Overlay {}

impl View for Overlay {
    fn into_node(mut self) -> Node {
        self.attributes.decorate();
        Node::Overlay {
            children: self.children,
            alignment: self.alignment,
            attributes: self.attributes,
        }
    }
}

/// Place children back to front, using native sizing and alignment.
#[macro_export]
macro_rules! stack {
    ($($child:expr),* $(,)?) => {
        $crate::Overlay::new(::std::vec![$($crate::Layer::from($child)),*])
    };
}
