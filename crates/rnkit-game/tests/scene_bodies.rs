use rnkit_game::{prelude::*, scene::*};

#[test]
fn empty_world_does_not_install_physics() -> SceneResult<()> {
    let doc = SceneDocument::new("Empty")?;
    let player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    assert!(!player.world().contains_resource::<SceneCollisions>());
    assert_eq!(player.dropped_collisions(), 0);
    assert!(player.physics_stats().is_none());
    assert!(player.collisions().is_empty());
    Ok(())
}

fn add(e: &mut Edit, name: &str, position: Vec3, b: Body) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let n = e.node(id)?;
    n.local.translation = position;
    n.set(Body::KEY, b)?;
    Ok(id)
}

#[cfg(not(all(feature = "physics2d", feature = "physics3d")))]
#[test]
fn missing_backend_explains_the_feature_and_node() -> SceneResult<()> {
    for (space, available, feature) in [
        (BodySpace::Planar, cfg!(feature = "physics2d"), "physics2d"),
        (BodySpace::Spatial, cfg!(feature = "physics3d"), "physics3d"),
    ] {
        let mut doc = SceneDocument::new("Test")?;
        let id = doc.edit(|e| add(e, "Player", Vec3::Y, Body::dynamic(space)))?;
        let result = ScenePlayer::new(&doc, TickRate::HZ_60);
        if available {
            assert!(result?.body(id).is_some());
        } else {
            assert!(
                matches!(result,Err(SceneError::Component(node,message)) if node==id && message.contains(feature))
            );
        }
    }
    Ok(())
}

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
mod simulation {
    use super::*;
    use rnkit_game::bevy::prelude::{IntoScheduleConfigs, Quat, Res, ResMut, Resource};
    const SPACES: [BodySpace; 2] = [BodySpace::Planar, BodySpace::Spatial];

    #[test]
    fn two_floors_do_not_interact_sleep_resume_and_restart_at_both_tick_rates() -> SceneResult<()> {
        let mut doc = SceneDocument::new("Gravity")?;
        let pairs = doc.edit(|e| {
            let mut pairs = Vec::new();
            for space in SPACES {
                let ground = add(e, "Floor", -0.5 * Vec3::Y, Body::fixed(space))?;
                e.node(ground)?.local.scale = vec3(15., 1., 15.);
                e.node(ground)?.set(
                    Velocity::KEY,
                    Velocity {
                        linear: Vec3::Y,
                        ..Default::default()
                    },
                )?;
                let ball = add(e, "Ball", Vec3::Y * 3., Body::dynamic(space))?;
                e.node(ball)?
                    .set(Primitive::KEY, Primitive::new(Shape::Sphere, [255; 3]))?;
                let child = e.insert("Hat", Some(ball))?;
                e.node(child)?.local.translation = Vec3::Y;
                pairs.push((ground, ball, child));
            }
            for _ in 0..32 {
                e.insert("Static", None)?;
            }
            Ok(pairs)
        })?;
        let before = doc.bytes()?;
        for rate in [TickRate::HZ_60, TickRate::HZ_120] {
            let mut scene = ScenePlayer::new(&doc, rate)?;
            let mut hits = Vec::new();
            for _ in 0..rate.hz() * 5 {
                scene.step(Input::default());
                hits.extend_from_slice(scene.collisions());
            }
            assert_eq!(hits.len(), 2, "{hits:?}");
            let stats = scene.physics_stats().unwrap();
            assert_eq!(
                (
                    stats.planar,
                    stats.spatial,
                    stats.invalid,
                    stats.sleeping,
                    stats.transitions
                ),
                (2, 2, 0, 2, 2)
            );
            for &(ground, ball, child) in &pairs {
                let contact = hits
                    .iter()
                    .find(|hit| hit.other(ball) == Some(ground))
                    .unwrap();
                assert!(contact.started && !contact.sensor);
                assert!(scene.body(ball).unwrap().sleeping());
                assert_eq!(scene.body(ball).unwrap().geometry().shape, BodyShape::Ball);
                let y = scene.local(ball)?.translation.y;
                assert!((y - 0.5).abs() < 0.02, "{rate:?}: {y}");
                assert_eq!(scene.local(ground)?.translation.y, -0.5);
                assert!((scene.node(child).unwrap().world.w_axis.y - y - 1.).abs() < 0.001);
                assert!(scene.apply_impulse(ground, Vec3::Y).is_err());
                scene.apply_impulse(ball, Vec3::Y * 2.)?;
            }
            let mut exits = Vec::new();
            for _ in 0..6 {
                scene.step(Input::default());
                exits.extend_from_slice(scene.collisions());
            }
            assert_eq!(exits.len(), 2);
            assert!(exits.iter().all(|e| !e.started && !e.sensor));
            for &(_, ball, _) in &pairs {
                assert!(!scene.body(ball).unwrap().sleeping());
                assert!(scene.body(ball).unwrap().velocity().linear.y > 1.);
            }
            assert_eq!(doc.bytes()?, before);
            let restart = ScenePlayer::new(&doc, rate)?;
            assert!(restart.collisions().is_empty());
            assert!(restart.last_collision(pairs[0].1).is_none());
            assert_eq!(restart.local(pairs[0].1)?.translation.y, 3.);
        }
        Ok(())
    }

    #[derive(Resource, Default)]
    struct Overlaps(Vec<Collision>);

    #[test]
    fn sensor_delivers_enter_exit_to_gameplay_and_filters_layers() -> SceneResult<()> {
        for space in SPACES {
            let mut doc = SceneDocument::new("Triggers")?;
            let (trigger, actor) = doc.edit(|e| {
                let sensor = Body {
                    sensor: true,
                    layers: 2,
                    mask: 1,
                    ..Body::fixed(space)
                };
                let trigger = add(e, "Trigger", Vec3::ZERO, sensor)?;
                add(e, "Ignored", Vec3::ZERO, Body { mask: 4, ..sensor })?;
                let actor = add(
                    e,
                    "Player",
                    -2. * Vec3::X,
                    Body {
                        gravity_scale: 0.,
                        mask: 2,
                        ..Body::dynamic(space)
                    },
                )?;
                e.node(actor)?.set(
                    Velocity::KEY,
                    Velocity {
                        linear: Vec3::X * 2.,
                        ..Default::default()
                    },
                )?;
                Ok((trigger, actor))
            })?;
            let mut scene = ScenePlayer::new(&doc, TickRate::HZ_60)?;
            scene.configure(|w, s| {
                w.init_resource::<Overlaps>();
                s.add_systems(
                    (|events: Res<SceneCollisions>, mut overlaps: ResMut<Overlaps>| {
                        overlaps.0.extend_from_slice(events.events());
                    })
                    .in_set(TickStage::AfterPhysics),
                );
            });
            for _ in 0..120 {
                scene.step(Input::default());
            }
            let overlaps = &scene.world().resource::<Overlaps>().0;
            let (tick, latest) = scene.last_collision(actor).unwrap();
            assert!(tick > 80 && tick < 120);
            assert_eq!(Some((tick, latest)), scene.last_collision(trigger));
            assert_eq!(latest, *overlaps.last().unwrap());
            assert_eq!(
                overlaps,
                &[
                    Collision {
                        a: trigger,
                        b: actor,
                        started: true,
                        sensor: true
                    },
                    Collision {
                        a: trigger,
                        b: actor,
                        started: false,
                        sensor: true
                    }
                ]
            );
            assert!(scene.collisions().is_empty());
            assert_eq!(scene.dropped_collisions(), 0);
            assert!((scene.local(actor)?.translation.x - 2.).abs() < 0.001);
            assert_eq!(scene.body(actor).unwrap().velocity().linear, 2. * Vec3::X);
        }
        Ok(())
    }

    #[test]
    fn impulses_and_commands_run_once_in_world_space_and_preserve_depth() -> SceneResult<()> {
        for space in SPACES {
            let mut doc = SceneDocument::new("Group")?;
            let (parent, id) = doc.edit(|e| {
                let parent = e.insert("Parent", None)?;
                e.node(parent)?.local.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                e.node(parent)?.local.scale = Vec3::splat(2.);
                let id = e.insert("Box", Some(parent))?;
                let n = e.node(id)?;
                n.local.translation.z = 8.;
                n.local.scale = Vec3::splat(0.5);
                n.set(
                    Body::KEY,
                    Body {
                        gravity_scale: 0.,
                        ..Body::dynamic(space)
                    },
                )?;
                n.set(
                    Velocity::KEY,
                    Velocity {
                        linear: Vec3::X,
                        ..Default::default()
                    },
                )?;
                Ok((parent, id))
            })?;
            let mut scene = ScenePlayer::new(&doc, TickRate::HZ_60)?;
            assert!((scene.body(id).unwrap().velocity().linear - Vec3::Y * 2.).length() < 1e-5);
            scene.set_body_velocity(
                id,
                Velocity {
                    linear: Vec3::X,
                    ..Default::default()
                },
            )?;
            scene.apply_impulse(id, Vec3::X)?;
            scene.apply_impulse(id, Vec3::X)?;
            assert!(scene.apply_impulse(id, Vec3::NAN).is_err());
            if space == BodySpace::Planar {
                assert!(scene.apply_impulse(id, Vec3::Z).is_err());
            }
            for _ in 0..60 {
                scene.step(Input::default());
            }
            assert!((scene.node(id).unwrap().world.w_axis.x - 3.).abs() < 0.001);
            assert!((scene.local(id)?.translation.z - 8.).abs() < 0.001);
            let mut moved = scene.local(id)?;
            moved.translation.y = 2.;
            scene.queue_local(id, moved)?;
            scene.step(Input::default());
            assert!((scene.node(id).unwrap().world.w_axis.x + 3.95).abs() < 0.001);
            let valid = scene.local(parent)?;
            let mut invalid = valid;
            invalid.scale.x = 4.;
            scene.set_local(parent, invalid)?;
            scene.step(Input::default());
            assert!(scene.body(id).unwrap().issue().unwrap().contains("uniform"));
            scene.set_local(parent, valid)?;
            scene.step(Input::default());
            assert!(scene.body(id).unwrap().issue().is_none());
        }
        Ok(())
    }
}

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
mod motion {
    use super::*;

    #[test]
    fn position_driven_mover_pushes_dynamic_box_without_double_integration() -> SceneResult<()> {
        for space in [BodySpace::Planar, BodySpace::Spatial] {
            let mut doc = SceneDocument::new("Conveyor")?;
            let (mover, passenger) = doc.edit(|e| {
                let mover = add(e, "Pusher", Vec3::ZERO, Body::kinematic(space))?;
                e.node(mover)?.set(
                    Velocity::KEY,
                    Velocity {
                        linear: Vec3::X,
                        ..Default::default()
                    },
                )?;
                let passenger = add(
                    e,
                    "Box",
                    Vec3::X * 1.25,
                    Body {
                        gravity_scale: 0.,
                        lock_rotation: true,
                        ..Body::dynamic(space)
                    },
                )?;
                Ok((mover, passenger))
            })?;
            let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
            for _ in 0..60 {
                player.step(Input::default());
            }
            assert!((player.local(mover)?.translation.x - 1.).abs() < 0.001);
            assert!((player.body(mover).unwrap().velocity().linear.x - 1.).abs() < 0.002);
            assert!(player.local(passenger)?.translation.x > 1.95);
            assert!(
                player
                    .set_body_velocity(mover, Velocity::default())
                    .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn sprite_cell_resize_and_explicit_offsets_update_contact_shape() -> SceneResult<()> {
        let mut doc = SceneDocument::new("Sheet")?;
        let mut sprite = Sprite2D {
            aspect: 4.,
            columns: 2,
            ..Sprite2D::new("actor.run".parse().unwrap())
        };
        let (actor, wall) = doc.edit(|e| {
            let actor = add(
                e,
                "Actor",
                Vec3::ZERO,
                Body {
                    gravity_scale: 0.,
                    ..Body::default()
                },
            )?;
            let n = e.node(actor)?;
            n.local.scale = vec3(-2., 2., 1.);
            n.set(Sprite2D::KEY, &sprite)?;
            let wall = add(
                e,
                "Sensor",
                Vec3::Y * 1.5,
                Body {
                    sensor: true,
                    offset: Vec3::Y * (-0.25),
                    shape: BodyShape::Capsule,
                    size: vec3(0.5, 1., 1.),
                    ..Body::fixed(BodySpace::Planar)
                },
            )?;
            Ok((actor, wall))
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        assert_eq!(
            player.body(actor).unwrap().geometry().size,
            vec3(2., 1., 0.)
        );
        let capsule = player.body(wall).unwrap().geometry();
        assert_eq!(capsule.shape, BodyShape::Capsule);
        assert_eq!(capsule.center, -Vec3::Y * 0.25);
        player.step(Input::default());
        assert!(player.collisions().is_empty());
        sprite.aspect = 2.;
        player.set_sprite(actor, sprite)?;
        player.step(Input::default());
        assert_eq!(
            player.body(actor).unwrap().geometry().size,
            vec3(2., 2., 0.)
        );
        assert_eq!(
            player.collisions(),
            [Collision {
                a: actor,
                b: wall,
                started: true,
                sensor: true
            }]
        );
        let mut small = player.local(actor)?;
        small.scale = Vec3::splat(0.25);
        player.set_local(actor, small)?;
        player.step(Input::default());
        assert_eq!(
            player.collisions(),
            [Collision {
                a: actor,
                b: wall,
                started: false,
                sensor: true
            }]
        );
        Ok(())
    }

    #[test]
    fn dense_sensors_bound_each_tick_and_report_all_dropped_pairs() -> SceneResult<()> {
        let mut doc = SceneDocument::new("Overlap")?;
        const N: usize = 96;
        doc.edit(|e| {
            for _ in 0..N {
                add(
                    e,
                    "Sensor",
                    Vec3::ZERO,
                    Body {
                        sensor: true,
                        ..Body::fixed(BodySpace::Planar)
                    },
                )?;
            }
            Ok(())
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        player.step(Input::default());
        assert_eq!(player.collisions().len(), SceneCollisions::LIMIT);
        assert_eq!(
            player.dropped_collisions(),
            N * (N - 1) / 2 - SceneCollisions::LIMIT
        );
        assert!(
            player
                .collisions()
                .windows(2)
                .all(|pair| (pair[0].a, pair[0].b) < (pair[1].a, pair[1].b))
        );
        player.step(Input::default());
        assert!(player.collisions().is_empty());
        assert_eq!(player.dropped_collisions(), 0);
        Ok(())
    }
}

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
#[path = "bodies/cost.rs"]
mod cost;

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
#[test]
fn fixed_sync_handles_parent_edits_sprite_resizing_and_foreign_systems() -> SceneResult<()> {
    use rnkit_game::bevy::prelude::{IntoScheduleConfigs, Transform, World};
    let mut doc = SceneDocument::new("Warehouse")?;
    let mut sprite = Sprite2D {
        aspect: 4.,
        ..Sprite2D::new("beam".parse().unwrap())
    };
    let (group, wall, beam) = doc.edit(|e| {
        let group = e.insert("Group", None)?;
        let wall = e.insert("Wall", Some(group))?;
        e.node(wall)?
            .set(Body::KEY, Body::fixed(BodySpace::Planar))?;
        let beam = add(
            e,
            "Trigger",
            Vec3::Y * 0.9,
            Body {
                sensor: true,
                ..Body::fixed(BodySpace::Planar)
            },
        )?;
        e.node(beam)?.set(Sprite2D::KEY, &sprite)?;
        Ok((group, wall, beam))
    })?;
    let mut scene = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    scene.step(Input::default());
    assert!(scene.collisions().is_empty());
    sprite.aspect = 1.;
    scene.set_sprite(beam, sprite)?;
    let check = |scene: &mut ScenePlayer, started: bool| {
        scene.step(Input::default());
        assert_eq!(
            scene.collisions(),
            [Collision {
                a: wall,
                b: beam,
                started,
                sensor: true
            }]
        );
        scene.step(Input::default());
        assert!(scene.collisions().is_empty());
    };
    check(&mut scene, true);
    scene.move_by(group, Vec3::X * 5.)?;
    check(&mut scene, false);
    let home = doc.node(group)?.local;
    scene.set_local(group, home)?;
    check(&mut scene, true);
    let mut bad = home;
    bad.scale.x = 2.;
    scene.queue_local(group, bad)?;
    for _ in 0..3 {
        scene.step(Input::default());
        assert_eq!(scene.physics_stats().unwrap().invalid, 1);
    }
    scene.queue_local(group, home)?;
    scene.step(Input::default());
    assert_eq!(scene.physics_stats().unwrap().invalid, 0);
    let entity = scene.instance().entity(wall).unwrap();
    scene.configure(|_, schedule| {
        schedule.add_systems(
            (move |w: &mut World| {
                w.get_mut::<Transform>(entity).unwrap().translation.x = 9.;
            })
            .in_set(TickStage::Gameplay),
        );
    });
    check(&mut scene, false);
    Ok(())
}

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
#[path = "support/resident.rs"]
mod resident;

#[cfg(all(feature = "physics2d", feature = "physics3d"))]
#[test]
#[ignore = "500 world lifecycle checks, run alone with --test-threads=1"]
fn release_scene_physics_500_times() -> SceneResult<()> {
    use rnkit_game::bevy::prelude::Resource;
    use std::sync::Arc;

    #[derive(Resource)]
    struct Owner(Arc<()>);

    let mut doc = SceneDocument::new("Teardown")?;
    doc.edit(|e| {
        for space in [BodySpace::Planar, BodySpace::Spatial] {
            for i in 0..32 {
                let at = Vec3::X * (i as f32 * 3.);
                add(e, "Ground", at, Body::fixed(space))?;
                add(e, "Crate", at + 0.99 * Vec3::Y, Body::dynamic(space))?;
            }
        }
        Ok(())
    })?;
    let owner = Arc::new(());
    let cycles = if std::env::var_os("RNKIT_LONG_TEST").is_some() {
        10_000usize
    } else {
        500
    };
    let interval = if cycles > 500 { 1000 } else { 100 };
    for i in 1..=20 + cycles {
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        assert!(player.collisions().is_empty());
        player.configure(|world, _| world.insert_resource(Owner(Arc::clone(&owner))));
        player.step(Input::default());
        assert_eq!(player.collisions().len(), 64);
        assert_eq!(player.physics_stats().unwrap().transitions, 64);
        assert!(Arc::ptr_eq(&owner, &player.world().resource::<Owner>().0));
        drop(player);
        assert_eq!(Arc::strong_count(&owner), 1);
        if i >= 20 && (i - 20).is_multiple_of(interval) {
            resident::sample("BODY_RELEASE", i - 20);
        }
    }
    Ok(())
}

/// The threads of the solver wait for each other. Worlds that took them from
/// one another stood still, once in twenty runs.
#[cfg(feature = "physics3d")]
#[test]
fn many_worlds_step_at_once() {
    use rnkit_game::{TickRate, scene::*};
    let mut doc = SceneDocument::new("Pile").unwrap();
    doc.edit(|e| {
        let floor = e.insert("Floor", None)?;
        let node = e.node(floor)?;
        node.local.translation = bevy::math::vec3(0., -0.5, 0.);
        node.local.scale = bevy::math::vec3(40., 1., 40.);
        node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
        for i in 0..60 {
            let id = e.insert("Box", None)?;
            let node = e.node(id)?;
            let at = [i % 4, i / 16, i / 4 % 4].map(|v| v as f32 * 1.05);
            node.local.translation = bevy::math::Vec3::from_array(at) + bevy::math::Vec3::Y;
            node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
        }
        Ok(())
    })
    .unwrap();
    let run = |doc: &SceneDocument| {
        let mut player = ScenePlayer::new(doc, TickRate::HZ_60).unwrap();
        for _ in 0..90 {
            player.step(rnkit_game::Input::default());
        }
        let places = player.nodes().iter().map(|n| n.world.w_axis.to_array());
        places.map(|a| a.map(f32::to_bits)).collect::<Vec<_>>()
    };
    let alone = run(&doc);
    let (send, done) = std::sync::mpsc::channel();
    for _ in 0..12 {
        let (doc, send) = (doc.clone(), send.clone());
        std::thread::spawn(move || {
            for _ in 0..8 {
                let _ = send.send(run(&doc));
            }
        });
    }
    for _ in 0..12 * 8 {
        let places = done
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("the worlds wait for each other");
        assert!(places == alone, "the result depends on the threads");
    }
}
