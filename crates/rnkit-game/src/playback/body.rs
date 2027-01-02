//! Authored body state and collision delivery. Only scenes with bodies
//! install a solver. The Rapier plugin for standalone games remains separate.
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
use super::character::CameraTracks;
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
use super::{cutscene, talker, vehicle};
/// The scene has a vehicle.
#[derive(Resource)]
pub(super) struct HasCars;
use super::*;
use crate::scene::{
    Body, BodyKind, BodyShape, BodySpace, Collider, CollisionMesh, Joint, SceneError,
};
use parts::ColliderPart;
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
pub(super) mod climb;
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
mod common;
#[cfg_attr(
    not(any(feature = "physics2d", feature = "physics3d")),
    allow(dead_code)
)]
mod parts;
#[cfg(feature = "physics2d")]
mod planar;
#[cfg(feature = "physics3d")]
mod spatial;
#[cfg(all(
    not(target_family = "wasm"),
    any(feature = "physics2d", feature = "physics3d")
))]
mod workers;

/// One contact transition from the most recent fixed tick. IDs are ordered
/// by node ID, independent of collider allocation or which body moved first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Collision {
    pub a: NodeId,
    pub b: NodeId,
    pub started: bool,
    pub sensor: bool,
}
impl Collision {
    pub fn other(self, id: NodeId) -> Option<NodeId> {
        if id == self.a {
            Some(self.b)
        } else if id == self.b {
            Some(self.a)
        } else {
            None
        }
    }
}

/// A solid below a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub node: NodeId,
    pub point: Vec3,
    pub normal: Vec3,
}

/// A point where a body touches another one, after the most recent tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint {
    pub other: NodeId,
    /// World position. In 2D, on the plane of this body.
    pub point: Vec3,
    /// Unit vector from the other body towards this one. It points up when
    /// this body stands on something.
    pub normal: Vec3,
    /// Overlap in meters.
    pub depth: f32,
    /// How hard the two were pushed apart in the last solver step, in N·s.
    /// Zero for kinematic and fixed bodies that nothing presses on.
    pub impulse: f32,
}
/// Resting bodies keep a tiny gap or overlap.
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
const TOUCHING: f32 = 0.005;

/// Aggregate data for the most recent fixed tick. No scene scan is needed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneBodyStats {
    pub planar: usize,
    pub spatial: usize,
    pub characters: usize,
    pub sleeping: usize,
    pub invalid: usize,
    /// Transitions since the start of this session, including overflow.
    pub transitions: u64,
    /// Transitions omitted from per-tick buffers over the entire session.
    pub dropped: u64,
}

/// Available during AfterPhysics, and through ScenePlayer after step().
/// Check dropped when a very dense scene exceeds the buffer for one tick.
#[derive(Resource, Default)]
pub struct SceneCollisions {
    events: Vec<Collision>,
    dropped: usize,
    latest: BTreeMap<NodeId, (u64, Collision)>,
    stats: SceneBodyStats,
    // None when arbitrary ECS systems can change collider inputs.
    pub(super) static_revision: Option<u64>,
}
impl SceneCollisions {
    pub const LIMIT: usize = 4096;
    pub fn events(&self) -> &[Collision] {
        &self.events
    }
    pub fn dropped(&self) -> usize {
        self.dropped
    }
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    fn finish(&mut self, first: usize, completed: u64) {
        if first == self.events.len() {
            return;
        }
        // Store a single sample per authored node. A 10 Hz inspector must
        // still see a transition that occurred on a 120 Hz simulation tick.
        self.events[first..].sort_by_key(|e| (e.a, e.b));
        for &e in &self.events[first..] {
            self.latest.insert(e.a, (completed, e));
            self.latest.insert(e.b, (completed, e));
        }
        if first != 0 {
            self.events.sort_by_key(|e| (e.a, e.b));
        }
    }
    /// Most recent delivered transition and completed tick count, retained
    /// until the next contact on this node or the end of the play session.
    pub fn last(&self, id: NodeId) -> Option<(u64, Collision)> {
        self.latest.get(&id).copied()
    }
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    fn reset(mut contacts: ResMut<Self>) {
        contacts.stats.sleeping = 0;
        contacts.stats.invalid = 0;
        contacts.events.clear();
        contacts.dropped = 0;
    }
}

/// The shape sent to Rapier. Dimensions and center are scaled world units
/// in the body's rotated reference frame. The 2D depth is zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderGeometry {
    pub shape: BodyShape,
    pub center: Vec3,
    pub size: Vec3,
}
impl ColliderGeometry {
    pub fn fit(
        body: &Body,
        primitive: Option<Shape>,
        sprite: Option<&crate::scene::Sprite2D>,
        scale: Vec3,
    ) -> Self {
        Self::fit_with_model(body, primitive, sprite, None, scale)
    }
    /// Fit the embedded model's local bounds before applying node scale.
    /// Explicit collider shapes keep their own size and offset.
    pub fn fit_with_model(
        body: &Body,
        primitive: Option<Shape>,
        sprite: Option<&crate::scene::Sprite2D>,
        model: Option<&crate::scene::Model3D>,
        scale: Vec3,
    ) -> Self {
        let flat = body.space == BodySpace::Planar;
        let mut center = body.offset * scale;
        let mut shape = body.shape;
        let mut size = body.size;
        if shape == BodyShape::Auto {
            size = Vec3::ONE;
            shape = if let Some(sprite) = sprite.filter(|_| flat) {
                let [w, h] = sprite.size();
                size = Vec3::new(w, h, 1.);
                BodyShape::Box
            } else if let Some(model) = model.filter(|_| !flat) {
                if let Some(bounds) = model.bounds {
                    center += Vec3::from_array(bounds.center) * scale;
                    size = Vec3::from_array(bounds.pick_size());
                }
                BodyShape::Box
            } else if matches!(primitive, Some(Shape::Sphere | Shape::Disc)) {
                BodyShape::Ball
            } else {
                BodyShape::Box
            };
        }
        size *= scale.abs();
        if flat {
            center.z = 0.;
        }
        let diameter = if flat { size.x } else { size.x.min(size.z) };
        match shape {
            BodyShape::Ball => size = Vec3::splat(diameter.min(size.y)),
            BodyShape::Cylinder if !flat => size = Vec3::new(diameter, size.y, diameter),
            BodyShape::Capsule => {
                let d = diameter.min(size.y);
                size = Vec3::new(d, size.y, d);
            }
            _ => {}
        }
        if flat {
            size.z = 0.;
        }
        Self {
            shape,
            center,
            size,
        }
    }
}

/// Read-only solver output plus a bounded command slot. An impulse is
/// accumulated in world units and consumed at the next physics stage.
#[derive(Component, Clone, Debug)]
pub struct SceneBody {
    settings: Body,
    velocity: Velocity,
    sleeping: bool,
    impulse: Vec3,
    requested: Option<Velocity>,
    issue: Option<String>,
    geometry: ColliderGeometry,
}
impl SceneBody {
    pub fn settings(&self) -> &Body {
        &self.settings
    }
    pub fn velocity(&self) -> Velocity {
        self.velocity
    }
    pub fn sleeping(&self) -> bool {
        self.sleeping
    }
    pub fn geometry(&self) -> ColliderGeometry {
        self.geometry
    }
    pub fn issue(&self) -> Option<&str> {
        self.issue.as_deref()
    }
    fn check_dynamic(&self) -> Result<(), String> {
        if self.settings.kind != BodyKind::Dynamic {
            return Err("Select a dynamic rigid body.".into());
        }
        Ok(())
    }
    /// Accumulates multiple hits until the next fixed physics stage.
    pub fn apply_impulse(&mut self, world: Vec3) -> Result<(), String> {
        self.check_dynamic()?;
        if self.settings.space == BodySpace::Planar && world.z != 0. {
            return Err("Use XY impulses on a 2D body.".into());
        }
        let total = self.impulse + world;
        if !total.length().is_finite() {
            return Err("Use a finite impulse.".into());
        }
        self.impulse = total;
        Ok(())
    }
    /// Replace the requested world-space velocity. Impulses run afterwards.
    pub fn set_velocity(&mut self, velocity: Velocity) -> Result<(), String> {
        self.check_dynamic()?;
        self.settings
            .check_velocity(velocity.linear, velocity.angular)?;
        if self.settings.lock_rotation && velocity.angular != Vec3::ZERO {
            return Err("Clear Lock Rotation or set the requested spin to 0.".into());
        }
        self.requested = Some(velocity);
        Ok(())
    }
}

/// How firmly a motor follows its speed, before its strength limits it.
/// Gravity slows a vertical slider by about 9.81 divided by this, in m/s.
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
const MOTOR_GAIN: f32 = 2000.;

/// A joint while playing. Change the motor through [`ScenePlayer::set_motor`]
/// or from a fixed-tick system.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneJoint {
    settings: Joint,
    broken: bool,
    force: f32,
    position: f32,
}
impl SceneJoint {
    pub fn settings(&self) -> &Joint {
        &self.settings
    }
    /// True after `break_force` was exceeded or [`Self::detach`] was called.
    pub fn broken(&self) -> bool {
        self.broken
    }
    /// Pull on the joint in the last tick, in N.
    pub fn force(&self) -> f32 {
        self.force
    }
    /// Degrees of a hinge or meters of a slider since the start. For the other
    /// kinds, the distance between the two joined points.
    pub fn position(&self) -> f32 {
        self.position
    }
    /// Release the two bodies at the next physics stage. It stays released.
    pub fn detach(&mut self) {
        self.broken = true;
    }
    /// Turn a motor on at `speed`, in degrees or meters per second. Negative
    /// runs backwards and 0 holds its place.
    pub fn set_motor(&mut self, speed: f32) -> Result<(), String> {
        if !self.settings.kind.driven() {
            return Err("Use a hinge or slider for a motor.".into());
        }
        if !speed.is_finite() || speed.abs() > 100000. {
            return Err("Use a motor speed between -100000 and 100000.".into());
        }
        self.settings.motor = true;
        self.settings.speed = speed;
        Ok(())
    }
    pub fn stop_motor(&mut self) {
        self.settings.motor = false;
    }
}

/// Points for hull and mesh shapes of this node.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneCollisionMesh(pub std::sync::Arc<CollisionMesh>);

#[derive(Component)]
pub(super) struct SolverMotion;

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<CollisionMesh, _, _>(
            CollisionMesh::KEY,
            CollisionMesh::validate,
            |mesh, e, _| {
                e.insert(SceneCollisionMesh(std::sync::Arc::new(mesh.clone())));
            },
        )
        .expect("reserved collision mesh component");
    registry
        .register_with::<Collider, _, _>(Collider::KEY, Collider::validate, |part, e, _| {
            e.insert(ColliderPart(*part));
        })
        .expect("reserved collider component");
    registry
        .register_with::<Joint, _, _>(Joint::KEY, Joint::validate, |joint, e, _| {
            e.insert(SceneJoint {
                settings: *joint,
                broken: false,
                force: 0.,
                position: 0.,
            });
        })
        .expect("reserved joint component");
    registry
        .register_with::<Body, _, _>(Body::KEY, Body::validate, |b, e, _| {
            e.insert(SceneBody {
                settings: *b,
                velocity: Velocity::default(),
                sleeping: false,
                impulse: Vec3::ZERO,
                requested: None,
                issue: None,
                geometry: ColliderGeometry::fit(b, None, None, Vec3::ONE),
            });
            if b.kind != BodyKind::Kinematic {
                e.insert(SolverMotion);
            }
        })
        .expect("reserved body component");
}

pub(super) fn install(player: &mut ScenePlayer, indices: &[usize]) -> SceneResult<()> {
    if indices.is_empty() {
        return Ok(());
    }
    for &i in indices {
        let id = player.frame[i].id;
        let settings = player.body(id).unwrap().settings;
        let missing = match settings.space {
            BodySpace::Planar if !cfg!(feature = "physics2d") => Some("physics2d"),
            BodySpace::Spatial if !cfg!(feature = "physics3d") => Some("physics3d"),
            _ => None,
        };
        if let Some(feature) = missing {
            return Err(SceneError::Component(
                id,
                format!("Enable rnkit-game/{feature} to simulate this rigid body."),
            ));
        }
    }
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    {
        let revision = player.animated.is_some().then_some(0);
        player.sim.configure(|w, s| {
            w.init_resource::<SceneCollisions>();
            w.resource_mut::<SceneCollisions>().static_revision = revision;
            s.add_systems(SceneCollisions::reset.in_set(TickStage::Begin));
        });
        #[cfg(feature = "physics2d")]
        planar::install(player, indices)?;
        #[cfg(feature = "physics3d")]
        spatial::install(player, indices)?;
    }
    Ok(())
}

impl ScenePlayer {
    // Used by every built-in path that can move or resize a static collider.
    // Only ancestors of fixed bodies need to notify the physics stage.
    pub(super) fn dirty_collider(&mut self, index: usize) {
        if self.poses[index].fixed_branch
            && let Some(mut contacts) = self.sim.world_mut().get_resource_mut::<SceneCollisions>()
            && let Some(v) = &mut contacts.static_revision
        {
            *v = v.wrapping_add(1);
        }
    }
    pub fn body(&self, id: NodeId) -> Option<&SceneBody> {
        self.world().get(self.instance.entity(id)?)
    }
    fn body_mut(&mut self, id: NodeId) -> SceneResult<Mut<'_, SceneBody>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneBody>(entity)
            .ok_or_else(|| SceneError::Component(id, "Attach a rigid body first.".into()))
    }
    pub fn apply_impulse(&mut self, id: NodeId, impulse: Vec3) -> SceneResult<()> {
        self.body_mut(id)?
            .apply_impulse(impulse)
            .map_err(|e| SceneError::Component(id, e))
    }
    pub fn set_body_velocity(&mut self, id: NodeId, velocity: Velocity) -> SceneResult<()> {
        self.body_mut(id)?
            .set_velocity(velocity)
            .map_err(|e| SceneError::Component(id, e))
    }
    pub fn joint(&self, id: NodeId) -> Option<&SceneJoint> {
        self.world().get(self.instance.entity(id)?)
    }
    fn joint_mut(&mut self, id: NodeId) -> SceneResult<Mut<'_, SceneJoint>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneJoint>(entity)
            .ok_or_else(|| SceneError::Component(id, "Attach a joint first.".into()))
    }
    /// See [`SceneJoint::set_motor`].
    pub fn set_motor(&mut self, id: NodeId, speed: f32) -> SceneResult<()> {
        self.joint_mut(id)?
            .set_motor(speed)
            .map_err(|e| SceneError::Component(id, e))
    }
    pub fn detach_joint(&mut self, id: NodeId) -> SceneResult<()> {
        self.joint_mut(id)?.detach();
        Ok(())
    }
    /// None for scenes without a solver.
    pub fn physics_stats(&self) -> Option<SceneBodyStats> {
        Some(self.world().get_resource::<SceneCollisions>()?.stats)
    }
    pub fn collisions(&self) -> &[Collision] {
        self.world()
            .get_resource::<SceneCollisions>()
            .map_or(&[], SceneCollisions::events)
    }
    /// Every point where a body touches something solid, ordered by the other
    /// body. For footsteps, sparks and damage by force. Characters move by
    /// their own rules. Ask them with [`Self::character`] instead.
    pub fn contacts(&self, id: NodeId) -> Vec<ContactPoint> {
        #[allow(unused_mut)]
        let mut out = Vec::<ContactPoint>::new();
        #[cfg(feature = "physics2d")]
        {
            planar::contacts(self.world(), id, &mut out);
            let z = self.node(id).map_or(0., |n| n.world.w_axis.z);
            for c in &mut out {
                c.point.z = z;
            }
        }
        #[cfg(feature = "physics3d")]
        spatial::contacts(self.world(), id, &mut out);
        let _ = id;
        out.sort_by_key(|c| c.other);
        out
    }
    /// The first solid within `depth` meters below a point in a 3D scene, for
    /// feet, footprints or a shadow. Sensors, characters and `ignore` with
    /// everything above it do not count. None before the first tick.
    pub fn surface_below(&self, from: Vec3, depth: f32, ignore: Option<NodeId>) -> Option<Surface> {
        if !from.is_finite() || !depth.is_finite() || depth <= 0. {
            return None;
        }
        #[cfg(feature = "physics3d")]
        {
            let mut own = Vec::new();
            let mut at = ignore.and_then(|id| self.index.get(&id).copied());
            while let Some(i) = at {
                own.push(self.frame[i].id);
                at = self.poses[i].parent;
            }
            spatial::surface_below(self.world(), from, depth, |id| {
                own.contains(&id) || self.character(id).is_some()
            })
        }
        #[cfg(not(feature = "physics3d"))]
        {
            let _ = ignore;
            None
        }
    }
    /// Everything a body touches or a sensor overlaps, each once.
    pub fn touching(&self, id: NodeId) -> Vec<NodeId> {
        let mut out: Vec<_> = self.contacts(id).iter().map(|c| c.other).collect();
        #[cfg(feature = "physics2d")]
        planar::touching(self.world(), id, &mut out);
        #[cfg(feature = "physics3d")]
        spatial::touching(self.world(), id, &mut out);
        out.sort_unstable();
        out.dedup();
        out
    }
    /// For diagnostics at display rates below the fixed simulation rate.
    /// Use `collisions` instead to process every transition once per tick.
    pub fn last_collision(&self, id: NodeId) -> Option<(u64, Collision)> {
        self.world().get_resource::<SceneCollisions>()?.last(id)
    }
    pub fn dropped_collisions(&self) -> usize {
        self.world()
            .get_resource::<SceneCollisions>()
            .map_or(0, SceneCollisions::dropped)
    }
}

#[cfg(feature = "physics3d")]
pub(super) use spatial::Columns;

/// Read exactly the same authored collider inputs as Rapier. Capturing
/// handles is a one-off cost per player with floor navigation.
pub(super) struct FixedSolids {
    #[cfg(feature = "physics3d")]
    bindings: Vec<common::Binding>,
}
impl FixedSolids {
    pub(super) fn new(player: &ScenePlayer) -> SceneResult<Self> {
        #[cfg(feature = "physics3d")]
        {
            let mut bindings = Vec::new();
            for (i, pose) in player.poses.iter().enumerate() {
                let Some(body) = player.world().get::<SceneBody>(pose.entity) else {
                    continue;
                };
                let b = &body.settings;
                if b.space == BodySpace::Spatial
                    && b.kind == BodyKind::Fixed
                    && !b.sensor
                    && b.mask != 0
                {
                    bindings.push(common::Binding::new(player, i)?);
                }
            }
            Ok(Self { bindings })
        }
        #[cfg(not(feature = "physics3d"))]
        {
            let _ = player;
            Ok(Self {})
        }
    }
    /// Returns whether any actual world-space volume changed. Sampling
    /// may be necessary even with no external pose command in a custom ECS.
    pub(super) fn sample(
        &self,
        world: &World,
        out: &mut Vec<floor::Volume>,
    ) -> Result<bool, NodeId> {
        #[cfg(feature = "physics3d")]
        {
            let mut changed = false;
            let mut i = 0;
            let mut put = |value: floor::Volume| {
                if out.get(i) != Some(&value) {
                    if i < out.len() {
                        out[i] = value;
                    } else {
                        out.push(value);
                    }
                    changed = true;
                }
                i += 1;
            };
            let mesh = |entity: Entity, scale: Vec3| {
                Some((world.get::<SceneCollisionMesh>(entity)?.0.clone(), scale))
            };
            let terrain = |entity: Entity, scale: Vec3| {
                let ground = world.get::<SceneTerrain>(entity)?.ground.clone();
                Some((floor::Ground3D(ground), scale))
            };
            for body in &self.bindings {
                let sample = body.sample(world).map_err(|_| body.id)?;
                let value = floor::Volume {
                    id: body.id,
                    origin: sample.global.translation,
                    rotation: sample.global.rotation,
                    shape: sample.geometry,
                    mesh: mesh(body.entity, sample.global.scale),
                    terrain: terrain(body.entity, sample.global.scale),
                };
                let (origin, rotation) = (value.origin, value.rotation);
                put(value);
                for (id, part) in body
                    .placed(world, sample.global.scale)
                    .map_err(|_| body.id)?
                {
                    put(floor::Volume {
                        id,
                        origin: origin + rotation * part.origin,
                        rotation: rotation * part.rotation,
                        shape: part.geometry,
                        mesh: mesh(part.entity, part.scale),
                        terrain: None,
                    });
                }
            }
            Ok(changed)
        }
        #[cfg(not(feature = "physics3d"))]
        {
            let _ = (world, out);
            Ok(false)
        }
    }
}
