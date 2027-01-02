use super::*;
use crate::physics2d::rapier::prelude as r;

const SPACE: BodySpace = BodySpace::Planar;
const STAGE: TickStage = TickStage::Physics2d;

fn vector(v: Vec3) -> r::Vector {
    r::Vector::new(v.x, v.y)
}
fn vec3_of(v: r::Vector) -> Vec3 {
    Vec3::new(v.x, v.y, 0.)
}
fn angular(v: Vec3) -> f32 {
    v.z
}
fn cuboid(half: Vec3) -> r::SharedShape {
    r::SharedShape::cuboid(half.x, half.y)
}
fn cylinder(half: Vec3) -> r::SharedShape {
    cuboid(half)
}
fn custom(
    kind: BodyShape,
    points: Vec<r::Vector>,
    _: &[[u32; 3]],
    _: bool,
) -> Option<r::SharedShape> {
    (kind == BodyShape::Hull)
        .then(|| r::SharedShape::convex_hull(&points))
        .flatten()
}
fn pose(t: Transform) -> r::Pose {
    r::Pose::new(vector(t.translation), t.rotation.to_scaled_axis().z)
}

fn read(rb: &r::RigidBody, global: &mut Transform) -> Velocity {
    let p = rb.translation();
    global.translation.x = p.x;
    global.translation.y = p.y;
    global.rotation = Quat::from_rotation_z(rb.rotation().angle());
    let v = rb.linvel();
    Velocity {
        linear: Vec3::new(v.x, v.y, 0.),
        angular: Vec3::Z * rb.angvel(),
    }
}
/// Terrains belong to the 3D world.
fn ground(_: &crate::scene::Terrain, _: ColliderGeometry, _: Vec3) -> Option<r::SharedShape> {
    None
}
fn bound_shape(
    w: &World,
    entity: Entity,
    settings: &Body,
    sample: common::Sample,
) -> (r::SharedShape, bool) {
    let g = sample.geometry;
    if sample.terrain.is_none() {
        return (solid(w, entity, g, sample.global.scale), true);
    }
    let layer = w.get::<SceneTileMap>(entity).expect("sampled terrain");
    if layer.solids.is_empty() {
        // A compound cannot be empty. A disabled handle lets us paint the
        // first cell without replacing the body or its collision identity.
        return (r::SharedShape::cuboid(0.5, 0.5), false);
    }
    let parts = layer
        .solids
        .iter()
        .map(|&rect| {
            let part = layer.box_geometry(rect, sample.global.scale, settings.offset);
            (
                r::Pose::new(vector(part.center - g.center), 0.),
                cuboid(part.size * 0.5),
            )
        })
        .collect();
    (r::SharedShape::compound(parts), true)
}
const BALL: r::JointAxesMask = r::JointAxesMask::LOCKED_REVOLUTE_AXES;
fn pivot(point: Vec3, axis: Vec3) -> r::Pose {
    // A hinge turns around Z, so its frame needs no direction.
    let flat = axis.truncate();
    let angle = if flat.length() > 1e-4 {
        flat.to_angle()
    } else {
        0.
    };
    r::Pose::new(vector(point), angle)
}
fn turn(relative: &r::Pose) -> f32 {
    relative.rotation.angle()
}
fn tension(impulses: &r::SpatialVector) -> f32 {
    impulses[0] * impulses[0] + impulses[1] * impulses[1]
}
include!("solver.rs");
/// Water belongs to the 3D world.
fn float(_: &World, _: &mut r::PhysicsWorld, _: &[Item]) {}
fn drive_cars(_: &mut World, _: &mut r::PhysicsWorld, _: &[Item]) {}
include!("planar_motion.rs");
