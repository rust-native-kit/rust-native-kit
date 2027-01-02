//! Walking over flat ground must not hitch, whatever the direction.
#![cfg(feature = "rapier")]
use bevy::math::{Quat, Vec3, vec3};
use rnkit_physics3d::{FixedWorld, Motor3d, Walker};

/// Ticks in which more than a tenth of the speed was lost, and the largest
/// sideways error in meters.
fn hitches(world: &FixedWorld, height: f32, hz: u32) -> (usize, f32) {
    let config = Walker::default();
    let (mut lost, mut drift, mut wobble) = (0, 0f32, 0f32);
    for i in 0..48 {
        let direction = Quat::from_rotation_y(i as f32 * 0.137) * Vec3::X;
        let start = vec3(i as f32 * 0.31 - 7., height, i as f32 * 0.17 - 4.);
        let mut motor = Motor3d::new(start);
        for tick in 0..hz * 3 {
            let before = motor.feet;
            motor.step(world, &config, direction, false, 1. / hz as f32);
            let speed = (motor.feet - before).with_y(0.).length() * hz as f32;
            if tick > hz / 2 && speed < config.speed * 0.9 {
                lost += 1;
            }
        }
        let way = (motor.feet - start).with_y(0.);
        drift = drift.max((way - direction * way.dot(direction)).length());
        wobble = wobble.max((motor.feet.y - height).abs());
    }
    assert!(wobble < 0.001, "{wobble} m up and down");
    (lost, drift)
}

#[test]
fn a_flat_floor_never_stops_a_walker() {
    for (size, height) in [(60., 0.), (400., 0.), (60., 37.3)] {
        let floor = FixedWorld::block(1, vec3(0., height - 0.5, 0.), vec3(size, 1., size));
        let world = FixedWorld::new([floor]);
        for hz in [60, 120] {
            let (lost, drift) = hitches(&world, height, hz);
            println!("size {size} height {height} {hz} Hz: {lost} hitches, {drift} m drift");
            assert_eq!(lost, 0);
            assert!(drift < 0.02, "{drift}");
        }
    }
}

#[test]
fn a_slope_is_climbed_and_descended_evenly() {
    use rnkit_physics3d::rapier::prelude::{ColliderBuilder, Rotation};
    for degrees in [8_f32, 20., 35.] {
        let tilt = Rotation::from_rotation_z(degrees.to_radians());
        let slope = ColliderBuilder::cuboid(100., 0.5, 100.).rotation(tilt.to_scaled_axis());
        let world = FixedWorld::new([slope.build()]);
        let config = Walker::default();
        for hz in [60, 120] {
            let (mut slow, mut fast) = (f32::MAX, 0f32);
            let (mut lost, mut total) = (0, 0);
            for i in 0..24 {
                let direction = Quat::from_rotation_y(i as f32 * 0.271) * Vec3::X;
                let x = i as f32 * 0.31 - 4.;
                let top = |x: f32| {
                    let a = degrees.to_radians();
                    x * a.tan() + 0.5 / a.cos() + config.radius * (1. / a.cos() - 1.)
                };
                let mut motor = Motor3d::new(vec3(x, top(x) + 0.01, i as f32 * 0.17));
                let mut last = f32::NAN;
                for tick in 0..hz * 2 {
                    let before = motor.feet;
                    motor.step(&world, &config, direction, false, 1. / hz as f32);
                    let speed = (motor.feet - before).with_y(0.).length() * hz as f32;
                    if tick > hz / 2 {
                        total += 1;
                        lost += usize::from(speed < last * 0.85);
                        slow = slow.min(speed);
                        fast = fast.max(speed);
                    }
                    last = speed;
                }
            }
            // Uphill, only the part along the surface is left.
            let least = config.speed * degrees.to_radians().cos().powi(2);
            assert_eq!(lost, 0, "{degrees} degrees at {hz} Hz");
            assert!(slow > least - 0.05 && fast < config.speed + 0.05);
            println!("{degrees} degrees {hz} Hz: {lost} of {total} hitches, {slow} to {fast} m/s");
        }
    }
}
