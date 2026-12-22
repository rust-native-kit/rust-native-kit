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
#[non_exhaustive]
pub enum Curve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Spring,
    Bezier,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Animation {
    curve: Curve,
    control_points: [f32; 4],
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
            control_points: [0., 0., 1., 1.],
            duration,
            delay: 0,
            mask: 0,
            velocity: 0.,
        }
    }
    /// A cubic timing curve. Horizontal control points are bounded by time,
    /// while vertical points may overshoot, for example for a springy entrance.
    pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        assert!(
            [x1, y1, x2, y2].iter().all(|n| n.is_finite())
                && (0.0..=1.0).contains(&x1)
                && (0.0..=1.0).contains(&x2),
            "invalid timing curve"
        );
        Self {
            control_points: [x1, y1, x2, y2],
            ..Self::new(Curve::Bezier, 240)
        }
    }

    pub const fn control_points(self) -> [f32; 4] {
        self.control_points
    }

    /// Sample the normalized curve for a seek, independently of delay and duration.
    pub fn sample(self, fraction: f32) -> f32 {
        let t = fraction.clamp(0., 1.);
        if t == 0. || t == 1. {
            return t;
        }
        match self.curve {
            Curve::Linear => t,
            Curve::EaseIn => t * t * t,
            Curve::EaseOut => 1. - (1. - t).powi(3),
            Curve::EaseInOut => t * t * (3. - 2. * t),
            Curve::Spring => 1. + (t - 1.).powi(2) * (2.25 * (t - 1.) + 1.25),
            Curve::Bezier => {
                let [x1, y1, x2, y2] = self.control_points;
                let cubic = |s: f32, a: f32, b: f32| {
                    let u = 1. - s;
                    3. * u * u * s * a + 3. * u * s * s * b + s * s * s
                };
                let (mut lo, mut hi) = (0., 1.);
                for _ in 0..21 {
                    let mid = (lo + hi) * 0.5;
                    if cubic(mid, x1, x2) < t {
                        lo = mid
                    } else {
                        hi = mid
                    }
                }
                cubic((lo + hi) * 0.5, y1, y2)
            }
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

#[cfg(test)]
mod bezier_tests {
    use super::*;
    #[test]
    fn cubic_curve_keeps_overshoot_and_round_trips_through_navigation() {
        let a = Animation::bezier(0.3, 1.5, 0.5, 1.)
            .duration_ms(700)
            .delay_ms(20);
        assert_eq!(
            [a.sample(-1.), a.sample(0.), a.sample(1.), a.sample(1.5)],
            [0., 0., 1., 1.]
        );
        assert!(a.sample(0.55) > 1.);
        let t = Transition::fade().animation(a);
        assert_eq!(Transition::from_parts(t.to_parts()), t);
        let linear = Animation::bezier(0.1, 0.1, 0.9, 0.9);
        for i in 1..100 {
            let t = i as f32 / 100.;
            assert!((linear.sample(t) - t).abs() < 0.0001);
        }
    }
}
