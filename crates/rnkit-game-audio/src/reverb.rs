//! One shared room for the sounds of the game world. A feedback network of
//! eight delay lines, allocated by the control side the first time a room is
//! used. The device callback never allocates or frees it.
use super::Stereo;

/// How the surroundings answer a sound. Music and interface sounds stay dry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reverb {
    /// Loudness of the echoes from 0 (none) to 1.
    pub amount: f32,
    /// Seconds until the echoes have faded by 60 dB.
    pub decay: f32,
    /// How much high tones fade first, from 0 (tiles) to 1 (curtains).
    pub damping: f32,
}
impl Reverb {
    pub const OFF: Self = Self {
        amount: 0.,
        decay: 1.,
        damping: 0.5,
    };
    pub const ROOM: Self = Self {
        amount: 0.25,
        decay: 0.6,
        damping: 0.6,
    };
    pub const HALL: Self = Self {
        amount: 0.35,
        decay: 2.2,
        damping: 0.4,
    };
    pub const CAVE: Self = Self {
        amount: 0.5,
        decay: 4.,
        damping: 0.25,
    };
    pub fn valid(self) -> bool {
        (0. ..=1.).contains(&self.amount)
            && (0.05..=30.).contains(&self.decay)
            && (0. ..=1.).contains(&self.damping)
    }
}

const LINES: usize = 8;
/// Mutually unrelated lengths, so that echoes do not line up into a tone.
const LINE_MS: [f32; LINES] = [29.7, 37.1, 41.1, 43.7, 53.1, 61.3, 71.9, 83.3];
const DIFFUSE_MS: [[f32; 2]; 2] = [[5.1, 12.6], [6.3, 10.7]];
/// Longer lines for faster devices would only cost memory. Above this rate the
/// room becomes proportionally smaller.
const MAX_RATE: f32 = 96_000.;
/// About -120 dB, below which a tail counts as finished.
const SILENCE: f32 = 1e-6;

struct Delay {
    data: Box<[f32]>,
    len: usize,
    at: usize,
}
impl Delay {
    fn new(ms: f32) -> Self {
        Self {
            data: vec![0.; Self::frames(ms, MAX_RATE)].into(),
            len: 1,
            at: 0,
        }
    }
    fn frames(ms: f32, rate: f32) -> usize {
        ((ms * rate.min(MAX_RATE) / 1000.) as usize).max(1)
    }
    fn reset(&mut self, ms: f32, rate: f32) {
        self.len = Self::frames(ms, rate).min(self.data.len());
        self.at = 0;
        self.data.fill(0.);
    }
    #[inline]
    fn read(&self) -> f32 {
        self.data[self.at]
    }
    #[inline]
    fn write(&mut self, value: f32) {
        self.data[self.at] = value;
        self.at += 1;
        if self.at == self.len {
            self.at = 0;
        }
    }
    /// Smear a click into many, without coloring it.
    #[inline]
    fn diffuse(&mut self, input: f32) -> f32 {
        const G: f32 = 0.6;
        let delayed = self.read();
        let value = input + delayed * G;
        self.write(value);
        delayed - value * G
    }
}

pub(super) struct Tank {
    lines: [Delay; LINES],
    diffusers: [[Delay; 2]; 2],
    tone: [f32; LINES],
    rate: f32,
    /// Smoothed towards the requested room, so walking into it never clicks.
    room: Reverb,
    quiet: usize,
}
impl Tank {
    pub fn new() -> Self {
        Self {
            lines: LINE_MS.map(Delay::new),
            diffusers: DIFFUSE_MS.map(|pair| pair.map(Delay::new)),
            tone: [0.; LINES],
            rate: 0.,
            room: Reverb::OFF,
            quiet: usize::MAX,
        }
    }
    fn reset(&mut self, rate: f32) {
        self.rate = rate;
        for (line, ms) in self.lines.iter_mut().zip(LINE_MS) {
            line.reset(ms, rate);
        }
        for (pair, times) in self.diffusers.iter_mut().zip(DIFFUSE_MS) {
            for (line, ms) in pair.iter_mut().zip(times) {
                line.reset(ms, rate);
            }
        }
        self.tone = [0.; LINES];
        self.quiet = usize::MAX;
    }

    /// Add the echoes of what `left` and `right` contain so far.
    pub fn process(&mut self, rate: u32, target: Reverb, left: &mut [f32], right: &mut [f32]) {
        let rate = rate as f32;
        if rate != self.rate {
            self.reset(rate);
        }
        let from = self.room;
        // Settle within about a tenth of a second.
        let share = (left.len() as f32 / (rate * 0.1)).min(1.);
        let blend = |a: f32, b: f32| {
            if (b - a).abs() < 1e-4 {
                b
            } else {
                a + (b - a) * share
            }
        };
        self.room = Reverb {
            amount: blend(from.amount, target.amount),
            decay: blend(from.decay, target.decay),
            damping: blend(from.damping, target.damping),
        };
        let longest = self.lines[LINES - 1].len;
        let heard = left.iter().chain(right.iter()).any(|v| v.abs() > SILENCE);
        if !heard && self.quiet > longest || from.amount == 0. && self.room.amount == 0. {
            // Nothing sounds and nothing is left. A room that was switched off
            // starts empty when it is used again.
            if self.quiet != usize::MAX {
                self.reset(rate);
            }
            return;
        }
        if heard {
            self.quiet = 0;
        }
        // Each line loses its share of the decay on every pass.
        let gains: [f32; LINES] = std::array::from_fn(|i| {
            10_f32.powf(-3. * self.lines[i].len as f32 / rate / self.room.decay)
        });
        // The same tone at every device rate.
        let damp = (self.room.damping * 0.85).powf(48_000. / rate);
        let step = (self.room.amount - from.amount) / left.len() as f32;
        let mut amount = from.amount;
        for (l, r) in left.iter_mut().zip(right) {
            let input: Stereo = [*l, *r];
            let mut fed = input;
            for (value, pair) in fed.iter_mut().zip(&mut self.diffusers) {
                for line in pair {
                    *value = line.diffuse(*value);
                }
            }
            let mut out = [0_f32; LINES];
            let mut sum = 0.;
            for i in 0..LINES {
                let tone = &mut self.tone[i];
                *tone = self.lines[i].read() * (1. - damp) + *tone * damp;
                out[i] = *tone * gains[i];
                sum += out[i];
            }
            // A lossless exchange between the lines. Only the gains take
            // energy out, so the network cannot run away.
            let shared = sum * (2. / LINES as f32);
            for (i, line) in self.lines.iter_mut().enumerate() {
                let value = fed[i % 2] + out[i] - shared;
                // Keep very small numbers from slowing the processor down.
                line.write(if value.abs() < 1e-15 { 0. } else { value });
            }
            amount += step;
            let wet = [
                out[0] - out[2] + out[4] - out[6],
                out[1] - out[3] + out[5] - out[7],
            ];
            let level = amount * 0.5;
            *l += wet[0] * level;
            *r += wet[1] * level;
            let loudest = out.iter().fold(0_f32, |a, v| a.max(v.abs()));
            self.quiet = if loudest > SILENCE {
                0
            } else {
                self.quiet.saturating_add(1)
            };
        }
    }
}
