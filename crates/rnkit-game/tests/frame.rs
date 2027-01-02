use rnkit_game::{
    bevy::math::Mat4,
    prelude::*,
    render::CameraPose,
    scene::{Primitive, RenderNode},
};

fn cameras() -> [SceneCamera; 2] {
    [
        SceneCamera::Planar {
            center: vec2(-0.25, 0.1),
            points_per_unit: 86.,
        },
        SceneCamera::Spatial {
            pose: CameraPose {
                eye: vec3(3.5, 4., 6.),
                target: Vec3::ZERO,
            },
            fov_y: 48f32.to_radians(),
        },
    ]
}

#[test]
fn projections_and_unprojections_agree_across_frames() {
    for camera in cameras() {
        for size in [vec2(839., 590.), vec2(360., 920.), vec2(1280., 720.)] {
            for reference in [vec2(390., 844.), vec2(844., 390.), vec2(1280., 720.)] {
                let lens = camera.lens(reference).unwrap();
                let fitted = camera
                    .fit_frame(size, reference, Insets::default())
                    .unwrap();
                let frame = fitted.bounds();
                assert!(frame.center().distance(size * 0.5) < 0.001);
                let area = |r: Rect| r.width() * r.height();
                let total = area(frame) + fitted.margins().map(area).sum::<f32>();
                assert!((total - size.x * size.y).abs() < 0.25);
                for world in [Vec3::ZERO, vec3(0.42, -0.58, 0.), vec3(-0.6, 0.1, 0.)] {
                    let target = lens.project(world).unwrap();
                    let actual = fitted.lens().project(world).unwrap();
                    assert!(fitted.to_surface(target).distance(actual) < 0.001);
                    assert!(fitted.to_reference(actual).unwrap().distance(target) < 0.002);
                    let pos = fitted.lens().on_plane(actual, Vec3::ZERO, Vec3::Z).unwrap();
                    assert!(pos.distance(world) < 0.001);
                }
            }
        }
    }
}

#[test]
fn fitted_screen_and_viewport_accept_identical_edges_for_fractional_sizes() {
    for reference in [
        vec2(390., 844.),
        vec2(844., 390.),
        vec2(1024., 768.),
        vec2(1280., 720.),
    ] {
        for i in 0..128 {
            let size = vec2(390.25 + 3.125 * i as f32, 604.75 + (i % 19) as f32);
            let view = GameViewport::new(
                Rect {
                    min: Vec2::ZERO,
                    max: size,
                },
                reference,
                ViewFit::Contain,
                1.,
            )
            .unwrap();
            let frame = cameras()[0]
                .fit_frame(size, reference, Insets::default())
                .unwrap();
            let rect = frame.bounds();
            for (point, inside) in [
                (rect.min, true),
                (rect.max.map(f32::next_down), true),
                (vec2(rect.max.x, rect.center().y), false),
                (vec2(rect.center().x, rect.max.y), false),
                (vec2(rect.min.x.next_down(), rect.center().y), false),
                (vec2(rect.center().x, rect.min.y.next_down()), false),
            ] {
                assert_eq!(
                    view.pick(point).is_some(),
                    inside,
                    "{size:?} {reference:?} {rect:?} {point:?}"
                );
                let actual = frame.to_reference(point);
                assert_eq!(actual.is_some(), inside);
                if let Some(actual) = actual {
                    assert!(
                        actual.cmpge(Vec2::ZERO).all() && actual.cmplt(reference).all(),
                        "{reference:?} {actual:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn safe_area_does_not_move_the_origin_and_margins_do_not_pick_geometry() {
    let camera = SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 1.,
    };
    let frame = camera
        .fit_frame(
            vec2(1000., 600.),
            vec2(400., 800.),
            Insets {
                left: 4.,
                top: 48.,
                right: 8.,
                bottom: 32.,
            },
        )
        .unwrap();
    assert_eq!(frame.scale(), 0.75);
    assert_eq!(frame.safe_area().min, vec2(353., 36.));
    assert_eq!(frame.safe_area().max, vec2(644., 576.));
    assert_eq!(frame.to_reference(frame.bounds().min), Some(Vec2::ZERO));
    for point in [vec2(650., 100.), vec2(400., 600.), Vec2::NAN] {
        assert!(frame.to_reference(point).is_none());
    }
    let nodes = [RenderNode {
        id: NodeId(1),
        world: Mat4::from_scale(Vec3::splat(5000.)),
        visible: true,
        primitive: Some(Primitive::default()),
    }];
    assert_eq!(frame.pick(&nodes, vec2(500., 10.)), Some(NodeId(1)));
    assert_eq!(frame.lens().pick(&nodes, vec2(100., 10.)), Some(NodeId(1)));
    assert_eq!(frame.pick(&nodes, vec2(100., 10.)), None);
}

#[test]
fn bad_frame_dimensions_cameras_and_margins_are_rejected() {
    for camera in cameras() {
        for size in [
            Vec2::ZERO,
            Vec2::NAN,
            Vec2::INFINITY,
            vec2(0., 8.),
            vec2(7., -1.),
        ] {
            assert!(
                camera
                    .fit_frame(size, Vec2::ONE, Insets::default())
                    .is_none()
            );
            assert!(
                camera
                    .fit_frame(Vec2::ONE, size, Insets::default())
                    .is_none()
            );
        }
        for margin in [
            Insets {
                right: -f32::EPSILON,
                ..Default::default()
            },
            Insets {
                bottom: -f32::EPSILON,
                ..Default::default()
            },
        ] {
            assert!(
                camera
                    .fit_frame(vec2(960., 540.), vec2(390., 844.), margin)
                    .is_none()
            );
        }
        for top in [f32::INFINITY, f32::NAN, -1., 1.] {
            assert!(
                camera
                    .fit_frame(
                        Vec2::ONE,
                        Vec2::ONE,
                        Insets {
                            top,
                            ..Default::default()
                        }
                    )
                    .is_none()
            );
        }
    }
    let SceneCamera::Spatial { pose, .. } = cameras()[1] else {
        unreachable!()
    };
    for fov_y in [0., f32::NAN, 7.] {
        let camera = SceneCamera::Spatial { pose, fov_y };
        assert!(
            camera
                .fit_frame(Vec2::ONE, Vec2::ONE, Insets::default())
                .is_none()
        );
    }
}
