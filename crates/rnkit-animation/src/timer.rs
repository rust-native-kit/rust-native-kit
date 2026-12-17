//! Waiting for a time. Unlike a timeline it has nothing to show, so reduced
//! motion does not shorten it.
use crate::{Alarm, AnimationContext};
use rnkit_lifecycle::updater;
use rnkit_reactive::{ModelScope, State, state};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Waiting {
    alarm: RefCell<Option<Alarm>>,
    epoch: Cell<u64>,
    run: Rc<dyn Fn(u32, u64)>,
}

/// Belongs to the screen or component that made it and ends with it.
#[derive(Clone, Copy)]
pub struct Timer(State<Rc<Waiting>>);

/// Calls `done` once for every [`Timer::start`]. A host without a clock, such
/// as a test without a screen, never calls it.
#[track_caller]
pub fn timer(done: impl Fn() + 'static) -> Timer {
    let context = ModelScope::provided::<AnimationContext>().unwrap_or_default();
    let wake = updater();
    let done = Rc::new(done);
    let waiting = Rc::new_cyclic(|me: &std::rc::Weak<Waiting>| {
        let me = me.clone();
        Waiting {
            alarm: RefCell::new(None),
            epoch: Cell::new(0),
            run: Rc::new(move |ms, epoch| {
                let Some(owner) = me.upgrade() else { return };
                let (me, wake, done) = (me.clone(), wake.clone(), done.clone());
                let call = Rc::new(move || {
                    if me.upgrade().is_some_and(|me| me.epoch.get() == epoch) {
                        wake.run(|| done());
                    }
                });
                *owner.alarm.borrow_mut() = context.alarm(ms, call);
            }),
        }
    });
    Timer(state(|| waiting))
}
impl Timer {
    /// Start, or start again from the beginning.
    pub fn start(self, ms: u32) {
        self.stop();
        if let Some(waiting) = self.0.try_with(Rc::clone) {
            (waiting.run)(ms, waiting.epoch.get());
        }
    }
    pub fn stop(self) {
        if let Some(waiting) = self.0.try_with(Rc::clone) {
            waiting.epoch.set(waiting.epoch.get().wrapping_add(1));
            let old = waiting.alarm.borrow_mut().take();
            drop(old);
        }
    }
}
