//! A directly controlled value. Only user commands write reactive state.
//! Normal playback takes place in the host even when there is a live reader.
use super::{Animation, Property, animate};
use rnkit_reactive::{State, state};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

type Read = dyn Fn() -> Option<f32>;

struct Driver {
    ticket: std::cell::Cell<u64>,
    target: f32,
    readers: RefCell<Vec<Weak<Read>>>,
}

/// A UI-thread handle. Pass the handle itself to a motion modifier to enable
/// sampling. A closure reading `get()` only observes changes to the target.
#[derive(Clone, Copy)]
pub struct Animatable(State<Driver>);

/// Create a motion value owned by the current screen or component.
#[track_caller]
pub fn animatable(initial: f32) -> Animatable {
    Animatable(state(|| Driver {
        ticket: std::cell::Cell::new(0),
        target: if initial.is_finite() { initial } else { 0. },
        readers: RefCell::default(),
    }))
}

impl Animatable {
    /// The requested target. This read participates in dependency tracking.
    pub fn get(self) -> f32 {
        self.0.with(|d| d.target)
    }
    /// Read the most recently attached live native control once. Without a
    /// host the current target is the only available value.
    pub fn current(self) -> f32 {
        let (target, reader) = self.0.with(|driver| {
            let reader = driver.readers.borrow().iter().rev().find_map(Weak::upgrade);
            (driver.target, reader)
        });
        reader
            .and_then(|read| read())
            .filter(|v| v.is_finite())
            .unwrap_or(target)
    }
    /// Stop at the displayed position. The return value is a suitable origin
    /// for a new drag, including when only one of several channels is stopped.
    pub fn stop(self) -> f32 {
        let at = self.current();
        self.snap_to(at);
        at
    }
    /// Cancel any animation on this value and request an immediate update.
    pub fn snap_to(self, value: f32) {
        self.submit(value, Animation::instant());
    }
    /// The default transition starts at the end of this expression. Chain
    /// `spring`, `velocity`, `duration_ms` or `using` before it starts.
    pub fn animate_to(self, value: f32) -> AnimateTo {
        AnimateTo {
            driver: self,
            value,
            rule: Animation::default(),
            pending: true,
        }
    }
    fn submit(self, value: f32, rule: Animation) {
        if self.0.is_alive() && value.is_finite() {
            self.claim();
            self.write(value, rule);
        }
    }
    pub(crate) fn same(self, other: Self) -> bool {
        self.0.same(other.0)
    }
    pub(crate) fn claim(self) -> Option<u64> {
        self.0.try_with(|driver| {
            let id = driver.ticket.get().wrapping_add(1);
            driver.ticket.set(id);
            id
        })
    }
    pub(crate) fn owns(self, ticket: u64) -> bool {
        self.0.try_with(|driver| driver.ticket.get() == ticket) == Some(true)
    }
    pub(crate) fn write(self, value: f32, rule: Animation) {
        animate(rule, || self.0.update(|driver| driver.target = value))
    }
    pub fn is_alive(self) -> bool {
        self.0.is_alive()
    }
    #[doc(hidden)]
    pub fn probe(self, property: Property) -> MotionProbe {
        MotionProbe {
            value: self,
            property,
        }
    }
}

/// A single write, committed on drop or explicitly by `start()`.
pub struct AnimateTo {
    driver: Animatable,
    value: f32,
    rule: Animation,
    pending: bool,
}
impl AnimateTo {
    pub fn using(mut self, animation: Animation) -> Self {
        self.rule = animation;
        self
    }
    pub fn spring(self) -> Self {
        self.using(Animation::spring())
    }
    pub fn velocity(mut self, units_per_second: f32) -> Self {
        self.rule = self.rule.velocity(units_per_second);
        self
    }
    pub fn duration_ms(mut self, ms: u32) -> Self {
        self.rule = self.rule.duration_ms(ms);
        self
    }
    pub fn delay_ms(mut self, ms: u32) -> Self {
        self.rule = self.rule.delay_ms(ms);
        self
    }
    pub fn start(mut self) {
        self.commit()
    }
    fn commit(&mut self) {
        if std::mem::take(&mut self.pending) {
            self.driver.submit(self.value, self.rule)
        }
    }
}
impl Drop for AnimateTo {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.commit()
        }
    }
}

/// Installed after the initial value. The state keeps only a weak reference
/// so a closed native surface is never retained by a longer lived parent.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct MotionProbe {
    value: Animatable,
    pub property: Property,
}
#[doc(hidden)]
#[must_use]
pub struct MotionReader {
    _read: Rc<Read>,
}
impl MotionProbe {
    pub fn attach(self, read: impl Fn() -> Option<f32> + 'static) -> MotionReader {
        let read: Rc<Read> = Rc::new(read);
        self.value.0.try_with(|driver| {
            let mut readers = driver.readers.borrow_mut();
            readers.retain(|r| r.strong_count() != 0);
            readers.push(Rc::downgrade(&read));
        });
        MotionReader { _read: read }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_reactive::StateScope;
    use std::cell::Cell;
    #[test]
    fn sample_on_demand_and_drop_stale_readers() {
        let owner = StateScope::default();
        let x = owner.build(|| animatable(3.));
        let reads = Rc::new(Cell::new(0));
        let r = reads.clone();
        let probe = x.probe(Property::OffsetX);
        let first = probe.attach(move || {
            r.set(r.get() + 1);
            Some(24.)
        });
        x.animate_to(80.).spring().velocity(-40.);
        assert_eq!(x.get(), 80.);
        assert_eq!(reads.get(), 0);
        let second = probe.attach(|| Some(17.));
        assert_eq!(x.current(), 17.);
        drop(second);
        assert_eq!(x.stop(), 24.);
        assert_eq!(reads.get(), 1);
        assert_eq!(x.get(), 24.);
        drop(first);
        x.snap_to(-31.);
        x.snap_to(f32::INFINITY);
        assert_eq!(x.current(), -31.);
        let pending = x.animate_to(-1.);
        drop(owner);
        drop(pending);
        assert!(!x.is_alive());
    }
    #[test]
    fn unwinding_does_not_submit_a_partially_built_command() {
        let owner = StateScope::default();
        let x = owner.build(|| animatable(f32::NAN));
        let _ = std::panic::catch_unwind(|| {
            let _pending = x.animate_to(34.);
            panic!("abort command")
        });
        assert_eq!(x.get(), 0.);
    }
}
