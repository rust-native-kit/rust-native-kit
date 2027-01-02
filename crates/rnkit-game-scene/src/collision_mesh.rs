//! Collision points stored in the scene. A server or a test needs no model
//! file, and every device computes with exactly the same numbers.
use crate::{Body, BodyKind, BodyShape, BodySpace, SceneError, SceneResult};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Shape data for a body or collider set to [`BodyShape::Hull`] or
/// [`BodyShape::Mesh`], in local units before the node's scale. Studio creates
/// it from the assigned model.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollisionMesh {
    pub points: Vec<Vec3>,
    /// Only used by a mesh. A hull needs the points alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub triangles: Vec<[u32; 3]>,
}

impl CollisionMesh {
    pub const KEY: &'static str = "rnkit.collision_mesh";
    /// Convex shapes with more corners cost much and look the same.
    pub const HULL_POINTS: usize = 64;
    pub const TRIANGLES: usize = 8192;

    /// The outermost of any number of points, seen from evenly spread
    /// directions. The hull never sticks out of the original.
    pub fn hull(points: &[Vec3]) -> Result<Self, String> {
        // Rounding first makes points equal that differ by a calculation error.
        let source = Self {
            points: points.to_vec(),
            triangles: Vec::new(),
        }
        .rounded();
        let (center, _) = source.bounds();
        let mut chosen = Vec::with_capacity(Self::HULL_POINTS);
        let golden = std::f32::consts::PI * (3. - 5_f32.sqrt());
        // The six axes first, so that the size is exact.
        let axes = [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .flat_map(|v| [v, -v]);
        // Corners of a box, which few of the spread directions hit exactly.
        let corners = (0..8).map(|i| {
            Vec3::new(
                if i & 1 == 0 { 1. } else { -1. },
                if i & 2 == 0 { 1. } else { -1. },
                if i & 4 == 0 { 1. } else { -1. },
            )
        });
        let count = 256;
        let spread = (0..count).map(|i| {
            let y = 1. - 2. * (i as f32 + 0.5) / count as f32;
            let r = (1. - y * y).sqrt();
            let a = golden * i as f32;
            Vec3::new(a.cos() * r, y, a.sin() * r)
        });
        for direction in axes.chain(corners).chain(spread) {
            // Of a whole face at the same height, take a corner.
            let Some(&far) = source.points.iter().max_by(|a, b| {
                let out = |p: &Vec3| (*p - center).length_squared();
                a.dot(direction)
                    .total_cmp(&b.dot(direction))
                    .then(out(a).total_cmp(&out(b)))
            }) else {
                break;
            };
            if chosen.len() < Self::HULL_POINTS && !chosen.contains(&far) {
                chosen.push(far);
            }
        }
        let mesh = Self {
            points: chosen,
            triangles: Vec::new(),
        };
        mesh.validate()?;
        Ok(mesh)
    }
    /// The surface itself, for level geometry that does not move by itself.
    pub fn surface(points: Vec<Vec3>, triangles: Vec<[u32; 3]>) -> Result<Self, String> {
        if triangles.len() > Self::TRIANGLES {
            return Err(format!(
                "The model has {} triangles, a collision mesh at most {}. Use a simpler model, or several bodies with hulls.",
                triangles.len(),
                Self::TRIANGLES
            ));
        }
        let mesh = Self { points, triangles }.rounded();
        mesh.validate()?;
        Ok(mesh)
    }
    /// About a ten-thousandth of the size, which keeps saved scenes short.
    fn rounded(mut self) -> Self {
        let size = self.bounds().1.max_element();
        if size.is_finite() && size > 0. {
            let step = 10_f32.powf(4. - size.log10().floor());
            for p in &mut self.points {
                *p = (*p * step).round() / step + Vec3::ZERO;
            }
        }
        self
    }
    /// Center and size of the box around all points.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let Some(&first) = self.points.first() else {
            return (Vec3::ZERO, Vec3::ZERO);
        };
        let (min, max) = self
            .points
            .iter()
            .fold((first, first), |(a, b), p| (a.min(*p), b.max(*p)));
        ((min + max) * 0.5, max - min)
    }
    /// Size and center for a [`Body`] or [`crate::Collider`] with this shape.
    /// They describe the space it takes up, the points decide the contacts.
    pub fn extent(&self) -> (Vec3, Vec3) {
        let (center, size) = self.bounds();
        (size.max(Vec3::splat(0.0001)), center)
    }
    pub fn validate(&self) -> Result<(), String> {
        let limit = if self.triangles.is_empty() {
            Self::HULL_POINTS
        } else {
            3 * Self::TRIANGLES
        };
        if self.points.len() < 3 || self.points.len() > limit {
            return Err(format!("Use 3 to {limit} collision points."));
        }
        if self.triangles.len() > Self::TRIANGLES {
            return Err(format!("Use at most {} triangles.", Self::TRIANGLES));
        }
        if self
            .points
            .iter()
            .any(|p| !p.is_finite() || p.abs().max_element() > 100000.)
        {
            return Err("Keep collision points between -100000 and 100000.".into());
        }
        if self
            .triangles
            .iter()
            .flatten()
            .any(|&i| i as usize >= self.points.len())
        {
            return Err("A triangle uses a missing point.".into());
        }
        Ok(())
    }

    /// Checked together with the body, which decides what is allowed.
    pub(crate) fn check(
        mesh: Option<&Self>,
        body: &Body,
        part: bool,
        parts: bool,
    ) -> Result<(), String> {
        let wants = matches!(body.shape, BodyShape::Hull | BodyShape::Mesh);
        let Some(mesh) = mesh.filter(|_| wants) else {
            return if wants {
                Err(
                    "The collision shape is missing. Assign a model and choose the shape again."
                        .into(),
                )
            } else {
                Ok(())
            };
        };
        mesh.validate()?;
        if body.shape == BodyShape::Mesh {
            if mesh.triangles.is_empty() {
                return Err("This shape has no triangles. Choose Mesh again.".into());
            }
            if body.space == BodySpace::Planar {
                return Err("A mesh needs the 3D world. Use Hull for a 2D outline.".into());
            }
            if body.kind == BodyKind::Dynamic {
                return Err(
                    "A mesh is hollow and cannot fall. Use Hull, or set Motion to Fixed.".into(),
                );
            }
            if part || parts {
                return Err("Give a mesh a body of its own, without child colliders.".into());
            }
        }
        let (_, size) = mesh.bounds();
        let flat = if body.space == BodySpace::Planar {
            size.truncate().min_element()
        } else {
            size.min_element()
        };
        if body.shape == BodyShape::Hull && flat < size.max_element() * 1e-4 {
            return Err("The points lie in a plane. Use a thin box instead.".into());
        }
        Ok(())
    }
    pub(crate) fn read(node: &crate::Node, id: crate::NodeId) -> SceneResult<Option<Self>> {
        node.read(Self::KEY)
            .map_err(|e| SceneError::Component(id, e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere(n: usize) -> Vec<Vec3> {
        (0..n)
            .map(|i| {
                let y = 1. - 2. * (i as f32 + 0.5) / n as f32;
                let r = (1. - y * y).sqrt();
                let a = i as f32 * 2.399_963;
                Vec3::new(a.cos() * r, y, a.sin() * r)
            })
            .collect()
    }

    #[test]
    fn a_hull_keeps_the_size_within_its_point_budget() {
        let hull = CollisionMesh::hull(&sphere(20_000)).unwrap();
        assert!(hull.points.len() <= 64 && hull.points.len() > 40);
        assert!((hull.bounds().1 - Vec3::splat(2.)).abs().max_element() < 0.01);
        // Inner points and duplicates never survive.
        let mut cube: Vec<_> = (0..1000)
            .map(|i| Vec3::new((i % 10) as f32, (i / 10 % 10) as f32, (i / 100) as f32))
            .collect();
        cube.extend(cube.clone());
        let hull = CollisionMesh::hull(&cube).unwrap();
        assert_eq!(hull.points.len(), 8);
        assert_eq!(hull.bounds(), (Vec3::splat(4.5), Vec3::splat(9.)));
        assert!(CollisionMesh::hull(&[Vec3::ZERO; 9]).is_err());
    }

    #[test]
    fn invalid_data_and_impossible_uses_are_explained() {
        let square = vec![Vec3::ZERO, Vec3::X, Vec3::ONE];
        assert!(CollisionMesh::surface(square.clone(), vec![[0, 1, 3]]).is_err());
        let error = CollisionMesh::surface(square.clone(), vec![[0, 1, 2]; 9000]).unwrap_err();
        assert!(error.contains("9000 triangles"));
        let mesh = CollisionMesh::surface(square, vec![[0, 1, 2]]).unwrap();
        let body = |space, kind, shape| Body {
            kind,
            shape,
            ..Body::dynamic(space)
        };
        use {BodyKind::*, BodyShape::*, BodySpace::*};
        for (body, part, hint) in [
            (body(Spatial, Dynamic, Mesh), false, "cannot fall"),
            (body(Planar, Fixed, Mesh), false, "3D world"),
            (body(Spatial, Fixed, Mesh), true, "body of its own"),
        ] {
            let error = CollisionMesh::check(Some(&mesh), &body, part, false).unwrap_err();
            assert!(error.contains(hint), "{error}");
        }
        let fixed = body(Spatial, Fixed, Mesh);
        assert!(CollisionMesh::check(None, &fixed, false, false).is_err());
        CollisionMesh::check(Some(&mesh), &fixed, false, false).unwrap();
        CollisionMesh::check(None, &body(Spatial, Dynamic, Box), false, false).unwrap();
    }
}
