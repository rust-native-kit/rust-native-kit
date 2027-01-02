use crate::{
    scene::CharacterView,
    physics3d::{
        Motor3d, Walker,
        rapier::parry::{query::ShapeCastOptions, shape::Ball},
    },
    render::{CameraPose, OrbitCamera},
};

#[derive(Default)]
struct Scratch;
struct Motor {
    mover: Motor3d,
    tuning: Walker,
    orbit: OrbitCamera,
    camera: CameraPose,
    swimming: bool,
    /// Jumped out of the water and still on the way up.
    leaping: bool,
}
/// Share of the body below the surface while swimming.
const DRAUGHT: f32 = 0.72;
impl Motor {
    fn feet(m: &Movement) -> Vec3 {
        m.center() - Vec3::Y * (m.size().y * 0.5)
    }
    fn new(m: &Movement) -> Self {
        let c = m.config;
        let size = m.size();
        let mut orbit = OrbitCamera::default();
        // Scale the eye height and obstruction sphere with the actor.
        orbit.offset = Vec3::Y * (size.y * 0.75);
        orbit.radius = (size.x * 0.3).clamp(0.01, 0.2);
        orbit.distance = c.camera_distance;
        orbit.half_life = c.camera_lag;
        orbit.yaw = c.camera_yaw.to_radians();
        orbit.pitch = c.camera_pitch.to_radians();
        if c.view == CharacterView::FirstPerson {
            orbit.offset = Vec3::Y * (size.y * 0.92);
        }
        let tuning = Walker {
            radius: size.x * 0.5,
            height: size.y,
            speed: c.speed,
            acceleration: c.acceleration,
            air_acceleration: c.acceleration * 0.46,
            jump_height: c.jump_height,
            gravity: if c.jump_height > 0. {
                2. * c.jump_height / (c.time_to_apex * c.time_to_apex)
            } else {
                23.
            },
            coyote_time: c.coyote_time,
            jump_buffer: c.jump_buffer,
            step_height: c.step_height,
            slope: c.max_slope.to_radians(),
            ..Default::default()
        };
        Self {
            mover: Motor3d::new(Self::feet(m)),
            tuning,
            orbit,
            camera: CameraPose {
                eye: Vec3::Z,
                target: Vec3::ZERO,
            },
            swimming: false,
            leaping: false,
        }
    }
    /// How the walker moves in this tick, with the feet `depth` below water.
    fn swim(&mut self, m: &Movement, depth: f32) -> (Walker, bool) {
        let tall = self.tuning.height;
        let part = depth / tall;
        self.leaping &= self.mover.velocity.y > 0.;
        // Different limits, or a wave of a few centimeters would switch it.
        self.swimming = part > if self.swimming { 0.55 } else { 0.66 };
        if !self.swimming || self.leaping {
            // Wading gets slower the deeper it is.
            let slow = 1. - 0.45 * (part / 0.66).clamp(0., 1.);
            return (
                Walker {
                    speed: self.tuning.speed * slow,
                    ..self.tuning
                },
                m.input.action,
            );
        }
        let tuning = Walker {
            speed: self.tuning.speed * 0.55,
            acceleration: self.tuning.acceleration * 0.3,
            air_acceleration: self.tuning.acceleration * 0.3,
            ..self.tuning
        };
        let lift = m.dt * tuning.gravity;
        // With the head out of the water, a jump reaches a low bank.
        if m.input.action && m.config.jump_height > 0. && part < DRAUGHT + 0.2 {
            self.leaping = true;
            self.mover.velocity.y = (1.6 * tuning.gravity * m.config.jump_height).sqrt() + lift;
            return (tuning, false);
        }
        // Glide to the surface without bobbing, and cancel the fall.
        let wanted = ((part - DRAUGHT) * tall * 3.5).clamp(-2.5, 2.5);
        let keep = (-7. * m.dt).exp();
        self.mover.velocity.y = wanted + (self.mover.velocity.y - wanted) * keep + lift;
        (tuning, false)
    }
    fn advance(&mut self, m: &Movement, _: &mut Scratch) -> (Vec3, CharacterState) {
        let start = Self::feet(m);
        if (self.mover.feet - start).abs().max_element() > 1e-4
            || self.tuning.height != m.size().y
            || self.tuning.radius != m.size().x * 0.5
        {
            let (yaw, pitch) = (self.orbit.yaw, self.orbit.pitch);
            *self = Self::new(m);
            (self.orbit.yaw, self.orbit.pitch) = (yaw, pitch);
        }
        self.look(m);
        let enabled = |_: r::ColliderHandle, collider: &r::Collider| {
            collider
                .parent()
                .is_some_and(|id| m.world.bodies[id].is_enabled())
        };
        let queries = m
            .world
            .query_pipeline_with_filter(m.filter().predicate(&enabled));
        let was_grounded = self.mover.grounded;
        let direction = self.direction(m);
        let (tuning, jump) = match m.water {
            Some(surface) => self.swim(m, surface - start.y),
            None => {
                (self.swimming, self.leaping) = (false, false);
                (self.tuning, m.input.action)
            }
        };
        let movement = self.mover.step(
            &queries,
            &tuning,
            direction,
            jump && m.config.jump_height > 0.,
            m.dt,
        );
        if m.config.follow && m.config.view == CharacterView::FirstPerson {
            self.camera = self.eyes();
        } else if m.config.follow {
            self.camera = self
                .orbit
                .follow(self.mover.feet, m.dt, |from, delta, radius| {
                    let (_, hit) = queries.cast_shape(
                        &r::Pose::from_translation(vector(from)),
                        vector(delta),
                        &Ball::new(radius),
                        ShapeCastOptions::with_max_time_of_impact(1.),
                    )?;
                    Some(hit.time_of_impact)
                });
        }
        let state = CharacterState {
            grounded: self.mover.grounded,
            landed: !was_grounded && self.mover.grounded,
            jumped: self.mover.jumped() || self.leaping && m.input.action,
            swimming: self.swimming,
            wall: movement.wall,
            ceiling: movement.ceiling,
            sliding: movement.sliding,
            ..Default::default()
        };
        (self.mover.feet - start, state)
    }
    fn wish(&self, m: &Movement) -> climb::Wish {
        climb::Wish {
            feet: Self::feet(m),
            way: self.direction(m),
            jump: m.input.action,
            grounded: self.mover.grounded,
            reach: m.size().x * 0.5 + 0.35,
            dt: m.dt,
        }
    }
    fn direction(&self, m: &Movement) -> Vec3 {
        if m.config.follow {
            self.orbit.movement(m.input.direction)
        } else {
            Vec3::new(m.input.direction.x, 0., m.input.direction.y).clamp_length_max(1.)
        }
    }
    fn hold(&mut self, m: &Movement, hold: &climb::Hold) {
        self.mover.feet = Self::feet(m) + hold.displacement;
        self.mover.velocity = Vec3::ZERO;
        self.mover.grounded = false;
        if let Some(velocity) = hold.release {
            self.mover.impulse(velocity);
        }
        self.look(m);
        if m.config.follow && m.config.view == CharacterView::FirstPerson {
            self.camera = self.eyes();
        } else if m.config.follow {
            // Nothing blocks the view on a ladder that did not before.
            self.camera = self.orbit.follow(self.mover.feet, m.dt, |_, _, _| None);
        }
    }
    fn look(&mut self, m: &Movement) {
        let turn = m.look * m.config.look_speed.to_radians();
        // To the right, and the mouse towards the player looks down.
        self.orbit.turn(Vec2::new(-turn.x, turn.y));
    }
    fn eyes(&self) -> CameraPose {
        let eye = self.mover.feet + self.orbit.offset;
        let (sin, cos) = self.orbit.pitch.sin_cos();
        let (x, z) = self.orbit.yaw.sin_cos();
        CameraPose {
            eye,
            target: eye - Vec3::new(x * cos, sin, z * cos),
        }
    }
    fn publish(&self, tracks: &mut CameraTracks, id: NodeId) {
        tracks.pose(id, self.camera);
    }
}
