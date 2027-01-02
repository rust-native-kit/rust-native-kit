//! Baked, vertex-painted geometry. Use one builder per material and spatial
//! chunk. Produces either static geometry or an indexed skinned mesh.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

#[derive(Clone, Copy, Debug)]
pub struct Influence {
    pub joints: [u16; 4],
    pub weights: [f32; 4],
}
impl Influence {
    pub const fn rigid(joint: u16) -> Self {
        Self {
            joints: [joint, 0, 0, 0],
            weights: [1., 0., 0., 0.],
        }
    }
    pub fn between(a: u16, b: u16, weight: f32) -> Self {
        let w = weight.clamp(0., 1.);
        Self {
            joints: [a, b, 0, 0],
            weights: [1. - w, w, 0., 0.],
        }
    }
}
impl Default for Influence {
    fn default() -> Self {
        Self::rigid(0)
    }
}
#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub color: Color,
    pub skin: Influence,
}
impl Vertex {
    pub fn new(position: Vec3, normal: Vec3, color: Color) -> Self {
        Self {
            position,
            normal,
            color,
            uv: Vec2::ZERO,
            skin: Influence::default(),
        }
    }
    pub fn uv(mut self, uv: Vec2) -> Self {
        self.uv = uv;
        self
    }
    pub fn skin(mut self, influence: Influence) -> Self {
        self.skin = influence;
        self
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum GeometryError {
    Empty,
    InvalidVertex(usize),
    Joint(usize),
    MissingVertex(u32),
    InvalidBounds,
}

#[derive(Default)]
pub struct Geometry {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl Geometry {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
    pub fn vertex(&mut self, v: Vertex) -> u32 {
        let i = self.vertices.len() as u32;
        self.vertices.push(v);
        i
    }
    pub fn face(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }
    pub fn triangle(&mut self, points: [Vec3; 3], color: Color, influence: Influence) {
        let [a, b, c] = points;
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let [i, j, k] = points.map(|p| self.vertex(Vertex::new(p, n, color).skin(influence)));
        self.face(i, j, k);
    }
    pub fn quad(&mut self, points: [Vec3; 4], color: Color, skin: Influence) {
        let [a, b, c, d] = points;
        let Some(n) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        let [i, j, k, l] = [(a, Vec2::ZERO), (b, Vec2::X), (c, Vec2::ONE), (d, Vec2::Y)]
            .map(|(p, uv)| self.vertex(Vertex::new(p, n, color).skin(skin).uv(uv)));
        self.face(i, j, k);
        self.face(i, k, l);
    }
    pub fn cuboid(
        &mut self,
        center: Vec3,
        size: Vec3,
        rotation: Quat,
        color: Color,
        skin: Influence,
    ) {
        let half = size * 0.5;
        for i in 0..3 {
            for sign in [-1., 1.] {
                let a = Vec3::AXES[i] * sign;
                let u = Vec3::AXES[(i + 1) % 3] * sign;
                let v = Vec3::AXES[(i + 2) % 3];
                self.quad(
                    [a - u - v, a + u - v, a + u + v, a - u + v]
                        .map(|p| center + rotation * (p * half)),
                    color,
                    skin,
                );
            }
        }
    }
    /// A tapered cylinder, with a stable frame even when aligned with Y.
    pub fn tapered(
        &mut self,
        endpoints: [Vec3; 2],
        radii: [f32; 2],
        sides: usize,
        color: Color,
        skin: Influence,
    ) {
        let [a, b] = endpoints;
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let (u, v) = axis.any_orthonormal_pair();
        let sides = sides.max(3);
        let mut last = u;
        for i in 1..=sides {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            let next = u * c + v * s;
            let p = a + last * radii[0];
            let q = a + next * radii[0];
            let r = b + next * radii[1];
            let t = b + last * radii[1];
            if radii[0] <= 0. {
                self.triangle([p, r, t], color, skin);
            } else if radii[1] <= 0. {
                self.triangle([p, q, r], color, skin);
            } else {
                self.quad([p, q, r, t], color, skin);
            }
            if radii[0] > 0. {
                self.triangle([a, q, p], color, skin);
            }
            if radii[1] > 0. {
                self.triangle([b, t, r], color, skin);
            }
            last = next;
        }
    }

    pub fn ellipsoid(
        &mut self,
        center: Vec3,
        radius: Vec3,
        rotation: Quat,
        sides: usize,
        color: Color,
        skin: Influence,
    ) {
        if radius.min_element() <= 0. {
            return;
        }
        let sides = sides.max(4);
        let rings = (sides / 2).max(3);
        let stride = sides as u32 + 1;
        for j in 0..=rings {
            let v = j as f32 / rings as f32;
            let (sr, cr) = (v * std::f32::consts::PI).sin_cos();
            for i in 0..=sides {
                let u = i as f32 / sides as f32;
                let (sa, ca) = (u * std::f32::consts::TAU).sin_cos();
                let unit = vec3(ca * sr, cr, sa * sr);
                let normal = rotation * (unit / radius).normalize();
                let k = self.vertex(
                    Vertex::new(center + rotation * (unit * radius), normal, color)
                        .skin(skin)
                        .uv(vec2(u, v)),
                );
                if i > 0 && j > 0 {
                    if j > 1 {
                        self.face(k - stride - 1, k - stride, k);
                    }
                    if j < rings {
                        self.face(k - stride - 1, k, k - 1);
                    }
                }
            }
        }
    }

    pub fn bake(self, joints: Option<usize>) -> Result<Mesh, GeometryError> {
        if self.indices.is_empty() {
            return Err(GeometryError::Empty);
        }
        let n = self.vertices.len();
        if let Some(&i) = self.indices.iter().find(|&&i| i as usize >= n) {
            return Err(GeometryError::MissingVertex(i));
        }
        let mut positions = Vec::with_capacity(n);
        let mut normals = Vec::with_capacity(n);
        let mut colors = Vec::with_capacity(n);
        let mut uv = Vec::with_capacity(n);
        let mut bones = Vec::new();
        let mut weights = Vec::new();
        if joints.is_some() {
            bones.reserve(n);
            weights.reserve(n);
        }
        for (i, v) in self.vertices.into_iter().enumerate() {
            let c = v.color.to_linear().to_f32_array();
            if !v.position.is_finite()
                || !v.normal.is_normalized()
                || !v.uv.is_finite()
                || !c.iter().all(|v| v.is_finite())
            {
                return Err(GeometryError::InvalidVertex(i));
            }
            if let Some(count) = joints {
                let mut w = v.skin.weights;
                let sum = w.iter().sum::<f32>();
                if !sum.is_finite()
                    || sum <= 1e-6
                    || w.iter().any(|v| *v < 0.)
                    || v.skin.joints.iter().any(|&j| j as usize >= count)
                {
                    return Err(GeometryError::Joint(i));
                }
                for a in &mut w {
                    *a /= sum;
                }
                bones.push(v.skin.joints);
                weights.push(w);
            }
            positions.push(v.position.to_array());
            normals.push(v.normal.to_array());
            colors.push(c);
            uv.push(v.uv.to_array());
        }
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(self.indices));
        if joints.is_none() {
            return Ok(mesh);
        }
        mesh.with_inserted_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(bones),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights)
        .with_generated_skinned_mesh_bounds()
        .map_err(|_| GeometryError::InvalidBounds)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_normals_point_outward_and_indices_match() {
        let mut g = Geometry::default();
        let weight = Influence::rigid(0);
        g.ellipsoid(
            Vec3::ZERO,
            vec3(0.6, 1.8, 1.3),
            Quat::from_rotation_y(0.4),
            12,
            Color::WHITE,
            weight,
        );
        g.cuboid(Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, Color::WHITE, weight);
        g.tapered([Vec3::NEG_Y, Vec3::Y], [1., 0.8], 9, Color::WHITE, weight);
        for t in g.indices.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| g.vertices[i as usize]);
            assert!(
                a.normal.dot(a.position) > 0.,
                "{:?} {:?}",
                a.position,
                a.normal
            );
            assert!(
                (b.position - a.position)
                    .cross(c.position - a.position)
                    .dot(a.normal)
                    > 0.
            );
        }
        assert!(g.bake(Some(1)).is_ok());
    }
    #[test]
    fn invalid_rig_references_are_reported_before_upload() {
        let mut g = Geometry::default();
        g.triangle(
            [Vec3::ZERO, Vec3::X, Vec3::Y],
            Color::WHITE,
            Influence::rigid(8),
        );
        assert!(matches!(g.bake(Some(2)), Err(GeometryError::Joint(0))));
    }
}
