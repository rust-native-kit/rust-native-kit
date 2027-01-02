//! Y-up locomotion. Scene queries run on both clients and headless servers.
//! A game using rigid body dynamics can supply its own query pipeline.
#[cfg(feature = "rapier")]
pub use bevy_rapier3d::*;
#[cfg(feature = "rapier")]
mod queries;
use bevy::math::Vec3;
#[cfg(feature = "rapier")]
pub use queries::*;

/// Total height includes the hemispherical caps. Units are metres.
#[derive(Clone, Copy, Debug)]
pub struct Walker {
    pub height: f32,
    pub radius: f32,
    pub speed: f32,
    pub acceleration: f32,
    pub air_acceleration: f32,
    pub gravity: f32,
    pub jump_height: f32,
    pub step_height: f32,
    pub snap: f32,
    /// Maximum climb angle in radians.
    pub slope: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
}
impl Default for Walker {
    fn default() -> Self {
        Self {
            height: 1.8,
            radius: 0.32,
            speed: 5.8,
            acceleration: 34.,
            air_acceleration: 12.,
            gravity: 23.,
            jump_height: 1.25,
            step_height: 0.32,
            snap: 0.2,
            slope: 45_f32.to_radians(),
            coyote_time: 0.09,
            jump_buffer: 0.12,
        }
    }
}
impl Walker {
    pub fn valid(&self) -> bool {
        [
            self.height,
            self.radius,
            self.speed,
            self.acceleration,
            self.air_acceleration,
            self.gravity,
            self.jump_height,
            self.step_height,
            self.snap,
            self.slope,
            self.coyote_time,
            self.jump_buffer,
        ]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.)
            && self.radius > 0.
            && self.height >= self.radius * 2.
            && self.slope < std::f32::consts::FRAC_PI_2
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Motion3d {
    pub translation: Vec3,
    pub grounded: bool,
    pub sliding: bool,
    pub ceiling: bool,
    pub wall: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct CapsuleMove {
    pub feet: Vec3,
    pub dt: f32,
    pub desired: Vec3,
    pub config: Walker,
}
pub trait CharacterSpace {
    fn slide(&self, movement: CapsuleMove) -> Motion3d;
}

#[derive(Debug, Clone)]
pub struct Motor3d {
    pub feet: Vec3,
    pub velocity: Vec3,
    /// Unit direction of travel, initially looking down the negative Z axis.
    pub forward: Vec3,
    pub grounded: bool,
    coyote: f32,
    buffer: f32,
    jumped: bool,
}
impl Motor3d {
    pub fn new(feet: Vec3) -> Self {
        Self {
            feet,
            velocity: Vec3::ZERO,
            forward: Vec3::NEG_Z,
            grounded: false,
            coyote: 0.,
            buffer: 0.,
            jumped: false,
        }
    }
    /// True for the tick in which a jump, including a buffered jump, started.
    pub fn jumped(&self) -> bool {
        self.jumped
    }
    pub fn impulse(&mut self, velocity: Vec3) {
        if velocity.is_finite() {
            self.velocity = velocity;
            if velocity.y > 0. {
                self.grounded = false;
                self.coyote = 0.;
            }
        }
    }
    pub fn step(
        &mut self,
        space: &impl CharacterSpace,
        config: &Walker,
        direction: Vec3,
        jump: bool,
        dt: f32,
    ) -> Motion3d {
        self.jumped = false;
        if !config.valid() || dt <= 0. || !dt.is_finite() || !direction.is_finite() {
            return Motion3d::default();
        }
        let flat = direction.with_y(0.).clamp_length_max(1.);
        if let Some(f) = flat.try_normalize() {
            self.forward = f;
        }
        let accel = if self.grounded {
            config.acceleration
        } else {
            config.air_acceleration
        };
        self.velocity +=
            (flat * config.speed - self.velocity.with_y(0.)).clamp_length_max(accel * dt);
        if jump {
            self.buffer = config.jump_buffer.max(dt);
        }
        if self.buffer > 0. && (self.grounded || self.coyote > 0.) {
            self.buffer = 0.;
            self.coyote = 0.;
            self.jumped = true;
            self.velocity.y = (2. * config.gravity * config.jump_height).sqrt();
            self.grounded = false;
        }
        self.velocity.y = (self.velocity.y - dt * config.gravity).max(-60.);
        let result = space.slide(CapsuleMove {
            feet: self.feet,
            dt,
            desired: self.velocity * dt,
            config: *config,
        });
        self.feet += result.translation;
        self.grounded = result.grounded && !result.sliding && self.velocity.y <= 0.;
        if self.grounded {
            self.coyote = config.coyote_time;
            self.velocity.y = 0.;
        }
        if result.ceiling {
            self.velocity.y = self.velocity.y.min(0.);
        }
        self.coyote = (self.coyote - dt).max(0.);
        self.buffer = (self.buffer - dt).max(0.);
        result
    }
}
