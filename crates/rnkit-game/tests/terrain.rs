//! Collisions, characters, queries and paths on one terrain.
#![cfg(feature = "physics3d")]
use rnkit_game::{
    Input, TickRate,
    bevy::math::{Quat, Vec2, Vec3},
    navigation::TravelMode,
    prelude::*,
    scene::*,
};

fn hills() -> Terrain {
    let mut t = Terrain::new(80., 12., 64).unwrap();
    t.hills(3, 30., 6.);
    t
}
fn ground(e: &mut Edit, terrain: &Terrain) -> SceneResult<NodeId> {
    let id = e.insert("Ground", None)?;
    let node = e.node(id)?;
    node.set(Terrain::KEY, terrain)?;
    node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
    Ok(id)
}
fn balls(doc: &mut SceneDocument, places: &[Vec2], high: f32) -> Vec<NodeId> {
    doc.edit(|e| {
        places
            .iter()
            .map(|at| {
                let id = e.insert("Ball", None)?;
                let node = e.node(id)?;
                node.local.translation = Vec3::new(at.x, high, at.y);
                node.local.scale = Vec3::splat(0.6);
                node.set(Primitive::KEY, Primitive::new(Shape::Sphere, [255; 3]))?;
                node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
                Ok(id)
            })
            .collect()
    })
    .unwrap()
}

#[test]
fn falling_balls_land_on_the_visible_ground() {
    let terrain = hills();
    let mut doc = SceneDocument::new("Hills").unwrap();
    doc.edit(|e| ground(e, &terrain)).unwrap();
    let places: Vec<_> = (0..40)
        .map(|i| Vec2::new((i % 8) as f32 * 9. - 31., (i / 8) as f32 * 14. - 27.))
        .collect();
    let ids = balls(&mut doc, &places, 14.);
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..600 {
        player.step(Input::default());
        for id in &ids {
            let p = player.local(*id).unwrap().translation;
            // Some roll over the edge of the world.
            let Some(y) = player.terrain_height(p.x, p.z) else {
                continue;
            };
            // Never below, and on a slope the ball touches beside its middle.
            assert!(p.y > y + 0.25, "ball at {p} fell into {y}");
        }
    }
    let above: Vec<_> = ids
        .iter()
        .filter_map(|id| {
            let p = player.local(*id).unwrap().translation;
            Some(p.y - player.terrain_height(p.x, p.z)?)
        })
        .collect();
    assert!(above.len() >= 25, "{} stay on the hills", above.len());
    assert!(above.iter().all(|y| *y < 0.45), "{above:?}");
}

#[test]
fn a_crater_lets_things_fall_and_a_hill_lifts_queries() {
    let mut doc = SceneDocument::new("Plain").unwrap();
    let flat = Terrain::new(40., 10., 64).unwrap();
    let id = doc.edit(|e| ground(e, &flat)).unwrap();
    let ball = balls(&mut doc, &[Vec2::ZERO], 0.5)[0];
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..180 {
        player.step(Input::default());
    }
    let y = player.local(ball).unwrap().translation.y;
    assert!((y - 0.3).abs() < 0.02, "rests at {y}");
    let patch = player
        .sculpt_terrain(id, Vec3::ZERO, 4., Sculpt::Raise(-3.))
        .unwrap();
    assert!(patch.is_some());
    for _ in 0..240 {
        player.step(Input::default());
    }
    let y = player.local(ball).unwrap().translation.y;
    assert!(y < -2., "a sleeping ball must notice the crater, {y}");
    assert!((player.terrain_height(0., 0.).unwrap() + 3.).abs() < 0.01);
    let below = player.surface_below(Vec3::new(0.7, 5., 0.4), 20., None);
    let hit = below.expect("ground").point;
    let expected = player.terrain_height(0.7, 0.4).unwrap();
    assert!((hit.y - expected).abs() < 0.01, "{hit} {expected}");
    // Replaying the scene starts with the saved ground.
    let again = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert_eq!(again.terrain_height(0., 0.), Some(0.));
}

#[test]
fn scaled_turned_and_mirrored_terrain_collides_where_it_is_seen() {
    for scale in [
        Vec3::new(1.5, 0.5, 1.),
        Vec3::new(-1., 1., 1.),
        Vec3::new(1., 1., -2.),
    ] {
        let mut doc = SceneDocument::new("Turned").unwrap();
        let terrain = hills();
        doc.edit(|e| {
            let id = ground(e, &terrain)?;
            let local = &mut e.node(id)?.local;
            local.scale = scale;
            local.rotation = Quat::from_rotation_y(0.7);
            local.translation = Vec3::new(3., 2., -1.);
            Ok(())
        })
        .unwrap();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        player.step(Input::default());
        for i in 0..60 {
            let (x, z) = ((i % 10) as f32 * 4. - 18., (i / 10) as f32 * 6. - 15.);
            let y = player.terrain_height(x, z).unwrap();
            let hit = player
                .surface_below(Vec3::new(x, 30., z), 60., None)
                .unwrap();
            assert!(
                (hit.point.y - y).abs() < 0.02,
                "{scale} {x} {z} {y} {}",
                hit.point
            );
        }
    }
}

#[test]
fn enemies_walk_over_hills_and_around_a_steep_rock() {
    let mut terrain = Terrain::new(40., 10., 64).unwrap();
    terrain.hills(5, 24., 1.6);
    // A pillar with steep sides in the straight way.
    terrain.sculpt(Vec2::ZERO, 4., Sculpt::Raise(8.));
    let mut doc = SceneDocument::new("Walk").unwrap();
    let floor = doc.edit(|e| ground(e, &terrain)).unwrap();
    let walker = doc
        .edit(|e| {
            let route = e.insert("Route", None)?;
            for (name, x) in [("A", -12.), ("B", 12.)] {
                let id = e.insert(name, Some(route))?;
                e.node(id)?.local.translation = Vec3::new(x, 0.9, 0.);
                e.node(id)?.set(Waypoint::KEY, Waypoint::default())?;
            }
            let id = e.insert("Walker", None)?;
            let node = e.node(id)?;
            node.local.translation = Vec3::new(-12., 0.9, 0.);
            let patrol = Patrol {
                speed: 4.,
                mode: TravelMode::Once,
                plane: TravelPlane::Xz,
                ..Patrol::new(route)
            };
            node.set(Patrol::KEY, patrol)?;
            let floor = FloorNavigation {
                climb: true,
                ..FloorNavigation::new(floor)
            };
            node.set(FloorNavigation::KEY, floor)?;
            Ok(id)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let (mut widest, mut nearest) = (0f32, f32::MAX);
    for _ in 0..60 * 20 {
        player.step(Input::default());
        if let FloorPathState::Blocked(e) = player.patrol(walker).unwrap().floor_state() {
            panic!("{e}");
        }
        let p = player.node(walker).unwrap().world.w_axis.truncate();
        if p.x.abs() < 2. {
            widest = widest.max(p.z.abs());
        }
        nearest = nearest.min(Vec2::new(p.x - 12., p.z).length());
        // The feet follow the hills.
        let y = player.terrain_height(p.x, p.z).unwrap();
        assert!((p.y - 0.9 - y).abs() < 0.45, "{p} above {y}");
    }
    assert!(nearest < 0.5, "it stopped {nearest} m away");
    assert!(widest > 1.5, "it went over the rock, {widest}");
}

#[test]
fn wrong_bodies_on_a_terrain_are_explained() {
    for body in [
        Body::dynamic(BodySpace::Spatial),
        Body::fixed(BodySpace::Planar),
        Body {
            shape: BodyShape::Ball,
            ..Body::fixed(BodySpace::Spatial)
        },
    ] {
        let mut doc = SceneDocument::new("Wrong").unwrap();
        let error = doc
            .edit(|e| {
                let id = ground(e, &Terrain::default())?;
                e.node(id)?.set(Body::KEY, body)
            })
            .unwrap_err();
        assert!(error.to_string().contains("terrain"), "{error}");
    }
}

fn lake(water: Water3D) -> SceneDocument {
    let mut doc = SceneDocument::new("Lake").unwrap();
    doc.edit(|e| {
        let id = e.insert("Water", None)?;
        let node = e.node(id)?;
        node.local.translation.y = 2.;
        node.local.scale = Vec3::new(20., 1., 20.);
        node.set(Water3D::KEY, water)
    })
    .unwrap();
    doc
}
fn crate_at(doc: &mut SceneDocument, at: Vec3, turn: Quat) -> NodeId {
    doc.edit(|e| {
        let id = e.insert("Crate", None)?;
        let node = e.node(id)?;
        node.local.translation = at;
        node.local.rotation = turn;
        node.local.scale = Vec3::new(1.6, 0.5, 1.);
        node.set(Primitive::KEY, Primitive::default())?;
        node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
        Ok(id)
    })
    .unwrap()
}
#[test]
fn crates_float_level_sink_without_lift_and_follow_the_current() {
    for hz in [60, 120] {
        let mut doc = lake(Water3D::default());
        let tilted = Quat::from_rotation_z(0.7) * Quat::from_rotation_x(0.3);
        let raft = crate_at(&mut doc, Vec3::new(0., 6., 0.), tilted);
        let beside = crate_at(&mut doc, Vec3::new(30., 6., 0.), Quat::IDENTITY);
        let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
        for _ in 0..hz * 12 {
            player.step(Input::default());
        }
        let world = player.node(raft).unwrap().world;
        let y = world.w_axis.y;
        // Lift 1.6 carries it with five eighths of its height below.
        let expected = 2. + 0.25 - 0.5 / 1.6;
        assert!(
            (y - expected).abs() < 0.04,
            "{hz} Hz floats at {y}, not {expected}"
        );
        let up = world.y_axis.truncate().normalize().y.abs();
        assert!(up > 0.995, "it lies level {up}");
        let gone = player.node(beside).unwrap().world.w_axis.y;
        assert!(gone < -50., "no water there {gone}");
    }
    let mut doc = lake(Water3D {
        lift: 0.,
        ..Water3D::default()
    });
    let stone = crate_at(&mut doc, Vec3::new(0., 3., 0.), Quat::IDENTITY);
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..240 {
        player.step(Input::default());
    }
    assert!(player.node(stone).unwrap().world.w_axis.y < -10.);

    let mut doc = lake(Water3D {
        current: 1.5,
        flow: 90.,
        ..Water3D::default()
    });
    let raft = crate_at(&mut doc, Vec3::new(0., 2., -6.), Quat::IDENTITY);
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..60 * 6 {
        player.step(Input::default());
    }
    let at = player.node(raft).unwrap().world.w_axis;
    assert!((0.5..4.).contains(&at.z) && at.x.abs() < 0.2, "{at}");
}

#[test]
fn a_walker_wades_swims_and_climbs_out_again() {
    for hz in [60, 120] {
        let mut doc = lake(Water3D::default());
        let hero = doc
            .edit(|e| {
                // A shore that sinks from 2.6 m above the ground to below it.
                let mut beach = Terrain::new(40., 10., 64).unwrap();
                beach.shape(|at| (2.6 - (at.x + 12.) * 0.3).clamp(-2.5, 2.6));
                ground(e, &beach)?;
                let id = e.insert("Hero", None)?;
                let node = e.node(id)?;
                node.local.translation = Vec3::new(-14., 3.8, 0.);
                let body = Body {
                    kind: BodyKind::Kinematic,
                    ..Body::dynamic(BodySpace::Spatial).with_capsule(0.3, 1.8)
                };
                node.set(Body::KEY, body)?;
                node.set(
                    Character::KEY,
                    Character {
                        follow: false,
                        ..Character::walker()
                    },
                )?;
                Ok(id)
            })
            .unwrap();
        let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
        let go = |x: f32, action: bool| Input {
            direction: Vec2::new(x, 0.),
            action,
            ..Input::default()
        };
        let feet = |p: &ScenePlayer| p.node(hero).unwrap().world.w_axis.y - 0.9;
        let state = |p: &ScenePlayer| p.character(hero).unwrap().state();
        // The lake of 20 m starts at x = -10.
        let mut swam = 0;
        for _ in 0..hz * 5 {
            player.step(go(1., false));
            swam += u32::from(state(&player).swimming);
        }
        assert!(swam > hz, "{hz} Hz swam {swam} ticks");
        for _ in 0..hz * 2 {
            player.step(go(0., false));
        }
        assert!(state(&player).swimming && !state(&player).grounded);
        let y = feet(&player);
        // The head stays above the surface at 2 m.
        assert!(
            (y - (2. - 1.8 * 0.72)).abs() < 0.05,
            "{hz} Hz floats at {y}"
        );
        // It does not bob.
        let mut range = (f32::MAX, f32::MIN);
        for _ in 0..hz {
            player.step(go(0., false));
            range = (range.0.min(feet(&player)), range.1.max(feet(&player)));
        }
        assert!(range.1 - range.0 < 0.005, "{range:?}");
        player.step(go(0., true));
        let mut top = f32::MIN;
        for _ in 0..hz {
            player.step(go(0., false));
            top = top.max(feet(&player));
        }
        assert!(top > y + 0.6, "a leap out of the water {top}");
        let ashore = (0..hz * 14).any(|_| {
            player.step(go(-1., false));
            let now = state(&player);
            now.grounded && !now.swimming && feet(&player) > 2.2
        });
        assert!(ashore, "it walks out of the water again");
    }
}

/// Prints what a tick costs. Run it optimized, with --ignored --nocapture.
#[test]
#[ignore = "a measurement"]
fn what_a_tick_costs_on_terrain_and_water() {
    let mut ground_shape = Terrain::new(200., 20., 256).unwrap();
    ground_shape.hills(3, 50., 8.);
    for (name, wet, count) in [
        ("200 on hills", false, 200),
        ("1000 on hills", false, 1000),
        ("200 in water", true, 200),
        ("1000 in water", true, 1000),
    ] {
        let mut doc = SceneDocument::new("Cost").unwrap();
        doc.edit(|e| {
            ground(e, &ground_shape)?;
            if wet {
                let id = e.insert("Lake", None)?;
                let node = e.node(id)?;
                node.local.translation.y = 12.;
                node.local.scale = Vec3::new(200., 1., 200.);
                node.set(Water3D::KEY, Water3D::default())?;
            }
            Ok(())
        })
        .unwrap();
        let side = (count as f32).sqrt().ceil() as i32;
        let places: Vec<_> = (0..count)
            .map(|i| Vec2::new((i % side) as f32, (i / side) as f32) * 4. - side as f32 * 2.)
            .collect();
        balls(&mut doc, &places, 14.);
        let start = std::time::Instant::now();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let load = start.elapsed();
        let mut times = Vec::new();
        for _ in 0..600 {
            let start = std::time::Instant::now();
            player.step(Input::default());
            times.push(start.elapsed().as_secs_f64() * 1000.);
        }
        let middle = |range: std::ops::Range<usize>| {
            let mut part = times[range].to_vec();
            part.sort_by(f64::total_cmp);
            part[part.len() / 2]
        };
        eprintln!(
            "TICK {name}: load {load:.1?}, falling {:.3} ms, later {:.3} ms",
            middle(20..120),
            middle(480..600)
        );
    }
}
