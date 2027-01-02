//! The same public SDK used by games and Studio. No renderer required.
#![cfg(feature = "physics3d")]
use rnkit_game::{
    bevy::math::{Quat, Vec3, vec3},
    navigation::{NavError, NavQuery},
    prelude::*,
    scene::*,
};

struct Hall {
    scene: SceneDocument,
    floor: NodeId,
    wall: NodeId,
    actors: Vec<NodeId>,
    stop: NodeId,
}
fn solid(
    e: &mut Edit,
    name: &str,
    parent: Option<NodeId>,
    at: Vec3,
    size: Vec3,
) -> SceneResult<NodeId> {
    let id = e.insert(name, parent)?;
    e.node(id)?.local = LocalTransform::at(at);
    e.node(id)?
        .set(Body::KEY, Body::fixed(BodySpace::Spatial).with_box(size))?;
    Ok(id)
}
fn hall(count: usize, unique: bool, drive: PatrolDrive) -> SceneResult<Hall> {
    let mut scene = SceneDocument::new("Hall")?;
    let (floor, wall, actors, stop) = scene.edit(|e| {
        let floor = solid(e, "Floor", None, vec3(0., -0.5, 0.), vec3(24., 1., 10.))?;
        let wall = solid(e, "Pillar", None, vec3(0., 1., 0.), vec3(2., 2., 4.))?;
        let group = e.insert("Route", None)?;
        let stop = e.insert("Stop", Some(group))?;
        e.node(stop)?.local = LocalTransform::at(vec3(4., 12., 0.));
        e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
        let mut actors = Vec::new();
        for i in 0..count {
            let actor = e.insert(format!("Guard {i}"), None)?;
            let x = if unique { -4. - i as f32 * 0.25 } else { -4. };
            e.node(actor)?.local = LocalTransform::at(vec3(x, 0.8, 0.));
            e.node(actor)?.set(
                Patrol::KEY,
                Patrol {
                    speed: 5.,
                    mode: TravelMode::Once,
                    plane: TravelPlane::Xz,
                    drive,
                    ..Patrol::new(group)
                },
            )?;
            e.set_patrol_floor(actor, Some(floor))?;
            actors.push(actor);
        }
        Ok((floor, wall, actors, stop))
    })?;
    Ok(Hall {
        scene,
        floor,
        wall,
        actors,
        stop,
    })
}

#[test]
fn xz_detours_use_fixed_ticks_preserve_height_and_wait_for_the_real_goal() -> SceneResult<()> {
    let h = hall(1, false, PatrolDrive::Direct)?;
    let id = h.actors[0];
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        let mut player = ScenePlayer::new(&h.scene, rate)?;
        let area = player.floor_surface(FloorNavigation::new(h.floor)).unwrap();
        assert_eq!(area.obstacle_count(), 1);
        // Outer rectangle shrinks while the pillar grows by the same clearance.
        let perimeter: f32 = area
            .boundary_edges()
            .map(|[a, b]| {
                assert_eq!(a.y, 0.);
                assert!(a.x == b.x || a.z == b.z, "interior seam on {a:?}->{b:?}");
                a.distance(b)
            })
            .sum();
        assert!((perimeter - 80.).abs() < 0.0001, "{perimeter}");
        let path = area
            .find(
                &mut NavQuery::default(),
                vec3(-4., 0.8, 0.),
                vec3(4., 12., 0.),
            )
            .unwrap();
        assert!(path.points.len() >= 4 && path.length > 8.);
        assert!(path.points.iter().all(|p| p.y == 0.8));
        let mut highest = 0f32;
        let mut previous = player.local(id)?.translation;
        let mut done = false;
        for tick in 0..rate.hz() * 4 {
            player.step(Input::default());
            let after = player.local(id)?.translation;
            let control = player.patrol(id).unwrap();
            assert_eq!(after.y, 0.8);
            assert!(after.distance(previous) <= 5. / rate.hz() as f32 + 1e-5);
            assert!(
                after.x.abs() >= 1.34999 || after.z.abs() >= 2.34999,
                "clipped {after:?}"
            );
            highest = highest.max(after.z.abs());
            let stats = player.floor_path_stats();
            assert_eq!(stats.bakes, u32::from(tick == 0));
            assert_eq!(stats.searches, u32::from(tick == 0));
            if control.intent().finished {
                assert_eq!(control.intent().arrived, Some(h.stop));
                assert!(after.abs_diff_eq(vec3(4., 0.8, 0.), 0.0001));
                done = true;
                break;
            }
            assert_eq!(control.floor_state(), FloorPathState::Following);
            assert_eq!(control.intent().arrived, None);
            previous = after;
        }
        assert!(done && highest >= 2.34999);
    }
    Ok(())
}

#[test]
fn identical_requests_are_shared_and_divergent_ones_progress_fairly() -> SceneResult<()> {
    for (count, unique) in [(14, true), (12, false)] {
        let h = hall(count, unique, PatrolDrive::Direct)?;
        let mut player = ScenePlayer::new(&h.scene, TickRate::HZ_120)?;
        let mut total = 0;
        for tick in 0..4 {
            player.step(Input::default());
            let s = player.floor_path_stats();
            total += s.searches;
            assert!(s.searches <= FloorPathStats::MAX_SEARCHES);
            assert_eq!(s.bakes, u32::from(tick == 0));
            assert_eq!(s.queued, 0);
            assert_eq!(s.reused + s.searches, count as u32);
        }
        if unique {
            assert!((1..=2).contains(&total));
        } else {
            assert_eq!(total, 1);
        }
        assert!(
            h.actors
                .iter()
                .all(|id| player.patrol(*id).unwrap().floor_state() == FloorPathState::Following)
        );
    }
    Ok(())
}

#[test]
fn blocked_then_open_replays_cache_failures_and_reacts_to_fixed_pose_edits() -> SceneResult<()> {
    let mut h = hall(1, false, PatrolDrive::Direct)?;
    h.scene.edit(|e| {
        e.node(h.wall)?.local.scale.z = 4.;
        Ok(())
    })?;
    let mut player = ScenePlayer::new(&h.scene, TickRate::HZ_60)?;
    let id = h.actors[0];
    let origin = player.local(id)?;
    for tick in 0..120 {
        player.step(Input::default());
        assert_eq!(player.local(id)?, origin);
        let state = player.patrol(id).unwrap();
        assert_eq!(
            state.floor_state(),
            FloorPathState::Blocked(FloorPathError::Navigation(NavError::NoRoute))
        );
        assert!(!state.intent().finished);
        assert_eq!(state.intent().arrived, None);
        let stats = player.floor_path_stats();
        assert_eq!(
            (stats.bakes, stats.searches),
            (u32::from(tick == 0), u32::from(tick == 0))
        );
        assert_eq!(stats.reused, u32::from(tick != 0));
        assert_eq!(stats.blocked, 1);
    }
    let mut wall = player.local(h.wall)?;
    wall.translation.y += 5.;
    player.queue_local(h.wall, wall)?;
    player.step(Input::default());
    assert_eq!(player.floor_path_stats().bakes, 1);
    assert_eq!(player.floor_path_stats().searches, 1);
    assert!(player.local(id)?.translation.x > origin.translation.x);
    let moved = player.local(id)?;
    wall.translation.y -= 5.;
    player.set_local(h.wall, wall)?;
    player.step(Input::default());
    assert_eq!(player.floor_path_stats().blocked, 1);
    assert_eq!(player.local(id)?, moved);
    Ok(())
}

#[test]
fn intent_is_not_consumed_until_the_project_actually_moves() -> SceneResult<()> {
    let h = hall(1, false, PatrolDrive::Intent)?;
    let mut player = ScenePlayer::new(&h.scene, TickRate::HZ_120)?;
    let id = h.actors[0];
    let origin = player.local(id)?;
    for _ in 0..280 {
        player.step(Input::default());
        let state = player.patrol(id).unwrap();
        assert_eq!(state.intent().waypoint, Some(h.stop));
        assert!(state.intent().offset.length() > 0.);
        assert_eq!(state.intent().offset.y, 0.);
        assert_eq!(player.local(id)?, origin);
    }
    let mut finished = false;
    for _ in 0..480 {
        player.step(Input::default());
        let intent = player.patrol(id).unwrap().intent();
        if intent.finished {
            finished = true;
            break;
        }
        player.move_by(id, intent.offset)?;
    }
    assert!(finished);
    assert!(
        player
            .local(id)?
            .translation
            .abs_diff_eq(vec3(4., 0.8, 0.), 0.0001)
    );
    Ok(())
}

#[test]
fn headroom_sensors_rotated_parents_and_scaled_offsets_use_the_collision_shapes() -> SceneResult<()>
{
    let mut doc = SceneDocument::new("Hangar")?;
    let (root, floor, roof) = doc.edit(|e| {
        let root = e.insert("Group", None)?;
        let t = &mut e.node(root)?.local;
        t.translation = vec3(-22., 7., -5.);
        t.rotation = Quat::from_rotation_y(0.7);
        t.scale = Vec3::splat(2.);
        let base = solid(
            e,
            "Floor",
            Some(root),
            vec3(1., -0.5, 0.),
            vec3(10., 1., 7.),
        )?;
        let wall = solid(e, "Local wall", Some(root), vec3(1., 0.5, 0.), Vec3::ONE)?;
        let mut body = Body::fixed(BodySpace::Spatial).with_box(Vec3::ONE);
        body.offset = vec3(1.5, 0., 0.);
        e.node(wall)?.set(Body::KEY, body)?;
        let roof = solid(e, "Roof", Some(root), vec3(1., 2., 0.), vec3(10., 1., 7.))?;
        let marker = e.insert("Sensor", Some(root))?;
        e.node(marker)?.set(
            Body::KEY,
            Body {
                sensor: true,
                ..Body::fixed(BodySpace::Spatial).with_box(vec3(14., 1., 10.))
            },
        )?;
        let ball = e.insert("Moving body", Some(root))?;
        e.node(ball)?
            .set(Body::KEY, Body::dynamic(BodySpace::Spatial).with_ball(1.))?;
        Ok((root, base, roof))
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let m = player.node(root).unwrap().world;
    let point = |x, z| m.transform_point3(vec3(x, 0., z));
    let cfg = FloorNavigation::new(floor);
    let nav = player.floor_surface(cfg).unwrap();
    assert_eq!(nav.obstacle_count(), 1);
    assert!(nav.contains(point(1., 0.)));
    assert!(!nav.contains(point(2.5, 0.)));
    assert!(!nav.contains(point(-3.95, 0.)));
    assert!(nav.contains(point(-3.8, 0.)));
    assert!(
        nav.triangle(0)
            .unwrap()
            .iter()
            .all(|p| (p.y - 7.).abs() < 1e-5)
    );
    let path = nav
        .find(&mut NavQuery::default(), point(-1., 0.), point(4., 0.))
        .unwrap();
    assert!(path.length > 10.);
    let mut pose = player.local(roof)?;
    pose.translation.y = 1.2;
    player.set_local(roof, pose)?;
    assert!(matches!(
        player.floor_surface(cfg),
        Err(FloorPathError::Navigation(NavError::NoWalkableFaces))
    ));
    assert!(nav.contains(point(1., 0.)));
    Ok(())
}

#[test]
fn distinct_sizes_share_a_bounded_bake_queue_and_fail_before_play_if_over_capacity()
-> SceneResult<()> {
    use rnkit_game::inspect::Counters;
    let count = FloorNavigation::MAX_SURFACES;
    let mut h = hall(count + 1, false, PatrolDrive::Direct)?;
    let resize = |edit: &mut Edit, i: usize| {
        let mut cfg = FloorNavigation::new(h.floor);
        cfg.height += i as f32 * 0.01;
        edit.node(h.actors[i])?.set(FloorNavigation::KEY, cfg)
    };
    h.scene.edit(|e| {
        for i in 0..count {
            resize(e, i)?;
        }
        Ok(())
    })?;
    let why = h.scene.edit(|e| resize(e, count)).unwrap_err().to_string();
    assert!(why.contains("Reuse a Floor, Radius and Height"), "{why}");
    let mut player = ScenePlayer::new(&h.scene, TickRate::HZ_120)?;
    for tick in 0..count + 1 {
        player.step(Input::default());
        let stats = player.floor_path_stats();
        assert_eq!(stats.bakes, u32::from(tick < count));
        assert_eq!(stats.searches, stats.bakes);
        assert_eq!(stats.blocked, 0);
        assert_eq!(stats.queued, count.saturating_sub(tick + 1) as u32);
        let mut values = Counters::default();
        values.set("Score", 42);
        player.write_counters(
            SceneCamera::Planar {
                center: Vec2::ZERO,
                points_per_unit: 48.,
            },
            &mut values,
        );
        for (key, value) in [
            ("Floor bakes", stats.bakes),
            ("Floor searches", stats.searches),
            ("Floor visits", stats.visited),
            ("Floor reuse", stats.reused),
            ("Floor queued", stats.queued),
            ("Floor blocked", stats.blocked),
        ] {
            assert_eq!(values.get(key), Some(u64::from(value)));
        }
        assert_eq!(values.get("Score"), Some(42));
        assert_eq!(values.get("Path searches"), None);
        assert_eq!(player.floor_path_stats(), stats);
    }
    Ok(())
}

#[test]
fn moving_goals_and_teleports_replace_stale_steering_without_a_geometry_rebuild() -> SceneResult<()>
{
    let mut h = hall(1, false, PatrolDrive::Intent)?;
    // Waypoints are baked into static routes. Use a live target for pursuit.
    h.scene.edit(|e| {
        e.node(h.actors[0])?.set(
            Patrol::KEY,
            Patrol {
                target: Some(h.stop),
                notice: 20.,
                leash: 30.,
                reach: 0.1,
                plane: TravelPlane::Xz,
                drive: PatrolDrive::Intent,
                ..Default::default()
            },
        )
    })?;
    let mut p = ScenePlayer::new(&h.scene, TickRate::HZ_120)?;
    let id = h.actors[0];
    p.step(Input::default());
    assert!(p.patrol(id).unwrap().intent().offset.x > 0.);
    p.set_local(h.stop, LocalTransform::at(vec3(-6., 0., 0.)))?;
    p.step(Input::default());
    assert!(p.patrol(id).unwrap().intent().offset.x < 0.);
    assert_eq!(p.floor_path_stats().bakes, 0);
    assert_eq!(p.floor_path_stats().searches, 1);
    for (x, reason) in [
        (0., Some(NavError::StartOutside)),
        (-15., Some(NavError::StartOutside)),
        (-7., None),
    ] {
        p.queue_local(id, LocalTransform::at(vec3(x, 0.8, 0.)))?;
        p.step(Input::default());
        let patrol = p.patrol(id).unwrap();
        if let Some(err) = reason {
            assert_eq!(
                patrol.floor_state(),
                FloorPathState::Blocked(FloorPathError::Navigation(err))
            );
            assert_eq!(patrol.intent().offset, Vec3::ZERO);
        } else {
            assert_eq!(patrol.floor_state(), FloorPathState::Following);
            assert!(patrol.intent().offset.x > 0.);
        }
        assert_eq!(p.floor_path_stats().bakes, 0);
        assert!(!patrol.intent().finished);
    }
    Ok(())
}

fn warehouse(count: usize) -> SceneResult<(SceneDocument, Vec<NodeId>, NodeId, NodeId)> {
    let mut scene = SceneDocument::new("Storage")?;
    let (actors, floor, stop) = scene.edit(|e| {
        let floor = solid(
            e,
            "Floor",
            None,
            vec3(193.5, -0.5, 24.),
            vec3(387., 1., 48.),
        )?;
        for i in 0..128 {
            solid(
                e,
                "Wall",
                None,
                vec3(2.45 + 3. * i as f32, 1., 20. + i as f32 / 16.),
                vec3(0.9, 2., 28.),
            )?;
        }
        let route = e.insert("Route", None)?;
        let stop = e.insert("End", Some(route))?;
        e.node(stop)?.local = LocalTransform::at(vec3(386., 0.5, 20.));
        e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
        let mut actors = Vec::with_capacity(count);
        for _ in 0..count {
            let id = e.insert("Agent", None)?;
            e.node(id)?.local = LocalTransform::at(vec3(1., 0.5, 20.));
            e.node(id)?.set(
                Patrol::KEY,
                Patrol {
                    plane: TravelPlane::Xz,
                    speed: 3.0,
                    ..Patrol::new(route)
                },
            )?;
            e.set_patrol_floor(id, Some(floor))?;
            actors.push(id);
        }
        Ok((actors, floor, stop))
    })?;
    Ok((scene, actors, floor, stop))
}

#[test]
fn long_corridors_reach_their_destination_using_the_default_limits() -> SceneResult<()> {
    let (mut scene, actors, _, stop) = warehouse(3)?;
    scene.edit(|e| {
        for &id in &actors {
            let actor = e.node(id)?;
            let mut patrol = actor.read::<Patrol>(Patrol::KEY)?.unwrap();
            patrol.speed = 220.;
            actor.set(Patrol::KEY, patrol)?;
        }
        Ok(())
    })?;
    let mut p = ScenePlayer::new(&scene, TickRate::HZ_120)?;
    let mut queries = 0;
    for _ in 0..600 {
        p.step(Input::default());
        let stats = p.floor_path_stats();
        assert_eq!(stats.blocked, 0);
        assert_eq!(stats.queued, 0);
        queries += stats.searches;
        if p.patrol(actors[0]).unwrap().intent().arrived == Some(stop) {
            assert_eq!(queries, 1);
            assert!(
                actors
                    .iter()
                    .all(|&id| p.patrol(id).unwrap().intent().arrived == Some(stop))
            );
            return Ok(());
        }
    }
    panic!("A single detour over a large floor must stay within the patrol budget")
}

#[test]
#[ignore = "CPU timings on identical routes, no actor rigid bodies, run alone in profile play"]
fn floor_tick_cost() -> SceneResult<()> {
    use std::{hint::black_box, time::Instant};
    for count in [1, 256, 1024] {
        let (scene, actors, _, _) = warehouse(count)?;
        let mut first = Vec::new();
        let mut warm = Vec::new();
        for run in 0..21 {
            let mut player = ScenePlayer::new(&scene, TickRate::HZ_120)?;
            for tick in 0..=120 {
                let now = Instant::now();
                black_box(&mut player).step(Input::default());
                let elapsed = now.elapsed().as_secs_f64() * 1e6;
                let stats = player.floor_path_stats();
                assert_eq!(stats.blocked + stats.queued, 0);
                assert_eq!(stats.bakes, u32::from(tick == 0));
                assert_eq!(stats.searches, stats.bakes);
                assert_eq!(stats.searches + stats.reused, count as u32);
                if run > 0 {
                    if tick == 0 {
                        first.push(elapsed);
                    } else {
                        warm.push(elapsed);
                    }
                }
            }
            assert!(player.local(actors[0])?.translation != vec3(1., 0.5, 20.));
        }
        for (stage, mut samples) in [("first", first), ("warm", warm)] {
            samples.sort_by(f64::total_cmp);
            let n = samples.len();
            println!(
                "FLOOR_TICK {stage} agents={count} n={n} p50_us={:.3} p95_us={:.3} p99_us={:.3} max_us={:.3}",
                samples[n / 2],
                samples[n * 95 / 100],
                samples[n * 99 / 100],
                samples[n - 1]
            );
        }
    }
    Ok(())
}

fn spread(agents: usize, large: bool) -> SceneResult<(SceneDocument, Vec<NodeId>)> {
    let (mut scene, ids) = if large {
        let (scene, ids, _, _) = warehouse(agents)?;
        (scene, ids)
    } else {
        let hall = hall(agents, false, PatrolDrive::Direct)?;
        (hall.scene, hall.actors)
    };
    scene.edit(|e| {
        for (i, &id) in ids.iter().enumerate() {
            let column = (i % 32) as f32;
            let row = (i / 32) as f32;
            e.node(id)?.local.translation = if large {
                vec3(0.6 + column * 0.025, 0.5, 15. + row * 0.31)
            } else {
                vec3(-4. - column * 0.16, 0.8, -1.6 + row * 0.1)
            };
        }
        Ok(())
    })?;
    Ok((scene, ids))
}
#[test]
#[ignore = "Time to get a path from distinct positions. Run alone with --profile play --ignored --nocapture"]
fn different_starts_cost() -> SceneResult<()> {
    use std::time::Instant;
    let count = 1024;
    for large in [false, true] {
        let (scene, ids) = spread(count, large)?;
        let mut measured = Vec::new();
        let mut frames = Vec::new();
        let mut queries = 0;
        let mut face_visits = 0;
        let mut peak = 0;
        for run in 0..7 {
            let mut p = ScenePlayer::new(&scene, TickRate::HZ_120)?;
            queries = 0;
            face_visits = 0;
            peak = 0;
            for tick in 1..=count {
                let now = Instant::now();
                p.step(Input::default());
                let elapsed = now.elapsed().as_secs_f64() * 1e6;
                if run > 0 {
                    measured.push(elapsed);
                }
                let stats = p.floor_path_stats();
                assert_eq!(stats.blocked, 0, "tick={tick} stats={stats:?}");
                peak = peak.max(stats.queued);
                queries += stats.searches;
                face_visits += stats.visited;
                if stats.queued == 0 {
                    frames.push(tick);
                    break;
                }
            }
            assert_eq!(frames.len(), run + 1);
            for &id in &ids {
                let p0 = scene.node(id)?.local.translation;
                assert_ne!(p.local(id)?.translation, p0);
            }
        }
        assert!(frames.iter().all(|&f| f == frames[0]));
        measured.sort_by(f64::total_cmp);
        let n = measured.len();
        println!(
            "CROWD large={large} agents={count} ticks={} queued={peak} searches={queries} visits={face_visits} n={n} p50_us={:.3} p95_us={:.3} p99_us={:.3} max_us={:.3} total_ms={:.3}",
            frames[0],
            measured[n / 2],
            measured[n * 95 / 100],
            measured[n * 99 / 100],
            measured[n - 1],
            measured.iter().sum::<f64>() / 6000.
        );
    }
    Ok(())
}

#[test]
fn staggered_starts_obey_work_limits_and_take_the_same_first_step_as_standalone_paths()
-> SceneResult<()> {
    for large in [false, true] {
        let (scene, ids) = spread(1024, large)?;
        let mut p = ScenePlayer::new(&scene, TickRate::HZ_120)?;
        let settings = *p.floor_navigation(ids[0]).unwrap();
        let area = p.floor_surface(settings).unwrap();
        let mut query = NavQuery::default();
        let mut waiting = ids;
        for tick in 1..=64 {
            let count = waiting.len();
            p.step(Input::default());
            let s = p.floor_path_stats();
            assert_eq!(s.blocked, 0);
            assert!(s.searches <= FloorPathStats::MAX_SEARCHES);
            assert!(s.queued < count as u32);
            assert!(
                count - s.queued as usize
                    <= FloorPathStats::MAX_REFINEMENTS + FloorPathStats::MAX_SEARCHES as usize
            );
            waiting.retain(|&id| {
                let control = p.patrol(id).unwrap();
                let start = scene.node(id).unwrap().local.translation;
                let now = p.local(id).unwrap().translation;
                if control.floor_state() == FloorPathState::Queued {
                    assert_eq!(now, start);
                    return true;
                }
                assert_eq!(control.floor_state(), FloorPathState::Following);
                let expected = area
                    .find(&mut query, start, control.intent().destination.unwrap())
                    .unwrap();
                let delta = expected.points[1] - start;
                let step = delta.normalize() * control.settings().speed / 120.;
                assert!(
                    now.abs_diff_eq(start + step, 0.00001),
                    "{tick}: {now} expected {step}"
                );
                false
            });
            assert_eq!(s.queued as usize, waiting.len());
            if waiting.is_empty() {
                break;
            }
        }
        assert!(waiting.is_empty());
    }
    Ok(())
}
