/// Cars push their bodies before the world goes on.
#[derive(Component)]
struct Car(crate::physics3d::rapier::control::DynamicRayCastVehicleController);

fn drive_cars(w: &mut World, physics: &mut r::PhysicsWorld, items: &[Item]) {
    use super::vehicle::SceneVehicle;
    use crate::{
        physics3d::rapier::control::{DynamicRayCastVehicleController, WheelTuning},
        scene::{CharacterControl, Drive},
    };
    let dt = physics.integration_parameters.dt;
    let mut local = w.resource::<SceneInput>().0;
    let tree = w.resource::<crate::ui::WidgetTree>();
    if let Some(direction) = tree.movement().filter(|v| v.length_squared() > 0.) {
        local.direction = direction;
    }
    local.action |= tree.actions().held(crate::input::Action::JUMP);
    if w.contains_resource::<super::talker::Held>()
        || w.contains_resource::<super::cutscene::Directed>()
    {
        local = Input {
            action: true,
            ..Input::default()
        };
    }
    for item in items {
        let entity = item.binding.entity;
        let Some(mut car) = w.get_mut::<SceneVehicle>(entity) else {
            continue;
        };
        let c = car.settings;
        let pending = car.pending.take();
        let input = pending.unwrap_or(if c.control == CharacterControl::Local {
            local
        } else {
            Input::default()
        });
        let (mut steer, heading) = (car.steer, car.heading);
        if input.direction != Vec2::ZERO
            && let Some(body) = physics.bodies.get_mut(item.handle)
        {
            body.wake_up(true);
        }
        let body = &physics.bodies[item.handle];
        if !body.is_enabled() {
            continue;
        }
        let size = item.binding.sampled.geometry.size;
        let center = item.binding.sampled.geometry.center;
        let mass = body.mass();
        let mut motor = w.entity_mut(entity).take::<Car>().unwrap_or_else(|| {
            let mut motor = DynamicRayCastVehicleController::new(item.handle);
            motor.index_up_axis = 1;
            motor.index_forward_axis = 2;
            // Springs that hold the car at half of their way.
            let stiffness = 9.81 / (4. * c.travel * 0.5);
            let damping = 2. * stiffness.sqrt();
            let tuning = WheelTuning {
                suspension_stiffness: stiffness,
                suspension_compression: damping * 0.6,
                suspension_damping: damping * 0.9,
                max_suspension_travel: c.travel,
                side_friction_stiffness: 1.,
                friction_slip: c.grip,
                max_suspension_force: mass * 9.81 * 6.,
            };
            for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let at = center
                    + Vec3::new(x * size.x * 0.46, -size.y * 0.5 + c.travel, z * size.z * 0.34);
                motor.add_wheel(
                    vector(at),
                    vector(-Vec3::Y),
                    vector(-Vec3::X),
                    c.travel,
                    c.wheel_radius,
                    &tuning,
                );
            }
            Car(motor)
        });
        let forward = vec3_of(body.rotation() * vector(-Vec3::Z));
        let speed = forward.dot(vec3_of(body.linvel()));
        let wish = -input.direction.y.clamp(-1., 1.);
        // Less at speed, or it turns over. The wheel needs a moment as well.
        let limit = c.steer.to_radians() / (1. + speed.abs() / c.top_speed * 2.5);
        let target = -input.direction.x.clamp(-1., 1.) * limit;
        steer += (target - steer) * (1. - (-dt * 9.).exp());
        let against = wish * speed < 0. && speed.abs() > 0.5;
        let room = if wish < 0. { c.top_speed * 0.35 } else { c.top_speed };
        let push = if against || speed.abs() > room && wish * speed > 0. {
            0.
        } else {
            wish * c.acceleration * (1. - (speed / room).powi(2)).clamp(0.05, 1.) * mass
        };
        // Rolls out without the pedal.
        let brake = if against {
            wish.abs() * c.braking
        } else if wish == 0. {
            0.6
        } else {
            0.
        };
        let driven: [bool; 4] = match c.drive {
            Drive::Front => [true, true, false, false],
            Drive::Rear => [false, false, true, true],
            Drive::All => [true; 4],
        };
        for (i, wheel) in motor.0.wheels_mut().iter_mut().enumerate() {
            wheel.steering = if i < 2 { steer } else { 0. };
            wheel.engine_force = 0.;
            wheel.brake = brake * mass * dt / 4.;
            wheel.friction_slip = c.grip;
            if input.action && i > 1 {
                wheel.brake = c.braking * mass * dt / 2.;
                wheel.friction_slip = c.grip * 0.45;
            }
        }
        let filter = r::QueryFilter::default()
            .exclude_sensors()
            .exclude_rigid_body(item.handle);
        let dispatcher = physics.narrow_phase.query_dispatcher();
        let queries = physics.broad_phase.as_query_pipeline_mut(
            dispatcher,
            &mut physics.bodies,
            &mut physics.colliders,
            filter,
        );
        motor.0.update_vehicle(dt, queries);
        let wheels = std::array::from_fn(|i| {
            let wheel = &motor.0.wheels()[i];
            let info = wheel.raycast_info();
            crate::playback::vehicle::WheelState {
                drop: info.suspension_length,
                spin: -wheel.rotation,
                steer: wheel.steering,
                grounded: info.is_in_contact,
                slides: info.is_in_contact
                    && wheel.side_impulse.abs()
                        > wheel.wheel_suspension_force * dt * c.grip * 0.9,
            }
        });
        // Keeps the wheels down when it pulls away, brakes and turns. In the air
        // it slowly comes level again.
        let (mut ground, mut count) = (Vec3::ZERO, 0);
        for wheel in motor.0.wheels() {
            let info = wheel.raycast_info();
            if info.is_in_contact {
                ground += vec3_of(info.contact_normal_ws);
                count += 1;
            }
        }
        let ground = ground.normalize_or(Vec3::Y);
        let body = &mut physics.bodies[item.handle];
        // At the middle of the car. At the wheels it would lift the front.
        let pulling = (0..4).filter(|i| driven[*i] && motor.0.wheels()[*i].raycast_info().is_in_contact);
        let share = pulling.count() as f32 / driven.iter().filter(|d| **d).count() as f32;
        let hold = c.grip * 9.81 * mass * share;
        let along = (forward - ground * forward.dot(ground)).normalize_or_zero();
        let force = push.clamp(-hold, hold) * share;
        if force != 0. {
            body.apply_impulse(vector(along * force * dt), true);
        }
        if !body.is_sleeping() {
            let up = vec3_of(body.rotation() * vector(Vec3::Y));
            let turning = vec3_of(body.angvel());
            let tipping = turning - up * turning.dot(up);
            let hold = if count > 0 { (40., 9.) } else { (4., 1.) };
            let mut change = up.cross(ground) * hold.0 - tipping * hold.1;
            // Turns as far as the wheels point and the tires hold, and no
            // further. The hand brake lets the back go.
            let yaw = turning.dot(up);
            if count == 0 {
                change -= up * yaw * 1.5;
            } else if !input.action {
                let held = c.grip * 9.81 / speed.abs().max(1.);
                let mut wanted = (speed * steer.tan() / (size.z * 0.68)).clamp(-held, held);
                let way = vec3_of(body.linvel());
                let aside = up.dot(forward.cross(way));
                if speed > 3. {
                    // Back in line with where it goes.
                    wanted += aside.atan2(speed) * 2.;
                }
                change += up * (wanted - yaw) * 8. * c.grip.min(1.);
            }
            body.set_angvel(vector(turning + change * dt), false);
        }
        // Behind the car, and around it without a jump when it turns.
        let body = &physics.bodies[item.handle];
        let at = vec3_of(body.translation());
        let way = Vec3::new(forward.x, 0., forward.z).normalize_or(-Vec3::Z);
        let heading = heading.map_or(way, |old| {
            old.lerp(way, 1. - (-dt * 5.).exp()).normalize_or(way)
        });
        if c.follow {
            let target = at + Vec3::Y * c.camera_height * 0.5;
            let eye = at - heading * c.camera_distance + Vec3::Y * c.camera_height;
            let pose = crate::render::CameraPose { eye, target };
            w.init_resource::<CameraTracks>();
            w.resource_mut::<CameraTracks>().pose(item.binding.id, pose);
        }
        let mut entity = w.entity_mut(entity);
        entity.insert(motor);
        if let Some(mut car) = entity.get_mut::<SceneVehicle>() {
            (car.wheels, car.speed) = (wheels, speed);
            (car.steer, car.heading) = (steer, Some(heading));
        }
    }
}
