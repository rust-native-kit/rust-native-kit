//! A score compiles a small number of property writes per stage. The host
//! schedules one deadline per group, without a recurring frame callback.
use crate::{Animatable, Animation, AnimationContext, Clip, Curve, clock::Alarm};
use rnkit_lifecycle::{Updater, updater};
use rnkit_reactive::{ModelScope, State, state};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Lane {
    value: Animatable,
    initial: f32,
    last: f32,
    ticket: Cell<Option<u64>>,
}
impl Lane {
    fn owned(&self) -> bool {
        self.ticket
            .get()
            .is_some_and(|epoch| self.value.owns(epoch))
    }
    fn set(&self, value: f32, rule: Animation) {
        if self.owned() {
            self.value.write(value, rule)
        }
    }
    fn snap(&self, value: f32) {
        self.set(value, Animation::instant())
    }
}
struct Part {
    lane: usize,
    clip: Clip,
}
struct Stage {
    start: u64,
    end: u64,
    parts: Vec<Part>,
}
#[derive(Default)]
struct Score {
    lanes: Vec<Lane>,
    stages: Vec<Stage>,
    total: u64,
}

impl Score {
    fn push(&mut self, clips: impl IntoIterator<Item = Clip>) {
        let mut parts = Vec::new();
        let mut length = 0;
        for clip in clips {
            let lane = self
                .lanes
                .iter()
                .position(|l| l.value.same(clip.driver))
                .unwrap_or_else(|| {
                    let id = self.lanes.len();
                    // Prepare even the last stage before the view is mounted.
                    if clip.driver.get() != clip.start {
                        clip.driver.snap_to(clip.start);
                    }
                    self.lanes.push(Lane {
                        value: clip.driver,
                        initial: clip.start,
                        last: clip.start,
                        ticket: Cell::new(None),
                    });
                    id
                });
            assert!(
                !parts.iter().any(|p: &Part| p.lane == lane),
                "two simultaneous clips cannot own the same value"
            );
            assert_eq!(
                self.lanes[lane].last, clip.start,
                "successive clips must meet at the same value"
            );
            self.lanes[lane].last = clip.end;
            let rule = clip.animation;
            if !rule.is_instant() {
                length = length.max(rule.duration().saturating_add(rule.delay()))
            }
            parts.push(Part { lane, clip });
        }
        if parts.is_empty() {
            return;
        }
        let start = self.total;
        self.total += u64::from(length);
        self.stages.push(Stage {
            start,
            end: self.total,
            parts,
        });
    }
    fn claim(&self) {
        for lane in &self.lanes {
            lane.ticket.set(lane.value.claim())
        }
    }
    fn valid(&self) -> bool {
        self.lanes.iter().any(Lane::owned)
    }
    fn endpoint(&self, reverse: bool) {
        for lane in &self.lanes {
            lane.snap(if reverse { lane.initial } else { lane.last })
        }
    }
    fn freeze(&self) {
        for lane in &self.lanes {
            if lane.owned() {
                lane.snap(lane.value.current())
            }
        }
    }
    fn seek(&self, at: u64) {
        let mut values = self.lanes.iter().map(|l| l.initial).collect::<Vec<_>>();
        for stage in &self.stages {
            if at < stage.start {
                break;
            }
            for Part { lane, clip } in &stage.parts {
                let elapsed = at - stage.start;
                let a = clip.animation;
                let t = if a.is_instant() {
                    1.
                } else {
                    (elapsed.saturating_sub(u64::from(a.delay())) as f32 / a.duration() as f32)
                        .clamp(0., 1.)
                };
                let k = sample(a.curve(), t);
                values[*lane] = clip.start * (1. - k) + clip.end * k;
            }
        }
        for (lane, value) in self.lanes.iter().zip(values) {
            lane.snap(value)
        }
    }
}
// Seeking needs one deterministic value. Actual playback uses the host curve.
fn sample(curve: Curve, t: f32) -> f32 {
    match curve {
        Curve::Linear => t,
        Curve::EaseIn => t * t * t,
        Curve::EaseOut => 1. - (1. - t).powi(3),
        Curve::EaseInOut => t * t * (3. - 2. * t),
        Curve::Spring => 1. + (t - 1.).powi(2) * (2.25 * (t - 1.) + 1.25),
    }
}

impl Stage {
    fn issue(&self, score: &Score, at: u64, reverse: bool) {
        for Part { lane, clip } in &self.parts {
            let lane = &score.lanes[*lane];
            if !lane.owned() {
                continue;
            }
            let mut a = clip.animation;
            let from = self.start + u64::from(a.delay());
            let to = from + u64::from(a.duration());
            let (end, delay, duration) = if reverse {
                a.curve = match a.curve {
                    Curve::EaseIn => Curve::EaseOut,
                    Curve::EaseOut => Curve::EaseIn,
                    other => other,
                };
                a.velocity = -a.velocity;
                (
                    clip.start,
                    at.saturating_sub(to),
                    at.min(to).saturating_sub(from),
                )
            } else {
                (
                    clip.end,
                    from.saturating_sub(at),
                    to.saturating_sub(from.max(at)),
                )
            };
            if a.is_instant() || duration == 0 {
                lane.snap(end)
            } else {
                lane.set(end, a.delay_ms(delay as u32).duration_ms(duration as u32))
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Ready,
    Primed,
    Playing,
    Paused,
    Ended,
    Cancelled,
}

pub(crate) struct Player {
    context: AnimationContext,
    wake: Updater,
    score: RefCell<Score>,
    timer: RefCell<Option<Alarm>>,
    epoch: Cell<u64>,
    mode: Cell<Mode>,
    cursor: Cell<u64>,
    reverse: Cell<bool>,
    anchor: Cell<f64>,
    limit: Cell<u64>,
    finish: RefCell<Option<Rc<dyn Fn()>>>,
}

impl Player {
    fn retire(&self) {
        self.epoch.set(self.epoch.get().wrapping_add(1));
        drop(self.timer.take());
    }
    fn running(&self) -> bool {
        matches!(self.mode.get(), Mode::Primed | Mode::Playing)
    }
    fn now(&self) -> u64 {
        let cursor = self.cursor.get();
        let Some(clock) = self
            .context
            .clock()
            .filter(|_| self.mode.get() == Mode::Playing)
        else {
            return cursor;
        };
        let delta = (clock.time() - self.anchor.get()).max(0.).round() as u64;
        if self.reverse.get() {
            cursor.saturating_sub(delta).max(self.limit.get())
        } else {
            cursor.saturating_add(delta).min(self.limit.get())
        }
    }
    fn post(self: &Rc<Self>, ms: u32) {
        let Some(clock) = self.context.clock() else {
            self.complete(true);
            return;
        };
        let weak = Rc::downgrade(self);
        let epoch = self.epoch.get();
        let wake = self.wake.clone();
        let callback = Rc::new(move || {
            let Some(p) = weak
                .upgrade()
                .filter(|p| p.epoch.get() == epoch && p.running())
            else {
                return;
            };
            wake.run(|| {
                p.cursor.set(p.limit.get());
                p.advance()
            });
        });
        let Some(timer) = clock.alarm(ms, callback) else {
            self.complete(true);
            return;
        };
        self.timer.replace(Some(timer));
    }
    fn complete(&self, snap: bool) {
        self.retire();
        let score = self.score.borrow();
        let reverse = self.reverse.get();
        self.cursor.set(if reverse { 0 } else { score.total });
        self.mode.set(Mode::Ended);
        if snap {
            score.endpoint(reverse)
        }
        let valid = score.valid();
        drop(score);
        let finish = self.finish.borrow().clone();
        if valid && let Some(f) = finish {
            f()
        }
    }
    pub(crate) fn reduce(&self) {
        if self.running() && self.wake.is_alive() {
            self.complete(true)
        }
    }
    fn advance(self: &Rc<Self>) {
        self.retire();
        let Some(clock) = self.context.clock() else {
            self.complete(true);
            return;
        };
        let at = self.cursor.get();
        let reverse = self.reverse.get();
        let score = self.score.borrow();
        if !score.valid() {
            self.mode.set(Mode::Cancelled);
            return;
        }
        let index = score.stages.partition_point(|stage| {
            if reverse {
                stage.start < at
            } else {
                stage.end <= at
            }
        });
        let stage = if reverse {
            index.checked_sub(1).map(|i| &score.stages[i])
        } else {
            score.stages.get(index)
        };
        // Zero-length clips at a boundary run in declaration order.
        let first = score.stages.partition_point(|s| s.end < at);
        let last = score.stages.partition_point(|s| s.start <= at);
        let instantaneous = &score.stages[first..last];
        for n in 0..instantaneous.len() {
            let s = &instantaneous[if reverse {
                instantaneous.len() - 1 - n
            } else {
                n
            }];
            if s.start == s.end {
                s.issue(&score, at, reverse)
            }
        }
        let Some(stage) = stage else {
            drop(score);
            self.complete(false);
            return;
        };
        let limit = if reverse { stage.start } else { stage.end };
        stage.issue(&score, at, reverse);
        drop(score);
        self.limit.set(limit);
        self.anchor.set(clock.time());
        self.mode.set(Mode::Playing);
        self.post(at.abs_diff(limit) as u32);
    }
    fn start(self: &Rc<Self>, reverse: bool) {
        self.retire();
        self.reverse.set(reverse);
        let score = self.score.borrow();
        score.claim();
        let start = if reverse { score.total } else { 0 };
        self.cursor.set(start);
        self.limit.set(start);
        if self.context.clock().is_none() || score.total == 0 {
            drop(score);
            self.complete(true);
            return;
        }
        score.endpoint(!reverse);
        drop(score);
        self.mode.set(Mode::Primed);
        // A separate turn lets hosts commit the first frame, even on replay.
        self.post(16);
    }
    fn pause(&self) {
        if !self.running() {
            return;
        }
        self.cursor.set(self.now());
        self.retire();
        self.score.borrow().freeze();
        self.mode.set(Mode::Paused);
    }
}

/// A screen-owned sequence of parallel stages. Playback can be controlled
/// from independent callbacks because the handle is Copy. Declare stages and
/// their start values inside the screen builder, before the first mount.
#[derive(Clone, Copy)]
pub struct Timeline(State<Rc<Player>>);

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}
impl Timeline {
    #[track_caller]
    pub fn new() -> Self {
        let context = ModelScope::provided::<AnimationContext>().unwrap_or_default();
        let player = Rc::new(Player {
            context: context.clone(),
            wake: updater(),
            score: RefCell::default(),
            timer: RefCell::default(),
            epoch: Cell::new(0),
            mode: Cell::new(Mode::Ready),
            cursor: Cell::new(0),
            reverse: Cell::new(false),
            anchor: Cell::new(0.),
            limit: Cell::new(0),
            finish: RefCell::default(),
        });
        context.register(&player);
        Self(state(|| player))
    }
    pub fn together(self, clips: impl IntoIterator<Item = Clip>) -> Self {
        let p = self.0.get();
        assert!(
            p.mode.get() == Mode::Ready,
            "declare stages before playback"
        );
        p.score.borrow_mut().push(clips);
        self
    }
    pub fn then(self, clip: Clip) -> Self {
        self.together([clip])
    }
    /// Run once at either natural end, including reduced motion. Cancellation
    /// and seeking never synthesize a finish event.
    pub fn on_finish(self, finish: impl Fn() + 'static) -> Self {
        self.0.get().finish.replace(Some(Rc::new(finish)));
        self
    }
    pub fn play(self) {
        if let Some(p) = self.player() {
            p.start(false)
        }
    }
    pub fn pause(self) {
        if let Some(p) = self.player() {
            p.pause()
        }
    }
    pub fn resume(self) {
        if let Some(p) = self.player()
            && p.mode.get() == Mode::Paused
        {
            p.advance()
        }
    }
    /// Reverse at the displayed position. From rest play from the opposite end.
    pub fn reverse(self) {
        let Some(p) = self.player() else { return };
        match p.mode.get() {
            Mode::Ready | Mode::Cancelled => p.start(true),
            Mode::Ended => p.start(!p.reverse.get()),
            _ => {
                p.pause();
                p.reverse.set(!p.reverse.get());
                p.advance();
            }
        }
    }
    /// Seek to a normalized position and stay paused. Offsets and angles
    /// use the same logical units as the original clips.
    pub fn progress(self, fraction: f32) {
        let Some(p) = self.player().filter(|_| fraction.is_finite()) else {
            return;
        };
        p.retire();
        let score = p.score.borrow();
        score.claim();
        let cursor = (f64::from(fraction.clamp(0., 1.)) * score.total as f64).round() as u64;
        p.cursor.set(cursor);
        p.mode.set(Mode::Paused);
        score.seek(cursor);
    }
    pub fn cancel(self) {
        if let Some(p) = self.player() {
            p.pause();
            p.mode.set(Mode::Cancelled);
        }
    }
    pub fn duration_ms(self) -> u64 {
        self.player().map_or(0, |p| p.score.borrow().total)
    }
    pub fn is_playing(self) -> bool {
        self.player()
            .is_some_and(|p| p.running() && p.score.borrow().valid())
    }
    pub fn position(self) -> f32 {
        let Some(p) = self.player() else { return 0. };
        let duration = p.score.borrow().total;
        if duration == 0 {
            return if p.mode.get() == Mode::Ended { 1. } else { 0. };
        }
        (p.now() as f64 / duration as f64) as f32
    }
    fn player(self) -> Option<Rc<Player>> {
        self.0.try_with(Rc::clone)
    }
}
