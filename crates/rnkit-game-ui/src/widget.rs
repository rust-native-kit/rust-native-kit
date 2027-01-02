//! Serializable screen-space properties. No window, renderer or input backend
//! is required to read, validate or edit a widget.
use crate::Feel;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    Panel,
    Button,
    Meter,
    Label,
    /// A pointer-operated analog stick. Does not take keyboard focus.
    Stick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Arrangement {
    Overlay,
    Row,
    Column,
}

/// Where the lines of a caption begin or end within the control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Start,
    #[default]
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Widget {
    pub kind: WidgetKind,
    pub label: String,
    /// Action slot in 0..64, used by buttons.
    pub action: u8,
    pub enabled: bool,
    /// Higher layers among siblings draw later and receive input first.
    pub layer: i16,
    /// Fraction of the parent content rectangle and of the child rectangle.
    pub anchor: Vec2,
    pub pivot: Vec2,
    /// Logical points, relative to the anchor.
    pub offset: Vec2,
    /// Child extent = parent content * stretch + size * HUD scale.
    pub stretch: Vec2,
    pub size: Vec2,
    pub children: Arrangement,
    pub padding: f32,
    pub gap: f32,
    pub clip: bool,
    /// Let a panel with a row or column of children scroll along it when they
    /// do not fit. Scenes saved before this setting do not scroll.
    #[serde(default)]
    pub scroll: bool,
    pub fill: [u8; 3],
    pub accent: [u8; 3],
    pub text_color: [u8; 3],
    pub font_size: f32,
    /// Continue a long caption on the next line. Otherwise it gets smaller
    /// until it fits on one.
    #[serde(default)]
    pub wrap: bool,
    #[serde(default)]
    pub align: TextAlign,
    pub opacity: f32,
    pub radius: f32,
    /// Fractional fill of a meter.
    pub value: f32,
    /// A name that lets the player carry this widget, such as `card`. Empty
    /// keeps it where it is.
    #[serde(default)]
    pub carry: String,
    /// Names that can be put here, separated by commas.
    #[serde(default)]
    pub accept: String,
    /// What the hand feels when this is pressed or picked up.
    #[serde(default)]
    pub feel: Feel,
}

impl Default for Widget {
    fn default() -> Self {
        Self {
            kind: WidgetKind::Button,
            label: "Interact".into(),
            action: 3,
            enabled: true,
            layer: 0,
            anchor: Vec2::ONE,
            pivot: Vec2::ONE,
            offset: Vec2::splat(-24.),
            stretch: Vec2::ZERO,
            size: Vec2::new(152., 48.),
            children: Arrangement::Overlay,
            padding: 0.,
            gap: 8.,
            clip: true,
            scroll: false,
            fill: [31, 65, 87],
            accent: [34, 137, 158],
            text_color: [243, 249, 255],
            font_size: 16.,
            wrap: false,
            align: TextAlign::Center,
            opacity: 1.,
            radius: 8.,
            value: 1.,
            carry: String::new(),
            accept: String::new(),
            feel: Feel::None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWidget(pub &'static str);
impl fmt::Display for InvalidWidget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid HUD widget field {}", self.0)
    }
}
impl std::error::Error for InvalidWidget {}

impl Widget {
    pub const KEY: &'static str = "rnkit.widget";
    pub const LIMIT: usize = 1024;
    pub const LABEL_BYTES: usize = 2048;
    pub(crate) fn valid_label(text: &str) -> bool {
        text.len() <= Self::LABEL_BYTES && !text.chars().any(|c| c.is_control() && c != '\n')
    }
    pub fn button(label: impl Into<String>, action: u8) -> Self {
        Self {
            label: label.into(),
            action,
            ..Self::default()
        }
    }
    /// A fixed movement stick near the lower-left of the safe area.
    pub fn stick() -> Self {
        Self {
            kind: WidgetKind::Stick,
            label: String::new(),
            anchor: Vec2::Y,
            pivot: Vec2::Y,
            offset: Vec2::new(16., -16.),
            size: Vec2::splat(116.),
            radius: 58.,
            opacity: 0.8,
            fill: [30, 45, 65],
            accent: [121, 220, 206],
            ..Self::default()
        }
    }
    /// A full-parent overlay with no default caption.
    pub fn panel() -> Self {
        Self {
            kind: WidgetKind::Panel,
            anchor: Vec2::ZERO,
            pivot: Vec2::ZERO,
            offset: Vec2::ZERO,
            stretch: Vec2::ONE,
            size: Vec2::ZERO,
            label: String::new(),
            fill: [17, 24, 38],
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), InvalidWidget> {
        if self.action >= 64 {
            return Err(InvalidWidget("action"));
        }
        if !Self::valid_label(&self.label) {
            return Err(InvalidWidget("label"));
        }
        for (name, text) in [("carry", &self.carry), ("accept", &self.accept)] {
            if text.len() > 256 || text.chars().any(char::is_control) {
                return Err(InvalidWidget(name));
            }
        }
        if self.carry.contains(',') {
            return Err(InvalidWidget("carry"));
        }
        for (name, v, min, max) in [
            ("anchor", self.anchor, 0., 1.),
            ("pivot", self.pivot, 0., 1.),
            ("stretch", self.stretch, 0., 1.),
            ("size", self.size, -65536., 65536.),
            ("offset", self.offset, -65536., 65536.),
        ] {
            if !v.is_finite() || v.min_element() < min || v.max_element() > max {
                return Err(InvalidWidget(name));
            }
        }
        for (name, value, min, max) in [
            ("padding", self.padding, 0., 16384.),
            ("gap", self.gap, 0., 16384.),
            ("font_size", self.font_size, 1., 512.),
            ("opacity", self.opacity, 0., 1.),
            ("radius", self.radius, 0., 16384.),
            ("value", self.value, 0., 1.),
        ] {
            if !(min..=max).contains(&value) {
                return Err(InvalidWidget(name));
            }
        }
        Ok(())
    }
}
