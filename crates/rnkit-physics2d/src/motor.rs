use super::*;

/// Author jump height and time to apex. Gravity and launch speed follow from
/// those values. Velocities are in world units per second.
#[derive(Clone, Copy, Debug)]
pub struct Platformer {
    pub speed: f32,
    pub ground_acceleration: f32,
    pub brake: f32,
    pub air_acceleration: f32,
    pub jump_height: f32,
    pub time_to_apex: f32,
    pub fall_multiplier: f32,
    pub terminal_speed: f32,
    pub jump_cut: f32,
    pub coyote_time: f32,
    pub jump_buffer: f32,
    pub air_jumps: u8,
    pub dash_speed: f32,
    pub dash_time: f32,
    pub dash_cooldown: f32,
}
impl Default for Platformer {
    fn default() -> Self {
        Self {
            speed: 320.,
            ground_acceleration: 3100.,
            brake: 4000.,
            air_acceleration: 1900.,
            jump_height: 128.,
            time_to_apex: 0.34,
            fall_multiplier: 1.4,
            terminal_speed: 1260.,
            jump_cut: 0.48,
            coyote_time: 0.10,
            jump_buffer: 0.12,
            air_jumps: 0,
            dash_speed: 820.,
            dash_time: 0.14,
            dash_cooldown: 0.52,
        }
    }
}
impl Platformer {
    pub fn gravity(&self) -> f32 {
        2. * self.jump_height.max(0.) / self.time_to_apex.max(0.001).powi(2)
    }
    pub fn launch_speed(&self) -> f32 {
        2. * self.jump_height.max(0.) / self.time_to_apex.max(0.001)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Movement2d {
    pub horizontal: f32,
    pub jump: bool,
    pub released: bool,
    pub dash: bool,
    pub drop: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion2d {
    pub jumped: bool,
    pub air_jump: bool,
    pub dashed: bool,
    pub landed: bool,
    pub impact_speed: f32,
    pub contacts: Sweep2d,
}

#[derive(Clone, Debug)]
pub struct Motor2d {
    /// Middle of the bottom edge, independent of sprite origin.
    pub feet: Vec2,
    pub velocity: Vec2,
    pub size: Vec2,
    pub ground: Option<u32>,
    pub facing: f32,
    coyote: f32,
    buffer: f32,
    drop_time: f32,
    jumps: u8,
    dash_time: f32,
    recharge: f32,
}
impl Motor2d {
    pub fn new(feet: Vec2, size: Vec2) -> Self {
        Self {
            feet,
            size,
            velocity: Vec2::ZERO,
            ground: None,
            facing: 1.,
            coyote: 0.,
            buffer: 0.,
            drop_time: 0.,
            jumps: 0,
            dash_time: 0.,
            recharge: 0.,
        }
    }
    pub fn bounds(&self) -> Rect {
        Rect::from_center_size(self.feet - vec2(0., self.size.y * 0.5), self.size)
    }
    pub fn dashing(&self) -> bool {
        self.dash_time > 0.
    }
    pub fn dash_cooldown(&self) -> f32 {
        self.recharge
    }
    pub fn grounded(&self) -> bool {
        self.ground.is_some()
    }
    pub fn impulse(&mut self, v: Vec2) {
        if v.is_finite() {
            self.velocity = v;
            self.dash_time = 0.;
            if v.y < 0. {
                self.ground = None;
                self.coyote = 0.;
            }
        }
    }
    pub fn step(
        &mut self,
        input: Movement2d,
        tune: &Platformer,
        surfaces: &[Platform],
        dt: f32,
    ) -> Motion2d {
        let mut events = Motion2d::default();
        if !dt.is_finite() || dt <= 0. {
            return events;
        }
        let horizontal = if input.horizontal.is_finite() {
            input.horizontal.clamp(-1., 1.)
        } else {
            0.
        };
        let ground = self
            .ground
            .and_then(|id| surfaces.iter().find(|p| p.id == id));
        let was_grounded = ground.is_some();
        let mut carry = ground.map_or(Vec2::ZERO, |p| p.delta);
        if was_grounded {
            self.coyote = tune.coyote_time;
            self.jumps = 0;
        }
        if input.jump {
            self.buffer = tune.jump_buffer.max(dt);
        }
        if input.drop && ground.is_some_and(|g| g.one_way) {
            self.drop_time = 0.16;
            self.coyote = 0.;
            self.buffer = 0.;
            self.ground = None;
            carry = Vec2::ZERO;
            self.velocity.y = self.velocity.y.max(40.);
        }
        if !self.dashing() && horizontal.abs() > 0.001 {
            self.facing = horizontal.signum();
        }
        if input.dash && self.recharge <= 0. && tune.dash_time > 0. {
            self.dash_time = tune.dash_time;
            self.recharge = tune.dash_cooldown.max(self.dash_time);
            self.velocity = vec2(self.facing * tune.dash_speed, 0.);
            events.dashed = true;
        }
        if !self.dashing() {
            let target = horizontal * tune.speed;
            let accel = if !was_grounded {
                tune.air_acceleration
            } else if horizontal.abs() < 0.001 {
                tune.brake
            } else {
                tune.ground_acceleration
            };
            let max_change = dt * accel.max(0.);
            self.velocity.x += (target - self.velocity.x).clamp(-max_change, max_change);
            if self.buffer > 0. {
                let floor_jump = self.ground.is_some() || self.coyote > 0.;
                if floor_jump || self.jumps < tune.air_jumps {
                    events.jumped = true;
                    if !floor_jump {
                        self.jumps += 1;
                        events.air_jump = true;
                    }
                    self.velocity.y = -tune.launch_speed();
                    self.buffer = 0.;
                    self.coyote = 0.;
                    self.ground = None;
                    carry.y = 0.;
                }
            }
            if input.released && self.velocity.y < 0. {
                self.velocity.y = self
                    .velocity
                    .y
                    .max(-tune.launch_speed() * tune.jump_cut.clamp(0., 1.));
            }
            let multiplier = if self.velocity.y > 0. {
                tune.fall_multiplier
            } else {
                1.
            };
            self.velocity.y =
                (self.velocity.y + tune.gravity() * multiplier * dt).min(tune.terminal_speed);
        }
        let mut d = self.velocity * dt + carry;
        if self.dashing() && self.ground.is_some() {
            d.y += 0.2;
        }
        let hit = move_box(self.bounds(), d, surfaces, self.drop_time > 0.);
        self.feet += hit.displacement;
        if hit.wall.is_some() {
            self.velocity.x = 0.;
            self.dash_time = 0.;
        }
        if hit.ceiling.is_some() {
            self.velocity.y = self.velocity.y.max(0.);
        }
        if hit.ground.is_some() {
            if !was_grounded {
                events.landed = true;
                events.impact_speed = self.velocity.y.max(0.);
            }
            self.velocity.y = self.velocity.y.min(0.);
            self.coyote = tune.coyote_time;
            self.jumps = 0;
        }
        self.ground = hit.ground;
        if self.dash_time > 0. && self.dash_time <= dt {
            self.velocity.x = self.facing * tune.speed;
        }
        for t in [
            &mut self.buffer,
            &mut self.coyote,
            &mut self.dash_time,
            &mut self.recharge,
            &mut self.drop_time,
        ] {
            *t = (*t - dt).max(0.);
        }
        events.contacts = hit;
        events
    }
}
