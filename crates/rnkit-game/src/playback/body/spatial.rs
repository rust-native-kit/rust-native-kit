use super::*;
use crate::physics3d::rapier::prelude as r;

const SPACE: BodySpace = BodySpace::Spatial;
const STAGE: TickStage = TickStage::Physics3d;

fn vector(v: Vec3) -> r::Vector {
    r::Vector::new(v.x, v.y, v.z)
}
fn vec3_of(v: r::Vector) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}
fn angular(v: Vec3) -> r::Vector {
    vector(v)
}
fn cuboid(half: Vec3) -> r::SharedShape {
    r::SharedShape::cuboid(half.x, half.y, half.z)
}
fn pose(t: Transform) -> r::Pose {
    let q = t.rotation;
    r::Pose::from_parts(
        vector(t.translation),
        r::Rotation::from_xyzw(q.x, q.y, q.z, q.w),
    )
}
fn read(rb: &r::RigidBody, global: &mut Transform) -> Velocity {
    let point = |v: r::Vector| Vec3::new(v.x, v.y, v.z);
    let q = rb.rotation();
    global.translation = point(rb.translation());
    global.rotation = Quat::from_xyzw(q.x, q.y, q.z, q.w);
    Velocity {
        linear: point(rb.linvel()),
        angular: point(rb.angvel()),
    }
}
fn cylinder(half: Vec3) -> r::SharedShape {
    r::SharedShape::cylinder(half.y, half.x)
}
fn custom(
    kind: BodyShape,
    points: Vec<r::Vector>,
    triangles: &[[u32; 3]],
    flip: bool,
) -> Option<r::SharedShape> {
    if kind == BodyShape::Hull {
        return r::SharedShape::convex_hull(&points);
    }
    let triangles = triangles
        .iter()
        .map(|&[a, b, c]| if flip { [a, c, b] } else { [a, b, c] })
        .collect();
    // Without this, a ball rolling over a flat floor bumps into the edges
    // between its triangles.
    let flags = r::TriMeshFlags::FIX_INTERNAL_EDGES;
    r::SharedShape::trimesh_with_flags(points, triangles, flags).ok()
}
/// A grid of heights, which collides much faster than its triangles.
fn ground(
    terrain: &crate::scene::Terrain,
    g: ColliderGeometry,
    scale: Vec3,
) -> Option<r::SharedShape> {
    let side = terrain.side();
    let middle = g.center.y;
    // By columns along Z. Mirroring turns the grid around.
    let mut heights = Vec::with_capacity(side * side);
    let turn = |i: usize, flip: bool| if flip { side - 1 - i } else { i };
    for x in 0..side {
        for z in 0..side {
            let y = terrain.vertex_height(turn(x, scale.x < 0.), turn(z, scale.z < 0.));
            heights.push(y * scale.y - middle);
        }
    }
    let heights = r::Array2::new(side, side, heights);
    let size = Vec3::new(
        terrain.size() * scale.x.abs(),
        1.,
        terrain.size() * scale.z.abs(),
    );
    let mut field = r::HeightField::new(heights, vector(size));
    if (scale.x < 0.) != (scale.z < 0.) {
        // Mirrored along one axis, the two triangles of a cell share the
        // other diagonal.
        for i in 0..side - 1 {
            for j in 0..side - 1 {
                field.set_cell_status(i, j, r::HeightFieldCellStatus::ZIGZAG_SUBDIVISION);
            }
        }
    }
    Some(r::SharedShape::new(field))
}
fn bound_shape(
    w: &World,
    entity: Entity,
    _: &Body,
    sample: common::Sample,
) -> (r::SharedShape, bool) {
    (solid(w, entity, sample.geometry, sample.global.scale), true)
}
const BALL: r::JointAxesMask = r::JointAxesMask::LOCKED_SPHERICAL_AXES;
/// The free or turning direction of a joint is the X axis of its frame.
fn pivot(point: Vec3, axis: Vec3) -> r::Pose {
    let q = Quat::from_rotation_arc(Vec3::X, axis);
    r::Pose::from_parts(vector(point), r::Rotation::from_xyzw(q.x, q.y, q.z, q.w))
}
fn turn(relative: &r::Pose) -> f32 {
    let q = relative.rotation;
    let angle = 2. * q.x.atan2(q.w);
    // The two signs of a quaternion are the same turn.
    angle - std::f32::consts::TAU * (angle / std::f32::consts::TAU).round()
}
fn tension(impulses: &r::SpatialVector) -> f32 {
    impulses[0] * impulses[0] + impulses[1] * impulses[1] + impulses[2] * impulses[2]
}
include!("solver.rs");
include!("float.rs");
include!("car.rs");
include!("spatial_motion.rs");

/// Fixed solids near an area, sampled from the side for walkable ground.
pub(in crate::playback) struct Columns {
    items: Vec<(r::SharedShape, r::Pose, r::Aabb, bool)>,
}
impl Columns {
    pub fn new(volumes: &[floor::Volume], min: Vec2, max: Vec2) -> Self {
        let items = volumes
            .iter()
            .filter_map(|v| {
                let at = v.origin + v.rotation * v.shape.center;
                let place = pose(Transform::from_translation(at).with_rotation(v.rotation));
                let thin = v.shape.shape == BodyShape::Mesh;
                let points = matches!(v.shape.shape, BodyShape::Hull | BodyShape::Mesh)
                    .then_some(v.mesh.as_ref())
                    .flatten()
                    .and_then(|(mesh, scale)| {
                        let points = mesh
                            .points
                            .iter()
                            .map(|p| vector(*p * *scale - v.shape.center))
                            .collect();
                        let flip = scale.x * scale.y * scale.z < 0.;
                        custom(v.shape.shape, points, &mesh.triangles, flip)
                    });
                let points = points.or_else(|| {
                    let (terrain, scale) = v.terrain.as_ref()?;
                    ground(&terrain.0, v.shape, *scale)
                });
                let solid = points.unwrap_or_else(|| shape(v.shape));
                let bounds = solid.compute_aabb(&place);
                let near = bounds.mins.x <= max.x
                    && bounds.maxs.x >= min.x
                    && bounds.mins.z <= max.y
                    && bounds.maxs.z >= min.y;
                near.then_some((solid, place, bounds, thin))
            })
            .collect();
        Self { items }
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn sample(&mut self, at: Vec2, out: &mut Vec<crate::navigation::Span>) {
        use crate::navigation::Span;
        for (solid, place, bounds, thin) in &self.items {
            if at.x < bounds.mins.x
                || at.x > bounds.maxs.x
                || at.y < bounds.mins.z
                || at.y > bounds.maxs.z
            {
                continue;
            }
            let (low, high) = (bounds.mins.y - 1., bounds.maxs.y + 1.);
            let cast = |from: f32, way: f32| {
                let ray = r::Ray::new(vector(Vec3::new(at.x, from, at.y)), vector(Vec3::Y * way));
                let hit = solid.cast_ray_and_get_normal(place, &ray, high - low, false)?;
                let normal = Vec3::new(hit.normal.x, hit.normal.y, hit.normal.z);
                Some((from + way * hit.time_of_impact, normal))
            };
            if !thin {
                if let (Some((top, normal)), Some((bottom, _))) = (cast(high, -1.), cast(low, 1.)) {
                    out.push(Span {
                        bottom,
                        top,
                        normal,
                    });
                }
                continue;
            }
            // Each triangle below another is a level of its own.
            let mut from = high;
            for _ in 0..32 {
                let Some((top, normal)) = cast(from, -1.) else {
                    break;
                };
                out.push(Span {
                    bottom: top - 0.01,
                    top,
                    normal: if normal.y < 0. { -normal } else { normal },
                });
                from = top - 0.02;
            }
        }
    }
}

/// The first solid below a point. Characters do not carry each other's feet.
pub(super) fn surface_below(
    w: &World,
    from: Vec3,
    depth: f32,
    skip: impl Fn(NodeId) -> bool,
) -> Option<Surface> {
    let sim = &w.get_resource::<Solver>()?.physics;
    let solid = |_: r::ColliderHandle, collider: &r::Collider| {
        collider
            .parent()
            .is_some_and(|id| sim.bodies[id].is_enabled())
            && !skip(NodeId(collider.user_data as u64))
    };
    let filter = r::QueryFilter::default()
        .exclude_sensors()
        .predicate(&solid);
    let ray = r::Ray::new(vector(from), vector(Vec3::NEG_Y));
    let (id, hit) = sim
        .query_pipeline_with_filter(filter)
        .cast_ray_and_get_normal(&ray, depth, true)?;
    let normal = vec3_of(hit.normal);
    Some(Surface {
        node: NodeId(sim.colliders[id].user_data as u64),
        point: from - Vec3::Y * hit.time_of_impact,
        // One side of a mesh reports the way it was built.
        normal: if normal.y < 0. { -normal } else { normal },
    })
}
