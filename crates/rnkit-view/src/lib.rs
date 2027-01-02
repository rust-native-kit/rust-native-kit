//! Platform-independent declarations. Building a component is deferred until
//! the runtime can give that instance its own scope.
mod attributes;
mod semantics;
pub use semantics::{AccessibilityExt, Semantics};
mod decoration;
pub use decoration::{DecorationExt, IntoGradient, PaddingExt};
mod handle;
pub use handle::{CommandHandle, CommandReceiver, command_handle};
mod motion;
pub use motion::{IntoScalar, Track, Tracks};
mod region;
#[allow(deprecated)]
#[doc(hidden)]
pub use region::keyed;
pub use region::{Conditional, Region, Selection, Selector, switch_view, when};
mod environment;
pub use environment::{Environment, Theme, Themed, WindowContext, environment};
mod button_style;
pub use button_style::{ButtonColors, ButtonRules, ButtonStyle};
mod flex;
mod gesture;
pub use flex::{StackItem, spacer};
pub use gesture::GestureExt;
mod overlay;
mod pressable;
pub use pressable::{Face, IntoFace, PressContent, PressParts, PressState};
mod screen;
mod scroll;
#[doc(hidden)]
pub use screen::{Around, inside_safe_area, open_screen};
mod web;
pub use attributes::{
    Attributes, IntoBackground, IntoColor, IntoLength, IntoRadius, NativeHook, PageContent,
    PageDetail, PageFrame, PageLinks, PageSelection, PageSlot, PageVisit, SizeExt, SurfaceExt,
    VisitKind,
};
pub use overlay::{InsetLayer, Layer, Overlay, fit_box};
pub use rnkit_animation::MotionTarget;
pub use rnkit_core::{FieldCommand, Hook, ITEM_SEPARATOR, LevelSpec};
use rnkit_layout::Axis;
pub use rnkit_layout::{Alignment, BoundSize, Insets, LIVE_SIZING, Point, Position, Refreshing};
use rnkit_lifecycle::Dismiss;
pub use rnkit_style::{Font, FontWeight, TextAlign, TextStyle};
pub use scroll::{InScrollExt, ScrollEvents, ScrollHandle, ScrollMetrics, ScrollView, scroll_view};
pub use web::{WebOptions, WebProperty};

pub trait View: 'static {
    #[doc(hidden)]
    fn into_node(self) -> Node;

    /// Divide a row or column's remaining space by whole-number weights.
    /// Apply last, just like overlay placement. A zero weight preserves size.
    fn grow(self, weight: u16) -> StackItem
    where
        Self: Sized,
    {
        StackItem::from(self).grow(weight)
    }

    /// Override this child's position in a `stack!` without adding a view.
    #[must_use]
    fn at(self, placement: Alignment) -> Layer
    where
        Self: Sized,
    {
        Layer::from(self).at(placement)
    }

    /// Shift from the overlay's default alignment, without affecting measurement.
    #[must_use]
    fn offset(self, x: impl Into<f64>, y: impl Into<f64>) -> Layer
    where
        Self: Sized,
    {
        Layer::from(self).offset(x, y)
    }

    #[must_use]
    fn offset_by<P: Into<Point>>(self, read: impl Fn() -> P + 'static) -> Layer
    where
        Self: Sized,
    {
        Layer::from(self).offset_by(read)
    }

    /// Place the top left of this child relative to the padded content origin.
    #[must_use]
    fn position(self, x: impl Into<f64>, y: impl Into<f64>) -> Layer
    where
        Self: Sized,
    {
        self.at(Alignment::TopLeft).offset(x, y)
    }

    /// Bind absolute coordinates to state. Only changed coordinates reach the host.
    #[must_use]
    fn position_by<P: Into<Point>>(self, read: impl Fn() -> P + 'static) -> Layer
    where
        Self: Sized,
    {
        self.at(Alignment::TopLeft).offset_by(read)
    }

    /// Start setting the margins inside the overlay's content area.
    fn inset(self) -> InsetLayer
    where
        Self: Sized,
    {
        Layer::from(self).inset()
    }

    #[doc(hidden)]
    fn model_scope(&self) -> Option<rnkit_reactive::ModelScope> {
        None
    }

    /// Origin of a separately mounted subtree such as a recycled cell.
    #[doc(hidden)]
    fn parent_updater(&self) -> Option<rnkit_lifecycle::Updater> {
        None
    }
}

/// A list selects its adapter once. Returning String directly keeps recycled
/// native labels independent of the size of a full Node.
pub trait IntoRow: row::Sealed + Sized + 'static {
    const IS_VIEW: bool;
    #[doc(hidden)]
    fn adapter<T>(render: impl Fn(&T) -> Self + 'static) -> RowRenderer<T>;
}
mod row {
    pub trait Sealed {}
    impl Sealed for String {}
    impl Sealed for &'static str {}
    impl<V: super::View> Sealed for V {}
}
#[doc(hidden)]
pub enum RowRenderer<T> {
    Text(Box<dyn Fn(&T) -> String>),
    View(Box<dyn Fn(&T) -> Node>),
}
impl IntoRow for String {
    const IS_VIEW: bool = false;
    fn adapter<T>(render: impl Fn(&T) -> Self + 'static) -> RowRenderer<T> {
        RowRenderer::Text(Box::new(render))
    }
}
impl IntoRow for &'static str {
    const IS_VIEW: bool = false;
    fn adapter<T>(render: impl Fn(&T) -> Self + 'static) -> RowRenderer<T> {
        RowRenderer::Text(Box::new(move |item| render(item).to_owned()))
    }
}
impl<V: View> IntoRow for V {
    const IS_VIEW: bool = true;
    fn adapter<T>(render: impl Fn(&T) -> Self + 'static) -> RowRenderer<T> {
        RowRenderer::View(Box::new(move |item| render(item).into_node()))
    }
}
pub trait Screen: View {
    type Output: 'static;
    /// Receive the selected value, or None when the screen closes without one.
    fn on_result(self, receive: impl FnOnce(Option<Self::Output>) + 'static) -> impl View;
}

/// An event can either finish immediately or return a typed request.
pub trait Action {
    fn execute(self);
}
impl Action for () {
    fn execute(self) {}
}

pub enum Prop<T> {
    Fixed(T),
    Dynamic(Box<dyn Fn() -> T>),
}

// Reading the handle when this property is evaluated keeps the normal
// dependency tracking, batching and lifetime rules of an explicit closure.
macro_rules! bind_value {
    ($conversion:ident, $method:ident, $output:ty) => {
        impl<T: Clone + Into<$output> + 'static> $conversion for rnkit_reactive::State<T> {
            fn $method(self) -> Prop<$output> {
                Prop::Dynamic(Box::new(move || self.get().into()))
            }
        }
        impl<T: Clone + Into<$output> + 'static> $conversion for rnkit_reactive::Memo<T> {
            fn $method(self) -> Prop<$output> {
                Prop::Dynamic(Box::new(move || self.get().into()))
            }
        }
    };
}

bind_value!(IntoText, into_text, String);
bind_value!(IntoEnabled, into_enabled, bool);
bind_value!(IntoRadius, into_radius, u16);
bind_value!(IntoColor, into_color, rnkit_style::Color);
bind_value!(
    IntoGradient,
    into_gradient,
    Option<rnkit_style::LinearGradient>
);
bind_value!(IntoScalar, into_scalar, f32);

pub trait IntoText {
    fn into_text(self) -> Prop<String>;
}
impl IntoText for String {
    fn into_text(self) -> Prop<String> {
        Prop::Fixed(self)
    }
}
impl IntoText for &str {
    fn into_text(self) -> Prop<String> {
        Prop::Fixed(self.to_owned())
    }
}
impl<F, T> IntoText for F
where
    F: Fn() -> T + 'static,
    T: Into<String>,
{
    fn into_text(self) -> Prop<String> {
        Prop::Dynamic(Box::new(move || self().into()))
    }
}

pub trait IntoEnabled {
    fn into_enabled(self) -> Prop<bool>;
}
impl IntoEnabled for bool {
    fn into_enabled(self) -> Prop<bool> {
        Prop::Fixed(self)
    }
}
impl<F: Fn() -> bool + 'static> IntoEnabled for F {
    fn into_enabled(self) -> Prop<bool> {
        Prop::Dynamic(Box::new(self))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boundary {
    Screen,
    Component,
}

#[doc(hidden)]
pub struct Level {
    pub label: Prop<String>,
    pub value: Prop<u16>,
    pub enabled: Prop<bool>,
    pub change: Option<Box<dyn Fn(u16)>>,
}

pub type SubmitHandler = Box<dyn Fn(&str)>;

pub enum Node {
    Level {
        spec: LevelSpec,
        config: Box<Level>,
        attributes: Attributes,
    },
    Scope {
        kind: Boundary,
        name: &'static str,
        build: Box<dyn FnOnce(Dismiss) -> Node>,
    },
    Scroll {
        content: Box<Node>,
        spec: rnkit_layout::ScrollSpec,
        events: ScrollEvents,
        request: Option<rnkit_reactive::State<Option<rnkit_layout::ScrollTarget>>>,
        attributes: Attributes,
    },
    Overlay {
        children: Vec<Layer>,
        alignment: Alignment,
        attributes: Attributes,
    },
    Stack {
        axis: Axis,
        children: Vec<Node>,
        attributes: Attributes,
    },
    Text {
        value: Prop<String>,
        attributes: Attributes,
    },
    TextField {
        multiline: bool,
        secret: bool,
        placeholder: std::rc::Rc<str>,
        value: Option<rnkit_reactive::State<String>>,
        change: Option<Box<dyn Fn(String)>>,
        submit: Option<SubmitHandler>,
        attributes: Attributes,
    },
    Button {
        custom: Option<Box<PressContent>>,
        title: Prop<String>,
        attributes: Attributes,
        enabled: Prop<bool>,
        press: Option<Box<dyn Fn()>>,
    },
    /// A view of the platform itself. Only the adapter that `create` was
    /// written for can open it.
    Native {
        create: Hook,
        /// It takes its color from the button around it, like an icon.
        tinted: bool,
        attributes: Attributes,
    },
}
impl View for Node {
    fn into_node(self) -> Node {
        self
    }
}

/// Apply a placement modifier directly to the first platform control.
/// A component still builds inside its own state and lifetime scope.
impl Node {
    pub fn map_attributes(mut self, apply: impl FnOnce(&mut Attributes) + 'static) -> Self {
        let attributes = match &mut self {
            Node::Scope { .. } => {
                let Node::Scope { kind, name, build } = self else {
                    unreachable!()
                };
                return Node::Scope {
                    kind,
                    name,
                    build: Box::new(move |dismiss| build(dismiss).map_attributes(apply)),
                };
            }
            Node::Level { attributes, .. }
            | Node::Text { attributes, .. }
            | Node::TextField { attributes, .. }
            | Node::Button { attributes, .. }
            | Node::Scroll { attributes, .. }
            | Node::Native { attributes, .. }
            | Node::Stack { attributes, .. }
            | Node::Overlay { attributes, .. } => attributes,
        };
        apply(attributes);
        self
    }
}

mod component;
pub use component::component;

#[must_use]
pub struct Stack {
    axis: Axis,
    children: Vec<Node>,
    attributes: Attributes,
}

impl Stack {
    pub fn child(mut self, child: impl Into<StackItem>) -> Self {
        self.push_item(child.into());
        self
    }

    /// Append a collection in order without introducing a layout container.
    /// Accepts iterators and optional children. For long lists use `list`.
    pub fn children<T: Into<StackItem>>(mut self, children: impl IntoIterator<Item = T>) -> Self {
        let items = children.into_iter();
        self.children.reserve(items.size_hint().0);
        for item in items {
            self.push_item(item.into());
        }
        self
    }
}

impl SizeExt for Stack {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Stack {}
impl View for Stack {
    fn into_node(mut self) -> Node {
        self.attributes.decorate();
        Node::Stack {
            axis: self.axis,
            children: self.children,
            attributes: self.attributes,
        }
    }
}

/// Any view class of the platform, placed like the built-in controls. Each
/// platform module has a `native` function that makes one from the view types
/// of that platform. The platform sizes it; a minimum size applies on top.
#[must_use]
pub struct Native {
    create: Hook,
    attributes: Attributes,
}

impl Native {
    /// For platform adapters. `create` holds what the adapter expects.
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new(create: Hook) -> Self {
        Self {
            create,
            attributes: Attributes::at_caller(),
        }
    }
}

impl SizeExt for Native {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Native {
    fn into_node(self) -> Node {
        Node::Native {
            tinted: false,
            create: self.create,
            attributes: self.attributes,
        }
    }
}

/// An ordinary native container. Additional children flow vertically.
#[cfg_attr(debug_assertions, track_caller)]
pub fn view() -> Stack {
    stack(Axis::Vertical, Vec::new())
}

#[doc(hidden)]
#[cfg_attr(debug_assertions, track_caller)]
pub fn stack(axis: Axis, children: Vec<Node>) -> Stack {
    Stack {
        axis,
        children,
        attributes: Attributes::at_caller(),
    }
}
#[doc(hidden)]
pub use rnkit_layout::Axis as StackAxis;

#[macro_export]
macro_rules! row {
    ($($child:expr),* $(,)?) => {
        $crate::Stack::from_items($crate::StackAxis::Horizontal,[$($crate::StackItem::from($child)),*])
    };
}
#[macro_export]
macro_rules! col {
    ($($child:expr),* $(,)?) => {
        $crate::Stack::from_items($crate::StackAxis::Vertical,[$($crate::StackItem::from($child)),*])
    };
}
