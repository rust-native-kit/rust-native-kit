// Bodies in water. Four parts of each body are pushed up by how deep they
// are, so that a boat lies level and a crate rights itself.
use crate::playback::water::Waters;

/// How fast water takes the speed of what moves through it, per second.
const DRAG: f32 = 2.2;

fn float(w: &World, physics: &mut r::PhysicsWorld, items: &[Item]) {
    let Some(waters) = w.get_resource::<Waters>().filter(|w| !w.0.is_empty()) else {
        return;
    };
    let dt = physics.integration_parameters.dt;
    let gravity = physics.gravity.length();
    for item in items {
        let settings = &item.binding.settings;
        if settings.kind != BodyKind::Dynamic || settings.sensor {
            continue;
        }
        let Some(body) = physics.bodies.get(item.handle).filter(|b| b.is_enabled()) else {
            continue;
        };
        let area = physics.colliders[item.collider].compute_aabb();
        let (low, high) = (area.mins.y, area.maxs.y);
        let t = body.translation();
        let Some((surface, water)) = waters.at(Vec3::new(t.x, t.y, t.z), low) else {
            continue;
        };
        // One that has come to rest stays, until something wakes it.
        if body.is_sleeping() {
            continue;
        }
        let tall = (high - low).max(1e-4);
        let geometry = item.binding.sampled.geometry;
        let q = body.rotation();
        let turn = Quat::from_xyzw(q.x, q.y, q.z, q.w);
        let origin = Vec3::new(t.x, t.y, t.z) + turn * geometry.center;
        let mass = body.mass();
        let mut under = 0.;
        let mut lifts = [(Vec3::ZERO, 0.); 4];
        for (i, lift) in lifts.iter_mut().enumerate() {
            let side = Vec3::new(
                if i & 1 == 0 { -0.35 } else { 0.35 },
                0.,
                if i & 2 == 0 { -0.35 } else { 0.35 },
            );
            let at = origin + turn * (side * geometry.size);
            let depth = ((surface - (at.y - tall * 0.5)) / tall).clamp(0., 1.);
            under += depth * 0.25;
            *lift = (at, depth * 0.25 * mass * gravity * water.lift * dt);
        }
        if under <= 0. {
            continue;
        }
        let body = &mut physics.bodies[item.handle];
        for (at, push) in lifts {
            if push > 0. {
                body.apply_impulse_at_point(vector(Vec3::Y * push), vector(at), true);
            }
        }
        // The water slows it down to its own speed.
        let keep = (-DRAG * under * dt).exp();
        let way = Vec2::from_angle(water.flow.to_radians()) * water.current;
        let stream = Vec3::new(way.x, 0., way.y);
        let v = body.linvel();
        let v = Vec3::new(v.x, v.y, v.z);
        body.set_linvel(vector(stream + (v - stream) * keep), true);
        let spin = body.angvel() * keep;
        body.set_angvel(spin, true);
    }
}
