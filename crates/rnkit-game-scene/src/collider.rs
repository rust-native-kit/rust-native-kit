//! An extra shape of a body, placed by an ordinary child node.
use crate::{Body, BodyShape, NodeId, SceneDocument, SceneError, SceneResult, WidgetData};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Add it to a child of a rigid body, at any depth. The nearest body above
/// moves with all of its shapes, and they share its friction, bounce, density,
/// layers and sensor setting. Contacts name the body, once per pair.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Collider {
    pub shape: BodyShape,
    /// Full dimensions in this node's local units, before its scale.
    pub size: Vec3,
    pub offset: Vec3,
}
impl Default for Collider {
    fn default() -> Self {
        Self {
            shape: BodyShape::Auto,
            size: Vec3::ONE,
            offset: Vec3::ZERO,
        }
    }
}
impl Collider {
    pub const KEY: &'static str = "rnkit.collider";
    /// Per body. Use several bodies or a tilemap for large levels.
    pub const LIMIT: usize = 64;

    /// Settings of the owning body with this shape in its place.
    pub fn on(self, body: &Body) -> Body {
        Body {
            shape: self.shape,
            size: self.size,
            offset: self.offset,
            ..*body
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        self.on(&Body::dynamic(crate::BodySpace::Spatial))
            .validate()
    }

    /// The body this shape belongs to.
    pub fn owner(doc: &SceneDocument, id: NodeId) -> SceneResult<Option<NodeId>> {
        let mut parent = doc.node(id)?.parent();
        while let Some(current) = parent {
            let node = doc.node(current)?;
            if node.components.contains_key(Body::KEY) {
                return Ok(Some(current));
            }
            parent = node.parent();
        }
        Ok(None)
    }

    pub(crate) fn check_node(&self, doc: &SceneDocument, id: NodeId) -> SceneResult<NodeId> {
        let node = doc.node(id)?;
        let fail =
            |e: String| SceneError::Component(id, format!("{:?} · {} ({e})", node.name, Self::KEY));
        if node.components.contains_key(Body::KEY) {
            return Err(fail(
                "This object already has a rigid body with its own shape. Add the collider to a child."
                    .into(),
            ));
        }
        if node.components.contains_key(WidgetData::KEY) {
            return Err(fail("Use a world object instead of a HUD widget.".into()));
        }
        let owner = Self::owner(doc, id)?.ok_or_else(|| {
            fail("Place this object under a rigid body. It adds a shape to that body.".into())
        })?;
        let body = doc
            .node(owner)?
            .read::<Body>(Body::KEY)?
            .ok_or(SceneError::Missing(owner))?;
        self.on(&body).validate().map_err(fail)?;
        crate::CollisionMesh::check(
            crate::CollisionMesh::read(node, id)?.as_ref(),
            &self.on(&body),
            true,
            false,
        )
        .map_err(fail)?;
        body.check_pose(node.local, false).map_err(fail)?;
        if doc
            .node(owner)?
            .components
            .contains_key(crate::Character::KEY)
        {
            return Err(fail(
                "A character moves with a single shape. Remove this collider or the character."
                    .into(),
            ));
        }
        if doc
            .node(owner)?
            .components
            .contains_key(crate::TileMap2D::KEY)
        {
            return Err(fail(
                "A tilemap builds its shape from solid tiles. Use a separate fixed body.".into(),
            ));
        }
        Ok(owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BodySpace, Character};

    #[test]
    fn a_shape_needs_a_body_above_it_that_can_carry_more_than_one() {
        let mut doc = SceneDocument::new("Table").unwrap();
        let (top, group, leg, loose) = doc
            .edit(|e| {
                let top = e.insert("Top", None)?;
                e.node(top)?
                    .set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
                let group = e.insert("Legs", Some(top))?;
                let leg = e.insert("Leg", Some(group))?;
                e.node(leg)?.set(Collider::KEY, Collider::default())?;
                Ok((top, group, leg, e.insert("Loose", None)?))
            })
            .unwrap();
        assert_eq!(Collider::owner(&doc, leg).unwrap(), Some(top));
        assert_eq!(Collider::owner(&doc, group).unwrap(), Some(top));
        let fails = |hint: &str, edit: &dyn Fn(&mut crate::Edit) -> SceneResult<()>| {
            let error = doc.clone().edit(|e| edit(e)).unwrap_err().to_string();
            assert!(error.contains(hint), "{error}");
        };
        fails("under a rigid body", &|e| {
            e.node(loose)?.set(Collider::KEY, Collider::default())
        });
        fails("to a child", &|e| {
            e.node(top)?.set(Collider::KEY, Collider::default())
        });
        fails("under a rigid body", &|e| {
            e.node(top)?.components.remove(Body::KEY);
            Ok(())
        });
        fails("single shape", &|e| {
            Character::walker().attach(e.node(top)?)
        });
        fails("0.0001", &|e| {
            e.node(leg)?.set(
                Collider::KEY,
                Collider {
                    size: Vec3::ZERO,
                    ..Collider::default()
                },
            )
        });
        fails("64 colliders", &|e| {
            for i in 0..Collider::LIMIT {
                let id = e.insert(format!("Part {i}"), Some(top))?;
                e.node(id)?.set(Collider::KEY, Collider::default())?;
            }
            Ok(())
        });
    }
}
