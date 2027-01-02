//! The visible stairs, ramp and path search use the same level coordinates.
use rnkit_game::{
    bevy::math::{Quat, UVec2},
    physics3d::{FixedWorld, rapier::prelude::ColliderBuilder},
    prelude::*,
};

pub const ENTRY: Vec3 = vec3(0., 0., 16.);
pub const GATE: Vec3 = vec3(0., 3.6, -29.);
pub const GUARDS: [Vec3; 4] = [
    vec3(-2.8, 0., 2.3),
    vec3(3.2, 0., -2.7),
    vec3(0., 2., -13.),
    vec3(0., 3.6, -24.5),
];
pub const ARCHES: [(f32, f32, f32); 3] = [(11., 0., 1.15), (-5., 0., 1.), (-18.6, 3.6, 1.27)];
pub const TREES: [(f32, f32, f32, f32); 9] = [
    (-5.6, 0., 13., 1.19),
    (6.7, 0., 11.7, 1.04),
    (-8., 0., 2.7, 0.95),
    (8., 0., -1.4, 1.22),
    (-6.7, 0., -5., 0.89),
    (6.2, 2., -12.7, 0.94),
    (-7.8, 3.6, -21., 1.3),
    (8.4, 3.6, -25.5, 1.22),
    (-6., 3.6, -30., 0.83),
];

pub struct Floor {
    pub x: f32,
    pub z: f32,
    pub top: f32,
    pub width: f32,
    pub depth: f32,
    pub angle: f32,
}
impl Floor {
    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_x(self.angle)
    }
    pub fn at(&self) -> Vec3 {
        vec3(self.x, self.top, self.z)
    }
    fn contains(&self, x: f32, z: f32) -> bool {
        (x - self.x).abs() <= self.width * 0.5
            && (z - self.z).abs() <= self.depth * self.angle.cos() * 0.5 + 0.001
    }
}
pub struct Court {
    pub floors: Vec<Floor>,
    pub space: FixedWorld,
    pub grid: NavGrid,
}
const ORIGIN: Vec2 = vec2(-12., -33.);
const CELL: f32 = 0.5;
impl Court {
    pub fn cell(&self, position: Vec3) -> Option<UVec2> {
        self.grid.locate(vec2(position.x, position.z), ORIGIN, CELL)
    }
    pub fn point(c: UVec2) -> Vec3 {
        let q = NavGrid::center(c, ORIGIN, CELL);
        vec3(q.x, 0., q.y)
    }
    pub fn new() -> Self {
        let mut floors = Vec::new();
        let mut slab = |z, top, width, depth, angle| {
            floors.push(Floor {
                x: 0.,
                z,
                top,
                width,
                depth,
                angle,
            })
        };
        // Two gardens, a narrow bridge, a sloped approach and eight risers.
        slab(14.5, 0., 18., 9., 0.);
        slab(7.5, 0., 6.4, 5., 0.);
        slab(0., 0., 20., 10., 0.);
        slab(-8.5, 1., 7., 53_f32.sqrt(), (2_f32 / 7.).atan());
        slab(-13., 2., 16., 2., 0.);
        for i in 0..8 {
            slab(-14.25 - 0.5 * i as f32, 2.2 + 0.2 * i as f32, 8., 0.5, 0.);
        }
        slab(-25., 3.6, 20., 14., 0.);
        let mut shapes = Vec::new();
        for (id, f) in floors.iter().enumerate() {
            let center = f.at() - f.rotation() * Vec3::Y * 0.4;
            shapes.push(
                ColliderBuilder::cuboid(f.width * 0.5, 0.4, f.depth * 0.5)
                    .translation(center)
                    .rotation(Vec3::X * f.angle)
                    .user_data(id as u128 + 1)
                    .build(),
            );
        }
        let mut grid = NavGrid::new(48, 106).unwrap();
        let mut obstacles = Vec::new();
        for (x, y, z, scale) in TREES {
            let radius = scale * 0.49;
            shapes.push(
                ColliderBuilder::cylinder(1.6, radius)
                    .translation(vec3(x, y + 1.6, z))
                    .build(),
            );
            obstacles.push((vec2(x, z), radius));
        }
        for (z, y, k) in ARCHES {
            for side in [-1., 1.] {
                let x = side * 2.55 * k;
                shapes.push(
                    ColliderBuilder::cylinder(2.45 * k, 0.31 * k)
                        .translation(vec3(x, y + 2.45 * k, z))
                        .build(),
                );
                obstacles.push((vec2(x, z), 0.31 * k));
            }
        }
        for side in [-1., 1.] {
            for (z, w, length, height) in [
                (7.5, 3.17, 5., 0.54),
                (-8.5, 3.52, 7., 1.55),
                (-16., 4.03, 4., 3.),
            ] {
                shapes.push(FixedWorld::block(
                    101,
                    vec3(side * w, height, z),
                    vec3(0.16, 2.9, length),
                ));
            }
        }
        for y in 0..grid.size().y {
            for x in 0..grid.size().x {
                let c = UVec2::new(x, y);
                let p = Self::point(c);
                let safe = floors
                    .iter()
                    .any(|f| f.contains(p.x, p.z) && p.x.abs() < f.width * 0.5 - 0.58)
                    && obstacles
                        .iter()
                        .all(|(q, r)| q.distance(vec2(p.x, p.z)) > r + 0.61);
                if !safe {
                    grid.set(c, 0);
                }
            }
        }
        Self {
            floors,
            space: FixedWorld::new(shapes),
            grid,
        }
    }
}
