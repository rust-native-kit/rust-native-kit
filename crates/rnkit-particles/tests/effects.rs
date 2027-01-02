use glam::{Mat4, Vec3};
use rnkit_particles::{Effect, InvalidEffect, Spread};

#[test]
fn seeded_restart_preserves_storage_and_resets_overflow() {
    let mut a = Effect {
        capacity: 8,
        ..Effect::default()
    }
    .play(11)
    .unwrap();
    let mut b = a.preset().play(12).unwrap();
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 8);
    b.step(0.25, Some(Mat4::IDENTITY));
    let before = a.samples(1.).collect::<Vec<_>>();
    assert_ne!(before, b.samples(1.).collect::<Vec<_>>());
    assert_eq!(a.particles().dropped(), 16);
    let storage = a.particles().iter().as_slice().as_ptr();
    a.restart();
    assert_eq!(a.particles().dropped(), 0);
    assert_eq!(a.particles().peak(), 0);
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 8);
    assert_eq!(storage, a.particles().iter().as_slice().as_ptr());
    assert_eq!(before, a.samples(1.).collect::<Vec<_>>());
}

#[test]
fn cutoff_is_frame_independent_and_drains() {
    for hz in [30, 60, 90, 120, 144, 240] {
        let mut a = Effect {
            duration: 1.,
            lifetime: 2.,
            ..Effect::default()
        }
        .play(1)
        .unwrap();
        for _ in 0..(hz + 1) {
            a.step(1. / hz as f32, Some(Mat4::IDENTITY));
        }
        assert_eq!(a.particles().len(), 60, "{hz} Hz");
        assert!(!a.emitting());
        assert!(!a.finished());
        a.step(3., Some(Mat4::IDENTITY));
        assert!(a.finished());
    }
}

#[test]
fn no_catch_up_for_hidden_or_full_emitters() {
    let mut a = Effect {
        capacity: 2,
        lifetime: 0.25,
        rate: 4.,
        jitter: 0.,
        ..Effect::default()
    }
    .play(1)
    .unwrap();
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 2);
    assert_eq!(a.particles().dropped(), 11);
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 1);
    assert_eq!(a.step(5., None), 0);
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 1);
    a.stop();
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 0);
    assert!(a.finished());
    a.restart();
    assert_eq!(a.step(0.25, None), 0);
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 1);
}

#[test]
fn volume_fills_both_sides_and_planar_stays_flat() {
    for spread in [Spread::Planar, Spread::Volume] {
        let mut a = Effect {
            spread,
            ..Effect::default()
        }
        .play(0)
        .unwrap();
        a.spawn(100, Mat4::IDENTITY);
        let samples = a.particles().iter();
        assert!(samples.clone().all(|p| p.position.length() <= 0.1001
            && p.velocity.normalize().y >= 35_f32.to_radians().cos() - 0.0001));
        if spread == Spread::Planar {
            assert!(
                samples
                    .clone()
                    .all(|p| p.velocity.z == 0. && p.position.z == 0.)
            );
        } else {
            for sign in [-1., 1.] {
                assert!(
                    samples
                        .clone()
                        .any(|p| sign * p.velocity.z > 0.1 && sign * p.position.z > 0.01)
                );
            }
        }
    }
}

#[test]
fn positions_are_world_space_and_color_and_size_interpolate() {
    let mut a = Effect {
        burst: 1,
        rate: 0.,
        radius: 0.,
        jitter: 0.,
        cone: 0.,
        lifetime: 1.,
        speed: 2.,
        drag: 0.,
        gravity: Vec3::ZERO,
        start_size: 2.,
        end_size: 0.,
        start_color: [255; 3],
        end_color: [0; 3],
        ..Effect::default()
    }
    .play(3)
    .unwrap();
    let at = Mat4::from_translation(Vec3::Y)
        * Mat4::from_rotation_z(-std::f32::consts::FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(3.));
    a.step(0.25, Some(at));
    a.step(0.5, Some(Mat4::IDENTITY));
    let mid = a.samples(0.5).next().unwrap();
    assert!((mid.center - Vec3::new(0.5, 1., 0.)).length() < 1e-5);
    assert_eq!(mid.color, [0.75; 4]);
    assert_eq!(mid.size, 1.5);
    assert_eq!(a.samples(f32::NAN).next().unwrap().color, [0.5; 4]);
}

#[test]
fn invalid_data_is_rejected_before_allocation() {
    assert_eq!(
        Effect {
            capacity: 4097,
            ..Effect::default()
        }
        .validate(),
        Err(InvalidEffect("capacity"))
    );
    for bad in [f32::NAN, f32::INFINITY, -1.] {
        assert!(
            Effect {
                rate: bad,
                ..Effect::default()
            }
            .play(0)
            .is_err()
        );
        assert!(
            Effect {
                lifetime: bad,
                ..Effect::default()
            }
            .play(0)
            .is_err()
        );
    }
    let mut a = Effect::default().play(7).unwrap();
    assert_eq!(a.step(0., Some(Mat4::IDENTITY)), 0);
    assert_eq!(a.step(f32::NAN, Some(Mat4::IDENTITY)), 0);
    assert_eq!(a.spawn(1, Mat4::NAN), 0);
    assert_eq!(a.step(0.25, Some(Mat4::IDENTITY)), 24);
}
