//! Style functions run once when declaring a control. Native input only
//! selects between the already compiled properties for the current state.
use super::{Attributes, IntoColor, IntoRadius, NativeHook, PressState, Prop};
use rnkit_style::{Color, Paint};

/// Colors and corners for a single button state. Sizing stays stable during input.
#[derive(Default)]
#[must_use]
pub struct ButtonColors {
    motion: Option<Box<crate::Tracks>>,
    foreground: Option<Prop<Color>>,
    background: Option<Prop<Color>>,
    radius: Option<Prop<u16>>,
}

impl ButtonColors {
    pub fn opacity(mut self, value: impl crate::IntoScalar) -> Self {
        self.motion
            .get_or_insert_with(Box::default)
            .set(rnkit_animation::Property::Opacity, value);
        self
    }
    pub fn scale(mut self, value: impl crate::IntoScalar) -> Self {
        self.motion
            .get_or_insert_with(Box::default)
            .set(rnkit_animation::Property::Scale, value);
        self
    }
    pub fn rotation(mut self, value: impl crate::IntoScalar) -> Self {
        self.motion
            .get_or_insert_with(Box::default)
            .set(rnkit_animation::Property::Rotation, value);
        self
    }
    pub fn offset_x(mut self, value: impl crate::IntoScalar) -> Self {
        self.motion
            .get_or_insert_with(Box::default)
            .set(rnkit_animation::Property::OffsetX, value);
        self
    }
    pub fn offset_y(mut self, value: impl crate::IntoScalar) -> Self {
        self.motion
            .get_or_insert_with(Box::default)
            .set(rnkit_animation::Property::OffsetY, value);
        self
    }

    pub fn foreground(mut self, value: impl IntoColor) -> Self {
        self.foreground = Some(value.into_color());
        self
    }
    pub fn background(mut self, value: impl IntoColor) -> Self {
        self.background = Some(value.into_color());
        self
    }
    pub fn radius(mut self, value: impl IntoRadius) -> Self {
        self.radius = Some(value.into_radius());
        self
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(crate) enum When {
    Disabled,
    Pressed,
    Hovered,
    Focused,
}

impl When {
    pub(crate) fn matches(self, enabled: bool, state: PressState) -> bool {
        match self {
            Self::Disabled => !enabled,
            Self::Pressed => enabled && state.pressed,
            Self::Hovered => enabled && state.hovered,
            Self::Focused => enabled && state.focused,
        }
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct ButtonRules {
    variants: Vec<(When, ButtonColors)>,
    base: ButtonColors,
}
pub(crate) struct RuleParts {
    pub background: bool,
    pub base_background: bool,
    pub foreground: bool,
    pub radius: bool,
}
impl ButtonRules {
    /// The corners, with or without a background to round.
    pub(crate) fn corners(&self, enabled: bool, state: PressState) -> u16 {
        let active = self
            .variants
            .iter()
            .filter(|(when, _)| when.matches(enabled, state))
            .find_map(|(_, colors)| colors.radius.as_ref());
        match active.or(self.base.radius.as_ref()) {
            Some(Prop::Fixed(radius)) => *radius,
            Some(Prop::Dynamic(read)) => read(),
            None => 0,
        }
    }
    pub fn resolve(&self, enabled: bool, state: PressState) -> Paint {
        fn read<T: Copy>(field: Option<&Prop<T>>) -> Option<T> {
            field.map(|v| match v {
                Prop::Fixed(value) => *value,
                Prop::Dynamic(read) => read(),
            })
        }
        let mut fg = None;
        let mut bg = None;
        for (when, colors) in &self.variants {
            if when.matches(enabled, state) {
                fg = fg.or(colors.foreground.as_ref());
                bg = bg.or(colors.background.as_ref());
            }
        }
        // A property hidden by a higher priority state has no active dependency.
        let background = read(bg.or(self.base.background.as_ref()));
        Paint {
            foreground: read(fg.or(self.base.foreground.as_ref())),
            background,
            radius: if background.is_some() {
                self.corners(enabled, state)
            } else {
                0
            },
        }
    }
    /// Which of the colors any state sets.
    pub(crate) fn parts(&self) -> RuleParts {
        let any = |test: fn(&ButtonColors) -> bool| {
            test(&self.base) || self.variants.iter().any(|(_, colors)| test(colors))
        };
        RuleParts {
            background: any(|c| c.background.is_some()),
            base_background: self.base.background.is_some(),
            foreground: any(|c| c.foreground.is_some()),
            radius: any(|c| c.radius.is_some()),
        }
    }
    pub fn observes_input(&self) -> bool {
        self.variants.iter().any(|(key, _)| *key != When::Disabled)
    }
}

/// The styling portion of a native button. Application state and activation
/// stay on the button, so a shared appearance cannot replace behavior.
#[must_use]
pub struct ButtonStyle(Attributes);

impl ButtonStyle {
    pub fn opacity(mut self, value: impl crate::IntoScalar) -> Self {
        self.0
            .motion()
            .set(rnkit_animation::Property::Opacity, value);
        self
    }
    pub fn scale(mut self, value: impl crate::IntoScalar) -> Self {
        self.0.motion().set(rnkit_animation::Property::Scale, value);
        self
    }
    pub fn rotation(mut self, value: impl crate::IntoScalar) -> Self {
        self.0
            .motion()
            .set(rnkit_animation::Property::Rotation, value);
        self
    }
    pub fn offset_x(mut self, value: impl crate::IntoScalar) -> Self {
        self.0
            .motion()
            .set(rnkit_animation::Property::OffsetX, value);
        self
    }
    pub fn offset_y(mut self, value: impl crate::IntoScalar) -> Self {
        self.0
            .motion()
            .set(rnkit_animation::Property::OffsetY, value);
        self
    }
    pub fn animation(mut self, rule: rnkit_animation::Animation) -> Self {
        self.0.motion().animate(rule);
        self
    }

    #[doc(hidden)]
    pub fn apply(attributes: Attributes, style: impl FnOnce(Self) -> Self) -> Attributes {
        style(Self(attributes)).0
    }
    pub fn foreground(mut self, value: impl IntoColor) -> Self {
        self.0.foreground = Some(value.into_color());
        self
    }
    pub fn background(mut self, value: impl IntoColor) -> Self {
        self.0.background = Some(value.into_color());
        self
    }
    pub fn radius(mut self, value: impl IntoRadius) -> Self {
        self.0.radius = Some(value.into_radius());
        self
    }
    pub fn fill_width(mut self) -> Self {
        self.0.layout.stretch_width();
        self
    }
    pub fn fill_height(mut self) -> Self {
        self.0.layout.stretch_height();
        self
    }
    pub fn fill(self) -> Self {
        self.fill_width().fill_height()
    }
    pub fn width(mut self, value: u16) -> Self {
        self.0.layout.min_width = value;
        self.0.layout.fill_width = false;
        self.0.layout.fixed_width = true;
        self
    }
    pub fn height(mut self, value: u16) -> Self {
        self.0.layout.min_height = value;
        self.0.layout.fill_height = false;
        self.0.layout.fixed_height = true;
        self
    }
    pub fn min_width(mut self, value: u16) -> Self {
        self.0.layout.min_width = value;
        self.0.layout.fill_width = false;
        self.0.layout.fixed_width = false;
        self
    }
    pub fn min_height(mut self, value: u16) -> Self {
        self.0.layout.min_height = value;
        self.0.layout.fill_height = false;
        self.0.layout.fixed_height = false;
        self
    }
    /// Compose other shared appearances in declaration order.
    pub fn style(self, style: impl FnOnce(Self) -> Self) -> Self {
        style(self)
    }
    fn when(mut self, key: When, apply: impl FnOnce(ButtonColors) -> ButtonColors) -> Self {
        let hooks = &mut self.0.native;
        let index = hooks
            .iter()
            .position(|h| matches!(h, NativeHook::ButtonRules(_)))
            .unwrap_or_else(|| {
                hooks.push(NativeHook::ButtonRules(Box::default()));
                hooks.len() - 1
            });
        let NativeHook::ButtonRules(rules) = &mut hooks[index] else {
            unreachable!()
        };
        match rules.variants.binary_search_by_key(&key, |(key, _)| *key) {
            Ok(i) => {
                let target = &mut rules.variants[i].1;
                *target = apply(std::mem::take(target));
            }
            Err(i) => rules
                .variants
                .insert(i, (key, apply(ButtonColors::default()))),
        }
        self
    }
    pub fn hovered(self, apply: impl FnOnce(ButtonColors) -> ButtonColors) -> Self {
        self.when(When::Hovered, apply)
    }
    pub fn pressed(self, apply: impl FnOnce(ButtonColors) -> ButtonColors) -> Self {
        self.when(When::Pressed, apply)
    }
    pub fn focused(self, apply: impl FnOnce(ButtonColors) -> ButtonColors) -> Self {
        self.when(When::Focused, apply)
    }
    pub fn disabled(self, apply: impl FnOnce(ButtonColors) -> ButtonColors) -> Self {
        self.when(When::Disabled, apply)
    }
}

impl Attributes {
    /// A button that is off looks faint, unless the app says how it looks or
    /// sets its opacity.
    #[doc(hidden)]
    pub fn dim_when_disabled(&mut self) {
        let styled = self.native.iter().any(|hook| match hook {
            NativeHook::ButtonRules(rules) => rules
                .variants
                .iter()
                .any(|(when, _)| *when == When::Disabled),
            NativeHook::Motion(tracks) => tracks.moves(rnkit_animation::Property::Opacity),
            _ => false,
        });
        if !styled {
            let attributes = std::mem::take(self);
            *self = ButtonStyle(attributes).disabled(|s| s.opacity(0.4)).0;
        }
    }

    /// Some adapters need to reserve a transform container before layout.
    #[doc(hidden)]
    pub fn has_motion(&self) -> bool {
        self.native.iter().any(|hook| match hook {
            NativeHook::Motion(motion) => motion.has_fields(),
            NativeHook::ButtonRules(rules) => {
                rules.variants.iter().any(|(_, v)| v.motion.is_some())
            }
            _ => false,
        })
    }

    #[doc(hidden)]
    pub fn button_observation(&self) -> Option<bool> {
        self.native.iter().find_map(|h| match h {
            NativeHook::ButtonRules(rules) => Some(rules.observes_input()),
            _ => None,
        })
    }
    #[doc(hidden)]
    pub fn take_button_rules(&mut self) -> Option<Box<ButtonRules>> {
        let index = self
            .native
            .iter()
            .position(|h| matches!(h, NativeHook::ButtonRules(_)))?;
        let NativeHook::ButtonRules(mut rules) = self.native.remove(index) else {
            unreachable!()
        };
        for (key, colors) in &mut rules.variants {
            if let Some(effects) = colors.motion.take() {
                self.motion().variant(*key, *effects);
            }
        }
        rules.base = ButtonColors {
            motion: None,
            foreground: self.foreground.take(),
            background: self.background.take(),
            radius: self.radius.take(),
        };
        Some(rules)
    }
}
