use super::{Animatable, Animation, Property, animatable};
use rnkit_reactive::{State, state};

struct Targets {
    sealed: bool,
    drivers: [Option<Animatable>; 5],
}

/// A lazy handle for the motion properties of a view. Each referenced field
/// gets one binding. Merely taking a handle creates no native property writes.
#[derive(Clone, Copy)]
pub struct ViewHandle(State<Targets>);

#[derive(Clone, Copy)]
pub struct MotionTarget(ViewHandle);

impl ViewHandle {
    #[doc(hidden)]
    pub fn for_view() -> Self {
        Self(state(|| Targets {
            sealed: false,
            drivers: [None; 5],
        }))
    }
    pub fn motion(self) -> MotionTarget {
        MotionTarget(self)
    }
    #[doc(hidden)]
    pub fn has_tracks(self) -> bool {
        self.0.with(|t| t.drivers.iter().any(Option::is_some))
    }
    #[doc(hidden)]
    pub fn take_tracks(self) -> [Option<Animatable>; 5] {
        self.0.update(|t| t.sealed = true);
        self.0.with(|t| t.drivers)
    }
}

impl MotionTarget {
    fn clip(self, property: Property, start: f32, end: f32) -> Clip {
        let index = property as usize;
        let slot = self.0.0;
        let driver = slot.with(|t| t.drivers[index]).unwrap_or_else(|| {
            assert!(
                !slot.with(|t| t.sealed),
                "declare timeline fields before mounting the view"
            );
            let x = animatable(property.normalize(start));
            slot.update(|t| t.drivers[index] = Some(x));
            x
        });
        driver.from_to(property.normalize(start), property.normalize(end))
    }
    pub fn opacity(self, from: f32, to: f32) -> Clip {
        self.clip(Property::Opacity, from, to)
    }
    pub fn scale(self, from: f32, to: f32) -> Clip {
        self.clip(Property::Scale, from, to)
    }
    pub fn rotation(self, from: f32, to: f32) -> Clip {
        self.clip(Property::Rotation, from, to)
    }
    pub fn offset_x(self, from: f32, to: f32) -> Clip {
        self.clip(Property::OffsetX, from, to)
    }
    pub fn offset_y(self, from: f32, to: f32) -> Clip {
        self.clip(Property::OffsetY, from, to)
    }
}

#[derive(Clone, Copy)]
#[must_use]
pub struct Clip {
    pub(crate) driver: Animatable,
    pub(crate) start: f32,
    pub(crate) end: f32,
    pub(crate) animation: Animation,
}
impl Animatable {
    pub fn from_to(self, from: f32, to: f32) -> Clip {
        assert!(
            from.is_finite() && to.is_finite(),
            "motion values must be finite"
        );
        Clip {
            driver: self,
            start: from,
            end: to,
            animation: Animation::default(),
        }
    }
}
impl Clip {
    pub fn using(mut self, a: Animation) -> Self {
        self.animation = a;
        self
    }
    pub fn duration_ms(mut self, ms: u32) -> Self {
        self.animation = self.animation.duration_ms(ms);
        self
    }
    pub fn delay_ms(mut self, ms: u32) -> Self {
        self.animation = self.animation.delay_ms(ms);
        self
    }
    pub fn spring(self) -> Self {
        self.using(Animation::spring())
    }
}
