//! Guards on ramps, stairs, hills and several floors of a real scene.
#![cfg(feature = "physics3d")]
use rnkit_game::{
    bevy::math::{Quat, Vec3, vec2, vec3},
    navigation::NavQuery,
    prelude::*,
    scene::*,
};

fn block(e: &mut Edit, name: &str, at: Vec3, size: Vec3, turn: Quat) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let node = e.node(id)?;
    node.local = LocalTransform {
        rotation: turn,
        ..LocalTransform::at(at)
    };
    node.set(Body::KEY, Body::fixed(BodySpace::Spatial).with_box(size))?;
    Ok(id)
}
/// A ground floor, an upper floor at 3 m, and a way up along X at z = 6.
fn house(e: &mut Edit, stairs: bool) -> SceneResult<NodeId> {
    let flat = Quat::IDENTITY;
    let ground = block(e, "Ground", vec3(0., -0.5, 0.), vec3(30., 1., 20.), flat)?;
    block(e, "Upper", vec3(9., 2.9, 0.), vec3(12., 0.2, 20.), flat)?;
    if stairs {
        for i in 0..12 {
            let top = (i + 1) as f32 * 0.25;
            let at = vec3(-1.5 + i as f32 * 0.4 - 0.1, top * 0.5, 6.);
            block(e, "Step", at, vec3(0.4, top, 2.), flat)?;
        }
    } else {
        // 9 m long, 3 m high, its upper edge level with the floor above.
        let angle = (3_f32 / 9.).atan();
        let length = 9_f32.hypot(3.);
        let middle = vec3(-1.5, 1.5, 6.) - Quat::from_rotation_z(angle) * vec3(0., 0.1, 0.);
        let turn = Quat::from_rotation_z(angle);
        block(e, "Ramp", middle, vec3(length, 0.2, 2.), turn)?;
    }
    Ok(ground)
}
fn guard(
    e: &mut Edit,
    floor: NodeId,
    at: Vec3,
    stops: &[Vec3],
    drive: PatrolDrive,
) -> SceneResult<NodeId> {
    let route = e.insert("Route", None)?;
    for (i, stop) in stops.iter().enumerate() {
        let id = e.insert(format!("Stop {i}"), Some(route))?;
        e.node(id)?.local = LocalTransform::at(*stop);
        e.node(id)?.set(Waypoint::KEY, Waypoint::default())?;
    }
    let id = e.insert("Guard", None)?;
    let node = e.node(id)?;
    node.local = LocalTransform::at(at);
    node.set(
        Patrol::KEY,
        Patrol {
            speed: 4.,
            mode: TravelMode::Once,
            plane: TravelPlane::Xz,
            drive,
            ..Patrol::new(route)
        },
    )?;
    node.set(
        FloorNavigation::KEY,
        FloorNavigation {
            climb: true,
            ..FloorNavigation::new(floor)
        },
    )?;
    Ok(id)
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.node(id).unwrap().world.w_axis.truncate()
}

#[test]
fn a_guard_goes_up_to_the_floor_above_its_start_and_comes_down_again() {
    for stairs in [false, true] {
        for hz in [60, 120] {
            let mut doc = SceneDocument::new("House").unwrap();
            let id = doc
                .edit(|e| {
                    let ground = house(e, stairs)?;
                    // Right above the start, then back below it.
                    let stops = [vec3(9., 3.9, -5.), vec3(9., 0.9, -5.)];
                    guard(e, ground, vec3(9., 0.9, -5.), &stops, PatrolDrive::Direct)
                })
                .unwrap();
            let doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
            let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
            let mut arrivals = Vec::new();
            let mut before = at(&player, id);
            let mut queued = 0;
            for tick in 0..hz * 40 {
                player.step(Input::default());
                let now = at(&player, id);
                let control = player.patrol(id).unwrap();
                match control.floor_state() {
                    FloorPathState::Queued => queued += 1,
                    FloorPathState::Blocked(e) => panic!("{e} at {now}"),
                    _ => {}
                }
                // The feet stay on the ground: at most one step at a time.
                assert!(
                    (now.y - before.y).abs() < 0.33,
                    "tick {tick} {before} {now}"
                );
                if control.intent().arrived.is_some() {
                    arrivals.push((f64::from(tick) / f64::from(hz), now));
                }
                before = now;
            }
            println!("stairs={stairs} {hz} Hz: baked in {queued} ticks, {arrivals:?}");
            assert!(queued > 1, "a large area is spread over several ticks");
            assert_eq!(arrivals.len(), 2);
            assert!((arrivals[0].1 - vec3(9., 3.9, -5.)).length() < 0.05);
            assert!((arrivals[1].1 - vec3(9., 0.9, -5.)).length() < 0.05);
            // Down over the same way takes as long as up.
            let [up, down] = [arrivals[0].0, arrivals[1].0 - arrivals[0].0];
            assert!(up > 6. && (up - down).abs() < 1.5, "{up} {down}");
        }
    }
}

#[test]
fn a_character_follows_the_route_with_its_own_feet() {
    let mut doc = SceneDocument::new("House").unwrap();
    let (id, ground) = doc
        .edit(|e| {
            let ground = house(e, true)?;
            let goal = [vec3(9., 3.9, -5.)];
            let start = vec3(9., 0.9, -5.);
            let id = guard(e, ground, start, &goal, PatrolDrive::Intent)?;
            let walker = Character {
                follow: false,
                control: CharacterControl::Script,
                ..Character::walker()
            };
            walker.attach(e.node(id)?)?;
            Ok((id, ground))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut arrived = false;
    for _ in 0..60 * 20 {
        let way = player.patrol(id).unwrap().intent().offset;
        let direction = vec2(way.x, way.z).normalize_or_zero();
        let input = Input {
            direction,
            ..Input::default()
        };
        player.queue_character(id, input).unwrap();
        player.step(Input::default());
        let p = at(&player, id);
        arrived |= p.distance(vec3(9., 3.9, -5.)) < 0.4;
    }
    assert!(arrived, "ended at {}", at(&player, id));
    let settings = FloorNavigation {
        climb: true,
        ..FloorNavigation::new(ground)
    };
    let surface = player.floor_surface(settings).unwrap();
    assert!(surface.contains(vec3(9., 3.9, 0.)) && surface.contains(vec3(9., 0.9, 0.)));
    assert!(surface.triangle(0).is_none() && surface.face_count() > 1000);
}

#[test]
fn hills_and_tilted_floors_need_no_extra_setting() {
    let side = 40u32;
    let height = |x: f32, z: f32| 1.2 * (x * 0.4).sin() * (z * 0.3).cos();
    let points: Vec<_> = (0..=side)
        .flat_map(|z| (0..=side).map(move |x| (x as f32 * 0.5 - 10., z as f32 * 0.5 - 10.)))
        .map(|(x, z)| vec3(x, height(x, z), z))
        .collect();
    let triangles = (0..side)
        .flat_map(|z| (0..side).map(move |x| z * (side + 1) + x))
        .flat_map(|a| {
            [
                [a, a + side + 1, a + 1],
                [a + 1, a + side + 1, a + side + 2],
            ]
        })
        .collect();
    let hills = CollisionMesh::surface(points, triangles).unwrap();
    let mut doc = SceneDocument::new("Hills").unwrap();
    let (land, tilted) = doc
        .edit(|e| {
            let land = e.insert("Land", None)?;
            let node = e.node(land)?;
            let body = Body::fixed(BodySpace::Spatial);
            node.set(Body::KEY, body.with_points(BodyShape::Mesh, &hills))?;
            node.set(CollisionMesh::KEY, &hills)?;
            // A wall across, with one gap.
            for z in [-6.5, 4.5] {
                let size = vec3(0.5, 6., if z < 0. { 7. } else { 11. });
                block(e, "Wall", vec3(0., 0., z), size, Quat::IDENTITY)?;
            }
            let turn = Quat::from_rotation_x(0.3);
            let tilted = block(e, "Tilted", vec3(50., 0., 0.), vec3(8., 1., 8.), turn)?;
            Ok((land, tilted))
        })
        .unwrap();
    let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let surface = player.floor_surface(FloorNavigation::new(land)).unwrap();
    let mut query = NavQuery::default();
    let start = vec3(-7., height(-7., 6.) + 0.9, 6.);
    let goal = vec3(7., height(7., 6.) + 0.9, 6.);
    let path = surface.find(&mut query, start, goal).unwrap();
    // Through the gap between z = -3 and z = -1.
    let gap = path.points.windows(2).find_map(|w| {
        let t = -w[0].x / (w[1].x - w[0].x);
        (0. ..=1.).contains(&t).then(|| w[0].lerp(w[1], t).z)
    });
    assert!((-2.7..=-1.3).contains(&gap.unwrap()), "{gap:?}");
    for p in &path.points {
        assert!((p.y - height(p.x, p.z) - 0.9).abs() < 0.12, "{p}");
    }
    let slope = player.floor_surface(FloorNavigation::new(tilted)).unwrap();
    assert!(slope.contains(vec3(50., 1., 0.)));
}

/// `cargo test --profile play --test uneven_navigation -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn measure_baking_and_searching() {
    let mut doc = SceneDocument::new("House").unwrap();
    let ground = doc
        .edit(|e| {
            let ground = house(e, true)?;
            for i in 0..100 {
                let at = vec3((i * 7 % 28) as f32 - 14., 0.5, (i * 5 % 18) as f32 - 9.);
                block(e, "Crate", at, Vec3::splat(0.6), Quat::IDENTITY)?;
            }
            Ok(ground)
        })
        .unwrap();
    let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let settings = FloorNavigation {
        climb: true,
        ..FloorNavigation::new(ground)
    };
    let median = |mut f: Box<dyn FnMut()>| {
        let mut times: Vec<_> = (0..40)
            .map(|_| {
                let start = std::time::Instant::now();
                f();
                start.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        times[20]
    };
    let surface = player.floor_surface(settings).unwrap();
    let cells = surface.face_count();
    let bake = median(Box::new(|| drop(player.floor_surface(settings).unwrap())));
    let mut query = NavQuery::default();
    let find = median(Box::new(|| {
        let path = surface.find(&mut query, vec3(9., 0.9, -5.), vec3(9., 3.9, -5.));
        assert!(path.is_ok());
    }));
    println!("UNEVEN {cells} cells: whole bake {bake:.2} ms, long search {find:.3} ms");
}

/// The house without stairs, with a link from the ground to the upper floor.
fn linked(kind: LinkKind, start: Vec3, goal: Vec3) -> (SceneDocument, NodeId, NodeId) {
    let mut doc = SceneDocument::new("Ladder").unwrap();
    let (guard, link) = doc
        .edit(|e| {
            let turn = Quat::IDENTITY;
            let ground = block(e, "Ground", vec3(0., -0.5, 0.), vec3(30., 1., 20.), turn)?;
            block(e, "Upper", vec3(9., 2.9, 0.), vec3(12., 0.2, 20.), turn)?;
            let top = e.insert("Top", None)?;
            e.node(top)?.local = LocalTransform::at(vec3(4., 3., 2.));
            let foot = e.insert("Foot", None)?;
            let node = e.node(foot)?;
            node.local = LocalTransform::at(vec3(2., 0., 2.));
            node.set(NavigationLink::KEY, NavigationLink::new(kind, top))?;
            Ok((guard(e, ground, start, &[goal], PatrolDrive::Direct)?, foot))
        })
        .unwrap();
    let doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
    (doc, guard, link)
}

#[test]
fn guards_climb_and_jump_up_and_down_at_every_tick_rate() {
    let (low, high) = (vec3(-8., 0.9, -5.), vec3(9., 3.9, -5.));
    for kind in [LinkKind::Climb, LinkKind::Jump] {
        for (start, goal) in [(low, high), (high, low)] {
            let mut times = Vec::new();
            for hz in [30, 60, 120] {
                let (doc, id, link) = linked(kind, start, goal);
                let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
                let (mut before, mut top) = (at(&player, id), 0_f32);
                let (mut crossed, mut arrived) = (0, None);
                // Sampling the ground takes a number of ticks, not of seconds.
                let mut left = None;
                for tick in 0..hz * 20 {
                    player.step(Input::default());
                    let now = at(&player, id);
                    let control = player.patrol(id).unwrap();
                    if let FloorPathState::Blocked(e) = control.floor_state() {
                        panic!("{e} at {now}");
                    }
                    let intent = control.intent();
                    if now != start {
                        left.get_or_insert(tick);
                    }
                    if let Some(on) = intent.link {
                        assert_eq!(on, link);
                        crossed += 1;
                        top = top.max(now.y);
                    } else {
                        let floor = if now.x > 3. { 3.9 } else { 0.9 };
                        assert!((now.y - floor).abs() < 0.01, "{now}");
                    }
                    assert!(
                        before.distance(now) < 12. / hz as f32,
                        "no leap {before} {now}"
                    );
                    before = now;
                    if intent.arrived.is_some() {
                        arrived.get_or_insert(f64::from(tick - left.unwrap()) / f64::from(hz));
                    }
                }
                assert!(
                    before.distance(goal) < 0.05,
                    "{kind:?} {hz} Hz ended at {before}"
                );
                assert!(crossed > 0);
                // A jump rises half a meter above the upper floor.
                let peaks = match kind {
                    LinkKind::Jump => 4.34..4.401,
                    LinkKind::Climb => 3.7..3.901,
                };
                assert!(peaks.contains(&top), "{kind:?} {hz} Hz {top}");
                times.push(arrived.expect("arrived"));
            }
            assert!((times[0] - times[2]).abs() < 0.2, "{times:?}");
        }
    }
}

#[test]
fn closed_links_are_not_used_and_open_ones_are_finished() {
    let (low, high) = (vec3(-3., 0.9, 2.), vec3(9., 3.9, 2.));
    let (doc, id, link) = linked(LinkKind::Climb, low, high);
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    player.open_link(link, false).unwrap();
    assert!(player.open_link(id, false).is_err());
    let run = |player: &mut ScenePlayer, ticks: u32| {
        for _ in 0..ticks {
            player.step(Input::default());
        }
    };
    run(&mut player, 180);
    let state = player.patrol(id).unwrap().floor_state();
    assert!(matches!(state, FloorPathState::Blocked(_)), "{state:?}");
    assert!((at(&player, id) - low).length() < 1e-4);

    player.open_link(link, true).unwrap();
    let mut ticks = 0;
    while player.patrol(id).unwrap().intent().link.is_none() {
        run(&mut player, 1);
        ticks += 1;
        assert!(ticks < 300, "starts by itself");
    }
    run(&mut player, 10);
    let middle = at(&player, id);
    assert!(middle.y > 1.2 && middle.y < 3.5, "{middle}");
    // The guard does not turn around or fall.
    player.open_link(link, false).unwrap();
    run(&mut player, 240);
    assert!(at(&player, id).distance(high) < 0.05, "{}", at(&player, id));
}

#[test]
fn a_guard_chases_over_the_ladder_and_goes_home_to_its_own_floor() {
    let home = vec3(9., 3.9, 2.);
    let mut doc = SceneDocument::new("Chase").unwrap();
    let (id, prey) = doc
        .edit(|e| {
            let turn = Quat::IDENTITY;
            let ground = block(e, "Ground", vec3(0., -0.5, 0.), vec3(30., 1., 20.), turn)?;
            block(e, "Upper", vec3(9., 2.9, 0.), vec3(12., 0.2, 20.), turn)?;
            let foot = e.insert("Foot", None)?;
            e.node(foot)?.local = LocalTransform::at(vec3(2., 0., 2.));
            let top = e.insert("Top", None)?;
            let node = e.node(top)?;
            node.local = LocalTransform::at(vec3(4., 3., 2.));
            node.set(
                NavigationLink::KEY,
                NavigationLink::new(LinkKind::Climb, foot),
            )?;
            let prey = e.insert("Prey", None)?;
            // Right below the guard.
            e.node(prey)?.local = LocalTransform::at(vec3(9., 0.5, 2.));
            let id = e.insert("Guard", None)?;
            let node = e.node(id)?;
            node.local = LocalTransform::at(home);
            node.set(
                Patrol::KEY,
                Patrol {
                    route: None,
                    target: Some(prey),
                    speed: 4.,
                    plane: TravelPlane::Xz,
                    drive: PatrolDrive::Direct,
                    notice: 6.,
                    reach: 1.,
                    leash: 20.,
                    memory_seconds: 8.,
                    ..Patrol::default()
                },
            )?;
            let floor = FloorNavigation {
                climb: true,
                ..FloorNavigation::new(ground)
            };
            node.set(FloorNavigation::KEY, floor)?;
            Ok((id, prey))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut struck = None;
    for tick in 0..60 * 12 {
        player.step(Input::default());
        let intent = player.patrol(id).unwrap().intent();
        if intent.attack && struck.is_none() {
            struck = Some(tick);
            let now = at(&player, id);
            assert!(now.y < 1. && now.distance(at(&player, prey)) < 1.1, "{now}");
        }
    }
    // Not through the floor at once, but after the way over the ladder.
    assert!(struck.is_some_and(|t| t > 180), "{struck:?}");
    player.patrol_mut(id).unwrap().sight = false;
    for _ in 0..60 * 20 {
        player.step(Input::default());
    }
    let end = at(&player, id);
    assert!(end.distance(home) < 0.05, "home is upstairs, not {end}");
}
