#![cfg(feature = "rapier")]
use bevy::math::{Vec3, vec3};
use rnkit_physics3d::{FixedWorld, Motor3d, Walker, rapier::prelude::ColliderBuilder};
const DT: f32 = 1. / 60.;
fn ground() -> rnkit_physics3d::rapier::prelude::Collider {
    FixedWorld::block(1, vec3(0., -0.5, 0.), vec3(60., 1., 60.))
}

#[test]
fn camera_retracts_before_near_plane_and_character_stops_at_wall() {
    let world = FixedWorld::new([
        ground(),
        FixedWorld::block(2, vec3(0., 1.5, 3.), vec3(6., 3., 0.2)),
    ]);
    let start = Vec3::Y;
    let d = Vec3::Z * 5.;
    let hit = world.ray(start, d).unwrap();
    assert_eq!(hit.id, 2);
    assert!((hit.point.z - 2.9).abs() < 0.0001);
    assert!(world.sweep(start, d, 0.25).unwrap() < hit.fraction - 0.045);
    let mut motor = Motor3d::new(Vec3::ZERO);
    let tune = Walker::default();
    for i in 0..180 {
        motor.step(&world, &tune, Vec3::Z, false, DT);
        if i >= 60 {
            assert!(motor.grounded, "lost contact on tick {i}");
        }
    }
    assert!(motor.grounded);
    assert!(
        (motor.feet.z - (2.9 - tune.radius)).abs() < 0.02,
        "{:?}",
        motor.feet
    );
}
#[test]
fn low_steps_climb_high_steps_block_and_jump_lands() {
    for (h, climb) in [(0.22, true), (0.9, false)] {
        let world = FixedWorld::new([
            ground(),
            FixedWorld::block(2, vec3(3., h * 0.5, 0.), vec3(4., h, 6.)),
        ]);
        let mut motor = Motor3d::new(Vec3::ZERO);
        let tune = Walker::default();
        for _ in 0..40 {
            motor.step(&world, &tune, Vec3::X, false, DT);
        }
        assert_eq!(motor.feet.x > 2., climb, "{:?}", motor.feet);
        if climb {
            assert!((motor.feet.y - h).abs() < 0.025, "{:?}", motor.feet);
            let mut peak = 0_f32;
            for i in 0..90 {
                motor.step(&world, &tune, Vec3::ZERO, i == 0, DT);
                peak = peak.max(motor.feet.y);
            }
            assert!(peak > h + 1.);
            assert!(motor.grounded);
        }
    }
}
#[test]
fn slope_limit_and_collision_layer_are_shared_with_rays() {
    for (angle, climb) in [(18_f32, true), (62., false)] {
        let slope = angle.to_radians();
        let ramp = ColliderBuilder::cuboid(4., 0.1, 2.)
            .rotation(Vec3::Z * slope)
            .translation(vec3(1., -0.1, 0.))
            .user_data(32)
            .build();
        let world = FixedWorld::new([ground(), ramp]);
        let mut motor = Motor3d::new(Vec3::ZERO);
        for _ in 0..55 {
            motor.step(&world, &Walker::default(), Vec3::X, false, DT);
        }
        assert_eq!(motor.feet.x > 2., climb, "{:?}", motor.feet);
        if climb {
            assert!(motor.feet.y > 0.5);
            assert_eq!(
                world
                    .ray(motor.feet + Vec3::Y, Vec3::NEG_Y * 3.)
                    .unwrap()
                    .id,
                32
            );
        }
    }
}

#[test]
fn standing_capsule_does_not_sink_after_jumping_on_wide_floors() {
    let tune = Walker {
        gravity: 2. * 1.25 / (0.34 * 0.34),
        ..Walker::default()
    };
    for width in [7., 30., 100.] {
        let world = FixedWorld::new([FixedWorld::block(
            9,
            Vec3::NEG_Y * 0.5,
            vec3(width, 1., width),
        )]);
        for hz in [60, 120] {
            let mut motor = Motor3d::new(Vec3::ZERO);
            let mut jumps = 0;
            for i in 0..hz * 5 {
                motor.step(&world, &tune, Vec3::ZERO, i == 1, 1. / hz as f32);
                jumps += usize::from(motor.jumped());
                if i >= hz {
                    assert!(
                        motor.grounded,
                        "ground contact at {hz}Hz on {width}, tick {i}"
                    );
                    assert!(
                        motor.feet.y.abs() < 0.002,
                        "drifted to {:?} at {hz}Hz on {width}, tick {i}",
                        motor.feet
                    );
                }
            }
            assert_eq!(jumps, 1);
        }
    }
}
