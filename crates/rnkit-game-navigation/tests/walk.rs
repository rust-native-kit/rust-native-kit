use glam::{Vec3, vec3};
use rnkit_game_navigation::*;

fn field(width: u32, length: u32, y: impl Fn(u32, u32) -> f32) -> NavMesh {
    let mut points = Vec::new();
    let mut source = Vec::new();
    for z in 0..=length {
        for x in 0..=width {
            points.push(vec3(x as f32, y(x, z), z as f32));
            if x < width && z < length {
                let a = z * (width + 1) + x;
                let b = a + width + 1;
                source.extend([[a, b, a + 1], [a + 1, b, b + 1]]);
            }
        }
    }
    NavMesh::bake(&points, &source, Default::default()).unwrap()
}
fn flat(w: u32, d: u32) -> NavMesh {
    field(w, d, |_, _| 0.)
}
fn cell(w: u32, x: u32, z: u32) -> u32 {
    2 * (z * w + x)
}
fn verify_floor(map: &NavMesh, path: &MeshPath) {
    assert!(path.valid(map));
    assert!(path.waypoints.iter().all(|p| p.is_finite()));
    for pair in path.faces.windows(2) {
        assert!(map.neighbors(pair[0]).any(|f| f == pair[1]));
    }
    for segment in path.waypoints.windows(2) {
        assert_ne!(segment[0], segment[1]);
        for k in 0..=32 {
            let p = segment[0].lerp(segment[1], k as f32 / 32.);
            assert!(
                map.project(p, 1e-4).is_some(),
                "off surface {p:?} on {segment:?}"
            );
        }
    }
}
#[test]
fn clean_corridor_pulls_straight_and_projection_keeps_world_height() {
    let m = flat(24, 1);
    let mut q = NavQuery::default();
    let start = vec3(0.1, 0.25, 0.35);
    let goal = vec3(23.85, -0.2, 0.57);
    let path = q.find(&m, start, goal).unwrap();
    assert_eq!(
        path.waypoints,
        &[vec3(0.1, 0., 0.35), vec3(23.85, 0., 0.57)]
    );
    assert_eq!(path.faces.len(), 48);
    verify_floor(&m, &path);
    let point = q.find(&m, start, start).unwrap();
    assert_eq!(point.waypoints.len(), 1);
    assert_eq!(point.length, 0.);
    assert_eq!(point.visited, 1);
    assert_eq!(m.project(vec3(0.5, 0., 0.5), 0.).unwrap().face, 0);
    assert!(m.project(vec3(0.5, 0.01, 0.5), 0.).is_none());
    assert!(m.project(vec3(-0.01, 0., 0.5), 5.).is_none());
}

#[test]
fn ridge_is_followed_in_3d_even_when_projected_route_is_straight() {
    let map = field(4, 1, |x, _| (2 - x.abs_diff(2)) as f32 * 0.5);
    let mut query = NavQuery::default();
    let path = query
        .find(&map, vec3(0., 0., 0.4), vec3(4., 0., 0.4))
        .unwrap();
    assert!(path.waypoints.iter().any(|v| (v.y - 1.).abs() < 1e-6));
    assert!((path.length - 2. * 5_f64.sqrt()).abs() < 1e-5, "{path:?}");
    verify_floor(&map, &path);
    let cached = path.to_route();
    let mid = cached.sample(&map, cached.length() / 2.).unwrap();
    assert!(mid.distance(vec3(2., 1., 0.4)) < 0.0001);
    assert!(cached.sample(&map, f64::NAN).is_none());
}

#[test]
fn stacked_islands_do_not_connect_through_overlapping_xz_or_a_single_point() {
    let pts = [
        Vec3::ZERO,
        Vec3::Z,
        Vec3::X,
        Vec3::Y * 3.,
        vec3(0., 3., 1.),
        vec3(1., 3., 0.),
        vec3(1., 0., 1.),
        Vec3::X * 2.,
    ];
    let map = NavMesh::bake(&pts, &[[0, 1, 2], [3, 4, 5], [2, 6, 7]], Default::default()).unwrap();
    let mut q = NavQuery::default();
    let a = vec3(0.25, 0., 0.25);
    assert_eq!(map.project(a + Vec3::Y * 1.5, 2.).unwrap().face, 0);
    assert_eq!(map.project(a + Vec3::Y * 2.8, 1.).unwrap().face, 1);
    for b in [a + Vec3::Y * 3., a + Vec3::X] {
        assert_eq!(q.find(&map, a, b).unwrap_err(), NavError::NoRoute);
    }
}

#[test]
fn bend_around_a_wall_detour_and_cache_invalidation() {
    let mut m = flat(6, 4);
    let start = vec3(0.2, 0., 0.2);
    let goal = vec3(5.7, 0., 0.2);
    for z in 0..3 {
        let id = cell(6, 3, z);
        for face in [id, id + 1] {
            assert!(m.set_cost(face, 0));
        }
    }
    let mut q = NavQuery::default();
    let path = q.find(&m, start, goal).unwrap();
    verify_floor(&m, &path);
    assert!(path.waypoints.iter().any(|p| p.z >= 3.));
    assert!(path.waypoints.len() <= 6, "{path:?}");
    let stored = path.to_route();
    let mut copy = m.clone();
    let door = cell(6, 3, 3);
    copy.set_cost(door, 1);
    assert!(stored.valid(&copy));
    copy.set_cost(door, 0);
    assert!(stored.waypoints(&copy).is_none());
    assert!(stored.valid(&m));
    assert_eq!(q.find(&copy, start, goal).unwrap_err(), NavError::NoRoute);
    m.set_cost(door + 1, 0);
    assert_eq!(m.generation(), copy.generation());
    assert!(!stored.valid(&m));
    assert!(stored.sample(&m, 0.).is_none());
    m.set_cost(door + 1, 1);
    assert!(q.find(&m, start, goal).is_ok());
}

#[test]
fn weighted_search_and_budget_recovery() {
    let mut m = flat(9, 4);
    let a = vec3(0.1, 0., 1.15);
    let b = vec3(8.85, 0., 1.8);
    let mut q = NavQuery::default();
    let restricted = cell(9, 4, 1);
    assert!(q.find(&m, a, b).unwrap().faces.contains(&restricted));
    m.set_cost(restricted, 200);
    let path = q.find(&m, a, b).unwrap();
    assert!(!path.faces.contains(&restricted));
    verify_floor(&m, &path);
    assert_eq!(
        q.find_with(
            &m,
            a,
            b,
            QueryOptions {
                max_visited: 2,
                ..Default::default()
            }
        )
        .unwrap_err(),
        NavError::VisitLimit
    );
    assert_eq!(q.visited(), 2);
    assert_eq!(
        q.find_with(
            &m,
            a,
            b,
            QueryOptions {
                min_portal_width: 1.1,
                ..Default::default()
            }
        )
        .unwrap_err(),
        NavError::NoRoute
    );
    assert!(q.find(&m, a, b).is_ok());
    assert_eq!(
        q.find(&m, Vec3::NAN, b).unwrap_err(),
        NavError::InvalidQuery
    );
    assert_eq!(
        q.find(&m, a, Vec3::NEG_X).unwrap_err(),
        NavError::GoalOutside
    );
    assert_eq!(
        q.find(&m, a + Vec3::Y * 4., b).unwrap_err(),
        NavError::StartOutside
    );
    assert_eq!(q.visited(), 0);
}

#[test]
fn importer_rejects_bad_topology_and_reports_filtering() {
    let points = [
        Vec3::ZERO,
        Vec3::Z,
        Vec3::X,
        Vec3::Y,
        vec3(-1., 0., 0.),
        vec3(-2., 0., 0.),
    ];
    let bake = |faces: &[[u32; 3]]| NavMesh::bake(&points, faces, Default::default());
    assert!(matches!(
        bake(&[[0, 1, 9]]),
        Err(NavError::MissingVertex {
            triangle: 0,
            vertex: 9
        })
    ));
    assert!(matches!(
        bake(&[[0, 1, 2], [0, 1, 2]]),
        Err(NavError::OverlappingFaces { .. })
    ));
    assert!(matches!(
        bake(&[[0, 1, 2], [1, 0, 4], [1, 0, 5]]),
        Err(NavError::NonManifoldEdge { .. })
    ));
    assert_eq!(bake(&[[0, 2, 1]]).unwrap_err(), NavError::NoWalkableFaces);
    let m = bake(&[[0, 0, 0], [1, 0, 2], [0, 1, 3], [0, 1, 2]]).unwrap();
    assert_eq!(m.source_triangle(0), Some(3));
    assert_eq!(
        m.report(),
        BakeReport {
            accepted: 1,
            degenerate: 1,
            back_faces: 1,
            steep: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        NavMesh::bake(&[Vec3::NAN], &[], Default::default()).unwrap_err(),
        NavError::InvalidVertex(0)
    );
    assert!(
        NavMesh::bake(
            &points,
            &[[0, 2, 1]],
            BakeSettings {
                two_sided: true,
                ..Default::default()
            }
        )
        .is_ok()
    );
    for slope in [90., -1., f32::INFINITY, f32::NAN] {
        assert_eq!(
            NavMesh::bake(
                &points,
                &[[0, 1, 2]],
                BakeSettings {
                    max_slope_degrees: slope,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            NavError::InvalidBakeSettings
        );
    }
}

#[test]
fn snapped_seams_join_only_matching_endpoints() {
    let pts = [
        Vec3::ZERO,
        Vec3::Z,
        Vec3::X,
        vec3(1.00003, 0., 0.),
        vec3(-0., 0., 1.00004),
        vec3(1., 0., 1.),
    ];
    let f = [[0, 1, 2], [3, 4, 5]];
    let map = NavMesh::bake(&pts, &f, Default::default()).unwrap();
    assert_eq!(map.neighbors(0).count(), 0);
    let map = NavMesh::bake(
        &pts,
        &f,
        BakeSettings {
            snap: 0.001,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(map.neighbors(0).collect::<Vec<_>>(), [1]);
    assert_eq!(map.report().welded_vertices, 2);
    assert_eq!(map.report().connected_edges, 1);
}

#[test]
fn visits_local_region_without_rescanning_large_tile() {
    let m = flat(128, 128);
    let mut q = NavQuery::default();
    for i in 1..100 {
        let x = i as f32;
        let p = q
            .find(&m, vec3(x + 0.1, 0., x + 0.4), vec3(x + 2.6, 0., x + 2.3))
            .unwrap();
        assert!(p.visited < 60);
        verify_floor(&m, &p);
    }
}
