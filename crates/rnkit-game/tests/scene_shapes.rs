//! Hulls, meshes and cylinders as they behave, not as they are stored.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{bevy::math::Quat, prelude::*, scene::*};

fn shaped(
    e: &mut Edit,
    name: &str,
    local: LocalTransform,
    body: Body,
    shape: BodyShape,
    mesh: &CollisionMesh,
) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let node = e.node(id)?;
    node.local = local;
    node.set(Body::KEY, body.with_points(shape, mesh))?;
    node.set(CollisionMesh::KEY, mesh)?;
    Ok(id)
}
fn ball(e: &mut Edit, space: BodySpace, at: Vec3, radius: f32) -> SceneResult<NodeId> {
    let id = e.insert("Ball", None)?;
    let node = e.node(id)?;
    node.local = LocalTransform::at(at);
    node.set(Body::KEY, Body::dynamic(space).with_ball(radius))?;
    Ok(id)
}
fn run(doc: &SceneDocument, seconds: u32) -> ScenePlayer {
    // Saved and loaded, as in a real project.
    let doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    for _ in 0..120 * seconds {
        player.step(Input::default());
    }
    player
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.node(id).unwrap().world.w_axis.truncate()
}
/// A square of `n` × `n` cells with heights, as one triangle mesh facing up.
fn ground(n: u32, size: f32, height: impl Fn(f32, f32) -> f32) -> CollisionMesh {
    let point = |i: u32| (i as f32 / n as f32 - 0.5) * size;
    let points = (0..=n)
        .flat_map(|z| (0..=n).map(move |x| (point(x), point(z))))
        .map(|(x, z)| vec3(x, height(x, z), z))
        .collect();
    let triangles = (0..n)
        .flat_map(|z| (0..n).map(move |x| z * (n + 1) + x))
        .flat_map(|a| {
            let (b, c, d) = (a + 1, a + n + 1, a + n + 2);
            [[a, c, b], [b, c, d]]
        })
        .collect();
    CollisionMesh::surface(points, triangles).unwrap()
}

#[test]
fn a_ball_settles_in_the_middle_of_a_bowl_that_a_box_would_fill() {
    let bowl = ground(24, 6., |x, z| (x * x + z * z) * 0.2);
    // Mirrored and stretched, the inside must still be the inside.
    for scale in [Vec3::ONE, vec3(-1., 1., 1.), vec3(1.5, 0.5, 1.5)] {
        let mut doc = SceneDocument::new("Bowl").unwrap();
        let ball = doc
            .edit(|e| {
                let local = LocalTransform {
                    scale,
                    ..LocalTransform::at(vec3(0., 2., 0.))
                };
                let body = Body {
                    friction: 0.9,
                    ..Body::fixed(BodySpace::Spatial)
                };
                shaped(e, "Bowl", local, body, BodyShape::Mesh, &bowl)?;
                let id = ball(e, BodySpace::Spatial, vec3(1.2, 4.5, 0.4), 0.25)?;
                let node = e.node(id)?;
                let slow = Body {
                    angular_damping: 1.5,
                    ..node.read::<Body>(Body::KEY)?.unwrap()
                };
                node.set(Body::KEY, slow)?;
                Ok(id)
            })
            .unwrap();
        let p = at(&run(&doc, 12), ball);
        assert!(
            (p - vec3(0., 2.25, 0.)).length() < 0.12,
            "scale {scale} ended at {p}"
        );
    }
}

#[test]
fn edges_between_flat_triangles_do_not_trip_a_rolling_ball() {
    let floor = ground(40, 40., |_, _| 0.);
    let mut doc = SceneDocument::new("Lane").unwrap();
    let id = doc
        .edit(|e| {
            shaped(
                e,
                "Floor",
                LocalTransform::at(Vec3::ZERO),
                Body::fixed(BodySpace::Spatial),
                BodyShape::Mesh,
                &floor,
            )?;
            let id = ball(e, BodySpace::Spatial, vec3(-15., 0.3, 0.37), 0.3)?;
            e.node(id)?.set(
                Velocity::KEY,
                Velocity {
                    linear: vec3(8., 0., 0.),
                    angular: vec3(0., 0., -8. / 0.3),
                },
            )?;
            Ok(id)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    let mut highest: f32 = 0.;
    for _ in 0..360 {
        player.step(Input::default());
        highest = highest.max(at(&player, id).y);
    }
    let end = at(&player, id);
    assert!(highest < 0.31, "jumped to {highest}");
    assert!((end - vec3(9., 0.3, 0.37)).length() < 0.3, "{end}");
}

#[test]
fn a_hull_rests_on_its_real_faces_in_both_worlds() {
    // A roof with a slope of 45 degrees. A box around it would be flat on top.
    let roof = [
        vec3(-1., 0., -1.),
        vec3(1., 0., -1.),
        vec3(-1., 0., 1.),
        vec3(1., 0., 1.),
        vec3(0., 1., -1.),
        vec3(0., 1., 1.),
    ];
    let roof = CollisionMesh::hull(&roof).unwrap();
    for space in [BodySpace::Planar, BodySpace::Spatial] {
        let mut doc = SceneDocument::new("Roof").unwrap();
        let (roof_id, ball_id) = doc
            .edit(|e| {
                let floor = e.insert("Floor", None)?;
                let node = e.node(floor)?;
                node.local = LocalTransform {
                    scale: vec3(40., 1., 40.),
                    ..LocalTransform::at(vec3(0., -0.5, 0.))
                };
                node.set(Body::KEY, Body::fixed(space))?;
                let heavy = Body {
                    density: 50.,
                    ..Body::dynamic(space)
                };
                let above = LocalTransform::at(vec3(0., 0.5, 0.));
                let roof_id = shaped(e, "Roof", above, heavy, BodyShape::Hull, &roof)?;
                let ball_id = ball(e, space, vec3(0.3, 3., 0.), 0.2)?;
                Ok((roof_id, ball_id))
            })
            .unwrap();
        let player = run(&doc, 3);
        assert!(at(&player, roof_id).y.abs() < 0.02, "{space:?}");
        let p = at(&player, ball_id);
        // Slid off to the right instead of lying on a flat top.
        assert!(p.x > 1.2 && p.y < 0.4, "{space:?} {p}");
    }
}

#[test]
fn a_cylinder_rolls_on_its_side_and_stands_on_its_end() {
    let mut doc = SceneDocument::new("Cylinders").unwrap();
    let (standing, rolling) = doc
        .edit(|e| {
            let slope = e.insert("Slope", None)?;
            let node = e.node(slope)?;
            node.local = LocalTransform {
                scale: vec3(60., 1., 60.),
                rotation: Quat::from_rotation_z(-0.12),
                ..LocalTransform::at(Vec3::ZERO)
            };
            node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
            let mut add = |name: &str, z: f32, turn: Quat| {
                let id = e.insert(name, None)?;
                let node = e.node(id)?;
                node.local = LocalTransform {
                    rotation: Quat::from_rotation_z(-0.12) * turn,
                    ..LocalTransform::at(vec3(0., 1.1, z))
                };
                node.set(
                    Body::KEY,
                    Body {
                        shape: BodyShape::Cylinder,
                        friction: 0.8,
                        ..Body::dynamic(BodySpace::Spatial)
                    },
                )?;
                SceneResult::Ok(id)
            };
            Ok((
                add("Standing", 0., Quat::IDENTITY)?,
                add(
                    "Rolling",
                    5.,
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                )?,
            ))
        })
        .unwrap();
    let player = run(&doc, 2);
    assert!(at(&player, standing).x < 0.1);
    assert!(at(&player, rolling).x > 1.);
}

#[test]
fn a_character_walks_over_a_mesh() {
    let hills = ground(30, 30., |x, _| 0.6 * (x * 0.5).sin());
    let mut doc = SceneDocument::new("Hills").unwrap();
    let id = doc
        .edit(|e| {
            shaped(
                e,
                "Hills",
                LocalTransform::at(Vec3::ZERO),
                Body::fixed(BodySpace::Spatial),
                BodyShape::Mesh,
                &hills,
            )?;
            let id = e.insert("Player", None)?;
            let node = e.node(id)?;
            node.local = LocalTransform::at(vec3(-10., 3., 0.));
            let walker = Character {
                follow: false,
                ..Character::walker()
            };
            walker.attach(node)?;
            Ok(id)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..60 {
        player.step(Input::default());
    }
    for _ in 0..180 {
        player.step(Input {
            direction: Vec2::X,
            ..Input::default()
        });
    }
    let p = at(&player, id);
    let feet = p.y - 0.9;
    let ground = 0.6 * (p.x * 0.5).sin();
    assert!(p.x > -4., "{p}");
    assert!((feet - ground).abs() < 0.25, "feet {feet} ground {ground}");
}

#[test]
fn contact_points_carry_the_weight_and_sensors_report_overlaps() {
    for (space, hz) in [
        (BodySpace::Planar, TickRate::HZ_60),
        (BodySpace::Planar, TickRate::HZ_120),
        (BodySpace::Spatial, TickRate::HZ_60),
        (BodySpace::Spatial, TickRate::HZ_120),
    ] {
        let mut doc = SceneDocument::new("Weight").unwrap();
        let [floor, crate_id, zone, far] = doc
            .edit(|e| {
                let mut add = |name: &str, at: Vec3, scale: Vec3, body: Body| {
                    let id = e.insert(name, None)?;
                    let node = e.node(id)?;
                    node.local = LocalTransform {
                        scale,
                        ..LocalTransform::at(at)
                    };
                    node.set(Body::KEY, body)?;
                    SceneResult::Ok(id)
                };
                let sensor = Body {
                    sensor: true,
                    ..Body::fixed(space)
                };
                let heavy = Body {
                    density: 3.,
                    ..Body::dynamic(space)
                };
                Ok([
                    add(
                        "Floor",
                        vec3(0., -0.5, 0.),
                        vec3(20., 1., 20.),
                        Body::fixed(space),
                    )?,
                    add("Crate", vec3(1., 1., 0.), vec3(2., 2., 1.), heavy)?,
                    add("Zone", vec3(1.5, 1., 0.), Vec3::ONE, sensor)?,
                    add("Far", vec3(8., 1., 0.), Vec3::ONE, sensor)?,
                ])
            })
            .unwrap();
        let mut player = ScenePlayer::new(&doc, hz).unwrap();
        for _ in 0..hz.hz() {
            player.step(Input::default());
        }
        let points = player.contacts(crate_id);
        assert!(points.len() >= 2, "{space:?} {points:?}");
        // Mass 3 × 2 × 2 (× 1), held up against gravity.
        let mut force = 0.;
        for c in &points {
            assert_eq!(c.other, floor);
            assert!((c.normal - Vec3::Y).length() < 1e-3, "{c:?}");
            assert!(c.point.y.abs() < 0.02 && (-0.05..2.05).contains(&c.point.x));
            assert!(c.depth < 0.02);
            force += c.impulse * hz.hz() as f32;
        }
        println!("{space:?} {} Hz: {force} N", hz.hz());
        // The same points seen from below point down.
        let below = player.contacts(floor);
        assert_eq!(below.len(), points.len());
        assert!(
            below
                .iter()
                .all(|c| c.other == crate_id && c.normal.y < -0.99)
        );
        assert_eq!(player.touching(crate_id), [floor, zone]);
        assert!(player.touching(zone).contains(&crate_id));
        assert!(player.touching(far).is_empty() && player.contacts(far).is_empty());
        assert!(player.contacts(NodeId(999)).is_empty());
    }
}

/// Cost of the shapes, run alone in release:
/// `cargo test --release --test scene_shapes -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn measure_shapes_and_contact_queries() {
    let bumps = ground(64, 64., |x, z| (x * 0.7).sin() * (z * 0.7).cos() * 0.15);
    let mut pebble = Vec::new();
    for i in 0..400 {
        let y = 1. - 2. * (i as f32 + 0.5) / 400.;
        let a = i as f32 * 2.4;
        let r = (1. - y * y).sqrt();
        pebble.push(vec3(a.cos() * r, y, a.sin() * r) * 0.5);
    }
    let pebble = CollisionMesh::hull(&pebble).unwrap();
    for (name, shape) in [
        ("box", BodyShape::Box),
        ("ball", BodyShape::Ball),
        ("cylinder", BodyShape::Cylinder),
        ("hull", BodyShape::Hull),
    ] {
        let mut doc = SceneDocument::new("Cost").unwrap();
        let ids = doc
            .edit(|e| {
                let fixed = Body::fixed(BodySpace::Spatial);
                let local = LocalTransform::at(Vec3::ZERO);
                shaped(e, "Ground", local, fixed, BodyShape::Mesh, &bumps)?;
                (0..400)
                    .map(|i| {
                        let at = vec3((i % 20) as f32 * 2. - 19., 1.5, (i / 20) as f32 * 2. - 19.);
                        let body = Body::dynamic(BodySpace::Spatial);
                        if shape == BodyShape::Hull {
                            let local = LocalTransform::at(at);
                            return shaped(e, "Item", local, body, shape, &pebble);
                        }
                        let id = e.insert("Item", None)?;
                        let node = e.node(id)?;
                        node.local = LocalTransform::at(at);
                        node.set(Body::KEY, Body { shape, ..body })?;
                        Ok(id)
                    })
                    .collect::<SceneResult<Vec<_>>>()
            })
            .unwrap();
        let start = std::time::Instant::now();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let load = start.elapsed();
        let mut times: Vec<_> = (0..180)
            .map(|_| {
                let start = std::time::Instant::now();
                player.step(Input::default());
                start.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let start = std::time::Instant::now();
        let points: usize = ids.iter().map(|id| player.contacts(*id).len()).sum();
        let query = start.elapsed().as_secs_f64() * 1e6 / ids.len() as f64;
        println!(
            "SHAPES 400 {name} on 8192 triangles: load {:.1} ms, tick p50 {:.2} p95 {:.2} ms, {points} contacts, {query:.2} us per query",
            load.as_secs_f64() * 1e3,
            times[90],
            times[171]
        );
    }
}

#[test]
fn games_can_ask_for_the_surface_below() {
    let mut doc = SceneDocument::new("Below").unwrap();
    let (floor, crate_, hero, hand) = doc
        .edit(|e| {
            let hill = ground(8, 8., |x, _| x * 0.5);
            let fixed = Body::fixed(BodySpace::Spatial);
            let floor = shaped(
                e,
                "Hill",
                LocalTransform::at(Vec3::ZERO),
                fixed,
                BodyShape::Mesh,
                &hill,
            )?;
            let crate_ = e.insert("Crate", None)?;
            let node = e.node(crate_)?;
            node.local = LocalTransform::at(vec3(0., 3., 3.));
            node.set(
                Body::KEY,
                Body::fixed(BodySpace::Spatial).with_box(Vec3::ONE),
            )?;
            let hero = e.insert("Hero", None)?;
            let node = e.node(hero)?;
            node.local = LocalTransform::at(vec3(2., 4., 0.));
            node.set(
                Body::KEY,
                Body::fixed(BodySpace::Spatial).with_box(Vec3::ONE),
            )?;
            let hand = e.insert("Hand", Some(hero))?;
            Ok((floor, crate_, hero, hand))
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert_eq!(player.surface_below(Vec3::Y * 5., 9., None), None);
    player.step(Input::default());
    let below = |at: Vec3, depth: f32, ignore| player.surface_below(at, depth, ignore);
    let hill = below(vec3(1.3, 5., -1.2), 9., None).unwrap();
    assert_eq!(hill.node, floor);
    assert!(
        (hill.point - vec3(1.3, 0.65, -1.2)).length() < 1e-4,
        "{hill:?}"
    );
    assert!((hill.normal - vec3(-0.5, 1., 0.).normalize()).length() < 1e-4);
    let top = below(vec3(0., 5., 3.), 9., None).unwrap();
    assert_eq!((top.node, top.point.y, top.normal), (crate_, 3.5, Vec3::Y));
    assert_eq!(below(vec3(0., 5., 3.), 1., None), None, "too far away");
    let above_hero = vec3(2., 6., 0.);
    assert_eq!(below(above_hero, 9., None).unwrap().node, hero);
    // Nothing that carries the hand counts for the hand.
    assert_eq!(below(above_hero, 9., Some(hand)).unwrap().node, floor);
    assert_eq!(below(Vec3::NAN, 9., None), None);
}
