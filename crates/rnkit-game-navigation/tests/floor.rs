use glam::{Vec3, vec2, vec3};
use rnkit_game_navigation::{FloorRect, NavError, NavMesh, NavQuery};
use std::collections::VecDeque;

fn rect(x: f32, z: f32, r: f32, t: f32) -> FloorRect {
    FloorRect::new(vec2(x, z), vec2(r, t))
}
fn p(x: f32, z: f32) -> Vec3 {
    vec3(x, 3., z)
}

/// Independent line vs. open rectangle test. A route may touch the edge,
/// but even a short segment must never enter the padded obstacle.
fn clear(points: &[Vec3], walls: &[FloorRect], padding: f32) {
    for edge in points.windows(2) {
        let a = [edge[0].x as f64, edge[0].z as f64];
        let b = [edge[1].x as f64, edge[1].z as f64];
        for &wall in walls {
            let mut enter = 0.0f64;
            let mut leave = 1.0f64;
            for i in 0..2 {
                let min = f64::from(wall.min[i] - padding) + 1.0e-7;
                let max = f64::from(wall.max[i] + padding) - 1.0e-7;
                if a[i] == b[i] {
                    if a[i] <= min || a[i] >= max {
                        leave = -1.;
                        break;
                    }
                } else {
                    let u = (min - a[i]) / (b[i] - a[i]);
                    let v = (max - a[i]) / (b[i] - a[i]);
                    enter = enter.max(u.min(v));
                    leave = leave.min(u.max(v));
                }
            }
            assert!(
                enter >= leave,
                "path {points:?}, edge {edge:?} enters {wall:?}"
            );
        }
    }
}

#[test]
fn radius_closes_a_door_and_keeps_clear_of_walls_and_floor_edges() {
    let floor = rect(-5., -4., 5., 4.);
    let walls = [rect(-1., -7., 1., -0.5), rect(-1., 0.5, 1., 7.)];
    let mut query = NavQuery::default();
    let open = NavMesh::bake_floor(floor, 3., &walls, 0.49).unwrap();
    let path = query.find(&open, p(-4., -1.), p(4., 1.)).unwrap();
    clear(path.waypoints, &walls, 0.49);
    assert!(open.project(p(4.6, 0.), 0.).is_none());
    assert!(open.project(p(4.5, 0.), 0.).is_some());
    assert!(open.project(p(0., 0.), 0.).is_some());
    assert!(open.project(p(0., 0.02), 0.).is_none());
    let shut = NavMesh::bake_floor(floor, 3., &walls, 0.5).unwrap();
    assert_eq!(
        query.find(&shut, p(-4., 0.), p(4., 0.)).unwrap_err(),
        NavError::NoRoute
    );
    assert_eq!(
        query.find(&shut, p(-4., 0.), p(0., 0.)).unwrap_err(),
        NavError::GoalOutside
    );
}

#[test]
fn several_doors_share_one_edge_and_overlapping_cuts_are_order_independent() {
    let floor = rect(-5., -4., 5., 4.);
    let mut walls = vec![
        rect(-5., -2., -4., 1.),
        rect(-3., -2., -1., 1.),
        rect(-1.7, -1., -1., 2.),
        rect(2., -2., 3., 1.),
        rect(0., -2., 1., 1.),
        rect(5.1, -52., 38., 2.),
    ];
    walls.push(walls[1]);
    let m = NavMesh::bake_floor(floor, 3., &walls, 0.125).unwrap();
    assert_eq!(m.report().degenerate, 0);
    assert!(m.project(p(4.86, 0.), 0.).is_some());
    let mut q = NavQuery::default();
    for x in [-3.5, -0.5, 1.5, 4.] {
        let path = q.find(&m, p(x, -3.), p(x, 3.)).unwrap();
        clear(path.waypoints, &walls, 0.125);
        assert!((path.length - 6.).abs() < 1e-5, "{:?}", path.waypoints);
    }
    walls.reverse();
    let other = NavMesh::bake_floor(floor, 3., &walls, 0.125).unwrap();
    assert_eq!(m.face_count(), other.face_count());
    for f in 0..m.face_count() as u32 {
        assert_eq!(m.triangle(f), other.triangle(f));
    }
}

#[test]
fn touching_points_are_not_passages_and_world_area_does_not_determine_cost() {
    let mut q = NavQuery::default();
    let floor = rect(-10., -10., 10., 10.);
    let pinch = NavMesh::bake_floor(
        floor,
        3.,
        &[rect(-20., -20., 0., 0.), rect(-0., 0., 22., 12.)],
        0.,
    )
    .unwrap();
    assert_eq!(
        q.find(&pinch, p(-1., 2.), p(1., -2.)).unwrap_err(),
        NavError::NoRoute
    );
    for scale in [1., 100_000.] {
        let floor = rect(-scale, -scale, scale, scale);
        let clear = NavMesh::bake_floor(floor, 3., &[], 0.).unwrap();
        assert_eq!(clear.face_count(), 2);
        let single = NavMesh::bake_floor(floor, 3., &[rect(-0.5, -0.5, 0.5, 0.5); 10], 0.).unwrap();
        assert_eq!(single.face_count(), 12);
    }
}

#[test]
fn malformed_limits_and_empty_floors_return_specific_errors() {
    let f = rect(0., 0., 10., 10.);
    let bake = |walls: &[FloorRect], r| NavMesh::bake_floor(f, 0., walls, r);
    assert_eq!(bake(&[], f32::NAN).unwrap_err(), NavError::InvalidFloor);
    assert_eq!(bake(&[], -1.).unwrap_err(), NavError::InvalidFloor);
    assert_eq!(bake(&[], 5.).unwrap_err(), NavError::NoWalkableFaces);
    assert_eq!(bake(&[f], 0.).unwrap_err(), NavError::NoWalkableFaces);
    assert_eq!(
        bake(&[f, rect(2., 1., 1., 1.)], 0.).unwrap_err(),
        NavError::InvalidObstacle(1)
    );
    assert_eq!(
        bake(&vec![f; NavMesh::MAX_FLOOR_OBSTACLES + 1], 0.).unwrap_err(),
        NavError::FloorLimit
    );
    let overlapping = (0..512)
        .map(|i| rect(2., i as f32 / 1024., 4., 2. + i as f32 / 1024.))
        .collect::<Vec<_>>();
    assert_eq!(bake(&overlapping, 0.).unwrap_err(), NavError::FloorLimit);
}

#[test]
fn reachability_agrees_with_an_independent_flood_fill() {
    const W: usize = 13;
    const H: usize = 11;
    let floor = rect(0., 0., W as f32, H as f32);
    let mut state = 0x3456_7890u32;
    let mut q = NavQuery::default();
    let point = |i: usize| p((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
    for seed in 0..96 {
        let mut walls = Vec::new();
        let mut grid = [0u8; W * H];
        for (i, cell) in grid.iter_mut().enumerate().skip(1) {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            if state >> 24 < 85 {
                *cell = 1;
                let (x, z) = ((i % W) as f32, (i / W) as f32);
                walls.push(rect(x, z, x + 1., z + 1.));
            }
        }
        let m = NavMesh::bake_floor(floor, 3., &walls, 0.).unwrap();
        let mut queue = VecDeque::from([0usize]);
        grid[0] = 2;
        while let Some(i) = queue.pop_front() {
            for (x, z) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let col = (i % W).wrapping_add_signed(x);
                let row = (i / W).wrapping_add_signed(z);
                if col < W && row < H && grid[row * W + col] == 0 {
                    grid[row * W + col] = 2;
                    queue.push_back(row * W + col);
                }
            }
        }
        for (i, cell) in grid.iter().enumerate() {
            assert_eq!(
                m.project(point(i), 0.).is_some(),
                *cell != 1,
                "seed {seed} at {i}"
            );
            if i % 9 != 0 {
                continue;
            }
            let path = q.find(&m, point(0), point(i));
            assert_eq!(path.is_ok(), *cell == 2, "seed {seed} at {i}");
            if let Ok(path) = path {
                clear(path.waypoints, &walls, 0.);
            }
        }
    }
}

#[test]
fn straight_corridors_honor_narrow_portals_and_updated_face_costs() {
    use rnkit_game_navigation::QueryOptions;
    let mut mesh = NavMesh::bake_floor(
        rect(-3., -3., 3., 3.),
        3.,
        &[rect(-3., -0.1, -0.25, 0.1), rect(0.25, -0.1, 3., 0.1)],
        0.,
    )
    .unwrap();
    let mut q = NavQuery::default();
    let (a, b) = (p(0., -2.), p(0., 2.));
    let direct = q.find(&mesh, a, b).unwrap();
    assert_eq!(direct.waypoints, &[a, b]);
    let door = mesh.project(p(0., 0.), 0.).unwrap().face;
    assert!(direct.faces.contains(&door));
    assert_eq!(
        q.find_with(
            &mesh,
            a,
            b,
            QueryOptions {
                min_portal_width: 0.6,
                ..Default::default()
            }
        )
        .unwrap_err(),
        NavError::NoRoute
    );
    assert_eq!(
        q.find_with(
            &mesh,
            a,
            b,
            QueryOptions {
                max_visited: 1,
                ..Default::default()
            }
        )
        .unwrap_err(),
        NavError::VisitLimit
    );
    mesh.set_cost(door, 0);
    assert_eq!(q.find(&mesh, a, b).unwrap_err(), NavError::NoRoute);
    mesh.set_cost(door, 1);
    assert!(q.find(&mesh, a, b).is_ok());
}

fn long_walls(n: usize, staggered: bool) -> (FloorRect, Vec<FloorRect>) {
    let level = rect(0., 0., (n + 1) as f32 * 3., 48.);
    let walls = (0..n)
        .map(|i| {
            let x = 2. + 3. * i as f32;
            let z = if staggered { i as f32 / 16. } else { 0. };
            rect(x, 6. + z, x + 0.9, 34. + z)
        })
        .collect();
    (level, walls)
}

#[test]
#[ignore = "Release CPU timing. Run alone with --profile play --ignored --nocapture"]
fn floor_cost() {
    use std::{hint::black_box, time::Instant};
    for (n, staggered) in [
        (1, false),
        (16, true),
        (64, true),
        (128, true),
        (128, false),
    ] {
        let (ground, walls) = long_walls(n, staggered);
        let start = p(1., 20.);
        let end = p(ground.max.x - 1., 20.);
        let level = NavMesh::bake_floor(ground, 3., &walls, 0.35).unwrap();
        let mut q = NavQuery::default();
        let result = q.find(&level, start, end).unwrap();
        clear(result.waypoints, &walls, 0.35);
        let details = (result.visited, result.waypoints.len(), result.length);
        let count = if n >= 128 && staggered { 105 } else { 205 };
        let mut measure = |op: &str| {
            let mut samples = Vec::new();
            for i in 0..count + 6 {
                let now = Instant::now();
                if op == "bake" {
                    let m = NavMesh::bake_floor(ground, 3., black_box(&walls), 0.35).unwrap();
                    black_box(m.face_count());
                } else {
                    let path = q.find(&level, black_box(start), black_box(end)).unwrap();
                    black_box(path);
                }
                if i >= 6 {
                    samples.push(now.elapsed().as_secs_f64() * 1e6);
                }
            }
            samples.sort_by(f64::total_cmp);
            println!(
                "FLOOR {op} walls={n} staggered={staggered} faces={} samples={count} p50_us={:.3} p95_us={:.3} p99_us={:.3} visited={} turns={} length={:.3}",
                level.face_count(),
                samples[count / 2],
                samples[count * 95 / 100],
                samples[count * 99 / 100],
                details.0,
                details.1,
                details.2
            );
        };
        measure("bake");
        measure("search");
    }
}

#[test]
fn unrelated_doorways_do_not_subdivide_long_corridors_or_exhaust_a_patrol_search() {
    let (ground, walls) = long_walls(128, true);
    let mesh = NavMesh::bake_floor(ground, 3., &walls, 0.35).unwrap();
    assert!(mesh.face_count() < 12 * walls.len());
    let mut q = NavQuery::default();
    let path = q
        .find_with(
            &mesh,
            p(1., 20.),
            p(ground.max.x - 1., 20.),
            rnkit_game_navigation::QueryOptions {
                max_visited: 4096,
                ..Default::default()
            },
        )
        .unwrap();
    clear(path.waypoints, &walls, 0.35);
    assert!(path.visited <= mesh.face_count());
    // Do not lose an obstacle or create a duplicate seam while coalescing.
    let extent = |r: FloorRect, grow: f32| {
        let pad = glam::Vec2::splat(grow);
        (r.max + pad).as_dvec2() - (r.min - pad).as_dvec2()
    };
    let bounds = extent(ground, -0.35);
    let mut perimeter = 2. * (bounds.x + bounds.y);
    let mut expected = bounds.x * bounds.y;
    for wall in &walls {
        let d = extent(*wall, 0.35);
        perimeter += 2. * (d.x + d.y);
        expected -= d.x * d.y;
    }
    let actual: f64 = mesh
        .boundary_edges()
        .map(|[a, b]| a.as_dvec3().distance(b.as_dvec3()))
        .sum();
    assert!((actual - perimeter).abs() < 1e-6, "{actual} vs {perimeter}");
    let total: f64 = (0..mesh.face_count() as u32)
        .map(|i| {
            let [a, b, c] = mesh.triangle(i).unwrap().map(|p| p.as_dvec3());
            (b - a).cross(c - a).y.abs() * 0.5
        })
        .sum();
    assert!((total - expected).abs() < 1e-6, "{total} vs {expected}");
}

#[test]
fn cached_corridors_recompute_each_line_and_match_independent_paths() {
    use rnkit_game_navigation::QueryOptions;
    use std::collections::BTreeMap;
    let ground = rect(-5., -5., 5., 5.);
    let walls = [rect(-1., -1., 1., 1.)];
    let mesh = NavMesh::bake_floor(ground, 3., &walls, 0.).unwrap();
    let mut fresh = NavQuery::default();
    let mut shared = NavQuery::with_corridors();
    let opts = QueryOptions::default();
    let mut hit = 0;
    let mut routes = BTreeMap::<[u32; 2], u8>::new();
    for pass in 0..2 {
        for i in 0..48 {
            for j in 0..48 {
                let z = |v: i32| -4.75 + 0.2 * v as f32;
                let (a, b) = (p(-3.4, z(i)), p(3.6, z(if pass == 0 { j } else { 47 - j })));
                let expected = fresh.find(&mesh, a, b).unwrap();
                let key = [expected.faces[0], *expected.faces.last().unwrap()];
                *routes.entry(key).or_default() |= if expected.waypoints.len() > 2 { 1 } else { 2 };
                let actual = if let Some(cached) = shared.try_reuse(&mesh, a, b, opts) {
                    hit += 1;
                    cached
                } else {
                    shared.find_with(&mesh, a, b, opts).unwrap()
                };
                assert_eq!(actual.waypoints, expected.waypoints);
                assert_eq!(actual.faces, expected.faces);
                assert_eq!(actual.search_cost, expected.search_cost);
                assert_eq!(actual.length, expected.length);
                clear(actual.waypoints, &walls, 0.);
            }
        }
    }
    assert!(
        routes.values().any(|&bits| bits == 3),
        "Need both a clear and obstructed segment in the same face pair"
    );
    assert!(hit > 4400, "{hit}");
}

#[test]
fn cached_corridors_require_the_same_surface_revision_and_query_options() {
    use rnkit_game_navigation::QueryOptions;
    let new =
        || NavMesh::bake_floor(rect(-5., -5., 5., 5.), 3., &[rect(-1., -1., 1., 1.)], 0.).unwrap();
    let mut mesh = new();
    let (a, b) = (p(-3., 0.), p(3., 0.));
    let mut q = NavQuery::with_corridors();
    let opts = QueryOptions::default();
    assert!(q.try_reuse(&mesh, a, b, opts).is_none());
    let from = q.find(&mesh, a, b).unwrap().faces[0];
    let original = mesh.clone();
    assert!(q.try_reuse(&original, a, b, opts).is_some());
    assert!(q.try_reuse(&new(), a, b, opts).is_none());
    assert!(q.try_reuse(&mesh, Vec3::NAN, b, opts).is_none());
    assert!(q.try_reuse(&mesh, b, a, opts).is_none());
    assert!(
        q.try_reuse(
            &mesh,
            a,
            b,
            QueryOptions {
                max_visited: 1,
                ..opts
            }
        )
        .is_none()
    );
    assert!(
        q.try_reuse(
            &mesh,
            a,
            b,
            QueryOptions {
                min_portal_width: 0.25,
                ..opts
            }
        )
        .is_none()
    );
    assert!(mesh.set_cost(from, 2));
    assert!(q.try_reuse(&mesh, a, b, opts).is_none());
    assert!(q.try_reuse(&original, a, b, opts).is_some());
    q.clear_corridors();
    assert!(q.try_reuse(&original, a, b, opts).is_none());
    let mut simple = NavQuery::default();
    simple.find(&mesh, a, b).unwrap();
    assert!(simple.try_reuse(&mesh, a, b, opts).is_none());
}

#[test]
fn moving_start_and_destination_keep_long_shared_portal_chains_exact() {
    let (ground, walls) = long_walls(128, true);
    let mesh = NavMesh::bake_floor(ground, 3., &walls, 0.35).unwrap();
    let mut fresh = NavQuery::default();
    let mut cached = NavQuery::with_corridors();
    let mut hits = 0;
    for i in 0..1024 {
        let from = p(0.6 + (i % 32) as f32 * 0.025, 15. + (i / 32) as f32 * 0.31);
        let to = p(
            ground.max.x - 1.,
            if i < 512 || i % 2 == 0 {
                20.
            } else {
                16. + (i / 32) as f32 * 0.25
            },
        );
        let normal = fresh.find(&mesh, from, to).unwrap();
        let reused = if let Some(path) = cached.try_reuse(&mesh, from, to, Default::default()) {
            hits += 1;
            path
        } else {
            cached.find(&mesh, from, to).unwrap()
        };
        assert_eq!(reused.faces, normal.faces);
        assert_eq!(reused.waypoints, normal.waypoints, "agent {i}");
        assert_eq!(reused.length, normal.length);
        assert_eq!(reused.search_cost, normal.search_cost);
        if i % 128 == 127 {
            cached.clear_corridors();
        }
    }
    assert!(hits > 990, "{hits}");
}

#[test]
fn one_call_owns_an_agent_route_and_respects_revision_and_limits() {
    use rnkit_game_navigation::{NavError, QueryOptions};
    let mut mesh =
        NavMesh::bake_floor(rect(-5., -5., 5., 5.), 3., &[rect(-1., -1., 1., 1.)], 0.).unwrap();
    let (a, b) = (p(-3., 0.), p(3., 0.));
    let mut q = NavQuery::with_corridors();
    let first = q.route(&mesh, a, b).unwrap();
    assert!(q.visited() > 1);
    let next = q.route(&mesh, a, b).unwrap();
    assert_eq!(q.visited(), 0);
    assert_eq!(first.waypoints(&mesh), next.waypoints(&mesh));
    assert_eq!(next.sample(&mesh, next.length()), Some(b));
    let tiny = QueryOptions {
        max_visited: 1,
        ..Default::default()
    };
    assert!(matches!(
        q.route_with(&mesh, a, b, tiny),
        Err(NavError::VisitLimit)
    ));
    assert!(matches!(
        q.route(&mesh, Vec3::NAN, b),
        Err(NavError::InvalidQuery)
    ));
    assert!(mesh.set_cost(0, 2));
    assert_eq!(first.sample(&mesh, 0.), None);
    assert!(q.route(&mesh, b, a).unwrap().valid(&mesh));
    assert!(q.visited() > 0);
}
