//! Choices and pickers. Each is the system's own control, reached through the
//! same integer values as a switch or a slider.
use crate::ValueControl;
use rnkit_platform::device::Date;
use rnkit_reactive::State;
use rnkit_view::{
    Alignment, Attributes, DecorationExt, IntoColor, IntoEnabled, IntoLength, IntoText, Layer,
    Level, LevelSpec, Node, PaddingExt, Prop, SizeExt, SurfaceExt, View,
};

pub type Checkbox = ValueControl<bool>;

/// The system's checkbox with its label. iOS has none, so it shows a system
/// button with the system's checkbox symbol.
#[cfg_attr(debug_assertions, track_caller)]
pub fn checkbox(label: impl IntoText) -> Checkbox {
    ValueControl::new(label, LevelSpec::Checkbox, false)
}

/// The system's radio button. It is on while `value` holds `choice`. iOS has
/// none, so it shows a system button with the system's radio symbol.
#[cfg_attr(debug_assertions, track_caller)]
pub fn radio<T: Copy + PartialEq + 'static>(
    label: impl IntoText,
    choice: T,
    value: State<T>,
) -> Picker {
    Picker::new(
        LevelSpec::Radio,
        label.into_text(),
        move || (value.get() == choice).into(),
        move |on| {
            if on != 0 {
                value.set(choice);
            }
        },
    )
}

/// The system's menu button. It shows one of `items`.
#[cfg_attr(debug_assertions, track_caller)]
pub fn select<T: Into<String>>(
    label: impl Into<String>,
    items: impl IntoIterator<Item = T>,
    value: State<usize>,
) -> Picker {
    let mut text = label.into();
    let mut count = 0_u16;
    for item in items {
        text.push(rnkit_view::ITEM_SEPARATOR);
        text.push_str(&item.into());
        count += 1;
    }
    assert!(count > 0, "a select needs at least one item");
    Picker::new(
        LevelSpec::Select { count },
        Prop::Fixed(text),
        move || value.get().min(usize::from(count - 1)) as u16,
        move |n| value.set(n.into()),
    )
}

/// The first day that a date picker can hold.
const FIRST: Date = Date::new(1900, 1, 1);

/// The system's date picker, for days from 1900 through June 2079.
#[cfg_attr(debug_assertions, track_caller)]
pub fn date_picker(label: impl IntoText, value: State<Date>) -> Picker {
    Picker::new(
        LevelSpec::Date,
        label.into_text(),
        move || (value.get().days() - FIRST.days()).clamp(0, i64::from(u16::MAX)) as u16,
        move |n| value.set(Date::from_days(FIRST.days() + i64::from(n))),
    )
}

/// The system's time picker. The value is the hour and the minute.
#[cfg_attr(debug_assertions, track_caller)]
pub fn time_picker(label: impl IntoText, value: State<(u8, u8)>) -> Picker {
    Picker::new(
        LevelSpec::Time,
        label.into_text(),
        move || {
            let (hour, minute) = value.get();
            (u16::from(hour) * 60 + u16::from(minute)).min(1439)
        },
        move |n| value.set(((n / 60) as u8, (n % 60) as u8)),
    )
}

/// A radio button, select, date or time picker bound to a state.
#[must_use]
pub struct Picker {
    spec: LevelSpec,
    label: Prop<String>,
    value: Box<dyn Fn() -> u16>,
    change: Box<dyn Fn(u16)>,
    enabled: Prop<bool>,
    attributes: Attributes,
}
impl Picker {
    #[cfg_attr(debug_assertions, track_caller)]
    fn new(
        spec: LevelSpec,
        label: Prop<String>,
        value: impl Fn() -> u16 + 'static,
        change: impl Fn(u16) + 'static,
    ) -> Self {
        Self {
            spec,
            label,
            value: Box::new(value),
            change: Box::new(change),
            enabled: Prop::Fixed(true),
            attributes: Attributes::at_caller(),
        }
    }
    pub fn enabled(mut self, enabled: impl IntoEnabled) -> Self {
        self.enabled = enabled.into_enabled();
        self
    }
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.pad(value);
        self
    }
    /// Color of the part that is on, where the system's control has one. Without
    /// one it is a neutral gray.
    pub fn tint(mut self, color: impl IntoColor) -> Self {
        self.attributes.foreground = Some(color.into_color());
        self
    }
}
impl SizeExt for Picker {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl SurfaceExt for Picker {}
impl DecorationExt for Picker {}
impl PaddingExt for Picker {}
impl View for Picker {
    fn into_node(mut self) -> Node {
        if matches!(
            self.spec,
            LevelSpec::Select { .. } | LevelSpec::Date | LevelSpec::Time
        ) {
            self.attributes.field_padding();
        }
        let frame = self.attributes.surface();
        let control = Node::Level {
            spec: self.spec,
            config: Box::new(Level {
                label: self.label,
                value: Prop::Dynamic(self.value),
                enabled: self.enabled,
                change: Some(self.change),
            }),
            attributes: self.attributes,
        };
        match frame {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(control)],
                alignment: Alignment::Center,
                attributes,
            },
            None => control,
        }
    }
}
