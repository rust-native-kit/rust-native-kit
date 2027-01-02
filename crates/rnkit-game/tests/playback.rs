use rnkit_game::{
    bevy::prelude::{GlobalTransform, Mat4, Quat, Transform},
    prelude::*,
    scene::*,
};

#[path = "playback/cost.rs"]
mod cost;
#[path = "playback/effects.rs"]
mod effects;
#[path = "playback/motion.rs"]
mod motion;
#[path = "playback/patrol.rs"]
mod patrol;
#[path = "playback/sparse.rs"]
mod sparse;
#[path = "playback/widgets.rs"]
mod widgets;

#[test]
fn incremental_edits_equal_a_full_rebuild_across_siblings_and_descendants() {
    let mut doc = SceneDocument::new("Forest").unwrap();
    let ids = doc
        .edit(|edit| {
            let mut ids = Vec::new();
            for i in 0..96 {
                // Three interleaved roots. The order of insertion is not the
                // traversal order and a subtree is not contiguous in the frame.
                let parent = if i < 3 { None } else { Some(ids[(i - 3) / 3]) };
                let id = edit.insert("node", parent)?;
                let node = edit.node(id)?;
                node.local.translation = vec3(0.1 * i as f32, -0.32, 2.);
                node.visible = i % 11 != 6;
                node.set(Primitive::KEY, Primitive::default())?;
                ids.push(id);
            }
            Ok(ids)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for i in [1, 0, 17, 95, 3, 7, 6, 21, 65, 2, 0] {
        let local = LocalTransform {
            translation: vec3(3., i as f32 * 0.035, -2.),
            rotation: Quat::from_rotation_z(0.47 + 0.2 * i as f32),
            scale: vec3(-1., 1.7, 0.65),
        };
        player.set_local(ids[i], local).unwrap();
        doc.edit(|e| {
            e.node(ids[i])?.local = local;
            Ok(())
        })
        .unwrap();
        let expected = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        assert_eq!(player.nodes(), expected.nodes());
        for node in player.nodes() {
            let entity = player.instance().entity(node.id).unwrap();
            assert_eq!(
                player
                    .world()
                    .get::<GlobalTransform>(entity)
                    .unwrap()
                    .to_matrix(),
                node.world
            );
        }
        player.step(Input::default());
        assert_eq!(player.interpolate(0.3), expected.nodes());
    }
}

#[test]
fn interpolation_stops_at_the_authoritative_tick_and_honors_ecs_removals() {
    use rnkit_game::bevy::prelude::{IntoScheduleConfigs, World};
    let (doc, root, child) = doc();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let entity = player.instance().entity(root).unwrap();
    let part = player.instance().entity(child).unwrap();
    let mut tick = 0;
    player.configure(|_, schedule| {
        schedule.add_systems(
            (move |world: &mut World| {
                tick += 1;
                match tick {
                    1 => {
                        world.entity_mut(entity).remove::<Velocity>();
                    }
                    3 => {
                        world.get_mut::<NodeVisible>(entity).unwrap().0 = false;
                    }
                    4 => {
                        world.entity_mut(entity).remove::<NodeVisible>();
                        world
                            .entity_mut(part)
                            .insert(Primitive::new(Shape::Sphere, [7, 9, 15]));
                    }
                    5 => {
                        world.entity_mut(entity).remove::<Transform>();
                    }
                    6 => {
                        world
                            .entity_mut(entity)
                            .insert(Transform::from_xyz(4., 0., 0.));
                    }
                    7 => {
                        world.entity_mut(part).despawn();
                    }
                    _ => {}
                }
            })
            .in_set(TickStage::End),
        );
    });
    player.step(Input::default());
    let fixed = *player.node(child).unwrap();
    player.interpolate(0.25);
    assert_ne!(player.node(child).unwrap().world, fixed.world);
    player.step(Input::default());
    player.interpolate(0.25);
    assert_eq!(*player.node(child).unwrap(), fixed);
    player.step(Input::default());
    assert!(!player.node(child).unwrap().visible);
    player.step(Input::default());
    assert!(player.node(child).unwrap().visible);
    assert_eq!(
        player.node(child).unwrap().primitive.unwrap().shape,
        Shape::Sphere
    );
    player.step(Input::default());
    assert!(!player.node(child).unwrap().visible);
    player.step(Input::default());
    assert!(player.node(child).unwrap().visible);
    assert_eq!(
        player
            .node(child)
            .unwrap()
            .world
            .transform_point3(Vec3::ZERO),
        Vec3::X * 5.
    );
    player.step(Input::default());
    assert!(!player.node(child).unwrap().visible);
    assert_eq!(player.node(child).unwrap().primitive, None);
    assert!(player.set_local(child, LocalTransform::default()).is_err());
}

#[test]
fn editing_a_sampled_child_snaps_the_moving_parent_too() {
    let (doc, root, child) = doc();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    player.step(Input::default());
    let fixed = player.node(root).unwrap().world;
    player.interpolate(0.4);
    player
        .set_local(child, LocalTransform::at(Vec3::Y))
        .unwrap();
    player.interpolate(0.);
    assert_eq!(player.node(root).unwrap().world, fixed);
    assert_eq!(
        player.node(child).unwrap().world,
        fixed * Mat4::from_translation(Vec3::Y)
    );
}

fn doc() -> (SceneDocument, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Assembly").unwrap();
    let (parent, child) = doc
        .edit(|e| {
            let parent = e.insert("Parent", None)?;
            e.node(parent)?.set(
                Velocity::KEY,
                Velocity {
                    linear: Vec3::X * 120.,
                    angular: Vec3::Z * (std::f32::consts::FRAC_PI_2 * 120.),
                },
            )?;
            let child = e.insert("Child", Some(parent))?;
            e.node(child)?.local.translation = Vec3::X;
            e.node(child)?.set(Primitive::KEY, Primitive::default())?;
            Ok((parent, child))
        })
        .unwrap();
    (doc, parent, child)
}

#[test]
fn editor_and_game_do_not_alias_worlds_or_save_interpolated_transforms() {
    let (doc, parent, child) = doc();
    let bytes = doc.bytes().unwrap();
    let edit = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let mut game = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let child_entity = game.instance().entity(child).unwrap();
    let parent_entity = game.instance().entity(parent).unwrap();
    game.step(Input::default());
    assert_eq!(game.ticks(), 1);
    assert_eq!(edit.ticks(), 0);
    assert_eq!(
        edit.node(child).unwrap().world.transform_point3(Vec3::ZERO),
        Vec3::X
    );
    let point = game.node(child).unwrap().world.transform_point3(Vec3::ZERO);
    assert!(point.abs_diff_eq(vec3(1., 1., 0.), 1e-5));
    game.interpolate(0.5);
    let halfway = game.node(child).unwrap().world.transform_point3(Vec3::ZERO);
    let expected = Vec3::X * 0.5 + Quat::from_rotation_z(std::f32::consts::FRAC_PI_4) * Vec3::X;
    assert!(halfway.abs_diff_eq(expected, 1e-5));
    assert!(
        game.world()
            .get::<GlobalTransform>(child_entity)
            .unwrap()
            .translation()
            .abs_diff_eq(point, 1e-5)
    );
    game.configure(|w, _| w.get_mut::<NodeVisible>(parent_entity).unwrap().0 = false);
    assert!(!game.node(child).unwrap().visible);
    assert!(edit.node(child).unwrap().visible);
    assert_eq!(doc.bytes().unwrap(), bytes);
}
#[test]
fn preview_preserves_extensions_and_rejects_invalid_edits() {
    let (mut doc, root, child) = doc();
    doc.edit(|e| {
        e.node(root)?
            .set("external.controller", json!({"body":child.reference()}))
    })
    .unwrap();
    assert!(ScenePlayer::new(&doc, TickRate::HZ_60).is_err());
    let mut player =
        ScenePlayer::load(&doc, TickRate::HZ_60, &ComponentRegistry::builtins(), true).unwrap();
    assert_eq!(
        player.omitted_components(),
        &[(root, "external.controller".to_owned())]
    );
    let before = player.node(child).unwrap().world;
    let invalid = LocalTransform {
        scale: Vec3::ZERO,
        ..Default::default()
    };
    assert!(player.set_local(root, invalid).is_err());
    assert_eq!(player.node(child).unwrap().world, before);
    player.set_local(root, LocalTransform::at(Vec3::Y)).unwrap();
    assert_eq!(
        player
            .node(child)
            .unwrap()
            .world
            .transform_point3(Vec3::ZERO),
        Vec3::X + Vec3::Y
    );
    let entity = player.instance().entity(root).unwrap();
    assert_eq!(
        player.world().get::<Transform>(entity).unwrap().translation,
        Vec3::Y
    );
    assert_eq!(
        doc.node(root).unwrap().components["external.controller"]["body"],
        child.reference()
    );
}

#[test]
fn cloned_scenes_can_be_owned_by_a_game_scene_and_released_with_their_resources() {
    use std::sync::Arc;
    #[derive(rnkit_game::bevy::prelude::Component, Clone)]
    struct Lease(Arc<()>);
    fn send_sync<T: Send + Sync>() {}
    send_sync::<ScenePlayer>();
    let (doc, root, _) = doc();
    let held = Arc::new(());
    for _ in 0..200 {
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let entity = player.instance().entity(root).unwrap();
        player.configure(|w, _| {
            w.entity_mut(entity).insert(Lease(held.clone()));
        });
        assert_eq!(
            Arc::strong_count(&player.world().get::<Lease>(entity).unwrap().0),
            2
        );
        player.step(Input::default());
    }
    assert_eq!(Arc::strong_count(&held), 1);
}

#[test]
fn planar_picking_matches_painter_order_rotation_mirroring_and_resize() {
    use rnkit_game::bevy::math::Mat4;
    let l = SceneCamera::Planar {
        center: vec2(1., 2.),
        points_per_unit: 50.,
    }
    .lens(vec2(400., 300.))
    .unwrap();
    let point = vec3(1., 3., 0.);
    let cursor = l.project(point).unwrap();
    assert_eq!(cursor, vec2(200., 100.));
    assert_eq!(l.on_plane(cursor, Vec3::ZERO, Vec3::Z), Some(point));
    let mut nodes = [1, 2].map(|id| RenderNode {
        id: NodeId(id),
        primitive: Some(Primitive::default()),
        visible: true,
        world: Mat4::from_scale_rotation_translation(
            vec3(-2., 1., 1.),
            Quat::from_rotation_z(0.7),
            point,
        ),
    });
    assert_eq!(l.pick(&nodes, cursor), Some(NodeId(2)));
    nodes[1].visible = false;
    assert_eq!(l.pick(&nodes, cursor), Some(NodeId(1)));
    let corner = l
        .project(nodes[0].world.transform_point3(vec3(0.45, 0.45, 0.)))
        .unwrap();
    assert_eq!(l.pick(&nodes, corner), Some(NodeId(1)));
    nodes[0].primitive.as_mut().unwrap().shape = Shape::Disc;
    assert_eq!(l.pick(&nodes, corner), None);
    assert_eq!(l.pick(&nodes, Vec2::NAN), None);
    assert!(
        SceneCamera::Planar {
            center: Vec2::ZERO,
            points_per_unit: 1.
        }
        .lens(Vec2::ZERO)
        .is_none()
    );
}

#[test]
fn spatial_pick_preserves_depth_across_nonuniform_scales_and_cap_hits() {
    use rnkit_game::{bevy::math::Mat4, render::CameraPose};
    let camera = SceneCamera::Spatial {
        pose: CameraPose {
            eye: vec3(0., 0., 10.),
            target: Vec3::ZERO,
        },
        fov_y: 1.,
    };
    let p = vec2(400., 300.);
    let l = camera.lens(2. * p).unwrap();
    let near = RenderNode {
        id: NodeId(1),
        visible: true,
        primitive: Some(Primitive::default()),
        world: Mat4::from_scale_rotation_translation(
            vec3(1., 2., 0.2),
            Quat::IDENTITY,
            Vec3::Z * 3.,
        ),
    };
    let far = RenderNode {
        id: NodeId(2),
        world: Mat4::from_scale(Vec3::splat(3.)),
        ..near
    };
    for shape in [
        Shape::Box,
        Shape::Sphere,
        Shape::Cylinder,
        Shape::Disc,
        Shape::Rectangle,
    ] {
        let obj = RenderNode {
            primitive: Some(Primitive::new(shape, [0, 0, 0])),
            ..near
        };
        assert_eq!(l.pick(&[far, obj], p), Some(near.id));
        assert_eq!(l.pick(&[obj, far], p + vec2(64., 0.)), Some(far.id));
        assert_eq!(l.pick(&[obj], Vec2::ZERO), None);
    }
    let cap = RenderNode {
        primitive: Some(Primitive::new(Shape::Cylinder, [255; 3])),
        world: Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2),
        ..near
    };
    assert_eq!(l.pick(&[cap], p), Some(near.id));
    assert!(l.on_plane(p, Vec3::ZERO, Vec3::X).is_none());
    assert!(l.on_plane(p, Vec3::Z * 14., Vec3::Z).is_none());
    assert_eq!(l.on_plane(p, Vec3::Z * 7., Vec3::Z), Some(Vec3::Z * 7.));
}
