//! All values crossing the UI boundary are integer ticks. There is no
//! floating-point equality test or string parsing during a drag.
use rnkit_reactive::State;
use rnkit_view::{
    Attributes, IntoColor, IntoEnabled, IntoText, Level, LevelSpec, Node, Prop, SizeExt, View,
};
use std::ops::RangeInclusive;

#[must_use]
pub struct ValueControl<T> {
    spec: LevelSpec,
    label: Prop<String>,
    initial: T,
    state: Option<State<T>>,
    change: Option<Box<dyn Fn(T)>>,
    enabled: Prop<bool>,
    attributes: Attributes,
}
pub type Switch = ValueControl<bool>;
pub type Slider = ValueControl<u16>;

/// A native on/off control. The label is its accessible name.
#[cfg_attr(debug_assertions, track_caller)]
pub fn switch(label: impl IntoText) -> Switch {
    ValueControl::new(label, LevelSpec::Switch, false).dimensions(44, 24)
}
/// A native integer slider with inclusive bounds, by default 0 through 100.
#[cfg_attr(debug_assertions, track_caller)]
pub fn slider(label: impl IntoText) -> Slider {
    ValueControl::new(label, LevelSpec::Slider { min: 0, max: 100 }, 0)
        .min_width(160)
        .height(24)
}
impl<T> ValueControl<T> {
    #[cfg_attr(debug_assertions, track_caller)]
    pub(crate) fn new(label: impl IntoText, spec: LevelSpec, initial: T) -> Self {
        Self {
            spec,
            label: label.into_text(),
            initial,
            state: None,
            change: None,
            enabled: Prop::Fixed(true),
            attributes: Attributes::at_caller(),
        }
    }
    /// Local native value, also preserved on host reconnect.
    pub fn initial(mut self, initial: T) -> Self {
        self.initial = initial;
        self.state = None;
        self
    }
    /// Model binding. An explicit on_change takes over writing the state,
    /// allowing the application to accept, transform or reject a change.
    pub fn value(mut self, state: State<T>) -> Self {
        self.state = Some(state);
        self
    }
    pub fn on_change(mut self, f: impl Fn(T) + 'static) -> Self {
        self.change = Some(Box::new(f));
        self
    }
    pub fn enabled(mut self, enabled: impl IntoEnabled) -> Self {
        self.enabled = enabled.into_enabled();
        self
    }
    /// Color of the part that is on. Without one it is a neutral gray.
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
}
impl Slider {
    pub fn range(mut self, range: RangeInclusive<u16>) -> Self {
        let (min, max) = range.into_inner();
        assert!(min < max, "a slider requires increasing bounds");
        self.spec = LevelSpec::Slider { min, max };
        self
    }
}
impl<T: 'static + Copy + Into<u16>> ValueControl<T> {
    fn node(self, decode: fn(u16) -> T) -> Node {
        let spec = self.spec;
        let value = match self.state {
            Some(s) => Prop::Dynamic(Box::new(move || spec.clamp(s.get().into()))),
            None => Prop::Fixed(spec.clamp(self.initial.into())),
        };
        let change = match self.change {
            Some(f) => Some(f),
            None => self
                .state
                .map(|s| Box::new(move |value| s.set(value)) as Box<dyn Fn(T)>),
        };
        Node::Level {
            spec,
            config: Box::new(Level {
                label: self.label,
                value,
                enabled: self.enabled,
                change: change.map(|f| Box::new(move |n| f(decode(n))) as Box<dyn Fn(u16)>),
            }),
            attributes: self.attributes,
        }
    }
}
impl View for Switch {
    fn into_node(self) -> Node {
        self.node(|n| n != 0)
    }
}
impl View for Slider {
    fn into_node(self) -> Node {
        self.node(|n| n)
    }
}
impl<T> SizeExt for ValueControl<T>
where
    Self: View,
{
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}

#[must_use]
pub struct Progress {
    attributes: Attributes,
    label: Prop<String>,
    max: u16,
    value: Prop<u16>,
}
/// A determinate native progress indicator. Values are clamped for display.
#[cfg_attr(debug_assertions, track_caller)]
pub fn progress(label: impl IntoText) -> Progress {
    Progress {
        attributes: Attributes::at_caller(),
        label: label.into_text(),
        value: Prop::Fixed(0),
        max: 100,
    }
    .min_width(160)
    .height(4)
}
#[must_use]
pub struct Spinner {
    attributes: Attributes,
    label: Prop<String>,
    large: bool,
}
/// The activity indicator of the platform. It turns for as long as it is on
/// the screen, so show it with `when` while something loads.
#[cfg_attr(debug_assertions, track_caller)]
pub fn spinner() -> Spinner {
    Spinner {
        attributes: Attributes::at_caller(),
        label: Prop::Fixed(String::new()),
        large: false,
    }
    .size(24)
}
impl Spinner {
    /// The larger of the two sizes that the platforms have.
    pub fn large(mut self) -> Self {
        self.large = true;
        self.size(40)
    }
    /// Without a color the platform chooses one.
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
    /// What a screen reader says, such as "Loading messages".
    pub fn label(mut self, label: impl IntoText) -> Self {
        self.label = label.into_text();
        self
    }
}
impl SizeExt for Spinner {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Spinner {
    fn into_node(self) -> Node {
        Node::Level {
            spec: LevelSpec::Busy { large: self.large },
            config: Box::new(Level {
                value: Prop::Fixed(0),
                label: self.label,
                enabled: Prop::Fixed(true),
                change: None,
            }),
            attributes: self.attributes,
        }
    }
}
pub trait IntoLevel {
    fn into_level(self) -> Prop<u16>;
}
impl IntoLevel for u16 {
    fn into_level(self) -> Prop<u16> {
        Prop::Fixed(self)
    }
}
impl IntoLevel for State<u16> {
    fn into_level(self) -> Prop<u16> {
        Prop::Dynamic(Box::new(move || self.get()))
    }
}
impl IntoLevel for rnkit_reactive::Derived<u16> {
    fn into_level(self) -> Prop<u16> {
        Prop::Dynamic(Box::new(move || self.get()))
    }
}
impl<F: Fn() -> u16 + 'static> IntoLevel for F {
    fn into_level(self) -> Prop<u16> {
        Prop::Dynamic(Box::new(self))
    }
}
impl Progress {
    /// Color of the finished part. Without one it is a neutral gray.
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
    pub fn max(mut self, max: u16) -> Self {
        assert!(max > 0, "progress maximum must be positive");
        self.max = max;
        self
    }
    pub fn value(mut self, v: impl IntoLevel) -> Self {
        self.value = v.into_level();
        self
    }
}
impl SizeExt for Progress {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Progress {
    fn into_node(self) -> Node {
        let spec = LevelSpec::Progress { max: self.max };
        let value = match self.value {
            Prop::Fixed(n) => Prop::Fixed(spec.clamp(n)),
            Prop::Dynamic(read) => Prop::Dynamic(Box::new(move || spec.clamp(read()))),
        };
        Node::Level {
            spec,
            config: Box::new(Level {
                value,
                label: self.label,
                enabled: Prop::Fixed(true),
                change: None,
            }),
            attributes: self.attributes,
        }
    }
}
