//! Authoring a walkable XZ floor uses the scene's fixed 3D colliders.
//! Baked triangles and search state are never serialized.
use crate::{Body, BodyKind, BodyShape, BodySpace, Node, NodeId, SceneError, SceneResult};
use glam::Mat4;
use serde::{Deserialize, Serialize};

/// Optional detours for an XZ patrol. Positions and the physical clearance
/// are measured in world units, independent of floor scale.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FloorNavigation {
    #[serde(with = "crate::patrol::reference")]
    pub floor: Option<NodeId>,
    /// Space between the actor's center and walls or edges of the floor.
    pub radius: f32,
    /// Ignore obstacles entirely above this height over the floor.
    pub height: f32,
    /// Walk over everything solid within the area of the floor: ramps, stairs,
    /// hills and upper levels. Always on for a floor that is not a level box.
    pub climb: bool,
    /// Highest single step in meters, and the steepest ground in degrees.
    pub step: f32,
    pub slope: f32,
}
impl Default for FloorNavigation {
    fn default() -> Self {
        Self {
            floor: None,
            radius: 0.35,
            height: 1.8,
            climb: false,
            step: 0.32,
            slope: 45.,
        }
    }
}
impl FloorNavigation {
    /// Maximum distinct (floor, radius, height) combinations active in one scene.
    pub const MAX_SURFACES: usize = 32;
    pub const KEY: &'static str = "rnkit.floor_navigation";
    pub fn new(floor: NodeId) -> Self {
        Self {
            floor: Some(floor),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=1000.0).contains(&self.radius) {
            return Err("Set Radius between 0 and 1000 world units.".into());
        }
        if !(0.001..=1000.0).contains(&self.height) {
            return Err("Set Height between 0.001 and 1000 world units.".into());
        }
        if !(0.0..=100.0).contains(&self.step) || !(0.0..=80.0).contains(&self.slope) {
            return Err("Set Step between 0 and 100 m and Slope between 0 and 80 degrees.".into());
        }
        Ok(())
    }

    /// The same selection rule is used by document validation and Studio.
    /// Any fixed, solid 3D body will do. See [`Self::level`] for the simple case.
    pub fn accepts(node: &Node) -> bool {
        matches!(node.read::<Body>(Body::KEY), Ok(Some(body))
            if body.kind == BodyKind::Fixed
                && body.space == BodySpace::Spatial
                && !body.sensor
                && body.mask != 0)
    }
    /// A box that is only turned around Y needs no sampling of the ground.
    pub fn level(node: &Node, world: Mat4) -> bool {
        let Ok(Some(body)) = node.read::<Body>(Body::KEY) else {
            return false;
        };
        if !Self::accepts(node) {
            return false;
        }
        let box_shape = match body.shape {
            BodyShape::Box => true,
            BodyShape::Auto if node.components.contains_key(crate::Terrain::KEY) => false,
            BodyShape::Auto => {
                node.components.contains_key(crate::Model3D::KEY)
                    || !matches!(
                        node.components
                            .get(crate::PRIMITIVE_KEY)
                            .and_then(|p| p.get("shape"))
                            .and_then(|s| s.as_str()),
                        Some("sphere" | "disc")
                    )
            }
            _ => false,
        };
        box_shape && Self::horizontal(world)
    }
    /// Only horizontal box tops can be used as flat navigation floors.
    pub fn horizontal(world: Mat4) -> bool {
        let Some(up) = world.y_axis.truncate().try_normalize() else {
            return false;
        };
        up.x.abs() <= 1e-5 && up.z.abs() <= 1e-5
    }
}

impl crate::Edit {
    /// Attach a walkable floor or remove it without losing tuned clearance.
    /// Set the Patrol axes to XZ in this same edit when linking a new floor.
    pub fn set_patrol_floor(&mut self, actor: NodeId, floor: Option<NodeId>) -> SceneResult<()> {
        let node = self.node(actor)?;
        let mut settings = node
            .read::<FloorNavigation>(FloorNavigation::KEY)?
            .unwrap_or_default();
        settings.floor = floor;
        if settings.floor.is_none() && settings == FloorNavigation::default() {
            node.components.remove(FloorNavigation::KEY);
            return Ok(());
        }
        node.set(FloorNavigation::KEY, settings)
    }
}

pub(crate) fn check_binding(
    doc: &crate::SceneDocument,
    actor: NodeId,
    floor: NodeId,
    _: Mat4,
) -> SceneResult<()> {
    let bad = |reason: String| {
        SceneError::Component(actor, format!("{} ({reason})", FloorNavigation::KEY))
    };
    let base = doc.node(floor)?;
    if !FloorNavigation::accepts(base) {
        return Err(bad(format!(
            "{} (#{floor}) needs a fixed 3D body with Sensor off and a nonzero collision mask. Choose another Floor.",
            base.name
        )));
    }
    let mut cursor = Some(floor);
    while let Some(id) = cursor {
        if actor == id {
            return Err(bad("Choose a floor outside this actor's hierarchy.".into()));
        }
        cursor = doc.node(id)?.parent();
    }
    Ok(())
}
