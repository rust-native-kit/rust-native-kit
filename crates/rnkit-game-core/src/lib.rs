//! Advance a playable or headless world independently of the display clock.
pub mod combat;
mod rate;
pub use rate::TickRate;
pub mod schedule;
use bevy::prelude::*;
pub use rnkit_game_input::Input;
pub use schedule::{GameTick, Simulation, TickStage, TickTime, TickWorld};
use std::time::Duration;

/// Compatibility constants for default-rate games. For a configurable
/// scene, use GameContext::delta or the current Session::tick_rate.
pub const HZ: u32 = TickRate::HZ_60.hz();
pub const DT: f32 = TickRate::HZ_60.delta();
pub const MAX_STEPS: u32 = TickRate::HZ_60.max_steps();

pub trait Game: Send + Sync + 'static {
    /// Sampled once at session creation. Render frequency is independent.
    fn tick_rate(&self) -> TickRate {
        TickRate::default()
    }
    fn tick(&mut self, input: Input);
    /// Drop transient controls when the host loses a view or focus.
    fn cancel_input(&mut self) {}
}

/// Independent of the view lifetime. The host passes elapsed time once per
/// session, regardless of the number of cameras rendering it.
#[derive(Resource)]
pub struct Session<G: Game> {
    pub game: G,
    pub ticks: u64,
    rate: TickRate,
    pending: Input,
    fraction: u64,
    direct_step: bool,
    discarded: u128,
    paused: bool,
}
impl<G: Game> Session<G> {
    pub fn new(game: G) -> Self {
        Self {
            rate: game.tick_rate(),
            game,
            ticks: 0,
            pending: Input::default(),
            fraction: 0,
            direct_step: true,
            discarded: 0,
            paused: false,
        }
    }
    pub fn tick_rate(&self) -> TickRate {
        self.rate
    }
    /// Remaining wall time to the next fixed step, rounded up to a whole
    /// nanosecond. An inactive session has no deadline. No float conversion.
    pub fn until_next_tick(&self) -> Option<Duration> {
        (!self.paused).then(|| {
            Duration::from_nanos(
                (1_000_000_000 - self.fraction).div_ceil(u64::from(self.rate.hz())),
            )
        })
    }
    pub fn elapsed(&self) -> Duration {
        self.rate.elapsed(self.ticks)
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn cancel_input(&mut self) {
        self.game.cancel_input();
        self.pending = Input::default();
        self.fraction = 0;
        self.direct_step = true;
    }
    pub fn pause(&mut self, value: bool) {
        if value {
            self.game.cancel_input();
        }
        self.paused = value;
        self.direct_step = true;
        self.pending = Input::default();
        self.fraction = 0;
    }
    pub fn alpha(&self) -> f32 {
        self.fraction as f32 / 1e9
    }
    /// Rendering weight. Explicit single steps (editor, server and on-demand
    /// frames) show the new pose immediately, without replaying the old pose.
    pub fn display_alpha(&self) -> f32 {
        if self.direct_step || self.ticks == 0 {
            1.
        } else {
            self.alpha()
        }
    }
    /// Local time discarded by the catch-up limit. Does not include time
    /// while paused or intervals the platform never delivered.
    pub fn discarded_time(&self) -> Duration {
        Duration::from_nanos((self.discarded / self.rate.hz() as u128).min(u64::MAX as u128) as u64)
    }
    fn buffer(&mut self, input: Input) {
        self.pending.direction = if input.direction.is_finite() {
            input.direction.clamp_length_max(1.)
        } else {
            Vec2::ZERO
        };
        self.pending.action |= input.action;
        self.pending.secondary |= input.secondary;
        self.pending.reset |= input.reset;
    }
    fn tick(&mut self) {
        self.game.tick(self.pending);
        self.pending.action = false;
        self.pending.secondary = false;
        self.pending.reset = false;
        self.ticks += 1;
    }
    /// Advance one exact tick, for frame-by-frame replay or deterministic tests.
    /// The displayed pose after a manual step is the current game state.
    pub fn step(&mut self, input: Input) {
        if self.prepare_step(input) {
            self.tick();
        }
    }
    fn prepare_step(&mut self, input: Input) -> bool {
        if self.paused {
            return false;
        }
        self.fraction = 0;
        self.direct_step = true;
        self.buffer(input);
        true
    }
    pub fn advance(&mut self, elapsed: Duration, input: Input) -> u32 {
        let n = self.prepare(elapsed, input);
        for _ in 0..n {
            self.tick();
        }
        n
    }
    fn prepare(&mut self, elapsed: Duration, input: Input) -> u32 {
        if self.paused {
            return 0;
        }
        self.buffer(input);
        // Accumulate integer nanoseconds times Hz. No per-tick floating point drift.
        let scaled = elapsed.as_nanos() * self.rate.hz() as u128;
        let accepted = scaled.min(self.rate.max_steps() as u128 * 1_000_000_000);
        self.discarded = self.discarded.saturating_add(scaled - accepted);
        self.direct_step = false;
        self.fraction += accepted as u64;
        let n = (self.fraction / 1_000_000_000) as u32;
        self.fraction %= 1_000_000_000;
        n
    }
}

/// Rolling distribution. Updates are allocation free. Sorting only occurs
/// when the diagnostics panel requests a summary.
#[derive(Resource)]
pub struct Frames {
    values: [u32; 240],
    count: usize,
}
impl Default for Frames {
    fn default() -> Self {
        Self {
            values: [0; 240],
            count: 0,
        }
    }
}
impl Frames {
    pub fn record(&mut self, d: Duration) {
        self.values[self.count % 240] = d.as_micros().min(u32::MAX as u128) as u32;
        self.count += 1;
    }
    pub fn len(&self) -> usize {
        self.count.min(self.values.len())
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    /// Samples in storage order. After wraparound this is a distribution,
    /// not a chronological trace.
    pub fn samples_us(&self) -> &[u32] {
        &self.values[..self.len()]
    }
    /// Average game-loop frames per second over the retained intervals.
    /// This includes stalls. It does not measure display presentation times.
    pub fn mean_fps(&self) -> Option<f64> {
        let us: u64 = self.samples_us().iter().map(|&t| u64::from(t)).sum();
        (us != 0).then(|| self.len() as f64 * 1_000_000. / us as f64)
    }
    pub fn over_budget(&self, hz: u32) -> usize {
        self.samples_us()
            .iter()
            .filter(|&&us| us as u64 * hz as u64 > 1_000_000)
            .count()
    }
    pub fn percentiles_ms(&self) -> [f32; 3] {
        let mut values = self.values;
        let n = self.count.min(240);
        if n == 0 {
            return [0.; 3];
        }
        values[..n].sort_unstable();
        [50, 95, 99].map(|p| values[(n * p).div_ceil(100) - 1] as f32 / 1000.)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Log(Vec<Input>);
    impl Game for Log {
        fn tick(&mut self, i: Input) {
            self.0.push(i)
        }
    }
    #[test]
    fn exact_step_preserves_queued_edges_and_respects_pause() {
        let mut session = Session::new(Log::default());
        session.advance(
            Duration::from_millis(5),
            Input {
                action: true,
                ..default()
            },
        );
        session.step(Input::default());
        session.step(Input::default());
        session.pause(true);
        session.step(Input::default());
        assert_eq!(session.ticks, 2);
        assert_eq!(session.alpha(), 0.);
        assert!(session.game.0[0].action);
        assert!(!session.game.0[1].action);
    }
    #[test]
    fn cadence() {
        let mut s = Session::new(Log::default());
        for _ in 0..1000 {
            s.advance(Duration::from_millis(1), Input::default());
        }
        assert_eq!(s.ticks, 60);
        assert_eq!(s.alpha(), 0.);
    }
    #[test]
    fn queued_action_and_resume() {
        let mut s = Session::new(Log::default());
        let tap = Input {
            action: true,
            ..default()
        };
        s.advance(Duration::from_millis(3), tap);
        assert_eq!(
            s.advance(Duration::from_secs(5), Input::default()),
            MAX_STEPS
        );
        assert_eq!(s.game.0.iter().filter(|i| i.action).count(), 1);
        s.pause(true);
        s.advance(Duration::from_secs(4), tap);
        s.pause(false);
        assert_eq!(s.advance(Duration::from_millis(1), Input::default()), 0);
        assert_eq!(s.ticks, 6);
    }
    #[test]
    fn display_interpolation_accounts_for_explicit_steps_and_discarded_time() {
        let mut s = Session::new(Log::default());
        s.advance(Duration::from_millis(25), Input::default());
        assert_eq!(s.ticks, 1);
        assert_eq!(s.display_alpha(), 0.5);
        s.step(Input::default());
        assert_eq!(s.display_alpha(), 1.);
        s.advance(Duration::from_secs(1), Input::default());
        assert_eq!(s.discarded_time(), Duration::from_millis(900));
    }
    #[test]
    fn distribution() {
        let mut f = Frames::default();
        for i in 1..=100 {
            f.record(Duration::from_millis(i));
        }
        assert_eq!(f.percentiles_ms(), [50., 95., 99.]);
    }

    #[test]
    fn frame_rate_includes_a_stall_until_it_leaves_the_history() {
        let mut frames = Frames::default();
        assert_eq!(frames.mean_fps(), None);
        frames.record(Duration::from_millis(110));
        for _ in 1..240 {
            frames.record(Duration::from_millis(10));
        }
        assert_eq!(frames.mean_fps(), Some(96.));
        frames.record(Duration::from_millis(10));
        assert_eq!(frames.mean_fps(), Some(100.));
    }
}
