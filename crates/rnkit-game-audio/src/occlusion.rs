//! Direct sound transmission. All geometry work remains on the game thread.
use super::Stereo;

/// Linear amplitude transmitted by an obstruction, with an optional -3 dB
/// low-pass frequency. This does not simulate reflections or diffraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occlusion {
    transmission: f32,
    cutoff: u32,
}

impl Default for Occlusion {
    fn default() -> Self {
        Self::OPEN
    }
}

impl Occlusion {
    pub const OPEN: Self = Self {
        transmission: 1.,
        cutoff: 0,
    };
    /// A starting point for an opaque divider. Tune for the game's materials.
    pub const WALL: Self = Self {
        transmission: 0.35,
        cutoff: 1200,
    };

    /// 0..=1 linear amplitude. A cutoff above the output's Nyquist frequency
    /// is bypassed and re-evaluated if the device rate changes.
    pub fn new(transmission: f32, cutoff_hz: Option<u32>) -> Option<Self> {
        if !(0.0..=1.0).contains(&transmission) || cutoff_hz == Some(0) {
            return None;
        }
        Some(Self {
            transmission: transmission.abs(),
            cutoff: cutoff_hz.unwrap_or(0),
        })
    }
    /// The amplitude fraction before low-pass filtering.
    #[inline]
    pub fn transmission(self) -> f32 {
        self.transmission
    }
    pub fn cutoff_hz(self) -> Option<u32> {
        (self.cutoff != 0).then_some(self.cutoff)
    }
    /// After validation only the sign of zero can be negative. Normalize it
    /// before comparing the positive float bit patterns during voice stealing.
    pub(super) fn apply(self, gain: f32) -> f32 {
        gain.abs() * self.transmission
    }
    pub(super) fn cutoff(self) -> u32 {
        self.cutoff
    }
}

/// One pole per channel. No scratch buffers or table initialization in mix.
/// The common bypass path avoids both the recurrence and filter math.
#[derive(Clone, Copy)]
pub(super) struct LowPass {
    history: Stereo,
    cutoff: u32,
    rate: u32,
    alpha: f32,
    target: f32,
}
impl LowPass {
    pub(super) fn new(cutoff: u32) -> Self {
        Self {
            history: [0.; 2],
            cutoff,
            rate: 0,
            alpha: if cutoff == 0 { 1. } else { 0. },
            target: 1.,
        }
    }
    pub(super) fn set(&mut self, cutoff: u32) {
        if self.cutoff != cutoff {
            self.cutoff = cutoff;
            self.rate = 0;
        }
    }

    /// Return the coefficient at the start of this block, or None for an
    /// entirely unfiltered block. The gain ramp smooths a voice's first start.
    pub(super) fn prepare(&mut self, rate: u32) -> Option<f32> {
        if self.cutoff == 0 && self.alpha == 1. {
            return None;
        }
        if self.rate != rate {
            self.rate = rate;
            self.target = if self.cutoff == 0 || self.cutoff >= rate.div_ceil(2) {
                1.
            } else {
                // Solve |H(exp(j*w))|^2 = 1/2 at the requested frequency.
                let s = (std::f64::consts::PI * f64::from(self.cutoff) / f64::from(rate)).sin();
                (2. * s / (s + (1. + s * s).sqrt())) as f32
            };
        }
        if self.alpha == 0. {
            self.alpha = self.target;
        }
        (self.alpha != 1. || self.target != 1.).then_some(self.alpha)
    }

    #[inline]
    pub(super) fn process(&mut self, sample: Stereo, initial: f32, t: f32) -> Stereo {
        self.alpha = if t >= 1. {
            self.target
        } else {
            initial + (self.target - initial) * t
        };
        for (value, input) in self.history.iter_mut().zip(sample) {
            let filtered = *value + self.alpha * (input - *value);
            // Avoid a denormal tail during a silent section. Never poison
            // the rest of a voice with a single non-finite input.
            *value = if filtered.abs() < 1e-25 || !filtered.is_finite() {
                0.
            } else {
                filtered
            };
        }
        self.history
    }
}
