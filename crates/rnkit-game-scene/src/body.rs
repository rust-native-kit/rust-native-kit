//! Authoring data for one rigid body and its attached collider.
//! Validation and asset compilation do not depend on a physics engine.
use crate::{
    LocalTransform, NodeId, Patrol, PatrolDrive, SceneDocument, SceneError, SceneResult, Waypoint,
    WidgetData,
};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodySpace {
    /// XY, with positive Y up. Preserve the visual Z depth.
    #[default]
    #[serde(rename = "2d")]
    Planar,
    #[serde(rename = "3d")]
    Spatial,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    /// Immovable terrain. An explicit pose edit can still move it.
    Fixed,
    /// Physics controls the pose. Velocity is the starting velocity.
    #[default]
    Dynamic,
    /// A mover controlled by gameplay, patrol or the velocity component.
    Kinematic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyShape {
    /// Fit a primitive or one cell of a sprite. Use a box for an empty node.
    #[default]
    Auto,
    Box,
    Ball,
    /// Aligned with local Y. Height includes both caps.
    Capsule,
    /// Aligned with local Y. A box in 2D.
    Cylinder,
    /// The tightest shape without dents around a [`crate::CollisionMesh`].
    /// In 2D, the outline of its points in XY.
    Hull,
    /// Every triangle of a [`crate::CollisionMesh`]. For fixed and kinematic
    /// 3D bodies.
    Mesh,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Body {
    pub space: BodySpace,
    pub kind: BodyKind,
    pub shape: BodyShape,
    /// Full dimensions in local units for explicit shapes, before node scale.
    pub size: Vec3,
    pub offset: Vec3,
    pub sensor: bool,
    pub density: f32,
    pub friction: f32,
    pub bounce: f32,
    pub gravity_scale: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub lock_rotation: bool,
    pub continuous: bool,
    /// Collision layers to occupy and layers to accept. Both peers must agree.
    pub layers: u16,
    pub mask: u16,
}
// Serialized channels shared with rnkit_game::scene::Velocity. Scene checks
// also run in the asset compiler, where no ECS is linked.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Motion {
    linear: Vec3,
    angular: Vec3,
}
impl Default for Body {
    fn default() -> Self {
        Self::dynamic(BodySpace::Planar)
    }
}
impl Body {
    pub const KEY: &'static str = "rnkit.body";
    pub const fn dynamic(space: BodySpace) -> Self {
        Self {
            space,
            kind: BodyKind::Dynamic,
            shape: BodyShape::Auto,
            size: Vec3::ONE,
            offset: Vec3::ZERO,
            sensor: false,
            density: 1.,
            friction: 0.5,
            bounce: 0.,
            gravity_scale: 1.,
            linear_damping: 0.,
            angular_damping: 0.,
            lock_rotation: false,
            continuous: false,
            layers: 1,
            mask: u16::MAX,
        }
    }
    pub const fn fixed(space: BodySpace) -> Self {
        Self {
            kind: BodyKind::Fixed,
            ..Self::dynamic(space)
        }
    }
    pub const fn kinematic(space: BodySpace) -> Self {
        Self {
            kind: BodyKind::Kinematic,
            ..Self::dynamic(space)
        }
    }

    /// Use a box of the given full dimensions, independent of visual bounds.
    /// In 2D use a positive Z dimension (for example 1). It is not simulated.
    #[must_use]
    pub const fn with_box(self, size: Vec3) -> Self {
        Self {
            shape: BodyShape::Box,
            size,
            ..self
        }
    }
    /// Use a circle in 2D or a sphere in 3D. Radius is in local units.
    #[must_use]
    pub const fn with_ball(self, radius: f32) -> Self {
        Self {
            shape: BodyShape::Ball,
            size: Vec3::splat(2. * radius),
            ..self
        }
    }
    /// Use a Y-axis capsule. Height includes the two hemispheres.
    #[must_use]
    pub const fn with_capsule(self, radius: f32, height: f32) -> Self {
        Self {
            shape: BodyShape::Capsule,
            size: Vec3::new(2. * radius, height, 2. * radius),
            ..self
        }
    }

    /// Use [`BodyShape::Hull`] or [`BodyShape::Mesh`] with these points. Store
    /// them on the same node under [`crate::CollisionMesh::KEY`].
    #[must_use]
    pub fn with_points(self, shape: BodyShape, mesh: &crate::CollisionMesh) -> Self {
        let (size, mut offset) = mesh.extent();
        if self.space == BodySpace::Planar {
            offset.z = 0.;
        }
        Self {
            shape,
            size,
            offset,
            ..self
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.size.is_finite()
            || self.size.min_element() < 0.0001
            || self.size.max_element() > 100000.
        {
            return Err("Set all collider dimensions between 0.0001 and 100000.".into());
        }
        if !self.offset.is_finite() || self.offset.abs().max_element() > 100000. {
            return Err("Choose a collider offset between -100000 and 100000.".into());
        }
        if self.space == BodySpace::Planar && self.offset.z != 0. {
            return Err("Set the Z offset to 0 for a 2D collider.".into());
        }
        for (name, value, lo, hi) in [
            ("density", self.density, 0.0001, 100000.),
            ("friction", self.friction, 0., 10.),
            ("bounce", self.bounce, 0., 1.),
            ("gravity_scale", self.gravity_scale, -100., 100.),
            ("linear_damping", self.linear_damping, 0., 1000.),
            ("angular_damping", self.angular_damping, 0., 1000.),
        ] {
            if !(lo..=hi).contains(&value) {
                return Err(format!("Set {name} between {lo} and {hi}."));
            }
        }
        if self.layers == 0 {
            return Err(
                "Choose at least one collision layer. A mask of 0 disables all collisions.".into(),
            );
        }
        Ok(())
    }

    /// Check authored motion channels and runtime commands using the same
    /// dimension rules. Fixed bodies ignore the velocity component.
    pub fn check_velocity(&self, linear: Vec3, angular: Vec3) -> Result<(), String> {
        if !linear.length().is_finite() || !angular.length().is_finite() {
            return Err("Use finite body speed and spin.".into());
        }
        if self.kind != BodyKind::Fixed
            && self.space == BodySpace::Planar
            && (linear.z != 0. || angular.x != 0. || angular.y != 0.)
        {
            let fields = match (linear.z != 0., angular.x != 0. || angular.y != 0.) {
                (true, true) => "Velocity Z and Spin X/Y",
                (true, false) => "Velocity Z",
                _ => "Spin X/Y",
            };
            return Err(format!(
                "Use XY speed and Z spin on a 2D body. Set {fields} to 0 or choose the 3D world."
            ));
        }
        Ok(())
    }

    /// Validate the local pose and each of its transform-only ancestors.
    /// Uniform, positive parent scales keep rotations invertible without shear.
    pub fn check_pose(&self, t: LocalTransform, ancestor: bool) -> Result<(), String> {
        if self.space == BodySpace::Planar
            && (t.rotation.x.abs() > 1e-5 || t.rotation.y.abs() > 1e-5)
        {
            return Err(
                "A 2D body rotates around Z only. Reset X and Y rotation or switch to 3D.".into(),
            );
        }
        if ancestor {
            let s = t.scale;
            let tolerance = s.x.abs() * 1e-5;
            if s.x <= 0.
                || (s.y - s.x).abs() > tolerance
                || (self.space == BodySpace::Spatial && (s.z - s.x).abs() > tolerance)
            {
                return Err("Use uniform positive group scale and resize the body itself.".into());
            }
        }
        Ok(())
    }

    pub(crate) fn check_node(
        &self,
        doc: &SceneDocument,
        id: NodeId,
        parts: bool,
    ) -> SceneResult<()> {
        let node = doc.node(id)?;
        let fail = |msg: String| {
            SceneError::Component(id, format!("{:?} · {} ({msg})", node.name, Self::KEY))
        };
        self.validate().map_err(fail)?;
        if node.components.contains_key(crate::Terrain::KEY) {
            if self.space != crate::BodySpace::Spatial || self.kind != BodyKind::Fixed {
                return Err(fail("Set a terrain to 3D and Fixed.".into()));
            }
            if self.shape != crate::BodyShape::Auto || parts {
                return Err(fail(
                    "Set the shape of a terrain to Auto, without child colliders.".into(),
                ));
            }
        }
        crate::CollisionMesh::check(
            crate::CollisionMesh::read(node, id)?.as_ref(),
            self,
            false,
            parts,
        )
        .map_err(fail)?;
        self.check_pose(node.local, false).map_err(fail)?;
        if let Some(v) = node.read::<Motion>(crate::VELOCITY_KEY)? {
            self.check_velocity(v.linear, v.angular)
                .map_err(|reason| fail(format!("{} ({reason})", crate::VELOCITY_KEY)))?;
        }
        if node.components.contains_key(WidgetData::KEY)
            || node.components.contains_key(Waypoint::KEY)
        {
            return Err(fail(
                "Attach a body to a world object. HUD and waypoint nodes cannot carry a body."
                    .into(),
            ));
        }
        if let Some(patrol) = node.read::<Patrol>(Patrol::KEY)?
            && patrol.drive == PatrolDrive::Direct
            && self.kind != BodyKind::Kinematic
        {
            return Err(fail(
                "Choose Kinematic for direct patrol motion, or set Patrol drive to Game code."
                    .into(),
            ));
        }
        let mut parent = node.parent();
        while let Some(ancestor) = parent {
            let group = doc.node(ancestor)?;
            if group.components.contains_key(Self::KEY) {
                return Err(fail(format!(
                    "Parent #{} already has a body. Move the bodies under a shared group instead.",
                    ancestor.0
                )));
            }
            self.check_pose(group.local, true)
                .map_err(|e| fail(format!("Parent #{}: {e}", ancestor.0)))?;
            parent = group.parent();
        }
        Ok(())
    }
}

impl SceneDocument {
    /// Count bodies by physics world, including initially hidden objects.
    pub fn body_counts(&self) -> SceneResult<[usize; 2]> {
        let mut counts = [0, 0];
        for (_, node) in self.nodes() {
            if let Some(body) = node.read::<Body>(Body::KEY)? {
                counts[usize::from(body.space == BodySpace::Spatial)] += 1;
            }
        }
        Ok(counts)
    }
}
