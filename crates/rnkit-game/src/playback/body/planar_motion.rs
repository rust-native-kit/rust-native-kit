use crate::physics2d::{Motor2d, Movement2d, Platform, Platformer, move_box};
use crate::render::Follow2d;
use crate::scene::CharacterMode;

// The platform motor uses screen coordinates and tolerances in pixels.
// Map exactly once at its boundary. Physics and the camera stay Y-up.
const UNITS: f32 = 100.;
fn screen(v: Vec2) -> Vec2 {
    Vec2::new(v.x, -v.y) * UNITS
}
fn world_units(v: Vec2) -> Vec2 {
    Vec2::new(v.x, -v.y) / UNITS
}

#[derive(Default)]
struct Scratch {
    platforms: Vec<Platform>,
}
struct Motor {
    mover: Motor2d,
    camera: Follow2d,
    tuning: Platformer,
}
impl Motor {
    fn feet(m: &Movement) -> Vec2 {
        screen(m.center().truncate()) + Vec2::Y * (m.size().y * UNITS * 0.5)
    }
    fn new(m: &Movement) -> Self {
        let c = m.config;
        let mut camera = Follow2d::new(m.center().truncate());
        camera.half_life = c.camera_lag;
        if c.camera_lag > 0. && c.mode == CharacterMode::Platformer {
            camera.dead_zone = Vec2::new(0.2, 0.45);
            camera.lead = Vec2::new(0.06, 0.);
        }
        let tuning = Platformer {
            speed: c.speed * UNITS,
            ground_acceleration: c.acceleration * UNITS,
            brake: c.acceleration * 1.25 * UNITS,
            air_acceleration: c.acceleration * 0.62 * UNITS,
            jump_height: if c.jump_height == 0. {
                125.
            } else {
                c.jump_height * UNITS
            },
            time_to_apex: c.time_to_apex,
            terminal_speed: 60. * UNITS,
            jump_buffer: c.jump_buffer,
            coyote_time: c.coyote_time,
            air_jumps: c.air_jumps,
            dash_speed: c.dash_speed * UNITS,
            ..Default::default()
        };
        Self {
            mover: Motor2d::new(Self::feet(m), m.size().truncate() * UNITS),
            camera,
            tuning,
        }
    }
    fn surfaces(&self, m: &Movement, out: &mut Vec<Platform>) {
        out.clear();
        let center = m.center().truncate();
        // Include a buffered jump, a new dash and a fast moving support.
        let speed = self
            .mover
            .velocity
            .abs()
            .max_element()
            .max(self.tuning.launch_speed())
            .max(self.tuning.dash_speed)
            .max(self.tuning.speed)
            .max(self.tuning.terminal_speed);
        let margin = m.travel * 2. + speed * m.dt / UNITS + 0.02;
        let half = m.size().truncate() * 0.5 + Vec2::splat(margin);
        let aabb = r::Aabb::new(
            vector((center - half).extend(0.)),
            vector((center + half).extend(0.)),
        );
        let q = m.world.query_pipeline_with_filter(m.filter());
        for (handle, collider) in q.intersect_aabb_conservative(aabb) {
            let Some(body) = collider.parent().and_then(|h| m.world.bodies.get(h)) else {
                continue;
            };
            if !body.is_enabled() || !collider.is_enabled() {
                continue;
            }
            if let Some(terrain) = collider.shape().as_compound() {
                // A map's full AABB can span many rooms and holes. Visit only merged
                // boxes near the character. The local BVH is maintained by Rapier.
                let pose = collider.position();
                let query = aabb.transform_by(&pose.inverse());
                let index = handle.into_raw_parts().0;
                for part in terrain.bvh().intersect_aabb(&query) {
                    let a = terrain.aabbs()[part as usize].transform_by(pose);
                    let bounds = Rect::from_corners(
                        screen(Vec2::new(a.mins.x, a.mins.y)),
                        screen(Vec2::new(a.maxs.x, a.maxs.y)),
                    );
                    // 65,536 scene bodies and 8,192 parts per layer. Keep a separate
                    // ID range for fixed terrain so a moving support cannot alias it.
                    let id = 0x8000_0000 | (index << 13) | part;
                    out.push(Platform::solid(id, bounds));
                }
                continue;
            }
            let a = collider.compute_aabb();
            let bounds = Rect::from_corners(
                screen(Vec2::new(a.mins.x, a.mins.y)),
                screen(Vec2::new(a.maxs.x, a.maxs.y)),
            );
            let motion = if body.is_kinematic() {
                let v = body.next_position().translation - body.translation();
                screen(Vec2::new(v.x, v.y))
            } else {
                Vec2::ZERO
            };
            // Solver membership is immutable during a play session. Slot IDs
            // are stable even for authored IDs larger than u32::MAX.
            out.push(Platform::solid(handle.into_raw_parts().0, bounds).moving(motion));
        }
        out.sort_unstable_by_key(|p| p.id);
    }
    fn advance(&mut self, m: &Movement, scratch: &mut Scratch) -> (Vec3, CharacterState) {
        let start = Self::feet(m);
        if (self.mover.feet - start).abs().max_element() > 0.01
            || self.mover.size != m.size().truncate() * UNITS
        {
            *self = Self::new(m);
        }
        self.surfaces(m, &mut scratch.platforms);
        let mut state = CharacterState::default();
        let platforms = &scratch.platforms;
        if m.config.mode == CharacterMode::TopDown {
            let direction = m.input.direction.clamp_length_max(1.);
            let v = self.mover.velocity;
            let delta = (direction * self.tuning.speed - v)
                .clamp_length_max(self.tuning.ground_acceleration * m.dt);
            let result = move_box(self.mover.bounds(), (v + delta) * m.dt, platforms, false);
            self.mover.feet += result.displacement;
            self.mover.velocity = result.displacement / m.dt;
            state.wall =
                result.wall.is_some() || result.ground.is_some() || result.ceiling.is_some();
            state.crushed = result.crushed;
        } else {
            let result = self.mover.step(
                Movement2d {
                    horizontal: m.input.direction.x,
                    jump: m.input.action && m.config.jump_height > 0.,
                    dash: m.input.secondary && m.config.dash_speed > 0.,
                    ..Default::default()
                },
                &self.tuning,
                platforms,
                m.dt,
            );
            state.grounded = self.mover.grounded();
            state.jumped = result.jumped;
            state.dashed = result.dashed;
            state.landed = result.landed;
            state.wall = result.contacts.wall.is_some();
            state.ceiling = result.contacts.ceiling.is_some();
            state.crushed = result.contacts.crushed;
        }
        let displacement = world_units(self.mover.feet - start);
        if m.config.follow {
            self.camera.follow(
                m.center().truncate() + displacement,
                displacement / m.dt,
                m.dt,
            );
        }
        (displacement.extend(0.), state)
    }
    fn wish(&self, m: &Movement) -> climb::Wish {
        let way = m.input.direction.clamp_length_max(1.);
        climb::Wish {
            feet: world_units(Self::feet(m)).extend(m.center().z),
            way: Vec3::new(way.x, -way.y, 0.),
            jump: m.input.action,
            grounded: self.mover.grounded(),
            reach: m.size().x * 0.5 + 0.1,
            dt: m.dt,
        }
    }
    fn hold(&mut self, m: &Movement, hold: &climb::Hold) {
        let to = hold.displacement.truncate();
        // Forget the ground, a dash and any speed.
        self.mover = Motor2d::new(Self::feet(m) + screen(to), self.mover.size);
        if let Some(velocity) = hold.release {
            self.mover.velocity = screen(velocity.truncate());
        }
        if m.config.follow {
            self.camera
                .follow(m.center().truncate() + to, to / m.dt, m.dt);
        }
    }
    fn publish(&self, tracks: &mut CameraTracks, id: NodeId) {
        tracks.center(id, self.camera.center);
    }
}
