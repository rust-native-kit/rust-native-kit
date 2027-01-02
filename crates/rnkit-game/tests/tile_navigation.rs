//! Exercise the SDK as a project with no extra pathfinding dependencies.
use rnkit_game::{
    bevy::math::{Quat, vec2, vec3},
    prelude::*,
    scene::*,
};

#[test]
fn transformed_wall_path_and_point_queries_use_the_fixed_layer() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Courtyard")?;
    let layer = doc.edit(|e| {
        let parent = e.insert("Town", None)?;
        e.node(parent)?.local = LocalTransform {
            translation: vec3(17., 2., 0.),
            rotation: Quat::from_rotation_z(0.45),
            scale: vec3(2., 0.7, 1.),
        };
        let layer = e.insert("Walls", Some(parent))?;
        e.node(layer)?.local.rotation = Quat::from_rotation_z(-0.58);
        let mut tiles = TileMap2D::new(0.5).unwrap();
        tiles.line([0, -2], [0, 2], 1).unwrap();
        e.node(layer)?.set(TileMap2D::KEY, tiles)?;
        Ok(layer)
    })?;
    let player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    let world = player.node(layer).unwrap().world;
    let point = |x, y| world.transform_point3(vec3(x, y, 0.) * 0.5).truncate();
    let mut finder = Pathfinder::default();
    let mut settings = TileNavigation::new(layer);
    let start = point(-2.5, 0.5);
    let end = point(3.5, 0.5);
    let path = player.tile_path(&mut finder, settings, start, end).unwrap();
    assert_eq!(path.points.first(), Some(&start));
    assert_eq!(path.points.last(), Some(&end));
    assert!(path.points.len() >= 4);
    for segment in path.points.windows(2) {
        for i in 0..=64 {
            let p = segment[0].lerp(segment[1], i as f32 / 64.);
            let local = world.inverse().transform_point3(p.extend(0.)).truncate();
            let map = player.tilemap(layer).unwrap();
            let cell = map.cell(local.to_array()).unwrap();
            assert_eq!(map.at(cell), 0, "{p:?} in {path:?}");
        }
    }
    for (a, b, reason) in [
        (point(0.5, 0.5), end, GridError::StartBlocked),
        (start, point(0.5, -0.5), GridError::GoalBlocked),
        (Vec2::NAN, end, GridError::StartOutside),
        (start, Vec2::INFINITY, GridError::GoalOutside),
    ] {
        assert_eq!(
            player.tile_path(&mut finder, settings, a, b).unwrap_err(),
            TilePathError::Grid(reason)
        );
    }
    settings.margin = 0;
    assert_eq!(
        player
            .tile_path(&mut finder, settings, start, end)
            .unwrap_err(),
        TilePathError::Grid(GridError::Unreachable)
    );
    assert_eq!(
        player
            .tile_path(&mut finder, settings, start, point(400., 400.))
            .unwrap_err(),
        TilePathError::AreaLimit
    );
    settings.clearance = 9;
    assert_eq!(
        player
            .tile_path(&mut finder, settings, start, end)
            .unwrap_err(),
        TilePathError::InvalidSettings
    );
    Ok(())
}

fn courtyard(
    count: usize,
    separate: bool,
    drive: PatrolDrive,
    rate: TickRate,
) -> SceneResult<(ScenePlayer, Vec<NodeId>, NodeId, NodeId)> {
    let mut doc = SceneDocument::new("Hall")?;
    let (actors, wall, stop) = doc.edit(|e| {
        let wall = e.insert("Obstacle map", None)?;
        let mut tiles = TileMap2D::default();
        tiles.line([0, -2], [0, 2], 1).unwrap();
        e.node(wall)?.set(TileMap2D::KEY, tiles)?;
        let group = e.insert("Route", None)?;
        let stop = e.insert("Goal", Some(group))?;
        e.node(stop)?.local = LocalTransform::at(vec3(3.5, 0.5, -1.));
        e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
        let mut actors = Vec::new();
        for i in 0..count {
            let actor = e.insert(format!("Scout {i}"), None)?;
            let x = if separate { -2.5 - i as f32 } else { -2.5 };
            e.node(actor)?.local = LocalTransform::at(vec3(x, 0.5, 4.));
            e.node(actor)?.set(
                Patrol::KEY,
                Patrol {
                    speed: 4.,
                    plane: TravelPlane::Xy,
                    mode: TravelMode::Once,
                    drive,
                    ..Patrol::new(group)
                },
            )?;
            e.set_patrol_walls(actor, Some(wall))?;
            actors.push(actor);
        }
        Ok((actors, wall, stop))
    })?;
    Ok((ScenePlayer::new(&doc, rate)?, actors, wall, stop))
}

#[test]
fn detours_do_not_report_authored_arrivals_until_the_actual_destination() -> SceneResult<()> {
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        let (mut player, actors, wall, stop) = courtyard(3, false, PatrolDrive::Direct, rate)?;
        assert!(player.omitted_components().is_empty());
        assert_eq!(
            player.tile_navigation(actors[0]),
            Some(&TileNavigation::new(wall))
        );
        let mut searches = 0;
        let mut arrivals = 0;
        let mut high = 0.0f32;
        for _ in 0..4 * rate.hz() {
            player.step(Input::default());
            let stats = player.tile_path_stats();
            searches += stats.searches;
            assert_eq!(stats.blocked + stats.queued, 0);
            for &actor in &actors {
                let at = player.local(actor)?.translation;
                assert_eq!(at.z, 4.);
                high = high.max((at.y - 0.5).abs());
                let map = player.tilemap(wall).unwrap();
                let cell = map.cell(at.truncate().to_array()).unwrap();
                assert_eq!(map.at(cell), 0, "{at:?}");
                let intent = player.patrol(actor).unwrap().intent();
                if let Some(id) = intent.arrived {
                    assert_eq!(id, stop);
                    assert!(at.truncate().distance(vec2(3.5, 0.5)) < 0.0001);
                    arrivals += 1;
                }
            }
        }
        assert!(high > 2.9);
        assert_eq!(arrivals, 3);
        assert_eq!(searches, 1);
    }
    Ok(())
}

#[test]
fn opening_a_gap_invalidates_a_negative_answer_but_a_failed_edit_does_not() -> SceneResult<()> {
    let (mut player, actors, wall, _) = courtyard(1, false, PatrolDrive::Direct, TickRate::HZ_60)?;
    let actor = actors[0];
    player.edit_tiles(wall, |t| t.line([0, -20], [0, 20], 1))?;
    let origin = player.local(actor)?;
    for i in 0..100 {
        player.step(Input::default());
        let stats = player.tile_path_stats();
        assert_eq!(stats.searches, u32::from(i == 0));
        assert_eq!(stats.blocked, 1);
        assert_eq!(player.local(actor)?, origin);
        assert_eq!(
            player.patrol(actor).unwrap().path_state(),
            TilePathState::Blocked(TilePathError::Grid(GridError::Unreachable))
        );
    }
    let rollback: SceneResult<()> = player.edit_tiles(wall, |t| {
        t.erase([0, 0])?;
        Err("cancel".into())
    });
    assert!(rollback.is_err());
    player.step(Input::default());
    assert_eq!(player.tile_path_stats().searches, 0);
    assert_eq!(player.tile_path_stats().blocked, 1);
    player.edit_tiles(wall, |t| t.erase([0, 0]))?;
    player.step(Input::default());
    assert_eq!(player.tile_path_stats().searches, 1);
    assert_eq!(
        player.patrol(actor).unwrap().path_state(),
        TilePathState::Following
    );
    let pos = player.local(actor)?.translation;
    assert!(pos.x > origin.translation.x);
    assert_eq!(pos.y, origin.translation.y);
    player.edit_tiles(wall, |t| t.paint([0, 0], 1))?;
    player.step(Input::default());
    assert_eq!(player.tile_path_stats().blocked, 1);
    assert_eq!(player.local(actor)?.translation, pos);
    Ok(())
}

#[test]
fn budget_is_fair_and_a_disabled_actor_waits_without_consuming_a_visit() -> SceneResult<()> {
    let (mut p, actors, _, _) = courtyard(15, true, PatrolDrive::Direct, TickRate::HZ_120)?;
    let mut served = std::collections::BTreeSet::new();
    p.patrol_mut(actors[0]).unwrap().enabled = false;
    for (step, pending) in [10, 6, 2, 0].into_iter().enumerate() {
        p.step(Input::default());
        let stats = p.tile_path_stats();
        assert!(stats.searches <= TilePathStats::MAX_SEARCHES);
        assert!(stats.visited <= stats.searches * TilePath::MAX_VISITS as u32);
        assert_eq!(stats.queued, pending, "{step}");
        assert_eq!(stats.blocked, 0);
        assert_eq!(
            p.patrol(actors[0]).unwrap().path_state(),
            TilePathState::Idle
        );
        for (n, &actor) in actors.iter().enumerate().skip(1) {
            let patrol = p.patrol(actor).unwrap();
            match patrol.path_state() {
                TilePathState::Following => {
                    served.insert(actor);
                }
                TilePathState::Queued => {
                    assert_eq!(patrol.intent().offset, Vec3::ZERO);
                    assert_eq!(p.local(actor)?.translation.x, -2.5 - n as f32);
                }
                other => panic!("{other:?}"),
            }
        }
    }
    assert_eq!(served.len(), 14);
    p.patrol_mut(actors[0]).unwrap().enabled = true;
    p.step(Input::default());
    let stats = p.tile_path_stats();
    assert_eq!((stats.searches, stats.reused), (1, 14));
    Ok(())
}

#[test]
fn steering_respects_blocked_controllers_teleports_and_transformed_walls() -> SceneResult<()> {
    let (mut p, actors, layer, goal) = courtyard(1, false, PatrolDrive::Intent, TickRate::HZ_60)?;
    let actor = actors[0];
    let origin = p.local(actor)?;
    for _ in 0..80 {
        p.step(Input::default());
        let patrol = p.patrol(actor).unwrap();
        assert_eq!(patrol.path_state(), TilePathState::Following);
        assert_eq!(patrol.intent().waypoint, Some(goal));
        assert!(patrol.intent().offset.y.abs() > 0.);
        assert!(patrol.intent().arrived.is_none());
        assert_eq!(p.local(actor)?, origin);
    }
    p.set_local(actor, LocalTransform::at(vec3(0.5, 0.5, 4.)))?;
    p.step(Input::default());
    assert_eq!(
        p.patrol(actor).unwrap().path_state(),
        TilePathState::Blocked(TilePathError::Grid(GridError::StartBlocked))
    );
    p.set_local(layer, LocalTransform::at(vec3(0., 6., 0.)))?;
    p.step(Input::default());
    let intent = p.patrol(actor).unwrap().intent();
    assert_eq!(
        p.patrol(actor).unwrap().path_state(),
        TilePathState::Following
    );
    assert!(intent.offset.x > 0. && intent.offset.y == 0. && intent.offset.z == 0.);
    p.set_local(actor, LocalTransform::at(vec3(3.5, 0.5, 4.)))?;
    p.step(Input::default());
    assert_eq!(p.patrol(actor).unwrap().intent().arrived, Some(goal));
    assert_eq!(p.patrol(actor).unwrap().path_state(), TilePathState::Idle);
    Ok(())
}

#[test]
fn scene_counters_report_the_current_tick_without_repeating_a_search() -> SceneResult<()> {
    use rnkit_game::inspect::Counters;
    let (mut player, _, wall, _) = courtyard(3, false, PatrolDrive::Direct, TickRate::HZ_120)?;
    let snapshot = |player: &ScenePlayer| {
        let mut values = Counters::default();
        values.set("Score", 42);
        player.write_counters(
            SceneCamera::Planar {
                center: Vec2::ZERO,
                points_per_unit: 48.,
            },
            &mut values,
        );
        assert_eq!(values.get("Score"), Some(42));
        values
    };
    let empty = ScenePlayer::new(&SceneDocument::new("Empty")?, TickRate::HZ_60)?;
    assert_eq!(snapshot(&empty).get("Path searches"), None);
    assert_eq!(snapshot(&empty).get("Painted tiles"), None);
    assert_eq!(snapshot(&player).get("Path searches"), Some(0));
    player.step(Input::default());
    let stats = player.tile_path_stats();
    let values = snapshot(&player);
    assert_eq!(values.get("Path searches"), Some(1));
    assert_eq!(values.get("Path visits"), Some(stats.visited.into()));
    assert!(stats.visited > 0);
    assert_eq!(values.get("Path reuse"), Some(2));
    assert_eq!(values.get("Paths blocked"), Some(0));
    assert_eq!(values.get("Paths queued"), Some(0));
    assert_eq!(values.get("Painted tiles"), Some(5));
    assert_eq!(player.tile_path_stats(), stats);
    player.edit_tiles(wall, |map| map.paint([3, 0], 1))?;
    player.step(Input::default());
    assert_eq!(snapshot(&player).get("Paths blocked"), Some(3));
    player.step(Input::default());
    let values = snapshot(&player);
    assert_eq!(values.get("Path searches"), Some(0));
    assert_eq!(values.get("Path reuse"), Some(3));
    assert_eq!(values.get("Path visits"), Some(0));
    Ok(())
}

#[test]
fn reaching_distance_alone_cannot_confirm_a_stop_behind_a_wall() -> SceneResult<()> {
    // Simulate a door that closes just before a stop is observed.
    for (from, to, expected) in [
        (-0.00003, 0.00003, GridError::GoalBlocked),
        (0.5, 0.5, GridError::StartBlocked),
    ] {
        let mut doc = SceneDocument::new("Threshold")?;
        let (id, layer, goal) = doc.edit(|e| {
            let layer = e.insert("Door", None)?;
            e.node(layer)?.set(TileMap2D::KEY, TileMap2D::default())?;
            let route = e.insert("Stops", None)?;
            let goal = e.insert("Beyond threshold", Some(route))?;
            e.node(goal)?.local = LocalTransform::at(vec3(to, 0.5, 0.));
            e.node(goal)?.set(
                Waypoint::KEY,
                Waypoint {
                    wait_seconds: 1.,
                    ..Default::default()
                },
            )?;
            let id = e.insert("Walker", None)?;
            e.node(id)?.local = LocalTransform::at(vec3(from, 0.5, 0.));
            e.node(id)?.set(
                Patrol::KEY,
                Patrol {
                    plane: TravelPlane::Xy,
                    mode: TravelMode::Once,
                    ..Patrol::new(route)
                },
            )?;
            e.set_patrol_walls(id, Some(layer))?;
            Ok((id, layer, goal))
        })?;
        let mut game = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        game.edit_tiles(layer, |map| map.paint([0, 0], 1))?;
        for _ in 0..3 {
            game.step(Input::default());
            let actor = game.patrol(id).unwrap();
            assert_eq!(actor.intent().arrived, None);
            assert_eq!(actor.intent().waiting_seconds, 0.);
            assert_eq!(
                actor.path_state(),
                TilePathState::Blocked(TilePathError::Grid(expected))
            );
            assert_eq!(game.local(id)?.translation.x, from);
        }
        game.edit_tiles(layer, |map| map.erase([0, 0]))?;
        game.step(Input::default());
        if from != to {
            assert_eq!(game.patrol(id).unwrap().intent().arrived, None);
            game.step(Input::default());
        }
        assert_eq!(game.patrol(id).unwrap().intent().arrived, Some(goal));
        assert_eq!(game.local(id)?.translation.x, to);
        assert!(game.patrol(id).unwrap().intent().waiting_seconds > 0.9);
    }
    Ok(())
}
