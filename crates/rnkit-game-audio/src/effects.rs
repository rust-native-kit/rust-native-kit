//! A fixed chain of effects for each bus: ducking, filters, echo and
//! compression, in this order. The control side allocates, the device callback
//! never does. Without a request, the mixer does not even know about it.
use super::{BUSES, Bus, Stereo};

/// Effects on everything a bus plays. The default changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BusEffects {
    /// Remove tones below this many hertz, as a small speaker does. 0 is off.
    pub low_cut: f32,
    /// Remove tones above this many hertz, as water or a wall does. 0 is off.
    pub high_cut: f32,
    /// Loudness of a clear echo from 0 (none) to 1.
    pub echo: f32,
    /// Seconds between echoes, up to 1.
    pub echo_time: f32,
    /// Share of the loudness that each further echo keeps, up to 0.9.
    pub echo_repeat: f32,
    /// Bring loud and quiet sounds closer together, from 0 (off) to 1.
    pub even: f32,
    /// Become quieter by this share while `duck_by` plays, from 0 to 1.
    pub duck: f32,
    pub duck_by: Option<Bus>,
}
impl BusEffects {
    pub const OFF: Self = Self {
        low_cut: 0.,
        high_cut: 0.,
        echo: 0.,
        echo_time: 0.3,
        echo_repeat: 0.4,
        even: 0.,
        duck: 0.,
        duck_by: None,
    };
    pub const UNDERWATER: Self = Self {
        high_cut: 500.,
        ..Self::OFF
    };
    pub const RADIO: Self = Self {
        low_cut: 400.,
        high_cut: 3000.,
        even: 0.8,
        ..Self::OFF
    };
    /// Make room for speech. Meant for the music.
    pub const UNDER_VOICE: Self = Self {
        duck: 0.6,
        duck_by: Some(Bus::Voice),
        ..Self::OFF
    };
    pub fn valid(self) -> bool {
        let cut = |v: f32| v == 0. || (10. ..=20_000.).contains(&v);
        let share = |v: f32| (0. ..=1.).contains(&v);
        cut(self.low_cut)
            && cut(self.high_cut)
            && share(self.echo)
            && (0.01..=1.).contains(&self.echo_time)
            && (0. ..=0.9).contains(&self.echo_repeat)
            && share(self.even)
            && share(self.duck)
    }
    pub(super) fn to_bits(self) -> [u32; 8] {
        let by = self.duck_by.map_or(0, |bus| bus as u32 + 1);
        let v = self;
        let [a, b, c, d, e, f, g] = [
            v.low_cut,
            v.high_cut,
            v.echo,
            v.echo_time,
            v.echo_repeat,
            v.even,
            v.duck,
        ]
        .map(f32::to_bits);
        [a, b, c, d, e, f, g, by]
    }
    pub(super) fn from_bits(bits: [u32; 8]) -> Self {
        let v = |i: usize| f32::from_bits(bits[i]);
        Self {
            low_cut: v(0),
            high_cut: v(1),
            echo: v(2),
            echo_time: v(3),
            echo_repeat: v(4),
            even: v(5),
            duck: v(6),
            duck_by: Bus::ALL.get((bits[7] as usize).wrapping_sub(1)).copied(),
        }
    }
}
impl Default for BusEffects {
    fn default() -> Self {
        Self::OFF
    }
}

/// Most frames rendered at once with effects.
pub(super) const CHUNK: usize = 1024;
/// Settings and loudness are followed in steps of this many frames.
const STEP: usize = 32;
/// Echoes at faster device rates become shorter instead of using more memory.
/// A power of two.
const LINE: usize = 1 << 17;
const SILENCE: f32 = 1e-6;
/// Loudness at which a bus counts as playing, about -50 dB.
const HEARD: f32 = 0.003;

/// Share of the way to a target after some seconds of a smooth approach.
fn approach(step: f32, seconds: f32) -> f32 {
    1. - (-step / seconds).exp()
}
fn settle(value: &mut f32, target: f32, share: f32) {
    *value += (target - *value) * share;
    if (target - *value).abs() < 1e-4 {
        *value = target;
    }
}

/// Second-order filter that stays stable while its frequency moves.
#[derive(Default)]
struct Filter {
    hz: f32,
    /// How much of the filtered sound is heard. Exactly 0 is no filter.
    mix: f32,
    state: [[f32; 2]; 2],
    /// Frequency over device rate, and what follows from it.
    tuned: (f32, [f32; 3]),
}
impl Filter {
    fn run(&mut self, rate: f32, hz: f32, high: bool, left: &mut [f32], right: &mut [f32]) {
        let target = f32::from(u8::from(hz > 0.));
        if self.mix == 0. {
            if target == 0. {
                return;
            }
            self.hz = hz;
            self.state = Default::default();
        }
        let seconds = left.len() as f32 / rate;
        if hz > 0. && self.hz != hz {
            // Pitch is heard in ratios.
            self.hz *= (hz / self.hz).powf(approach(seconds, 0.04));
            if (self.hz / hz - 1.).abs() < 1e-3 {
                self.hz = hz;
            }
        }
        let from = self.mix;
        self.mix = (from + (target - from).signum() * seconds / 0.05).clamp(0., 1.);
        if from == target {
            self.mix = target;
        }
        let step = (self.mix - from) / left.len() as f32;
        let k = std::f32::consts::SQRT_2;
        let turn = (self.hz / rate).min(0.45);
        if self.tuned.0 != turn {
            let g = (std::f32::consts::PI * turn).tan();
            let a1 = 1. / (1. + g * (g + k));
            self.tuned = (turn, [a1, g * a1, g * g * a1]);
        }
        let [a1, a2, a3] = self.tuned.1;
        for (samples, state) in [left, right].into_iter().zip(&mut self.state) {
            let [mut s1, mut s2] = *state;
            let mut mix = from;
            for x in samples {
                let v3 = *x - s2;
                let v1 = a1 * s1 + a2 * v3;
                let v2 = s2 + a2 * s1 + a3 * v3;
                s1 = 2. * v1 - s1;
                s2 = 2. * v2 - s2;
                let filtered = if high { *x - k * v1 - v2 } else { v2 };
                mix += step;
                *x += (filtered - *x) * mix;
            }
            let clean = |v: f32| if v.abs() < 1e-15 { 0. } else { v };
            *state = [clean(s1), clean(s2)];
        }
    }
}

#[derive(Default)]
struct Echo {
    line: Box<[Stereo]>,
    at: usize,
    /// Frames between echoes. Moves smoothly, which bends the pitch briefly.
    delay: f32,
    amount: f32,
    quiet: usize,
}
impl Echo {
    fn clear(&mut self) {
        self.line.fill([0.; 2]);
        self.amount = 0.;
        self.quiet = usize::MAX;
    }
    fn run(&mut self, rate: f32, fx: &BusEffects, left: &mut [f32], right: &mut [f32]) {
        if self.line.is_empty() || fx.echo == 0. && self.amount == 0. {
            return;
        }
        let len = LINE;
        let Ok(line) = <&mut [Stereo; LINE]>::try_from(&mut *self.line) else {
            return;
        };
        let wanted = (fx.echo_time * rate).clamp(1., (len - 2) as f32);
        let share = approach(left.len() as f32 / rate, 0.08);
        if self.quiet == usize::MAX {
            self.delay = wanted;
        }
        let (delay, amount) = (self.delay, self.amount);
        self.delay += (wanted - delay) * share;
        settle(&mut self.amount, fx.echo, share);
        let heard = left.iter().chain(right.iter()).any(|v| v.abs() > SILENCE);
        if !heard && self.quiet > len {
            if self.quiet != usize::MAX || self.amount == 0. {
                let amount = self.amount;
                self.clear();
                self.amount = amount;
            }
            return;
        }
        if heard {
            self.quiet = 0;
        }
        let n = left.len() as f32;
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let t = i as f32 / n;
            let back = delay + (self.delay - delay) * t;
            let (whole, part) = (back as usize, back.fract());
            let near = line[(self.at + len - whole) & (LINE - 1)];
            let far = line[(self.at + len - whole - 1) & (LINE - 1)];
            let wet = [0, 1].map(|c| near[c] + (far[c] - near[c]) * part);
            let fed = [*l + wet[0] * fx.echo_repeat, *r + wet[1] * fx.echo_repeat];
            line[self.at & (LINE - 1)] = fed.map(|v| if v.abs() < 1e-15 { 0. } else { v });
            self.at = (self.at + 1) & (LINE - 1);
            let level = amount + (self.amount - amount) * t;
            *l += wet[0] * level;
            *r += wet[1] * level;
            self.quiet = if wet[0].abs().max(wet[1].abs()) > SILENCE {
                0
            } else {
                self.quiet.saturating_add(1)
            };
        }
        if fx.echo == 0. && self.amount == 0. {
            self.clear();
        }
    }
}

struct Chain {
    low: Filter,
    high: Filter,
    echo: Echo,
    even: f32,
    loudness: f32,
    squeeze: f32,
    duck: f32,
}
impl Default for Chain {
    fn default() -> Self {
        Self {
            low: Filter::default(),
            high: Filter::default(),
            echo: Echo {
                quiet: usize::MAX,
                ..Echo::default()
            },
            even: 0.,
            loudness: 0.,
            squeeze: 1.,
            duck: 1.,
        }
    }
}

fn scale(from: f32, to: f32, left: &mut [f32], right: &mut [f32]) {
    if from == 1. && to == 1. {
        return;
    }
    let step = (to - from) / left.len() as f32;
    let mut gain = from;
    for (l, r) in left.iter_mut().zip(right) {
        gain += step;
        *l *= gain;
        *r *= gain;
    }
}
fn peak(left: &[f32], right: &[f32]) -> f32 {
    let both = left.iter().chain(right);
    both.fold(0., |a: f32, v| a.max(v.abs()))
}

impl Chain {
    fn run(&mut self, rate: f32, fx: &BusEffects, key: f32, left: &mut [f32], right: &mut [f32]) {
        let seconds = left.len() as f32 / rate;
        let before = self.duck;
        let target = if key > HEARD { 1. - fx.duck } else { 1. };
        let time = if target < before { 0.06 } else { 0.35 };
        settle(&mut self.duck, target, approach(seconds, time));
        scale(before, self.duck, left, right);

        self.low.run(rate, fx.low_cut, true, left, right);
        self.high.run(rate, fx.high_cut, false, left, right);
        self.echo.run(rate, fx, left, right);

        settle(&mut self.even, fx.even, approach(seconds, 0.05));
        let now = peak(left, right);
        let time = if now > self.loudness { 0.005 } else { 0.15 };
        self.loudness += (now - self.loudness) * approach(seconds, time);
        let before = self.squeeze;
        self.squeeze = if self.even == 0. {
            1.
        } else {
            // Above -24 dB, loudness grows at an eighth of the speed at most.
            let over = 20. * (self.loudness.max(1e-6) / 0.063).log10();
            let ratio = 1. + 7. * self.even;
            let lost = 1. - 1. / ratio;
            // Half of what a full-scale sound loses comes back for all.
            10_f32.powf((12. * lost - over.max(0.) * lost) / 20.)
        };
        scale(before, self.squeeze, left, right);
    }
}

pub(super) struct Rack {
    chains: [Chain; BUSES],
    /// Left and right of each bus.
    planes: Box<[[f32; CHUNK]]>,
    /// Recent loudness of each bus before its effects, with a short memory so
    /// that the gaps between words do not count as silence.
    keys: [f32; BUSES],
    rate: f32,
}
impl Rack {
    pub fn new() -> Self {
        Self {
            chains: Default::default(),
            planes: vec![[0.; CHUNK]; BUSES * 2].into(),
            keys: [0.; BUSES],
            rate: 0.,
        }
    }
    pub fn line() -> Box<[Stereo]> {
        vec![[0.; 2]; LINE].into()
    }
    pub fn give(&mut self, bus: usize, line: Box<[Stereo]>) {
        self.chains[bus].echo.line = line;
    }
    pub fn clear(&mut self, frames: usize) {
        for plane in &mut self.planes {
            plane[..frames].fill(0.);
        }
    }
    pub fn plane(&mut self, bus: usize, frames: usize) -> (&mut [f32], &mut [f32]) {
        let [left, right] = &mut self.planes[bus * 2..bus * 2 + 2] else {
            unreachable!("two planes for each bus");
        };
        (&mut left[..frames], &mut right[..frames])
    }
    pub fn process(&mut self, rate: u32, effects: &[BusEffects; BUSES], frames: usize) {
        let rate = rate as f32;
        if rate != self.rate {
            // Filters and echoes hold samples of the old device.
            self.rate = rate;
            for chain in &mut self.chains {
                chain.echo.clear();
                chain.low.state = Default::default();
                chain.high.state = Default::default();
            }
        }
        for start in (0..frames).step_by(STEP) {
            let range = start..(start + STEP).min(frames);
            let fade = (-(range.len() as f32) / rate / 0.12).exp();
            for (key, planes) in self.keys.iter_mut().zip(self.planes.chunks(2)) {
                let now = peak(&planes[0][range.clone()], &planes[1][range.clone()]);
                *key = now.max(*key * fade);
            }
            for ((bus, chain), planes) in self
                .chains
                .iter_mut()
                .enumerate()
                .zip(self.planes.chunks_mut(2))
            {
                let fx = &effects[bus];
                let by = fx.duck_by.map(|b| b as usize).filter(|b| *b != bus);
                let [left, right] = planes else {
                    unreachable!("two planes for each bus");
                };
                chain.run(
                    rate,
                    fx,
                    by.map_or(0., |b| self.keys[b]),
                    &mut left[range.clone()],
                    &mut right[range.clone()],
                );
            }
        }
    }
}
