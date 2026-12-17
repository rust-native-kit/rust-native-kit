//! Declarative motion. A transition describes a target once. Native adapters
//! own playback and can retarget a property independently during an animation.
mod clock;
mod driver;
mod page;
mod target;
mod timeline;
mod timer;
pub use clock::{Alarm, AnimationClock, AnimationContext};
pub use driver::{Animatable, AnimateTo, MotionProbe, MotionReader, animatable};
pub use page::{PageMotion, PagePose, Transition};
use std::cell::Cell;
pub use target::{Clip, MotionTarget, ViewHandle};
pub use timeline::Timeline;
pub use timer::{Timer, timer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Property {
    Opacity,
    Scale,
    Rotation,
    OffsetX,
    OffsetY,
}

impl Property {
    pub const ALL: [Self; 5] = [
        Self::Opacity,
        Self::Scale,
        Self::Rotation,
        Self::OffsetX,
        Self::OffsetY,
    ];
    pub const fn initial(self) -> f32 {
        match self {
            Self::Scale | Self::Opacity => 1.,
            _ => 0.,
        }
    }
    #[doc(hidden)]
    pub fn normalize(self, v: f32) -> f32 {
        if !v.is_finite() {
            return self.initial();
        }
        match self {
            Self::Opacity => v.clamp(0., 1.),
            Self::Scale => v.max(0.),
            _ => v,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Curve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Spring,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Animation {
    curve: Curve,
    duration: u32,
    delay: u32,
    mask: u8,
    velocity: f32,
}
impl Default for Animation {
    fn default() -> Self {
        Self::ease_in_out()
    }
}
impl Animation {
    const fn new(curve: Curve, duration: u32) -> Self {
        Self {
            curve,
            duration,
            delay: 0,
            mask: 0,
            velocity: 0.,
        }
    }
    pub const fn instant() -> Self {
        Self::new(Curve::Linear, 0)
    }
    pub const fn linear() -> Self {
        Self::new(Curve::Linear, 220)
    }
    pub const fn ease_in() -> Self {
        Self::new(Curve::EaseIn, 180)
    }
    pub const fn ease_out() -> Self {
        Self::new(Curve::EaseOut, 220)
    }
    pub const fn ease_in_out() -> Self {
        Self::new(Curve::EaseInOut, 240)
    }
    pub const fn spring() -> Self {
        Self::new(Curve::Spring, 420)
    }
    pub const fn duration_ms(mut self, ms: u32) -> Self {
        self.duration = ms;
        self
    }
    pub const fn delay_ms(mut self, ms: u32) -> Self {
        self.delay = ms;
        self
    }
    /// Restrict a default to a single field. Repeated calls extend the selection.
    pub const fn only(mut self, property: Property) -> Self {
        self.mask |= 1 << (property as u8);
        self
    }
    pub const fn applies_to(self, property: Property) -> bool {
        self.mask == 0 || self.mask & (1 << (property as u8)) != 0
    }
    /// Starting velocity in property units per second.
    pub fn velocity(mut self, velocity: f32) -> Self {
        self.velocity = if velocity.is_finite() { velocity } else { 0. };
        self
    }
    pub const fn duration(self) -> u32 {
        self.duration
    }
    pub const fn delay(self) -> u32 {
        self.delay
    }
    pub const fn curve(self) -> Curve {
        self.curve
    }
    pub const fn initial_velocity(self) -> f32 {
        self.velocity
    }
    pub const fn is_instant(self) -> bool {
        self.duration == 0
    }
}

thread_local! {
    static ACTIVE:Cell<Option<Animation>>=const{Cell::new(None)};
}

/// Override a view's defaults for writes made by `update`. The scope is
/// synchronous and nested scopes restore the previous rule, even on unwind.
pub fn animate<R>(animation: Animation, update: impl FnOnce() -> R) -> R {
    struct Restore(Option<Animation>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ACTIVE.set(self.0)
        }
    }
    let _restore = Restore(ACTIVE.replace(Some(animation)));
    update()
}
#[doc(hidden)]
pub fn current() -> Option<Animation> {
    ACTIVE.get()
}

/// A single changed channel. Rotation uses degrees and offsets use logical
/// units. Adapters combine these with the existing layout position.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Motion {
    pub property: Property,
    pub target: f32,
    pub animation: Animation,
}

impl Motion {
    pub fn new(property: Property, value: f32, animation: Animation) -> Self {
        Self {
            property,
            target: property.normalize(value),
            animation,
        }
    }
    pub fn settled(self) -> Self {
        Self {
            animation: Animation::instant(),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_are_nested_and_unwind_safe() {
        let duration = Animation::linear().duration_ms(450);
        assert_eq!(current(), None);
        let value = animate(duration, || {
            assert_eq!(current(), Some(duration));
            let _ = std::panic::catch_unwind(|| animate(Animation::instant(), || panic!("stop")));
            assert_eq!(current(), Some(duration));
            42
        });
        assert_eq!(value, 42);
        assert_eq!(current(), None);
        let rule = duration.only(Property::Opacity).only(Property::Scale);
        assert!(!rule.applies_to(Property::OffsetY));
        assert!(rule.applies_to(Property::Scale));
        assert!(rule.applies_to(Property::Opacity));
    }
}
