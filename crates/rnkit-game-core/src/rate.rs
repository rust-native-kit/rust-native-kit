//! Fixed simulation rate, independent of OS refresh requests and render caps.
use std::time::Duration;
/// A nonzero frequency and a maximum number of ticks per display update.
/// Chosen once per world. The default allows 100ms of catch-up (six ticks
/// at 60 Hz or twelve at 120 Hz).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TickRate {
    hz: u32,
    max_steps: u32,
}
impl Default for TickRate {
    fn default() -> Self {
        Self::HZ_60
    }
}
impl TickRate {
    pub const HZ_30: Self = Self::new(30);
    pub const HZ_60: Self = Self::new(60);
    pub const HZ_90: Self = Self::new(90);
    pub const HZ_120: Self = Self::new(120);
    pub const HZ_144: Self = Self::new(144);
    pub const HZ_240: Self = Self::new(240);

    /// For user-supplied rates. Every tick must span at least one nanosecond.
    pub const fn try_new(hz: u32) -> Option<Self> {
        if hz == 0 || hz > 1_000_000_000 {
            return None;
        }
        Some(Self {
            hz,
            max_steps: hz.div_ceil(10),
        })
    }
    /// For literal configuration. Panics for zero or a sub-nanosecond period.
    pub const fn new(hz: u32) -> Self {
        match Self::try_new(hz) {
            Some(rate) => rate,
            None => panic!("invalid tick rate"),
        }
    }
    pub const fn with_max_steps(self, max_steps: u32) -> Self {
        assert!(
            max_steps > 0,
            "a running session must accept at least one tick"
        );
        Self { max_steps, ..self }
    }
    pub const fn hz(self) -> u32 {
        self.hz
    }
    pub const fn max_steps(self) -> u32 {
        self.max_steps
    }
    pub const fn delta(self) -> f32 {
        1. / self.hz as f32
    }
    /// Round an absolute boundary once instead of summing rounded periods.
    pub fn elapsed(self, ticks: u64) -> Duration {
        let hz = self.hz as u64;
        Duration::new(ticks / hz, ((ticks % hz) * 1_000_000_000 / hz) as u32)
    }
    pub fn duration_of(self, index: u64) -> Duration {
        let position = index % self.hz as u64;
        self.elapsed(position + 1) - self.elapsed(position)
    }
}
