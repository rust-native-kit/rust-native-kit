use crate::{Prop, View};
use rnkit_core::Hook;
use rnkit_layout::Layout;
use rnkit_style::{Color, Paint};
use std::{cell::RefCell, rc::Rc};

/// What a platform adapter does with the object behind a view.
pub enum NativeHook {
    #[doc(hidden)]
    Accessibility(Box<crate::Semantics>),
    /// An attached, typed one-shot command channel.
    Commands(crate::CommandReceiver),
    #[doc(hidden)]
    Motion(Box<crate::Tracks>),
    /// The single child of a deferred region, consumed before host configuration.
    #[doc(hidden)]
    Region(crate::Selector),
    /// Compiled control states stay with the runtime, never serialized as a platform closure.
    ButtonRules(Box<crate::ButtonRules>),
    /// Deferred screen roots, consumed by the window runtime.
    Pages(Box<PageContent>),
    /// Reports which view a placeholder became.
    #[doc(hidden)]
    Slot(PageSlot),
    /// Callbacks stay in the runtime. A standard container installs one input adapter.
    Pointer(Box<rnkit_gesture::Subscriptions>),
    /// Applied once to every platform object that the view gets.
    Once(Hook),
    /// Read like any other property: applied first, then again each time it
    /// returns a hook that is not the one before.
    Bound(Box<dyn Fn() -> Hook>),
}

impl NativeHook {
    /// A hook that follows `value`. `make` wraps one value for the adapter;
    /// an equal value keeps the hook that is already applied.
    pub fn bound<V: PartialEq + 'static>(
        value: impl Fn() -> V + 'static,
        make: impl Fn(Rc<V>) -> Hook + 'static,
    ) -> Self {
        let last: RefCell<Option<(Rc<V>, Hook)>> = RefCell::new(None);
        Self::Bound(Box::new(move || {
            let new = value();
            let mut last = last.borrow_mut();
            if let Some((old, hook)) = &*last
                && **old == new
            {
                return hook.clone();
            }
            let new = Rc::new(new);
            let hook = make(new.clone());
            *last = Some((new, hook.clone()));
            hook
        }))
    }
}

#[derive(Default)]
pub struct Attributes {
    #[doc(hidden)]
    #[cfg(all(feature = "live", debug_assertions))]
    pub caller: Option<&'static std::panic::Location<'static>>,
    pub(crate) layers: Option<Box<crate::decoration::Layers>>,
    pub layout: Layout,
    /// Axes allocated by a live size binding or a weighted parent. These are
    /// known before the first native size is available. Keep this metadata
    /// local to the view tree instead of extending the renderer wire format.
    #[doc(hidden)]
    pub allocated: [bool; 2],
    #[doc(hidden)]
    pub intrinsic: bool,
    /// The app decides here what is clear of the bars of the system.
    pub(crate) places_edges: bool,
    /// A list. Alone on a screen it has no container that keeps it clear.
    #[doc(hidden)]
    pub scrolls: bool,
    /// No container around these pages keeps them clear of the bars.
    #[doc(hidden)]
    pub inset_pages: bool,
    pub foreground: Option<Prop<Color>>,
    pub(crate) background: Option<Prop<Color>>,
    pub(crate) radius: Option<Prop<u16>>,
    /// Opened by the platform adapter, which lends each one the object it
    /// created: after the first properties of the view, before its children.
    pub native: Vec<NativeHook>,
}

impl Attributes {
    #[doc(hidden)]
    pub fn bounded_axes(&self) -> [bool; 2] {
        [
            self.allocated[0] || self.layout.fixed_width || self.layout.fill_width,
            self.allocated[1] || self.layout.fixed_height || self.layout.fill_height,
        ]
    }

    /// Remember the construction site only in developer builds.
    #[doc(hidden)]
    #[cfg_attr(all(debug_assertions, feature = "live"), track_caller)]
    #[inline]
    pub fn at_caller() -> Self {
        Self {
            #[cfg(all(feature = "live", debug_assertions))]
            caller: Some(std::panic::Location::caller()),
            ..Default::default()
        }
    }
    pub fn into_paint(self) -> Option<Prop<Paint>> {
        let Self {
            foreground,
            background,
            radius,
            ..
        } = self;
        // All color and shape reads share one subscription and one native write.
        // Literal styles stay on the allocation-free path.
        fn value<T: Copy>(prop: &Option<Prop<T>>) -> Option<T> {
            prop.as_ref().map(|p| match p {
                Prop::Fixed(v) => *v,
                Prop::Dynamic(read) => read(),
            })
        }
        if foreground.is_none() && background.is_none() {
            return None;
        }
        let radius = background.as_ref().and(radius);
        let dynamic = matches!(background, Some(Prop::Dynamic(_)))
            || matches!(foreground, Some(Prop::Dynamic(_)))
            || matches!(radius, Some(Prop::Dynamic(_)));
        let paint = move || Paint {
            foreground: value(&foreground),
            background: value(&background),
            radius: value(&radius).unwrap_or(0),
        };
        Some(if dynamic {
            Prop::Dynamic(Box::new(paint))
        } else {
            Prop::Fixed(paint())
        })
    }
}

/// A logical length, fixed or bound to state.
pub trait IntoLength {
    fn into_length(self) -> Prop<u16>;
}
impl<T: IntoRadius> IntoLength for T {
    fn into_length(self) -> Prop<u16> {
        self.into_radius()
    }
}

pub trait IntoRadius {
    fn into_radius(self) -> Prop<u16>;
}
impl IntoRadius for u16 {
    fn into_radius(self) -> Prop<u16> {
        Prop::Fixed(self)
    }
}
impl<F: Fn() -> u16 + 'static> IntoRadius for F {
    fn into_radius(self) -> Prop<u16> {
        Prop::Dynamic(Box::new(self))
    }
}

pub trait IntoColor {
    fn into_color(self) -> Prop<Color>;
}

impl IntoColor for Color {
    fn into_color(self) -> Prop<Color> {
        Prop::Fixed(self)
    }
}

impl<F: Fn() -> Color + 'static> IntoColor for F {
    fn into_color(self) -> Prop<Color> {
        Prop::Dynamic(Box::new(self))
    }
}

/// What `background` takes: a color, a token or a closure that returns one,
/// and a color with alpha such as `Color::WHITE.opacity(0.6)`.
pub trait IntoBackground {
    #[doc(hidden)]
    fn paint(self, attributes: &mut Attributes);
}
impl<C: IntoColor> IntoBackground for C {
    fn paint(self, attributes: &mut Attributes) {
        attributes.background = Some(self.into_color());
    }
}
// Every platform can blend the two ends of a gradient. Equal ones are a color.
impl IntoBackground for rnkit_style::Rgba {
    fn paint(self, attributes: &mut Attributes) {
        attributes.set_gradient(crate::IntoGradient::into_gradient(
            rnkit_style::LinearGradient::rgba(self, self),
        ));
    }
}
impl IntoBackground for rnkit_style::Token<rnkit_style::Rgba> {
    fn paint(self, attributes: &mut Attributes) {
        attributes.set_gradient(match crate::Theme::system().bind(self).prop() {
            Prop::Fixed(color) => {
                Prop::Fixed(Some(rnkit_style::LinearGradient::rgba(color, color)))
            }
            Prop::Dynamic(read) => Prop::Dynamic(Box::new(move || {
                let color = read();
                Some(rnkit_style::LinearGradient::rgba(color, color))
            })),
        });
    }
}

/// Applied directly to the existing control, without a wrapper view.
pub trait SizeExt: View + Sized {
    #[doc(hidden)]
    fn attributes(&mut self) -> &mut Attributes;
    /// Bind a timeline to selected properties before the view is mounted.
    fn handle(&mut self) -> rnkit_animation::ViewHandle {
        self.attributes().motion().handle()
    }
    fn opacity(mut self, value: impl crate::IntoScalar) -> Self {
        self.attributes()
            .motion()
            .set(rnkit_animation::Property::Opacity, value);
        self
    }
    fn scale(mut self, value: impl crate::IntoScalar) -> Self {
        self.attributes()
            .motion()
            .set(rnkit_animation::Property::Scale, value);
        self
    }
    fn rotation(mut self, value: impl crate::IntoScalar) -> Self {
        self.attributes()
            .motion()
            .set(rnkit_animation::Property::Rotation, value);
        self
    }
    fn offset_x(mut self, value: impl crate::IntoScalar) -> Self {
        self.attributes()
            .motion()
            .set(rnkit_animation::Property::OffsetX, value);
        self
    }
    fn offset_y(mut self, value: impl crate::IntoScalar) -> Self {
        self.attributes()
            .motion()
            .set(rnkit_animation::Property::OffsetY, value);
        self
    }
    fn animation(mut self, rule: rnkit_animation::Animation) -> Self {
        self.attributes().motion().animate(rule);
        self
    }

    /// Reuse an ordinary Rust function for a view's common styling.
    #[must_use]
    fn style(self, apply: impl FnOnce(Self) -> Self) -> Self {
        apply(self)
    }

    /// Configure the browser element from a shared view declaration.
    /// Other targets type-check the closure without calling or storing it.
    #[must_use]
    fn web(self, configure: impl FnOnce(crate::WebOptions) -> crate::WebOptions) -> Self {
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        {
            let mut view = self;
            view.attributes()
                .native
                .extend(configure(Default::default()).hooks);
            view
        }
        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        {
            drop(configure);
            self
        }
    }

    /// Stretch across the bounded width of a native parent. Use grow to
    /// share the main axis of a row with siblings.
    #[must_use]
    fn fill_width(mut self) -> Self {
        self.attributes().layout.stretch_width();
        self
    }

    /// Stretch across the bounded height of a native parent. Use grow to
    /// share the main axis of a column with siblings.
    #[must_use]
    fn fill_height(mut self) -> Self {
        self.attributes().layout.stretch_height();
        self
    }

    /// Cap this view within its parent. Combine with fill_width to center a reading column.
    #[must_use]
    fn max_width(mut self, value: u16) -> Self {
        self.attributes().layout.max_width = Some(value);
        self
    }

    /// Limit the measured height without reading the window size.
    #[must_use]
    fn max_height(mut self, value: u16) -> Self {
        self.attributes().layout.max_height = Some(value);
        self
    }

    /// Prefer this width to height ratio, subject to the parent's bounds.
    #[must_use]
    fn aspect_ratio(mut self, width: u16, height: u16) -> Self {
        assert!(
            width > 0 && height > 0,
            "aspect ratio requires two positive lengths"
        );
        self.attributes().layout.aspect = Some((width, height));
        self
    }

    /// Allow pointer events to pass through a decorative subtree.
    #[must_use]
    fn hit_test(mut self, enabled: bool) -> Self {
        self.attributes().layout.passive = !enabled;
        self
    }

    /// Keep intrinsic container sizing even at a window or page boundary.
    /// Explicit widths, heights and fill modifiers still apply.
    #[must_use]
    fn intrinsic(mut self) -> Self {
        self.attributes().intrinsic = true;
        self
    }

    /// Stretch along both bounded axes without measuring the window in Rust.
    #[must_use]
    fn fill(self) -> Self {
        self.fill_width().fill_height()
    }

    /// Override the intrinsic width in logical units. A later min_width
    /// returns the axis to native measurement.
    #[must_use]
    fn width(mut self, value: u16) -> Self {
        let layout = &mut self.attributes().layout;
        layout.min_width = value;
        layout.fill_width = false;
        layout.fixed_width = true;
        self
    }

    #[must_use]
    fn height(mut self, value: u16) -> Self {
        let layout = &mut self.attributes().layout;
        layout.min_height = value;
        layout.fill_height = false;
        layout.fixed_height = true;
        self
    }

    #[must_use]
    fn bind_width(mut self, read: impl Fn() -> u16 + 'static) -> Self {
        if !rnkit_layout::LIVE_SIZING {
            return self.width(read());
        }
        let attrs = self.attributes();
        attrs.allocated[0] = true;
        attrs.layout.min_width = 0;
        attrs.layout.fixed_width = false;
        attrs.layout.fill_width = false;
        attrs.native.push(NativeHook::bound(read, |w| {
            Hook::new(rnkit_layout::BoundSize {
                width: *w,
                height: None,
            })
        }));
        self
    }
    /// Update both axes in one native transaction. Hosts without live sizing
    /// read the initial values at mount. Key the region by size on those hosts.
    #[must_use]
    fn bind_dimensions(mut self, read: impl Fn() -> (u16, u16) + 'static) -> Self {
        if !rnkit_layout::LIVE_SIZING {
            let (w, h) = read();
            return self.dimensions(w, h);
        }
        let attrs = self.attributes();
        attrs.allocated = [true; 2];
        attrs.layout.min_width = 0;
        attrs.layout.min_height = 0;
        attrs.layout.fixed_width = false;
        attrs.layout.fixed_height = false;
        attrs.layout.fill_width = false;
        attrs.layout.fill_height = false;
        attrs.native.push(NativeHook::bound(read, |size| {
            Hook::new(rnkit_layout::BoundSize {
                width: size.0,
                height: Some(size.1),
            })
        }));
        self
    }
    #[must_use]
    fn dimensions(self, width: u16, height: u16) -> Self {
        self.width(width).height(height)
    }

    #[must_use]
    fn size(self, side: u16) -> Self {
        self.dimensions(side, side)
    }

    #[must_use]
    fn min_width(mut self, value: u16) -> Self {
        self.attributes().layout.fill_width = false;
        self.attributes().layout.fixed_width = false;
        self.attributes().layout.min_width = value;
        self
    }

    #[must_use]
    fn min_height(mut self, value: u16) -> Self {
        self.attributes().layout.fill_height = false;
        self.attributes().layout.fixed_height = false;
        self.attributes().layout.min_height = value;
        self
    }
}

/// Background decoration on containers and buttons. The button keeps its
/// platform input, keyboard and accessibility behavior.
pub trait SurfaceExt: SizeExt {
    /// Let the content of this screen reach under the clock and the other bars
    /// of the system. Use it on the outer container of the screen.
    #[must_use]
    fn edge_to_edge(mut self) -> Self {
        crate::screen::take_edges();
        self.attributes().places_edges = true;
        self
    }
    #[must_use]
    fn background(mut self, value: impl IntoBackground) -> Self {
        value.paint(self.attributes());
        self
    }

    /// Corner radius of the explicit background in logical units.
    #[must_use]
    fn radius(mut self, value: impl IntoRadius) -> Self {
        if let Some(layers) = self.attributes().layers.as_mut() {
            layers.corners = None;
        }
        self.attributes().radius = Some(value.into_radius());
        self
    }
}

#[doc(hidden)]
pub struct PageSelection {
    pub slot: std::rc::Rc<std::cell::Cell<Option<rnkit_core::ViewId>>>,
    pub active: rnkit_reactive::State<usize>,
    #[cfg(rnkit_vm_guest)]
    pub history: Vec<rnkit_reactive::State<String>>,
    pub detail: rnkit_reactive::State<Option<PageDetail>>,
    /// The page inside the shell, which a covering detail leaves alone.
    pub inner: rnkit_reactive::State<Option<PageDetail>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageDetail {
    pub title: std::rc::Rc<str>,
    pub back: Option<rnkit_core::ViewId>,
}

#[doc(hidden)]
pub type PageSlot = std::rc::Rc<std::cell::Cell<Option<rnkit_core::ViewId>>>;

/// Chrome around the pages of a deck. One shell holds the tab roots and every
/// detail that keeps the tab bar. A covering detail brings its own bar, so the
/// shell and the detail move as whole screens.
#[doc(hidden)]
pub struct PageFrame {
    pub shell: Box<dyn FnOnce(PageSlot) -> crate::Node>,
    pub detail: std::rc::Rc<dyn Fn(PageDetail, PageSlot) -> crate::Node>,
}

#[doc(hidden)]
pub struct PageContent {
    pub motion: rnkit_animation::Transition,
    pub frame: Option<PageFrame>,
    /// Whether a detail covers the tab bar unless its request says otherwise.
    pub covers: bool,
    pub transition: bool,
    pub initial: usize,
    pub roots: Vec<crate::Node>,
    pub selection: Option<PageSelection>,
    pub links: Option<PageLinks>,
}

pub use rnkit_core::{PageVisit, VisitKind};

#[doc(hidden)]
#[derive(Clone)]
pub struct PageLinks {
    pub roots: std::rc::Rc<[Option<std::rc::Rc<str>>]>,
    pub visit: rnkit_reactive::State<Option<PageVisit>>,
}
