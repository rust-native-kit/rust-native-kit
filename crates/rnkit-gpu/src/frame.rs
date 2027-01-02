//! Decide when to submit work to a native surface. No sleeps or timers are
//! started by this module. A display callback samples the controller once.
use bevy::prelude::Resource;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::Waker,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RenderMode {
    /// Follow the display refresh rate.
    #[default]
    Display,
    /// Limit submissions to the requested rate, bounded by the display.
    Continuous { fps: u32 },
    /// Render while something changes. Input, resizing and commands wake it.
    OnDemand,
    /// Render at the display rate after interaction, then ease to 15 Hz.
    Adaptive,
    /// Preserve the session while skipping updates and presentation.
    Paused,
}
impl RenderMode {
    fn normalized(self) -> Self {
        match self {
            Self::Continuous { fps: 0 } => Self::Paused,
            other => other,
        }
    }
}
/// Native scheduling observations for the current render mode and surface.
/// An update is a granted CPU frame, not a guarantee of display scanout.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct FrameStats {
    pub polls: u64,
    pub updates: u64,
    /// Extra OnDemand submissions after the host reported a dropped image.
    pub presentation_retries: u64,
    pub elapsed: Duration,
    pub requested_fps: Option<u32>,
    pub omitted_moves: u64,
    pub rejected_pointers: u64,
    pub pointer_resets: u64,
    initial_update: bool,
}
impl FrameStats {
    pub fn skipped(self) -> u64 {
        self.polls.saturating_sub(self.updates)
    }
    pub fn poll_hz(self) -> Option<f64> {
        (!self.elapsed.is_zero())
            .then(|| self.polls.saturating_sub(1) as f64 / self.elapsed.as_secs_f64())
    }
    pub fn update_hz(self) -> Option<f64> {
        (!self.elapsed.is_zero()).then(|| {
            self.updates.saturating_sub(u64::from(self.initial_update)) as f64
                / self.elapsed.as_secs_f64()
        })
    }
}
#[derive(Default)]
struct State {
    started: Option<Instant>,
    stats: FrameStats,
    mode: RenderMode,
    pending: bool,
    last: Option<Instant>,
    next: Option<Instant>,
    activity: Option<Instant>,
    warmup: u8,
    presentation: u64,
    retry: bool,
    attempts: u8,
    epoch: u64,
    wake: Option<Waker>,
    hidden: bool,
    covered: bool,
    detached: bool,
    pause: Option<Arc<AtomicBool>>,
}
impl State {
    const MAX_RETRIES: u8 = 2;
    fn invalidate_presentation(&mut self) {
        self.presentation = self.presentation.wrapping_add(1).max(1);
        self.retry = false;
    }
    fn final_submission(&self) -> bool {
        self.mode == RenderMode::OnDemand
            && !self.paused()
            && !self.pending
            && !self.retry
            && self.warmup == 0
            && self.last.is_some()
            && self.attempts < Self::MAX_RETRIES
    }
    fn paused(&self) -> bool {
        self.hidden || self.detached || self.mode == RenderMode::Paused
    }
    fn publish_pause(&self) {
        if let Some(flag) = &self.pause {
            flag.store(self.paused(), Ordering::Release);
        }
    }
}
/// Cloneable request channel. It retains only timing state, never a surface,
/// render world or display callback.
#[derive(Resource, Clone, Default)]
pub struct FrameControl(Arc<Mutex<State>>);
impl FrameControl {
    pub fn new(mode: RenderMode) -> Self {
        Self(Arc::new(Mutex::new(State {
            mode: mode.normalized(),
            ..Default::default()
        })))
    }
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn mode(&self) -> RenderMode {
        self.state().mode
    }
    pub fn stats(&self) -> FrameStats {
        self.state().stats
    }
    /// Platform adapters report the preference they submitted to the OS.
    pub fn record_request(&self, fps: Option<u32>) {
        self.state().stats.requested_fps = fps;
    }
    pub fn set_mode(&self, mode: RenderMode) {
        let mut s = self.state();
        let mode = mode.normalized();
        if s.mode != mode {
            s.invalidate_presentation();
            if mode == RenderMode::Paused {
                s.epoch = s.epoch.wrapping_add(1);
            }
            s.mode = mode;
            s.publish_pause();
            s.started = None;
            s.stats = FrameStats {
                requested_fps: s.stats.requested_fps,
                ..Default::default()
            };
            s.next = None;
            s.last = None;
            s.pending = true;
            let wake = s.wake.take();
            drop(s);
            if let Some(w) = wake {
                w.wake();
            }
        }
    }
    /// A per-mount, read-only mirror for real-time subsystems like audio.
    /// Consumers load the flag without locking or retaining the frame clock.
    /// A parked OnDemand display is not a suspended game.
    pub fn pause_signal(&self) -> Arc<AtomicBool> {
        let mut s = self.state();
        let paused = s.paused();
        s.pause
            .get_or_insert_with(|| Arc::new(AtomicBool::new(paused)))
            .clone()
    }
    /// OS visibility is separate from the game-requested render mode.
    /// This method does not force the display clock to keep running.
    pub fn set_view_hidden(&self, hidden: bool) {
        let mut s = self.state();
        if s.hidden != hidden {
            s.invalidate_presentation();
        }
        s.hidden = hidden;
        s.publish_pause();
    }
    /// Desired presentation rate. The OS and display make the final decision.
    /// A sleeping view clears high-refresh requests without stopping its clock.
    pub fn preferred_fps(&self, now: Instant, maximum: u32) -> Option<u32> {
        if maximum == 0 {
            return None;
        }
        let state = self.state();
        match state.mode {
            RenderMode::Display => Some(maximum),
            RenderMode::Continuous { fps } => Some(fps.min(maximum)),
            RenderMode::Adaptive
                if !state.pending
                    && state.activity.is_some_and(|t| {
                        now.saturating_duration_since(t) > Duration::from_millis(450)
                    }) =>
            {
                Some(15.min(maximum))
            }
            RenderMode::Adaptive => Some(maximum),
            RenderMode::OnDemand | RenderMode::Paused => None,
        }
    }
    /// Drop held and buffered inputs after a focus change, independently
    /// of visibility, audio and presentation. No on-demand tick is forced.
    pub fn cancel_input(&self) {
        let mut state = self.state();
        state.epoch = state.epoch.wrapping_add(1);
    }
    /// A paused display can skip all host systems until resumed.
    pub fn input_epoch(&self) -> u64 {
        self.state().epoch
    }
    /// The adapter samples the pause flag and generation under one lock.
    pub fn active_input_epoch(&self) -> Option<u64> {
        let state = self.state();
        (state.mode != RenderMode::Paused).then_some(state.epoch)
    }
    /// Keep input loss observable, including between two simulation ticks.
    pub fn record_pointer_pressure(&self, moves: u64, rejected: u64, resets: u64) {
        if moves | rejected | resets == 0 {
            return;
        }
        let mut state = self.state();
        state.stats.omitted_moves = state.stats.omitted_moves.saturating_add(moves);
        state.stats.rejected_pointers = state.stats.rejected_pointers.saturating_add(rejected);
        state.stats.pointer_resets = state.stats.pointer_resets.saturating_add(resets);
        if resets > 0 {
            state.epoch = state.epoch.wrapping_add(1);
        }
    }
    /// Called by a native display driver before it stops scheduling
    /// callbacks. Registration and the pending-work check must be atomic.
    /// The waker must schedule work on the owning UI thread.
    pub fn park_if_idle(&self, wake: &Waker) -> bool {
        let mut s = self.state();
        let idle = s.mode == RenderMode::Paused
            || (s.mode == RenderMode::OnDemand
                && !s.pending
                && !s.retry
                && s.warmup == 0
                && s.last.is_some());
        if idle {
            let previous = s.wake.replace(wake.clone());
            drop(s);
            drop(previous);
        }
        idle
    }
    /// For native hosts. Observe the final OnDemand submission only, using
    /// the returned nonzero identifier with this same clock.
    #[doc(hidden)]
    pub fn presentation_to_watch(&self) -> Option<u64> {
        let s = self.state();
        s.final_submission().then_some(s.presentation)
    }
    /// A newer submission, user request or lifecycle change supersedes the
    /// callback. Only an explicitly dropped image warrants another attempt.
    #[doc(hidden)]
    pub fn retry_presentation(&self, id: u64) -> bool {
        let mut s = self.state();
        if s.presentation != id || !s.final_submission() {
            return false;
        }
        s.retry = true;
        let wake = s.wake.take();
        drop(s);
        if let Some(w) = wake {
            w.wake();
        }
        true
    }
    pub fn request(&self) {
        let mut s = self.state();
        s.pending = true;
        if s.mode == RenderMode::Paused {
            return;
        }
        let wake = s.wake.take();
        drop(s);
        if let Some(w) = wake {
            w.wake();
        }
    }
    /// Draw, but show nothing of it yet, while the first picture is not complete.
    pub fn cover(&self, covered: bool) {
        self.state().covered = covered;
    }
    pub fn is_covered(&self) -> bool {
        self.state().covered
    }
    /// A finite number of frames for initial asynchronous pipeline compilation.
    pub fn warm_up(&self, frames: u8) {
        let mut s = self.state();
        s.warmup = s.warmup.max(frames);
        if s.mode == RenderMode::Paused || frames == 0 {
            return;
        }
        let wake = s.wake.take();
        drop(s);
        if let Some(w) = wake {
            w.wake();
        }
    }
    /// Never accumulate simulation time during a detached or hidden interval.
    pub fn reset(&self) {
        let mut s = self.state();
        s.invalidate_presentation();
        s.detached = true;
        s.publish_pause();
        s.last = None;
        s.next = None;
        s.activity = None;
        s.started = None;
        s.stats = FrameStats {
            requested_fps: s.stats.requested_fps,
            ..Default::default()
        };
        s.epoch = s.epoch.wrapping_add(1);
        s.pending = true;
        let wake = s.wake.take();
        drop(s);
        if let Some(w) = wake {
            w.wake();
        }
    }
    /// Return the elapsed time for this frame or None to skip GPU submission.
    /// Use once per display callback, even when several cameras share a view.
    pub fn poll(&self, now: Instant) -> Option<Duration> {
        let mut s = self.state();
        let start = *s.started.get_or_insert(now);
        s.stats.polls = s.stats.polls.saturating_add(1);
        s.stats.elapsed = now.saturating_duration_since(start);
        if s.mode == RenderMode::Paused {
            return None;
        }
        if s.detached {
            s.detached = false;
            s.publish_pause();
        }
        let urgent = s.pending || s.retry || s.last.is_none() || s.warmup != 0;
        if urgent {
            s.activity = Some(now);
        }
        let period = match s.mode {
            RenderMode::OnDemand if !urgent => return None,
            RenderMode::Continuous { fps } => Some(Duration::from_nanos(
                (1_000_000_000 / fps.max(1) as u64).max(1),
            )),
            RenderMode::Adaptive
                if s.activity.is_some_and(|t| {
                    now.saturating_duration_since(t) > Duration::from_millis(450)
                }) =>
            {
                Some(Duration::from_nanos(1_000_000_000 / 15))
            }
            _ => None,
        };
        if let Some(period) = period {
            // Follow a running deadline instead of rounding every interval up
            // to a whole display refresh (e.g. 50 Hz on a 120 Hz monitor).
            let target = s.next.unwrap_or(now);
            // A small early allowance absorbs callback jitter around a
            // real VSync. The next deadline stays on the original timeline.
            let tolerance = (period / 16).min(Duration::from_micros(500));
            if target.saturating_duration_since(now) > tolerance {
                return None;
            }
            s.next = Some(if now.saturating_duration_since(target) >= period {
                now + period
            } else {
                target + period
            });
        } else {
            s.next = None;
        }
        s.stats.updates = s.stats.updates.saturating_add(1);
        if s.stats.polls == 1 {
            s.stats.initial_update = true;
        }
        let retry = s.retry && !s.pending && s.warmup == 0;
        s.invalidate_presentation();
        if retry {
            s.attempts += 1;
            s.stats.presentation_retries = s.stats.presentation_retries.saturating_add(1);
            // Do not run another fixed tick, or steal elapsed time from
            // the next real update. Input arriving before poll wins.
            return Some(Duration::ZERO);
        }
        s.attempts = 0;
        s.pending = false;
        s.warmup = s.warmup.saturating_sub(1);
        let elapsed = now.saturating_duration_since(s.last.replace(now).unwrap_or(now));
        Some(if elapsed > Duration::from_millis(250) {
            Duration::ZERO
        } else {
            elapsed
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn losing_keyboard_focus_preserves_the_display_and_audio() {
        let c = FrameControl::new(RenderMode::OnDemand);
        let t = Instant::now();
        c.poll(t).unwrap();
        let before = c.input_epoch();
        let muted = c.pause_signal();
        c.cancel_input();
        assert_eq!(c.active_input_epoch(), Some(before + 1));
        assert_eq!(c.mode(), RenderMode::OnDemand);
        assert!(c.poll(t + Duration::from_millis(100)).is_none());
        assert!(!muted.load(Ordering::Relaxed));
    }
    #[test]
    fn dropped_final_image_can_wake_twice_without_advancing_time() {
        use std::{sync::atomic::AtomicUsize, task::Wake};
        struct Driver(AtomicUsize);
        impl Wake for Driver {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::Relaxed);
            }
        }
        let counter = Arc::new(Driver(AtomicUsize::new(0)));
        let wake = Waker::from(counter.clone());
        let c = FrameControl::new(RenderMode::OnDemand);
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        assert_eq!(c.presentation_to_watch(), None);
        c.warm_up(2);
        c.poll(at(0)).unwrap();
        assert_eq!(c.presentation_to_watch(), None);
        c.poll(at(8)).unwrap();
        for i in 1..=2 {
            let id = c.presentation_to_watch().unwrap();
            assert!(c.park_if_idle(&wake));
            assert!(c.retry_presentation(id));
            assert_eq!(counter.0.load(Ordering::Relaxed), i);
            assert!(!c.retry_presentation(id));
            assert!(!c.park_if_idle(&wake));
            assert_eq!(c.poll(at(8 + i as u64 * 8)), Some(Duration::ZERO));
            assert!(!c.retry_presentation(id));
        }
        assert_eq!(c.stats().presentation_retries, 2);
        assert_eq!(c.presentation_to_watch(), None);
        assert!(c.park_if_idle(&wake));
        assert!(c.poll(at(32)).is_none());
        c.request();
        assert_eq!(c.poll(at(40)), Some(Duration::from_millis(32)));
        assert!(c.presentation_to_watch().is_some());
    }

    #[test]
    fn late_presentations_never_override_input_or_restart_a_suspended_view() {
        let c = FrameControl::new(RenderMode::OnDemand);
        let now = Instant::now();
        c.poll(now).unwrap();
        let first = c.presentation_to_watch().unwrap();
        c.request();
        assert!(!c.retry_presentation(first));
        c.poll(now).unwrap();
        assert!(!c.retry_presentation(first));
        let next = c.presentation_to_watch().unwrap();
        assert!(c.retry_presentation(next));
        c.request();
        let dt = Duration::from_millis(17);
        assert_eq!(c.poll(now + dt), Some(dt));
        assert_eq!(c.stats().presentation_retries, 0);
        let id = c.presentation_to_watch().unwrap();
        c.set_view_hidden(true);
        assert!(!c.retry_presentation(id));
        c.set_view_hidden(false);
        assert!(!c.retry_presentation(id));
        for mode in [
            RenderMode::Paused,
            RenderMode::Adaptive,
            RenderMode::Display,
            RenderMode::Continuous { fps: 60 },
        ] {
            c.request();
            c.poll(now + dt).unwrap();
            let id = c.presentation_to_watch().unwrap();
            c.set_mode(mode);
            assert_eq!(c.presentation_to_watch(), None);
            assert!(!c.retry_presentation(id));
            c.set_mode(RenderMode::OnDemand);
            c.poll(now + dt).unwrap();
            assert!(!c.retry_presentation(id));
        }
        let id = c.presentation_to_watch().unwrap();
        c.reset();
        assert!(!c.retry_presentation(id));
        c.poll(now + dt).unwrap();
        assert!(!c.retry_presentation(id));
    }
    #[test]
    fn pause_mirror_distinguishes_idle_hidden_paused_and_detached() {
        let t = Instant::now();
        let clock = FrameControl::new(RenderMode::OnDemand);
        let flag = clock.pause_signal();
        let suspended = || flag.load(Ordering::Acquire);
        assert!(clock.poll(t).is_some());
        assert!(clock.poll(t).is_none());
        assert!(!suspended(), "a parked window can still play music");
        clock.set_view_hidden(true);
        clock.request();
        assert!(clock.poll(t).is_some());
        assert!(suspended());
        clock.set_mode(RenderMode::Paused);
        clock.set_view_hidden(false);
        assert!(suspended());
        clock.reset();
        clock.set_mode(RenderMode::Display);
        assert!(suspended(), "detached window has not presented again");
        assert!(clock.poll(t).is_some());
        assert!(!suspended());
        let other = FrameControl::new(RenderMode::Paused);
        assert!(other.pause_signal().load(Ordering::Acquire));
        assert!(!suspended());
        drop(clock);
        assert_eq!(Arc::strong_count(&flag), 1);
    }

    #[test]
    fn only_requested_work_is_admitted_after_warmup() {
        let t = Instant::now();
        let control = FrameControl::new(RenderMode::OnDemand);
        control.warm_up(2);
        assert_eq!(control.poll(t), Some(Duration::ZERO));
        assert!(control.poll(t + Duration::from_millis(16)).is_some());
        assert!(control.poll(t + Duration::from_millis(32)).is_none());
        let worker = control.clone();
        std::thread::spawn(move || {
            worker.request();
            worker.request();
        })
        .join()
        .unwrap();
        assert_eq!(
            control.poll(t + Duration::from_secs(11)),
            Some(Duration::ZERO)
        );
        assert_eq!(control.poll(t + Duration::from_secs(12)), None);
    }
    #[test]
    fn sleeping_driver_cannot_lose_a_request_or_wake_while_paused() {
        use std::{
            sync::atomic::{AtomicUsize, Ordering},
            task::Wake,
        };
        struct Counter {
            n: AtomicUsize,
            clock: FrameControl,
        }
        impl Wake for Counter {
            fn wake(self: Arc<Self>) {
                // A driver is allowed to read the clock during wakeup.
                let _ = self.clock.stats();
                self.n.fetch_add(1, Ordering::SeqCst);
            }
        }
        let c = FrameControl::new(RenderMode::OnDemand);
        let signal = Arc::new(Counter {
            n: AtomicUsize::new(0),
            clock: c.clone(),
        });
        let w = Waker::from(signal.clone());
        let now = Instant::now();
        assert!(!c.park_if_idle(&w));
        c.poll(now).unwrap();
        c.request();
        assert!(!c.park_if_idle(&w));
        c.poll(now).unwrap();
        assert!(c.park_if_idle(&w));
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| c.request());
            }
        });
        assert_eq!(signal.n.load(Ordering::SeqCst), 1);
        c.poll(now).unwrap();
        c.set_mode(RenderMode::Paused);
        assert!(c.park_if_idle(&w));
        c.request();
        assert_eq!(signal.n.load(Ordering::SeqCst), 1);
        c.set_mode(RenderMode::OnDemand);
        assert_eq!(signal.n.load(Ordering::SeqCst), 2);
        c.poll(now).unwrap();
        assert!(c.park_if_idle(&w));
        c.warm_up(2);
        assert_eq!(signal.n.load(Ordering::SeqCst), 3);
        c.poll(now).unwrap();
        assert!(!c.park_if_idle(&w));
        c.poll(now).unwrap();
        assert!(c.park_if_idle(&w));
        c.reset();
        assert_eq!(signal.n.load(Ordering::SeqCst), 4);
    }
    #[test]
    fn pressure_resets_input_without_restart_or_clock_drift() {
        let c = FrameControl::default();
        let t = Instant::now();
        assert_eq!(c.poll(t), Some(Duration::ZERO));
        let before = c.active_input_epoch();
        c.record_pointer_pressure(18, 1, 0);
        assert_eq!(before, c.active_input_epoch());
        c.record_pointer_pressure(1, 2, 1);
        assert_ne!(before, c.active_input_epoch());
        let dt = Duration::from_millis(6);
        assert_eq!(c.poll(t + dt), Some(dt));
        let s = c.stats();
        assert_eq!(
            (s.omitted_moves, s.rejected_pointers, s.pointer_resets),
            (19, 3, 1)
        );
        c.set_mode(RenderMode::Paused);
        assert_eq!(None, c.active_input_epoch());
        c.set_mode(RenderMode::Display);
        assert_eq!(c.stats().pointer_resets, 0);
    }
    #[test]
    fn non_divisor_rates_do_not_drift() {
        let start = Instant::now();
        for fps in [15, 24, 30, 50, 60, 90, 120] {
            let c = FrameControl::new(RenderMode::Continuous { fps });
            let count = (0..1200)
                .filter(|i| {
                    c.poll(start + Duration::from_nanos(i * 1_000_000_000 / 120))
                        .is_some()
                })
                .count();
            assert_eq!(count, 10 * fps as usize);
        }
    }
    #[test]
    fn continuous_cap_survives_a_stream_of_input_and_exposes_measured_rates() {
        let clock = FrameControl::new(RenderMode::Continuous { fps: 60 });
        clock.record_request(Some(60));
        let start = Instant::now();
        for i in 0..=120 {
            clock.request();
            let _ = clock.poll(start + Duration::from_nanos(i * 1_000_000_000 / 120));
        }
        let stats = clock.stats();
        assert_eq!((stats.polls, stats.updates, stats.skipped()), (121, 61, 60));
        assert_eq!(
            (stats.poll_hz(), stats.update_hz()),
            (Some(120.), Some(60.))
        );
        assert_eq!(stats.requested_fps, Some(60));
        clock.set_mode(RenderMode::Paused);
        assert!(clock.poll(start + Duration::from_secs(2)).is_none());
        assert_eq!(clock.stats().updates, 0);
        clock.reset();
        assert_eq!(clock.stats().polls, 0);
    }
    #[test]
    fn jitter_near_vsync_does_not_halve_120_hz_or_uncap_60_hz() {
        let start = Instant::now();
        for fps in [30, 60, 120] {
            let clock = FrameControl::new(RenderMode::Continuous { fps });
            assert_eq!(clock.preferred_fps(start, 120), Some(fps));
            assert_eq!(clock.preferred_fps(start, 60), Some(fps.min(60)));
            let count = (0..1200)
                .filter(|i| {
                    let jitter = [180_000u64, 12_000, 250_000, 33_000][*i as usize % 4];
                    let dt = Duration::from_nanos(i * 1_000_000_000 / 120 + jitter);
                    clock.poll(start + dt).is_some()
                })
                .count();
            assert_eq!(count, 10 * fps as usize);
        }
        let mode = FrameControl::new(RenderMode::Adaptive);
        assert_eq!(mode.preferred_fps(start, 144), Some(144));
        mode.poll(start);
        assert_eq!(
            mode.preferred_fps(start + Duration::from_secs(1), 144),
            Some(15)
        );
        mode.set_mode(RenderMode::Paused);
        assert_eq!(mode.preferred_fps(start, 144), None);
    }
    #[test]
    fn pause_blocks_wakes_and_adaptive_slows_after_idle() {
        let now = Instant::now();
        let c = FrameControl::new(RenderMode::Continuous { fps: 0 });
        c.request();
        assert_eq!(c.poll(now), None);
        c.set_mode(RenderMode::Adaptive);
        assert_eq!(c.poll(now), Some(Duration::ZERO));
        assert_eq!(c.poll(now + Duration::from_secs(1)), Some(Duration::ZERO));
        assert_eq!(c.poll(now + Duration::from_millis(1016)), None);
        c.request();
        assert!(c.poll(now + Duration::from_millis(1017)).is_some());
    }
}
