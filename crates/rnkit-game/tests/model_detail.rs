//! Lighter versions of real shapes keep their outline and tell their error.
#![cfg(all(feature = "3d", feature = "window"))]

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use rnkit_game::assets::lighter_meshes;

fn parts(mesh: &Mesh) -> (Vec<[f32; 3]>, Vec<u32>) {
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let indices = mesh.indices().unwrap().iter().map(|i| i as u32).collect();
    (positions.as_float3().unwrap().to_vec(), indices)
}
fn point(p: [f32; 3]) -> [i32; 3] {
    p.map(|v| (v * 1e4).round() as i32)
}
/// How many triangles meet at each edge.
fn edges(positions: &[[f32; 3]], indices: &[u32]) -> HashMap<[[i32; 3]; 2], usize> {
    let mut result = HashMap::default();
    for t in indices.chunks_exact(3) {
        for i in 0..3 {
            let mut edge = [t[i], t[(i + 1) % 3]].map(|v| point(positions[v as usize]));
            edge.sort_unstable();
            *result.entry(edge).or_default() += 1;
        }
    }
    result
}

#[test]
fn a_ball_stays_closed_and_the_error_is_true() {
    let ball: Mesh = Sphere::new(1.).mesh().uv(96, 48);
    let (positions, indices) = parts(&ball);
    let levels = lighter_meshes(&positions, &indices);
    assert!(levels.len() >= 6, "{}", levels.len());
    let mut count = indices.len();
    for level in &levels {
        assert!(level.indices.len() * 10 <= count * 6, "about half");
        count = level.indices.len();
        assert!(
            edges(&positions, &level.indices).values().all(|n| *n == 2),
            "closed"
        );
        let mut deepest = 0_f32;
        for t in level.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|v| Vec3::from(positions[v as usize]));
            let normal = (b - a).cross(c - a);
            assert!(normal.dot(a + b + c) > 0., "faces outwards");
            for i in 0..=8 {
                for k in 0..=8 - i {
                    let p = a + (b - a) * (i as f32 / 8.) + (c - a) * (k as f32 / 8.);
                    deepest = deepest.max(1. - p.length());
                }
            }
        }
        assert!(
            level.error <= deepest * 1.3 + 1e-3 && level.error > deepest * 0.6,
            "{} {deepest}",
            level.error
        );
    }
    assert!(
        levels[0].error < 0.005 && levels[3].error < 0.05,
        "{:?}",
        levels.iter().map(|l| l.error).collect::<Vec<_>>()
    );
}

#[test]
fn flat_ground_costs_nothing_and_keeps_its_outline() {
    let side = 40_u32;
    let positions: Vec<_> = (0..=side)
        .flat_map(|z| (0..=side).map(move |x| [x as f32, 0., z as f32]))
        .collect();
    let indices: Vec<_> = (0..side)
        .flat_map(|z| (0..side).map(move |x| z * (side + 1) + x))
        .flat_map(|a| [a, a + side + 1, a + 1, a + 1, a + side + 1, a + side + 2])
        .collect();
    let levels = lighter_meshes(&positions, &indices);
    let last = levels.last().unwrap();
    assert!(
        last.indices.len() / 3 < 130 && last.error < 1e-4,
        "{}",
        last.error
    );
    let area: f32 = last
        .indices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|v| Vec3::from(positions[v as usize]));
            let cross = (b - a).cross(c - a);
            assert!(cross.y > 0.);
            cross.length() * 0.5
        })
        .sum();
    assert!((area - 1600.).abs() < 0.1, "{area}");
}

#[test]
fn seams_of_a_texture_stay_together() {
    // Two halves of a sheet with other vertices along the middle.
    let half = |from: u32, base: u32| -> (Vec<[f32; 3]>, Vec<u32>) {
        let points = (0..=20)
            .flat_map(|z| {
                (0..=20)
                    .map(move |x| [(from + x) as f32, ((x + from) as f32 * 0.3).sin(), z as f32])
            })
            .collect();
        let ids = (0..20)
            .flat_map(|z| (0..20).map(move |x| base + z * 21 + x))
            .flat_map(|a| [a, a + 21, a + 1, a + 1, a + 21, a + 22])
            .collect();
        (points, ids)
    };
    let (mut positions, mut indices) = half(0, 0);
    let (more, ids) = half(20, 441);
    positions.extend(more);
    indices.extend(ids);
    let levels = lighter_meshes(&positions, &indices);
    assert!(levels.len() >= 3);
    for level in &levels {
        for t in level.indices.chunks_exact(3) {
            let sides = t.iter().filter(|v| **v < 441).count();
            assert!(sides == 0 || sides == 3, "no triangle mixes both textures");
        }
        // The middle has no gap: each of its edges has both sides.
        for (edge, count) in edges(&positions, &level.indices) {
            let x = edge.map(|p| p[0]);
            assert!(x != [200_000; 2] || count == 2);
        }
    }
}

#[test]
fn odd_input_is_refused_or_left_alone() {
    assert!(lighter_meshes(&[], &[]).is_empty());
    assert!(lighter_meshes(&[[f32::NAN; 3]; 3], &[0, 1, 2]).is_empty());
    assert!(lighter_meshes(&[[0.; 3]; 3], &[0, 1, 9]).is_empty());
    assert!(lighter_meshes(&[[0.; 3]; 300], &(0..300).collect::<Vec<_>>()).is_empty());
    let (positions, indices) = parts(&Cuboid::default().into());
    assert!(
        lighter_meshes(&positions, &indices).is_empty(),
        "light already"
    );
    // The same input always gives the same result.
    let (positions, indices) = parts(&Torus::new(0.5, 1.).mesh().into());
    let run = || lighter_meshes(&positions, &indices);
    assert_eq!(run(), run());
}

#[test]
#[ignore = "timing on the release profile"]
fn cost_of_simplifying() {
    for n in [64, 128, 224] {
        let (positions, indices) = parts(&Sphere::new(1.).mesh().uv(n * 2, n));
        let start = std::time::Instant::now();
        let levels = lighter_meshes(&positions, &indices);
        println!(
            "SIMPLIFY {} triangles into {} versions in {:.1?}",
            indices.len() / 3,
            levels.len(),
            start.elapsed()
        );
    }
}
