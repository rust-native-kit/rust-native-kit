//! Serializable effect presets and runtime state. Simulation is in world
//! units and seconds. Visual randomness never reads gameplay RNG state.
use super::{Emitter, Particle, Particles, VisualRandom};
use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spread {
    /// Fan in the emitter's local XY plane, centered on +Y.
    Planar,
    /// Uniform solid angle around the emitter's local +Y axis.
    Volume,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    pub spread: Spread,
    pub capacity: u16,
    pub seed: u32,
    pub burst: u16,
    pub rate: f32,
    /// Zero is continuous. A finite duration stops only future emissions.
    pub duration: f32,
    pub lifetime: f32,
    /// Half-angle in degrees, 180 for all directions.
    pub cone: f32,
    /// Initial disk or ball radius in local units.
    pub radius: f32,
    pub speed: f32,
    /// Fractional reduction in speed and lifetime, independently sampled.
    pub jitter: f32,
    pub gravity: Vec3,
    pub drag: f32,
    pub start_size: f32,
    pub end_size: f32,
    /// sRGB control points. Sampled colors are converted to linear light.
    pub start_color: [u8; 3],
    pub end_color: [u8; 3],
    pub fade: bool,
}
impl Default for Effect {
    fn default() -> Self {
        Self {
            spread: Spread::Planar,
            capacity: 128,
            seed: 1,
            burst: 12,
            rate: 48.,
            duration: 0.,
            lifetime: 1.2,
            cone: 35.,
            radius: 0.1,
            speed: 1.8,
            jitter: 0.3,
            gravity: Vec3::new(0., -1., 0.),
            drag: 0.2,
            start_size: 0.12,
            end_size: 0.025,
            start_color: [255, 217, 117],
            end_color: [255, 78, 35],
            fade: true,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidEffect(pub &'static str);
impl fmt::Display for InvalidEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid particle effect field {}", self.0)
    }
}
impl std::error::Error for InvalidEffect {}
impl Effect {
    pub const KEY: &'static str = "rnkit.particles";
    pub const MAX_CAPACITY: u16 = 4096;
    pub fn validate(&self) -> Result<(), InvalidEffect> {
        macro_rules! range {
            ($field:ident, $limits:expr) => {
                if !$limits.contains(&self.$field) {
                    return Err(InvalidEffect(stringify!($field)));
                }
            };
        }
        range!(capacity, 1..=Self::MAX_CAPACITY);
        range!(burst, 0..=Self::MAX_CAPACITY);
        range!(rate, 0.0..=10_000.);
        range!(duration, 0.0..=3600.);
        range!(lifetime, 0.001..=120.);
        range!(cone, 0.0..=180.);
        range!(radius, 0.0..=10_000.);
        range!(speed, 0.0..=100_000.);
        range!(jitter, 0.0..=0.99);
        range!(drag, 0.0..=1_000.);
        range!(start_size, 0.0..=10_000.);
        range!(end_size, 0.0..=10_000.);
        if !self.gravity.is_finite() || self.gravity.abs().max_element() > 100_000. {
            return Err(InvalidEffect("gravity"));
        }
        Ok(())
    }
    pub fn play(self, stream: u64) -> Result<EffectPlayer, InvalidEffect> {
        self.validate()?;
        Ok(EffectPlayer {
            preset: self,
            pool: Particles::new(usize::from(self.capacity), seed(self.seed, stream)),
            emission: Emitter::default(),
            elapsed: 0.,
            last_step: 0.,
            stream,
            colors: [self.start_color, self.end_color].map(|rgb| Vec3::from_array(rgb.map(linear))),
            limit_cos: self.cone.to_radians().cos(),
            stopped: false,
        })
    }
}

fn seed(seed: u32, stream: u64) -> u64 {
    u64::from(seed) ^ stream.wrapping_mul(0x9e3779b97f4a7c15)
}
fn linear(value: u8) -> f32 {
    let c = f32::from(value) / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSample {
    pub center: Vec3,
    /// Diameter in world units.
    pub size: f32,
    /// Linear RGB with unassociated alpha.
    pub color: [f32; 4],
}

pub struct EffectPlayer {
    preset: Effect,
    pool: Particles,
    emission: Emitter,
    elapsed: f64,
    last_step: f32,
    stream: u64,
    colors: [Vec3; 2],
    limit_cos: f32,
    stopped: bool,
}
impl EffectPlayer {
    pub fn preset(&self) -> &Effect {
        &self.preset
    }
    pub fn particles(&self) -> &Particles {
        &self.pool
    }
    pub fn emitting(&self) -> bool {
        !self.stopped
            && (self.preset.duration == 0. || self.elapsed < f64::from(self.preset.duration))
            && (self.preset.rate > 0. || self.elapsed == 0. && self.preset.burst > 0)
    }
    pub fn finished(&self) -> bool {
        !self.emitting() && self.pool.is_empty()
    }
    /// Drain live particles normally, with no new emissions.
    pub fn stop(&mut self) {
        self.stopped = true;
    }
    /// Keep the allocated particle storage and rewind the visual stream.
    pub fn restart(&mut self) {
        self.pool.clear();
        self.pool.random = VisualRandom::new(seed(self.preset.seed, self.stream));
        self.pool.dropped = 0;
        self.pool.peak = 0;
        self.elapsed = 0.;
        self.last_step = 0.;
        self.stopped = false;
        self.emission = Emitter::default();
    }
    /// Advance existing particles and emit once per fixed simulation tick.
    /// A missing emitter transform ages old particles without a later burst.
    pub fn step(&mut self, dt: f32, world: Option<Mat4>) -> usize {
        if !dt.is_finite() || dt <= 0. {
            return 0;
        }
        let first = self.elapsed == 0.;
        let enabled = self.emitting();
        let remaining = if self.preset.duration == 0. {
            dt
        } else {
            (f64::from(self.preset.duration) - self.elapsed)
                .max(0.)
                .min(f64::from(dt)) as f32
        };
        self.elapsed += f64::from(dt);
        self.last_step = dt;
        self.pool.advance(dt);
        if !enabled {
            return 0;
        }
        let total = self
            .emission
            .advance(self.preset.rate, remaining)
            .saturating_add(if first {
                usize::from(self.preset.burst)
            } else {
                0
            });
        let Some(world) = world.filter(|m| m.is_finite()) else {
            return 0;
        };
        self.spawn(total, world)
    }
    /// Trigger an explicit burst independently of the rate and duration.
    pub fn spawn(&mut self, count: usize, world: Mat4) -> usize {
        if !world.is_finite() {
            return 0;
        }
        let preset = self.preset;
        let limit_cos = self.limit_cos;
        self.pool.burst(count, |rng| {
            let (offset, direction) = match preset.spread {
                Spread::Planar => {
                    let (s, c) = (rng.range(-1., 1.) * preset.cone.to_radians()).sin_cos();
                    (rng.direction2() * rng.unit().sqrt(), Vec3::new(s, c, 0.))
                }
                Spread::Volume => {
                    let y = rng.range(limit_cos, 1.);
                    let w = (1. - y * y).max(0.).sqrt();
                    let azimuth = rng.direction2();
                    (
                        rng.direction3() * rng.unit().cbrt(),
                        Vec3::new(w * azimuth.x, y, w * azimuth.y),
                    )
                }
            };
            let at = world.transform_point3(offset * preset.radius);
            let velocity = world.transform_vector3(direction).normalize_or_zero();
            let mut p = Particle::new(0, at, preset.lifetime * rng.range(1. - preset.jitter, 1.));
            p.velocity = velocity * preset.speed * rng.range(1. - preset.jitter, 1.);
            p.drag = preset.drag;
            p.acceleration = preset.gravity;
            p.size = preset.start_size;
            p
        })
    }
    /// Sample without advancing the simulation or consuming random numbers.
    pub fn samples(&self, alpha: f32) -> impl ExactSizeIterator<Item = ParticleSample> + '_ {
        let alpha = if alpha.is_finite() {
            alpha.clamp(0., 1.)
        } else {
            1.
        };
        self.pool.iter().map(move |p| {
            let u = ((p.age - self.last_step * (1. - alpha)) / p.lifetime).clamp(0., 1.);
            let color = self.colors[0].lerp(self.colors[1], u);
            let opacity = if self.preset.fade { 1. - u } else { 1. };
            ParticleSample {
                center: p.at(alpha),
                size: self.preset.start_size + (self.preset.end_size - self.preset.start_size) * u,
                color: [color.x, color.y, color.z, opacity],
            }
        })
    }
}
