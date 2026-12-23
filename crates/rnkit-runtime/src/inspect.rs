//! The inspector sees only typed declarations. Never use Debug on a Kind,
//! Hook, model, input or callback. They can contain application data.
use super::Property;
use rnkit_renderer::Axis;
use rnkit_renderer::{Kind, LevelSpec};

pub(super) fn control(kind: &Kind) -> &'static str {
    match kind {
        Kind::Presentation(_) => "presentation",
        Kind::Stack(Axis::Horizontal) => "row",
        Kind::Stack(Axis::Vertical) => "col",
        Kind::Level(LevelSpec::Switch) => "switch",
        Kind::Level(LevelSpec::Progress { .. }) => "progress",
        Kind::Level(LevelSpec::Busy { .. }) => "spinner",
        Kind::Level(LevelSpec::Slider { .. }) => "slider",
        Kind::Level(LevelSpec::Checkbox) => "checkbox",
        Kind::Level(LevelSpec::Radio) => "radio",
        Kind::Level(LevelSpec::Select { .. }) => "select",
        Kind::Level(LevelSpec::Date) => "date_picker",
        Kind::Level(LevelSpec::Time) => "time_picker",
        Kind::Overlay => "stack",
        Kind::Scroll(_) => "scroll_view",
        Kind::Text => "text",
        Kind::TextField(_) => "text_field",
        Kind::TextArea(_) => "text_area",
        Kind::SecretField(_) => "secret_field",
        Kind::Button | Kind::StyledButton { .. } => "button",
        Kind::Pressable { .. } => "pressable",
        Kind::Native(_) => "native",
    }
}
pub(super) fn property(prop: &Property) -> &'static str {
    match prop {
        Property::Commands(_) => "commands",
        Property::Motion(_) => "motion",
        Property::Region(_) => "region",
        Property::Text(_) => "text",
        Property::Field(_) => "field",
        Property::Level(_) => "level",
        Property::Paint(_) => "paint",
        Property::ButtonPaint(..) => "button_paint",
        Property::Translation(_) => "translation",
        Property::Scroll(_) => "scroll",
        Property::Enabled(_) => "enabled",
        Property::Native(..) => "native",
    }
}
