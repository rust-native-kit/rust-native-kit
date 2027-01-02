//! Baked, layered Y-up walking surfaces. Geometry is immutable and shared.
//! Dynamic travel costs and blocked areas are owned by the particular map.
use glam::{DVec2, DVec3, Vec3};
use std::{fmt, sync::Arc};

mod bake;
mod floor;
mod index;
mod path;
pub use floor::FloorRect;
pub use path::{MeshPath, MeshRoute, NavQuery, QueryOptions};

const NONE: u32 = u32::MAX;
/// Per tile. Split very large worlds before importing geometry.
pub const MAX_TRIANGLES: usize = 262_144;
pub const MAX_VERTICES: usize = MAX_TRIANGLES * 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakeSettings {
    /// Inclination from horizontal. Must be finite and in [0, 90).
    pub max_slope_degrees: f32,
    /// Round source coordinates to a grid before joining equal vertices.
    /// Use zero to keep the original positions. In world units.
    pub snap: f32,
    /// By default only triangles whose normal points up are walkable.
    pub two_sided: bool,
}
impl Default for BakeSettings {
    fn default() -> Self {
        Self {
            max_slope_degrees: 45.,
            snap: 0.,
            two_sided: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BakeReport {
    pub accepted: usize,
    pub degenerate: usize,
    pub back_faces: usize,
    pub steep: usize,
    pub connected_edges: usize,
    pub welded_vertices: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavError {
    InvalidBakeSettings,
    InvalidFloor,
    InvalidObstacle(usize),
    FloorLimit,
    TooLarge,
    InvalidVertex(usize),
    MissingVertex { triangle: usize, vertex: u32 },
    NonManifoldEdge { triangle: usize },
    OverlappingFaces { triangle: usize },
    NoWalkableFaces,
    InvalidQuery,
    StartOutside,
    GoalOutside,
    NoRoute,
    VisitLimit,
}
impl fmt::Display for NavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use NavError::*;
        match *self {
            InvalidFloor => f.write_str(
                "Choose a finite floor with positive width and depth and a nonnegative radius",
            ),
            InvalidObstacle(i) => write!(f, "Floor obstacle {i} needs finite, increasing bounds"),
            FloorLimit => {
                f.write_str("Split the floor into smaller areas or combine overlapping obstacles")
            }
            InvalidBakeSettings => {
                f.write_str("Expected a slope in [0, 90) degrees and a nonnegative snap interval")
            }
            TooLarge => write!(
                f,
                "At most {MAX_TRIANGLES} triangles and {MAX_VERTICES} vertices per navigation mesh"
            ),
            InvalidVertex(index) => write!(f, "Navigation vertex {index} must be finite"),
            MissingVertex { triangle, vertex } => write!(
                f,
                "Navigation triangle {triangle} references missing vertex {vertex}"
            ),
            NonManifoldEdge { triangle } => write!(
                f,
                "More than two walkable faces share an edge at triangle {triangle}"
            ),
            OverlappingFaces { triangle } => write!(
                f,
                "Walkable faces occupy the same side of an edge at triangle {triangle}"
            ),
            NoWalkableFaces => f.write_str("No walkable triangle after filtering the source mesh"),
            InvalidQuery => f.write_str("Invalid navigation endpoint or query limits"),
            StartOutside => f.write_str("Start is outside the walkable mesh"),
            GoalOutside => f.write_str("Goal is outside the walkable mesh"),
            NoRoute => f.write_str("No connected walkable corridor between endpoints"),
            VisitLimit => f.write_str("Navigation visit limit reached"),
        }
    }
}
impl std::error::Error for NavError {}

/// Index into the *baked* faces, with position on that face's plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    pub face: u32,
    pub position: Vec3,
}

#[derive(Debug)]
struct Face {
    /// Counterclockwise in (x,z). Edge i leads from i to (i+1)%3.
    vertices: [u32; 3],
    neighbors: [u32; 3],
    source: u32,
    center: Vec3,
}
#[derive(Debug)]
struct Surface {
    vertices: Vec<Vec3>,
    faces: Vec<Face>,
    report: BakeReport,
    index: index::Index,
}
impl Surface {
    fn points(&self, face: u32) -> [Vec3; 3] {
        self.faces[face as usize]
            .vertices
            .map(|i| self.vertices[i as usize])
    }
}

/// A mesh clone shares the surface acceleration structure but can set its
/// own costs. Mutating a clone invalidates paths only on that clone.
#[derive(Clone, Debug)]
pub struct NavMesh {
    surface: Arc<Surface>,
    /// A generated flat floor can prefer a clear direct segment until costs change.
    plain_floor: bool,
    cost: Vec<u16>,
    revision: Arc<()>,
    generation: u64,
}
impl NavMesh {
    pub fn face_count(&self) -> usize {
        self.surface.faces.len()
    }
    pub fn report(&self) -> BakeReport {
        self.surface.report
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn source_triangle(&self, face: u32) -> Option<u32> {
        Some(self.surface.faces.get(face as usize)?.source)
    }
    pub fn triangle(&self, face: u32) -> Option<[Vec3; 3]> {
        self.surface
            .faces
            .get(face as usize)
            .map(|_| self.surface.points(face))
    }
    pub fn neighbors(&self, face: u32) -> impl Iterator<Item = u32> + '_ {
        self.surface
            .faces
            .get(face as usize)
            .into_iter()
            .flat_map(|t| t.neighbors)
            .filter(|&n| n != NONE)
    }
    /// Exposed edges of traversable triangles. Interior seams between
    /// walkable faces are skipped, including seams where costs differ.
    pub fn boundary_edges(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        self.surface
            .faces
            .iter()
            .enumerate()
            .flat_map(move |(index, face)| {
                (0..3).filter_map(move |edge| {
                    let other = face.neighbors[edge];
                    if self.cost[index] == 0 || (other != NONE && self.cost[other as usize] != 0) {
                        return None;
                    }
                    Some(
                        [edge, (edge + 1) % 3]
                            .map(|i| self.surface.vertices[face.vertices[i] as usize]),
                    )
                })
            })
    }
    /// Zero is blocked. Higher weights discourage crossing this face.
    pub fn set_cost(&mut self, face: u32, cost: u16) -> bool {
        let Some(slot) = self.cost.get_mut(face as usize) else {
            return false;
        };
        if *slot != cost {
            *slot = cost;
            self.plain_floor = false;
            self.generation = self.generation.wrapping_add(1);
            Arc::make_mut(&mut self.revision);
        }
        true
    }
    pub fn cost(&self, face: u32) -> Option<u16> {
        self.cost.get(face as usize).copied()
    }

    /// Find the closest unblocked floor above or below this XZ position.
    /// Equal distances prefer the lower baked face index. This never snaps
    /// across a gap or through a wall to a nearby horizontal point.
    pub fn project(&self, position: Vec3, height_tolerance: f32) -> Option<SurfacePoint> {
        if !position.is_finite() || !height_tolerance.is_finite() || height_tolerance < 0. {
            return None;
        }
        let p = xz(position);
        let mut vertical = f64::from(height_tolerance);
        let mut best = NONE;
        let mut height = 0.;
        self.surface
            .index
            .visit(position, height_tolerance, |face| {
                if self.cost[face as usize] == 0 {
                    return;
                }
                let points = self.surface.points(face);
                let [a, b, c] = points.map(xz);
                let denom = area(a, b, c);
                let weights = [area(b, c, p), area(c, a, p), area(a, b, p)];
                if weights.iter().any(|w| *w < -denom * 1e-12) {
                    return;
                }
                let y = f64::from(points[0].y)
                    + (weights[1] * (f64::from(points[1].y) - f64::from(points[0].y))
                        + weights[2] * (f64::from(points[2].y) - f64::from(points[0].y)))
                        / denom;
                let delta = (y - f64::from(position.y)).abs();
                if delta < vertical || (delta == vertical && face < best) {
                    best = face;
                    vertical = delta;
                    height = y as f32;
                }
            });
        (best != NONE).then_some(SurfacePoint {
            face: best,
            position: Vec3::new(position.x, height, position.z),
        })
    }
}
fn xz(p: Vec3) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.z))
}
fn area(a: DVec2, b: DVec2, c: DVec2) -> f64 {
    (b - a).perp_dot(c - a)
}
fn mean([a, b, c]: [Vec3; 3]) -> Vec3 {
    ((DVec3::from(a) + DVec3::from(b) + DVec3::from(c)) / 3.).as_vec3()
}
