//! Shapes contributed by child nodes. Bodies without any keep one plain
//! collider and never run this code.
use super::*;
use crate::scene::Collider;

/// Marks a child whose shape belongs to a body above it.
#[derive(Component, Clone, Copy, Debug)]
pub(in crate::playback) struct ColliderPart(pub Collider);

pub(super) struct Part {
    pub id: NodeId,
    entity: Entity,
    /// Nodes between the body and this part, outermost first.
    chain: Box<[Entity]>,
}
/// Relative to the unscaled frame of the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placed {
    pub geometry: ColliderGeometry,
    pub origin: Vec3,
    pub rotation: Quat,
    pub entity: Entity,
    pub scale: Vec3,
}
impl Placed {
    pub fn center(&self) -> Vec3 {
        self.origin + self.rotation * self.geometry.center
    }
}

pub(super) fn find(player: &ScenePlayer, body: usize) -> Box<[Part]> {
    let mut parts = Vec::new();
    let mut chain = Vec::new();
    fn visit(player: &ScenePlayer, i: usize, chain: &mut Vec<Entity>, parts: &mut Vec<Part>) {
        let pose = &player.poses[i];
        if player.world().get::<ColliderPart>(pose.entity).is_some() {
            parts.push(Part {
                id: player.frame[i].id,
                entity: pose.entity,
                chain: chain.as_slice().into(),
            });
        }
        chain.push(pose.entity);
        children(player, i, chain, parts);
        chain.pop();
    }
    fn children(player: &ScenePlayer, i: usize, chain: &mut Vec<Entity>, parts: &mut Vec<Part>) {
        let mut child = player.branches[i].first_child;
        while let Some(index) = child {
            visit(player, index.get(), chain, parts);
            child = player.branches[index.get()].next_sibling;
        }
    }
    children(player, body, &mut chain, &mut parts);
    // The order of the shapes must not depend on how siblings are linked.
    parts.sort_unstable_by_key(|part| part.id);
    parts.into()
}

impl Part {
    /// `scale` is the world scale of the body, `None` a part that was removed.
    pub fn place(&self, w: &World, body: &Body, scale: Vec3) -> Result<Option<Placed>, String> {
        let Some(ColliderPart(shape)) = w.get::<ColliderPart>(self.entity) else {
            return Ok(None);
        };
        let mut matrix = Mat4::from_scale(scale);
        for &entity in self.chain.iter().chain([&self.entity]) {
            let Some(local) = w.get::<Transform>(entity) else {
                return Ok(None);
            };
            matrix *= local.to_matrix();
        }
        let axes = [matrix.x_axis, matrix.y_axis, matrix.z_axis].map(|v| v.truncate());
        let size = Vec3::from_array(axes.map(Vec3::length));
        if !matrix.is_finite() || size.min_element() < 1e-6 {
            return Err(format!("Check the size of collider #{}.", self.id.0));
        }
        let [x, y, z] = [axes[0] / size.x, axes[1] / size.y, axes[2] / size.z];
        // Rotation below a stretched parent shears a box into something that
        // is no longer a box. The picture and the collision would disagree.
        if x.dot(y).abs().max(y.dot(z).abs()).max(z.dot(x).abs()) > 1e-3 {
            return Err(format!(
                "Collider #{} is rotated below a stretched parent. Scale the collider itself.",
                self.id.0
            ));
        }
        let flip = x.cross(y).dot(z).signum();
        let rotation = Quat::from_mat3(&Mat3::from_cols(x, y, z * flip)).normalize();
        let primitive = w.get::<Primitive>(self.entity).map(|p| p.shape);
        let sprite = w.get::<SceneSprite>(self.entity).map(|s| &s.0);
        let model = w.get::<SceneModel>(self.entity).map(|m| &m.model);
        Ok(Some(Placed {
            geometry: ColliderGeometry::fit_with_model(
                &shape.on(body),
                primitive,
                sprite,
                model,
                size.with_z(size.z * flip),
            ),
            origin: matrix.w_axis.truncate(),
            rotation,
            entity: self.entity,
            scale: size.with_z(size.z * flip),
        }))
    }
}

impl ScenePlayer {
    /// Every node that gives this body a collision shape, itself first. For a
    /// child collider, only that child. Empty for other nodes.
    pub fn collider_nodes(&self, id: NodeId) -> Vec<NodeId> {
        let Some(&i) = self.index.get(&id) else {
            return Vec::new();
        };
        let entity = self.poses[i].entity;
        if self.world().get::<SceneBody>(entity).is_some() {
            let mut nodes = vec![id];
            nodes.extend(find(self, i).iter().map(|part| part.id));
            nodes
        } else if self.world().get::<ColliderPart>(entity).is_some() {
            vec![id]
        } else {
            Vec::new()
        }
    }
    /// Points of a hull or mesh shape on this node.
    pub fn collision_mesh(&self, id: NodeId) -> Option<&crate::scene::CollisionMesh> {
        let entity = self.instance.entity(id)?;
        Some(&self.world().get::<SceneCollisionMesh>(entity)?.0)
    }
    /// Shape settings of a body or child collider, with the rest taken from the
    /// body that owns it. Fit them with [`ColliderGeometry::fit_with_model`].
    pub fn collider_settings(&self, id: NodeId) -> Option<Body> {
        let mut i = *self.index.get(&id)?;
        let part = self.world().get::<ColliderPart>(self.poses[i].entity);
        loop {
            if let Some(body) = self.world().get::<SceneBody>(self.poses[i].entity) {
                return Some(part.map_or(body.settings, |part| part.0.on(&body.settings)));
            }
            i = self.poses[i].parent?;
        }
    }
}
