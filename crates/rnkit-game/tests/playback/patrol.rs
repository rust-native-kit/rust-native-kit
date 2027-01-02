use super::*;

fn position(p: &ScenePlayer, node: NodeId) -> Vec3 {
    p.node(node).unwrap().world.w_axis.truncate()
}

fn route() -> SceneResult<(SceneDocument, [NodeId; 6])> {
    let mut doc = SceneDocument::new("Path")?;
    let ids = doc.edit(|e| {
        let root = e.insert("Container", None)?;
        e.node(root)?.local = LocalTransform {
            translation: vec3(2., 4., 1.),
            rotation: Quat::from_rotation_y(1.3),
            scale: vec3(2., 3., 0.5),
        };
        let actor = e.insert("Carrier", Some(root))?;
        let child = e.insert("Child", Some(actor))?;
        e.node(child)?.local = LocalTransform::at(Vec3::Y);
        let group = e.insert("Route", None)?;
        e.node(group)?.local = LocalTransform::at(vec3(2., -9., 1.));
        let last = e.insert("Last", Some(group))?;
        e.node(last)?.local = LocalTransform::at(Vec3::X * 8.);
        e.node(last)?.set(
            Waypoint::KEY,
            Waypoint {
                order: 20,
                ..Default::default()
            },
        )?;
        let first = e.insert("First", Some(group))?;
        e.node(first)?.set(
            Waypoint::KEY,
            Waypoint {
                order: 10,
                wait_seconds: 0.25,
            },
        )?;
        let player = e.insert("Target", None)?;
        e.node(player)?.local = LocalTransform::at(vec3(100., 4., 1.));
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                plane: TravelPlane::Xz,
                speed: 4.,
                ..Patrol::new(group)
            },
        )?;
        Ok([actor, child, group, first, last, player])
    })?;
    Ok((doc, ids))
}

#[test]
fn nonuniform_parent_motion_uses_world_speed_and_fixed_snapshots() -> SceneResult<()> {
    let (doc, [actor, child, group, first, last, _]) = route()?;
    let saved = doc.bytes()?;
    for hz in [60, 120] {
        for custom in [false, true] {
            let mut p = ScenePlayer::new(&doc, TickRate::new(hz))?;
            if custom {
                p.configure(|_, _| {});
            }
            assert_eq!(p.waypoints(group), [first, last]);
            let stationary = position(&p, actor);
            for _ in 0..hz / 4 {
                p.step(Input::default());
            }
            assert!(position(&p, actor).abs_diff_eq(stationary, 0.000001));
            for _ in hz / 4..hz {
                p.interpolate(0.13);
                p.step(Input::default());
            }
            let intent = p.patrol(actor).unwrap().intent();
            assert_eq!(intent.waypoint, Some(last));
            assert!(
                position(&p, actor).abs_diff_eq(vec3(5., 4., 1.), 0.0001),
                "{:?}",
                position(&p, actor)
            );
            assert!(position(&p, child).abs_diff_eq(vec3(5., 7., 1.), 0.0001));
            p.interpolate(0.5);
            assert!((position(&p, actor).x - (5. - 2. / hz as f32)).abs() < 0.0001);
            p.patrol_mut(actor).unwrap().enabled = false;
            p.step(Input::default());
            assert_eq!(p.patrol(actor).unwrap().intent(), PatrolIntent::default());
            assert!(position(&p, actor).abs_diff_eq(vec3(5., 4., 1.), 0.0001));
        }
    }
    assert_eq!(saved, doc.bytes()?);
    Ok(())
}

#[test]
fn interleaved_actors_share_the_correct_parent_after_queued_changes() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Interleaved")?;
    let (one, actors) = doc.edit(|e| {
        let route = e.insert("Route", None)?;
        let point = e.insert("Point", Some(route))?;
        e.node(point)?.local.translation = Vec3::X * 100.;
        e.node(point)?.set(Waypoint::KEY, Waypoint::default())?;
        let a = e.insert("Parent A", None)?;
        let b = e.insert("Parent B", None)?;
        e.node(a)?.local.scale = vec3(2., 1., 3.);
        e.node(b)?.local = LocalTransform {
            rotation: Quat::from_rotation_z(1.),
            scale: vec3(0.5, 3., 1.),
            ..Default::default()
        };
        let mut actors = Vec::new();
        for parent in [Some(a), Some(b), Some(a), None, Some(b)] {
            let id = e.insert("Agent", parent)?;
            e.node(id)?.set(
                Patrol::KEY,
                Patrol {
                    speed: 60.,
                    ..Patrol::new(route)
                },
            )?;
            actors.push(id);
        }
        Ok((a, actors))
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    player.step(Input::default());
    for &id in &actors {
        assert!(position(&player, id).abs_diff_eq(Vec3::X, 1e-5));
    }
    player.queue_local(
        one,
        LocalTransform {
            scale: vec3(4., 1., 2.),
            ..Default::default()
        },
    )?;
    player.interpolate(0.3);
    player.step(Input::default());
    for (i, &id) in actors.iter().enumerate() {
        let x = if matches!(i, 0 | 2) { 3. } else { 2. };
        assert!(position(&player, id).abs_diff_eq(Vec3::X * x, 1e-5));
    }
    Ok(())
}

#[test]
fn direct_motion_pauses_on_singular_parents_until_they_recover() -> SceneResult<()> {
    let (doc, [actor, _, _, first, _, _]) = route()?;
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let parent = p
        .instance()
        .entity(doc.node(actor)?.parent().unwrap())
        .unwrap();
    let scale = p.configure(|w, _| {
        let mut t = w.get_mut::<Transform>(parent).unwrap();
        std::mem::replace(&mut t.scale, Vec3::ZERO)
    });
    for _ in 0..60 {
        p.step(Input::default());
        assert_eq!(p.patrol(actor).unwrap().intent().arrivals, 0);
    }
    p.configure(|w, _| w.get_mut::<Transform>(parent).unwrap().scale = scale);
    p.step(Input::default());
    let intent = p.patrol(actor).unwrap().intent();
    assert_eq!(intent.arrivals, 1);
    assert!(position(&p, actor).is_finite());
    assert_eq!(position(&p, actor).x, position(&p, first).x);
    Ok(())
}

#[test]
fn intent_drive_waits_for_actual_arrival_and_uses_queued_input() -> SceneResult<()> {
    let (mut doc, [actor, _, group, _, last, _]) = route()?;
    doc.edit(|e| {
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                drive: PatrolDrive::Intent,
                plane: TravelPlane::Xz,
                speed: 60.,
                mode: TravelMode::Once,
                ..Patrol::new(group)
            },
        )
    })?;
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    for _ in 0..80 {
        p.step(Input::default());
    }
    assert_eq!(position(&p, actor), vec3(2., 4., 1.));
    let intent = p.patrol(actor).unwrap().intent();
    assert_eq!(intent.offset, Vec3::X);
    assert_eq!(intent.waypoint, Some(last));
    // A collision controller accepted a teleport to the final point.
    let parent = doc.node(actor)?.parent().unwrap();
    let local = p
        .node(parent)
        .unwrap()
        .world
        .inverse()
        .transform_point3(vec3(10., 4., 1.));
    p.queue_local(actor, LocalTransform::at(local))?;
    p.step(Input::default());
    let intent = p.patrol(actor).unwrap().intent();
    assert_eq!(intent.arrived, Some(last));
    assert!(intent.finished);
    p.step(Input::default());
    assert_eq!(p.patrol(actor).unwrap().intent().arrived, None);
    Ok(())
}

#[test]
fn two_actors_observe_one_snapshot_even_when_spawn_order_is_reversed() -> SceneResult<()> {
    for reverse in [false, true] {
        let mut doc = SceneDocument::new("Mutual observation")?;
        let (a, b) = doc.edit(|e| {
            let one = e.insert("One", None)?;
            let two = e.insert("Two", None)?;
            let (a, b) = if reverse { (two, one) } else { (one, two) };
            e.node(b)?.local = LocalTransform::at(vec3(5., 0., 100.));
            for (id, target) in [(a, b), (b, a)] {
                e.node(id)?.set(
                    Patrol::KEY,
                    Patrol {
                        target: Some(target),
                        speed: 60.,
                        plane: TravelPlane::Xy,
                        reach: 4.5,
                        ..Default::default()
                    },
                )?;
            }
            Ok((a, b))
        })?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        p.step(Input::default());
        for id in [a, b] {
            assert_eq!(p.patrol(id).unwrap().intent().behavior, Behavior::Pursue);
        }
        assert!(position(&p, a).abs_diff_eq(Vec3::X, 0.0001));
        assert!(position(&p, b).abs_diff_eq(vec3(4., 0., 100.), 0.0001));
        p.step(Input::default());
        for id in [a, b] {
            assert_eq!(p.patrol(id).unwrap().intent().behavior, Behavior::Windup);
        }
    }
    Ok(())
}

#[test]
fn sight_obeys_ancestors_and_return_resumes_the_interrupted_wait() -> SceneResult<()> {
    let (mut doc, [actor, _, group, _, last, target]) = route()?;
    let parent = doc.edit(|e| {
        let parent = e.insert("Hidden root", None)?;
        e.node(parent)?.visible = false;
        e.reparent(target, Some(parent), Preserve::Local)?;
        e.node(target)?.local = LocalTransform::at(vec3(5., 100., 1.));
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                plane: TravelPlane::Xz,
                speed: 4.,
                memory_seconds: 0.,
                target: Some(target),
                ..Patrol::new(group)
            },
        )?;
        Ok(parent)
    })?;
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    p.step(Input::default());
    let intent = p.patrol(actor).unwrap().intent();
    assert_eq!(intent.behavior, Behavior::Idle);
    assert!(intent.waiting_seconds > 0.2);
    let parent = p.instance().entity(parent).unwrap();
    p.configure(|w, _| {
        w.get_mut::<NodeVisible>(parent).unwrap().0 = true;
    });
    p.step(Input::default());
    let active = p.patrol(actor).unwrap().intent();
    assert_eq!(active.behavior, Behavior::Pursue);
    assert_eq!(active.destination, Some(vec3(5., 4., 1.)));
    p.patrol_mut(actor).unwrap().sight = false;
    p.step(Input::default());
    assert_eq!(p.patrol(actor).unwrap().intent().behavior, Behavior::Return);
    assert!(position(&p, actor).abs_diff_eq(vec3(2., 4., 1.), 0.00001));
    p.step(Input::default());
    let resumed = p.patrol(actor).unwrap().intent();
    assert_eq!(resumed.waypoint, Some(last));
    assert!(resumed.waiting_seconds > 0.19);
    p.patrol_mut(actor).unwrap().sight = true;
    p.step(Input::default());
    let t = p.instance().entity(target).unwrap();
    p.configure(|w, _| {
        w.despawn(t);
    });
    p.step(Input::default());
    assert_eq!(p.patrol(actor).unwrap().intent().behavior, Behavior::Return);
    let entity = p.instance().entity(actor).unwrap();
    p.configure(|w, _| {
        w.despawn(entity);
    });
    p.step(Input::default());
    assert!(p.patrol(actor).is_none());
    Ok(())
}

#[test]
fn attack_edge_uses_seconds_across_rates_and_new_worlds_start_idle() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Watch")?;
    let guard = doc.edit(|e| {
        let guard = e.insert("Guard", None)?;
        let target = e.insert("Target", None)?;
        e.node(target)?.local = LocalTransform::at(Vec3::X * 0.1);
        e.node(guard)?.set(
            Patrol::KEY,
            Patrol {
                target: Some(target),
                windup_seconds: 0.25,
                strike_seconds: 0.1,
                recover_seconds: 1.,
                ..Default::default()
            },
        )?;
        Ok(guard)
    })?;
    for hz in [60, 120] {
        let mut p = ScenePlayer::new(&doc, TickRate::new(hz))?;
        let mut hits = Vec::new();
        for t in 0..hz {
            p.step(Input::default());
            let action = p.patrol(guard).unwrap().intent();
            if action.attack {
                hits.push(t);
                assert_eq!(action.behavior, Behavior::Strike);
            }
        }
        assert_eq!(hits, [hz / 4]);
        let fresh = ScenePlayer::new(&doc, TickRate::new(hz))?;
        assert_eq!(
            fresh.patrol(guard).unwrap().intent(),
            PatrolIntent::default()
        );
    }
    assert!(
        matches!(ScenePlayer::new(&doc,TickRate::new(100_000)),Err(SceneError::Component(id,_)) if id==guard)
    );
    Ok(())
}

#[test]
fn distinct_followers_and_custom_systems_share_the_same_route() -> SceneResult<()> {
    use rnkit_game::bevy::prelude::{Query, ResMut, Resource};
    let (mut doc, [actor, _, group, _, _, _]) = route()?;
    let other = doc.edit(|e| {
        let alternate = e.insert("Slow", None)?;
        e.node(alternate)?.local = LocalTransform::at(vec3(2., 4., 1.));
        e.node(alternate)?.set(
            Patrol::KEY,
            Patrol {
                speed: 1.,
                plane: TravelPlane::Xz,
                ..Patrol::new(group)
            },
        )?;
        Ok(alternate)
    })?;
    #[derive(Resource, Default)]
    struct Arrivals(u32);
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    p.configure(|w, s| {
        w.init_resource::<Arrivals>();
        s.add_systems(|actors: Query<&ScenePatrol>, mut count: ResMut<Arrivals>| {
            for a in actors {
                count.0 += u32::from(a.intent().arrivals);
            }
        });
    });
    p.patrol_mut(other).unwrap().enabled = false;
    for _ in 0..30 {
        p.step(Input::default());
    }
    assert_eq!(p.world().resource::<Arrivals>().0, 1);
    p.patrol_mut(other).unwrap().enabled = true;
    for _ in 0..30 {
        p.step(Input::default());
    }
    assert_eq!(p.world().resource::<Arrivals>().0, 2);
    assert!(position(&p, actor).abs_diff_eq(vec3(5., 4., 1.), 0.001));
    assert!(position(&p, other).abs_diff_eq(vec3(2.25, 4., 1.), 0.001));
    Ok(())
}
