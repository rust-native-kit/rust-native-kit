//! A dense pool of short-lived effects. The renderer chooses how to draw
//! them. The visual seed is independent of gameplay random numbers.
use glam::Vec3;
mod effect;
pub use effect::{Effect, EffectPlayer, InvalidEffect, ParticleSample, Spread};

#[derive(Copy, Clone, Debug)]
pub struct Particle {
    pub kind: u16,
    pub previous: Vec3,
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub drag: f32,
    pub angle: f32,
    pub spin: f32,
    pub size: f32,
    pub age: f32,
    pub lifetime: f32,
}
impl Particle {
    pub fn new(kind: u16, position: Vec3, lifetime: f32) -> Self {
        Self {
            kind,
            previous: position,
            position,
            velocity: Vec3::ZERO,
            acceleration: Vec3::ZERO,
            drag: 0.,
            angle: 0.,
            spin: 0.,
            size: 1.,
            age: 0.,
            lifetime,
        }
    }
    pub fn progress(&self) -> f32 {
        (self.age / self.lifetime).clamp(0., 1.)
    }
    pub fn at(&self, alpha: f32) -> Vec3 {
        self.previous.lerp(self.position, alpha.clamp(0., 1.))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct VisualRandom(u64);
impl VisualRandom {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) * (1. / 16777216.)
    }
    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.unit()
    }
    pub fn direction2(&mut self) -> Vec3 {
        let (s, c) = self.range(0., std::f32::consts::TAU).sin_cos();
        Vec3::new(c, s, 0.)
    }
    pub fn direction3(&mut self) -> Vec3 {
        let z = self.range(-1., 1.);
        self.direction2() * (1. - z * z).sqrt() + Vec3::Z * z
    }
}

/// Rate accumulator. A burst dropped at the pool limit does not become a
/// catch-up spike later.
#[derive(Default, Clone, Debug)]
pub struct Emitter(f64);
impl Emitter {
    pub fn advance(&mut self, per_second: f32, seconds: f32) -> usize {
        if !per_second.is_finite() || !seconds.is_finite() || per_second <= 0. || seconds <= 0. {
            return 0;
        }
        self.0 += per_second as f64 * seconds as f64;
        let total = self.0.floor() as usize;
        self.0 = self.0.fract();
        total
    }
}

pub struct Particles {
    items: Vec<Particle>,
    limit: usize,
    random: VisualRandom,
    dropped: u64,
    peak: usize,
}
impl Particles {
    pub fn new(capacity: usize, seed: u64) -> Self {
        Self {
            items: Vec::with_capacity(capacity),
            limit: capacity,
            random: VisualRandom::new(seed),
            dropped: 0,
            peak: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn capacity(&self) -> usize {
        self.limit
    }
    pub fn peak(&self) -> usize {
        self.peak
    }
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn iter(&self) -> std::slice::Iter<'_, Particle> {
        self.items.iter()
    }
    pub fn burst(
        &mut self,
        count: usize,
        mut make: impl FnMut(&mut VisualRandom) -> Particle,
    ) -> usize {
        let n = count.min(self.limit - self.len());
        let mut added = 0;
        for _ in 0..n {
            let p = make(&mut self.random);
            if p.lifetime > 0.
                && p.lifetime.is_finite()
                && p.position.is_finite()
                && p.previous.is_finite()
                && p.velocity.is_finite()
                && p.acceleration.is_finite()
                && p.size.is_finite()
                && p.angle.is_finite()
                && p.spin.is_finite()
                && p.drag.is_finite()
                && p.age.is_finite()
            {
                self.items.push(p);
                added += 1;
            }
        }
        self.peak = self.peak.max(self.len());
        self.dropped = self.dropped.saturating_add((count - added) as u64);
        added
    }
    pub fn advance(&mut self, seconds: f32) {
        if !seconds.is_finite() || seconds <= 0. {
            return;
        }
        self.items.retain_mut(|p| {
            p.age += seconds;
            if p.age >= p.lifetime {
                return false;
            }
            p.previous = p.position;
            let v = p.velocity;
            p.velocity = (v + p.acceleration * seconds) / (1. + p.drag.max(0.) * seconds);
            p.position += (v + p.velocity) * (seconds * 0.5);
            p.angle += p.spin * seconds;
            p.position.is_finite() && p.velocity.is_finite() && p.angle.is_finite()
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capacity_is_strict_and_rate_is_independent_of_tick_frequency() {
        let mut fx = Particles::new(16, 1);
        let make = |r: &mut VisualRandom| Particle::new(0, r.direction3(), 0.2);
        for _ in 0..500 {
            assert_eq!(fx.burst(100, make), 16);
            fx.advance(0.3);
            assert!(fx.is_empty());
        }
        assert_eq!(fx.dropped(), 84 * 500);
        assert_eq!(fx.peak(), 16);
        for hz in [30, 60, 120] {
            let mut e = Emitter::default();
            assert_eq!(
                (0..hz)
                    .map(|_| e.advance(73., 1. / hz as f32))
                    .sum::<usize>(),
                73
            );
        }
    }
}
