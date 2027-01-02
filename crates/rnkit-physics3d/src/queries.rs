use super::{CapsuleMove, CharacterSpace, Motion3d};
use bevy::math::Vec3;
use bevy_rapier3d::rapier::{
    control::{CharacterAutostep, CharacterLength::Absolute, KinematicCharacterController},
    parry::{
        bounding_volume::Aabb,
        query::{DefaultQueryDispatcher, ShapeCastOptions, contact as shape_contact},
        shape::{Ball, Capsule},
    },
    prelude::{
        BroadPhaseBvh, Collider, ColliderBuilder, ColliderSet, IntegrationParameters, Pose,
        QueryFilter, QueryPipeline, Ray, RigidBodySet,
    },
};
/// Immutable BVH built once for static geometry. Use raw Collider builders
/// to include convex meshes, height fields or arbitrary triangle meshes.
pub struct FixedWorld {
    colliders: ColliderSet,
    bodies: RigidBodySet,
    broad: BroadPhaseBvh,
}
#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub id: u128,
    pub fraction: f32,
    pub point: Vec3,
    pub normal: Vec3,
}
impl FixedWorld {
    pub fn new(items: impl IntoIterator<Item = Collider>) -> Self {
        let mut colliders = ColliderSet::new();
        let bodies = RigidBodySet::new();
        let mut broad = BroadPhaseBvh::new();
        let added = items
            .into_iter()
            .map(|c| colliders.insert(c))
            .collect::<Vec<_>>();
        broad.update(
            &IntegrationParameters::default(),
            &colliders,
            &bodies,
            &added,
            &[],
            &mut Vec::new(),
        );
        Self {
            colliders,
            bodies,
            broad,
        }
    }
    pub fn block(id: u128, center: Vec3, size: Vec3) -> Collider {
        ColliderBuilder::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5)
            .translation(center)
            .user_data(id)
            .build()
    }
    pub fn queries(&self) -> QueryPipeline<'_> {
        self.broad.as_query_pipeline(
            &DefaultQueryDispatcher,
            &self.bodies,
            &self.colliders,
            QueryFilter::default().exclude_sensors(),
        )
    }
    /// Cast a finite segment. The fraction is measured along the full delta.
    pub fn ray(&self, origin: Vec3, delta: Vec3) -> Option<Trace> {
        if !origin.is_finite() || !delta.is_finite() || delta.length_squared() < 1e-12 {
            return None;
        }
        let (id, hit) =
            self.queries()
                .cast_ray_and_get_normal(&Ray::new(origin, delta), 1., true)?;
        Some(Trace {
            id: self.colliders[id].user_data,
            fraction: hit.time_of_impact,
            point: origin + delta * hit.time_of_impact,
            normal: hit.normal,
        })
    }
    /// Pass directly to OrbitCamera::follow for camera collision.
    pub fn sweep(&self, origin: Vec3, delta: Vec3, radius: f32) -> Option<f32> {
        if radius <= 0. {
            return self.ray(origin, delta).map(|r| r.fraction);
        }
        if !origin.is_finite()
            || !delta.is_finite()
            || !radius.is_finite()
            || delta.length_squared() < 1e-12
        {
            return None;
        }
        let (_, hit) = self.queries().cast_shape(
            &Pose::from_translation(origin),
            delta,
            &Ball::new(radius),
            ShapeCastOptions::with_max_time_of_impact(1.),
        )?;
        Some(hit.time_of_impact)
    }
}
impl CharacterSpace for FixedWorld {
    fn slide(&self, m: CapsuleMove) -> Motion3d {
        self.queries().slide(m)
    }
}
/// The single surface under the feet.
struct Ground {
    normal: Vec3,
    /// A kinematic body carries the character along.
    moving: bool,
}
impl Ground {
    /// None in the air, on an edge, or between two surfaces.
    fn find(world: &QueryPipeline<'_>, feet: Vec3, c: &crate::Walker, skin: f32) -> Option<Self> {
        let center = feet + Vec3::Y * (c.radius + skin);
        let bottom = Pose::from_translation(center);
        let ball = Ball::new(c.radius);
        let reach = skin + 0.02;
        let radius = Vec3::splat(c.radius + reach);
        let mut found = None::<Self>;
        for (_, other) in
            world.intersect_aabb_conservative(Aabb::new(center - radius, center + radius))
        {
            if let Ok(Some(hit)) =
                shape_contact(&bottom, &ball, other.position(), other.shape(), reach)
                && hit.dist <= reach
                && hit.normal2.y > 0.01
            {
                let moving = other
                    .parent()
                    .and_then(|body| world.bodies.get(body))
                    .is_some_and(|body| body.is_kinematic());
                match &mut found {
                    Some(ground) if ground.normal.dot(hit.normal2) < 0.9999 => return None,
                    Some(ground) => ground.moving |= moving,
                    None => {
                        found = Some(Self {
                            normal: hit.normal2,
                            moving,
                        });
                    }
                }
            }
        }
        found
    }
    /// The step along the surface. Uphill is slower, downhill keeps its pace.
    fn along(&self, step: Vec3) -> Vec3 {
        let flat = step.with_y(0.);
        let into = flat.dot(self.normal);
        if into < 0. {
            flat - self.normal * into
        } else {
            flat.with_y(-into / self.normal.y)
        }
    }
}
impl CharacterSpace for QueryPipeline<'_> {
    fn slide(&self, m: CapsuleMove) -> Motion3d {
        let c = m.config;
        if !c.valid() {
            return Motion3d::default();
        }
        let capsule = Capsule::new_y(c.height * 0.5 - c.radius, c.radius);
        // The skin is outside the capsule. Start on it when the author
        // places logical feet exactly on a collider's top face.
        const SKIN: f32 = 0.005;
        let auto = (c.step_height > 0. && m.desired.y <= 0.).then_some(CharacterAutostep {
            max_height: Absolute(c.step_height),
            min_width: Absolute(c.radius * 0.75),
            include_dynamic_bodies: false,
        });
        // Sweeping into the ground on every step is not reliable. The sweep can
        // report a tilted normal, and Rapier splits the movement along a
        // direction that is only rounding noise on level ground. Now and then a
        // step was lost to either. Follow a single surface just above it
        // instead. Snapping and the support below return the feet to it.
        let limit = c.slope.cos();
        let ground = (m.desired.y <= 0.)
            .then(|| Ground::find(self, m.feet, &c, SKIN))
            .flatten()
            .filter(|g| g.normal.y >= limit);
        let level = ground.as_ref().is_some_and(|g| g.normal.y > 0.9999);
        let (rise, desired) = match &ground {
            // Straight up, because the feet come straight down again.
            Some(g) if !g.moving => (Vec3::Y * (0.002 / g.normal.y), g.along(m.desired)),
            // A moving platform carries only what it touches.
            _ => (Vec3::ZERO, m.desired),
        };
        let pose = Pose::from_translation(m.feet + rise + Vec3::Y * (c.height * 0.5 + SKIN));
        let controller = KinematicCharacterController {
            offset: Absolute(SKIN),
            autostep: auto,
            max_slope_climb_angle: c.slope,
            min_slope_slide_angle: if level { -1. } else { c.slope },
            snap_to_ground: (m.desired.y <= 0. && c.snap > 0.).then_some(Absolute(c.snap)),
            ..Default::default()
        };
        let mut contact = Motion3d::default();
        let mut walkable = false;
        let mut steep = false;
        let result = controller.move_shape(m.dt, self, &capsule, &pose, desired, |e| {
            let y = e.hit.normal1.y;
            if y < -0.5 {
                contact.ceiling = true;
            } else if y < limit {
                contact.wall = true;
                steep |= y > 0.01;
            } else {
                walkable = true;
            }
        });
        contact.translation = result.translation + rise;
        contact.grounded = result.grounded;
        // Very small downward sweeps against wide faces can start inside the
        // controller skin. A tangent hit can then be missed on the next tick,
        // causing a stationary capsule to sink. Resolve support analytically
        // at the lower hemisphere with the same query filter and slope limit.
        if m.desired.y <= 0. && result.grounded {
            let base = m.feet + contact.translation + Vec3::Y * (c.radius + SKIN);
            let bottom = Pose::from_translation(base);
            let ball = Ball::new(c.radius);
            // Snapping can stop short above a slope. Bring the feet all the way
            // down if they were on a surface before.
            let reach = SKIN + if ground.is_some() { 0.05 } else { 0.002 };
            let radius = Vec3::splat(c.radius + reach);
            let mut lift = None::<f32>;
            for (_, other) in
                self.intersect_aabb_conservative(Aabb::new(base - radius, base + radius))
            {
                if let Ok(Some(hit)) =
                    shape_contact(&bottom, &ball, other.position(), other.shape(), reach)
                    && hit.normal2.y >= limit
                    && hit.dist <= reach
                {
                    let delta = (SKIN - hit.dist) / hit.normal2.y;
                    if delta <= c.radius {
                        lift = Some(lift.map_or(delta, |current| current.max(delta)));
                    }
                }
            }
            if let Some(lift) = lift {
                contact.translation.y += lift;
            }
        }
        // Rapier also reports unconstrained tangential movement along flat
        // surfaces and walls as sliding. Only suppress ground control on
        // an actual steep downhill contact without a second support.
        contact.sliding =
            result.is_sliding_down_slope && steep && !walkable && result.translation.y < 0.;
        contact
    }
}
