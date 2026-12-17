//! UI-thread alarms used only at stage boundaries. Dropping the returned
//! token must retire the callback. A generation check also rejects late ticks.
use super::timeline::Player;
use std::{
    any::Any,
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[doc(hidden)]
pub type Alarm = Box<dyn Any>;
type Schedule = fn(u32, Rc<dyn Fn()>) -> Option<Alarm>;

#[derive(Clone, Copy)]
pub struct AnimationClock {
    now: fn() -> f64,
    schedule: Schedule,
}

impl AnimationClock {
    /// Monotonic time in milliseconds and a one-shot event on the UI thread.
    /// A scheduler returns None if the host can no longer post events.
    pub const fn new(now: fn() -> f64, schedule: Schedule) -> Self {
        Self { now, schedule }
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    pub fn native(schedule: Schedule) -> Self {
        fn now() -> f64 {
            thread_local! { static EPOCH:std::time::Instant=std::time::Instant::now(); }
            EPOCH.with(|t| t.elapsed().as_secs_f64() * 1_000.)
        }
        Self::new(now, schedule)
    }
    pub(crate) fn time(self) -> f64 {
        (self.now)()
    }
    #[doc(hidden)]
    pub fn alarm(self, ms: u32, call: Rc<dyn Fn()>) -> Option<Alarm> {
        (self.schedule)(ms, call)
    }
}

struct Context {
    clock: Option<AnimationClock>,
    reduced: Cell<bool>,
    players: RefCell<Vec<Weak<Player>>>,
}

/// One per mounted tree. Hidden windows and reusable cells share a clock.
#[doc(hidden)]
#[derive(Clone, Default)]
pub struct AnimationContext(Option<Rc<Context>>);
impl AnimationContext {
    pub fn new(clock: Option<AnimationClock>) -> Self {
        Self(clock.map(|clock| {
            Rc::new(Context {
                clock: Some(clock),
                reduced: Cell::new(false),
                players: RefCell::default(),
            })
        }))
    }
    pub(crate) fn clock(&self) -> Option<AnimationClock> {
        self.0
            .as_ref()
            .filter(|c| !c.reduced.get())
            .and_then(|c| c.clock)
    }
    /// A wait that reduced motion does not end.
    pub(crate) fn alarm(&self, ms: u32, call: Rc<dyn Fn()>) -> Option<Alarm> {
        self.0.as_ref()?.clock?.alarm(ms, call)
    }
    pub(crate) fn register(&self, player: &Rc<Player>) {
        let Some(c) = self.0.as_ref() else { return };
        let mut players = c.players.borrow_mut();
        players.retain(|p| p.strong_count() > 0);
        players.push(Rc::downgrade(player));
    }
    pub fn reduce_motion(&self, reduced: bool) {
        let Some(c) = self.0.as_ref() else { return };
        if c.reduced.replace(reduced) == reduced || !reduced {
            return;
        }
        let players = c
            .players
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .collect::<Vec<_>>();
        for p in players {
            p.reduce()
        }
    }
}
