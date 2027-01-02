//! Materials and texture positions of shapes that have a surface.
use super::*;
use crate::{scene::Surface3D, streaming::surfaces::SurfaceImages};
use bevy::mesh::VertexAttributeValues;
use std::{
    f32::consts::PI,
    hash::{Hash, Hasher},
    sync::Arc,
};

/// Shapes with the same values share one material.
#[derive(Clone)]
pub(super) struct Skin(pub Arc<Surface3D>);
impl Skin {
    fn numbers(&self) -> [u32; 4] {
        let s = &*self.0;
        [s.tile, s.brightness, s.opacity, s.cutout].map(f32::to_bits)
    }
}
impl PartialEq for Skin {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.numbers() == other.numbers() && self.0 == other.0
    }
}
impl Eq for Skin {}
impl Hash for Skin {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.numbers().hash(state);
        (self.0.glow, self.0.pixelated, self.0.reflections).hash(state);
        for (id, color) in self.0.images() {
            (id, color).hash(state);
        }
    }
}

/// How images lie on a shape of a certain size.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Wrap {
    /// Millimeters, so that rounding does not make new geometry.
    size: [u32; 3],
    tile: u32,
    bumps: bool,
}
impl Wrap {
    pub(super) fn new(surface: &Surface3D, size: Vec3) -> Option<Self> {
        surface.images().next()?;
        let bumps = surface.normal_image.is_some();
        if surface.tile == 0. {
            return bumps.then_some(Self {
                size: [0; 3],
                tile: 0,
                bumps,
            });
        }
        Some(Self {
            size: (size * 1000.).round().as_uvec3().to_array(),
            tile: surface.tile.to_bits(),
            bumps,
        })
    }
    pub(super) fn apply(self, shape: Shape, mesh: &mut Mesh) {
        if self.tile != 0 {
            let size = Vec3::from(self.size.map(|n| n as f32 / 1000.));
            place(shape, mesh, size / f32::from_bits(self.tile));
        }
        if self.bumps {
            if let Err(e) = mesh.generate_tangents() {
                warn!("Bumps cannot be shown on this shape ({e})");
            }
            repair_tangents(mesh);
        }
    }
}

/// Whether some corner has no direction for bumps, as at the pole of a ball.
/// It becomes an invalid color on the graphics card, which glow and smoothing
/// then spread over the whole picture.
pub(crate) fn broken_tangents(mesh: &Mesh) -> bool {
    match mesh.attribute(Mesh::ATTRIBUTE_TANGENT) {
        Some(VertexAttributeValues::Float32x4(v)) => v.iter().any(|t| !usable(t)),
        _ => false,
    }
}
fn usable(&[x, y, z, w]: &[f32; 4]) -> bool {
    let length = vec3(x, y, z).length_squared();
    (0.01..100.).contains(&length) && w.abs() == 1.
}
/// Give those corners any direction along the surface.
pub(crate) fn repair_tangents(mesh: &mut Mesh) {
    if !broken_tangents(mesh) {
        return;
    }
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL).cloned()
    else {
        return;
    };
    if let Some(VertexAttributeValues::Float32x4(tangents)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_TANGENT)
    {
        for (tangent, normal) in tangents.iter_mut().zip(normals) {
            if !usable(tangent) {
                let normal = Vec3::from(normal).try_normalize().unwrap_or(Vec3::Y);
                *tangent = normal.any_orthonormal_vector().extend(1.).to_array();
            }
        }
    }
}

/// Texture positions for an object of `size` images in each direction.
fn place(shape: Shape, mesh: &mut Mesh, size: Vec3) {
    let points = |mesh: &Mesh, key| match mesh.attribute(key) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => Vec::new(),
    };
    let positions = points(mesh, Mesh::ATTRIBUTE_POSITION);
    let normals = points(mesh, Mesh::ATTRIBUTE_NORMAL);
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    else {
        return;
    };
    // Whole images around, or the seam would show.
    let around = (PI * (size.x + size.z) * 0.5).round().max(1.);
    for ((uv, p), n) in uvs.iter_mut().zip(positions).zip(normals) {
        // From a corner, so that the pattern starts at an edge.
        let q = (Vec3::from(p) + 0.5) * size;
        let back = (0.5 - Vec3::from(p)) * size;
        let flat = |n: [f32; 3]| {
            if n[1].abs() > 0.5 {
                [q.x, if n[1] > 0. { q.z } else { back.z }]
            } else if n[0].abs() > 0.5 {
                [if n[0] > 0. { back.z } else { q.z }, back.y]
            } else {
                [if n[2] > 0. { q.x } else { back.x }, back.y]
            }
        };
        *uv = match shape {
            Shape::Box | Shape::Rectangle | Shape::Disc => flat(n),
            Shape::Cylinder if n[1].abs() > 0.5 => flat(n),
            Shape::Cylinder => [uv[0] * around, back.y],
            Shape::Sphere => [uv[0] * around, uv[1] * PI * 0.5 * size.y],
        };
    }
}

pub(super) fn material(p: Primitive, surface: &Surface3D) -> StandardMaterial {
    let mut material = super::material(p);
    let [r, g, b] = surface.glow;
    material.emissive = Color::srgb_u8(r, g, b).to_linear() * surface.brightness;
    if surface.detail_image.is_some() {
        // The image decides. The values of the shape scale it.
        material.metallic = 1.;
        material.perceptual_roughness = 1.;
    }
    if surface.opacity < 1. {
        material.base_color.set_alpha(surface.opacity);
        material.alpha_mode = AlphaMode::Blend;
        // The far side of a glass box would be drawn over the near one.
        if !matches!(p.shape, Shape::Rectangle | Shape::Disc) {
            material.double_sided = false;
            material.cull_mode = Some(bevy::render::render_resource::Face::Back);
        }
    } else if surface.cutout > 0. {
        material.alpha_mode = AlphaMode::Mask(surface.cutout);
    }
    material
}

/// Materials that wait for images or change with them.
#[derive(Resource, Default)]
pub(super) struct Dressed {
    list: Vec<(AssetId<StandardMaterial>, Arc<Surface3D>)>,
    fresh: usize,
    revision: u64,
}
impl Dressed {
    pub(super) fn add(&mut self, material: &Handle<StandardMaterial>, surface: &Arc<Surface3D>) {
        if surface.images().next().is_some() {
            self.list.push((material.id(), surface.clone()));
            self.fresh += 1;
        }
    }
}

pub(super) fn dress(
    images: Option<Res<SurfaceImages>>,
    mut dressed: ResMut<Dressed>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(images) = images else { return };
    let start = if dressed.revision != images.revision {
        0
    } else {
        dressed.list.len() - dressed.fresh.min(dressed.list.len())
    };
    dressed.revision = images.revision;
    dressed.fresh = 0;
    if start == dressed.list.len() {
        return;
    }
    dressed.list.retain(|(id, _)| materials.contains(*id));
    for (id, surface) in dressed.list.iter().skip(if start == 0 { 0 } else { start }) {
        let Some(mut material) = materials.get_mut(*id) else {
            continue;
        };
        let find = |image: &Option<crate::scene::SpriteImage>, color| {
            images.get(&image.as_ref()?.id, color, surface.pixelated)
        };
        material.base_color_texture = find(&surface.color_image, true);
        material.normal_map_texture = find(&surface.normal_image, false);
        material.metallic_roughness_texture = find(&surface.detail_image, false);
        material.occlusion_texture = material.metallic_roughness_texture.clone();
        material.emissive_texture = find(&surface.glow_image, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn uvs(shape: Shape, size: Vec3, tile: f32) -> (Vec2, Vec2) {
        let surface = Surface3D {
            tile,
            ..Surface3D::new("wall".parse().unwrap())
        };
        let mut shapes = detail::Shapes::default();
        let mut meshes = Assets::<Mesh>::default();
        let (mesh, _) = shapes.start(shape, Wrap::new(&surface, size), &mut meshes);
        let Some(VertexAttributeValues::Float32x2(uv)) =
            meshes.get(&mesh).unwrap().attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no texture positions");
        };
        let all = uv.iter().map(|&v| Vec2::from(v));
        (
            all.clone().reduce(Vec2::min).unwrap(),
            all.reduce(Vec2::max).unwrap(),
        )
    }
    #[test]
    fn images_keep_their_size_on_large_objects() {
        // A wall of 10 by 3 meters with one image every 2 meters.
        let (min, max) = uvs(Shape::Box, vec3(10., 3., 0.2), 2.);
        assert!(min.abs_diff_eq(Vec2::ZERO, 1e-3) && max.abs_diff_eq(vec2(5., 1.5), 1e-3));
        let (min, max) = uvs(Shape::Rectangle, vec3(4., 4., 1.), 1.);
        assert!(min.abs_diff_eq(Vec2::ZERO, 1e-3) && max.abs_diff_eq(vec2(4., 4.), 1e-3));
        // Whole images around a column.
        let (_, max) = uvs(Shape::Cylinder, vec3(1., 5., 1.), 1.);
        assert!(max.abs_diff_eq(vec2(3., 5.), 1e-3), "{max}");
        let (_, max) = uvs(Shape::Box, vec3(10., 3., 0.2), 0.);
        assert_eq!(max, Vec2::ONE, "stretched once over each face");
    }
    #[test]
    fn equal_surfaces_share_and_unused_geometry_leaves() {
        let a = Skin(Arc::new(Surface3D::new("wall".parse().unwrap())));
        let b = Skin(Arc::new(Surface3D::new("wall".parse().unwrap())));
        let c = Skin(Arc::new(Surface3D::new("roof".parse().unwrap())));
        assert!(a == b && a != c);
        let mut set = bevy::platform::collections::HashSet::new();
        set.extend([a, b, c]);
        assert_eq!(set.len(), 2);
        let mut shapes = detail::Shapes::default();
        let mut meshes = Assets::<Mesh>::default();
        let surface = Surface3D::new("wall".parse().unwrap());
        let wrap = |x| Wrap::new(&surface, vec3(x, 1., 1.));
        let kept = shapes.start(Shape::Box, wrap(1.), &mut meshes);
        drop(shapes.start(Shape::Box, wrap(2.), &mut meshes));
        shapes.start(Shape::Box, None, &mut meshes);
        assert_eq!(shapes.len(), 3);
        shapes.tidy();
        assert_eq!(shapes.len(), 2);
        drop(kept);
    }
    #[test]
    fn bumps_have_a_direction_at_every_corner() {
        let surface = Surface3D {
            normal_image: Some(crate::scene::SpriteImage {
                id: "bumps".parse().unwrap(),
            }),
            ..Surface3D::default()
        };
        for shape in [
            Shape::Box,
            Shape::Sphere,
            Shape::Cylinder,
            Shape::Rectangle,
            Shape::Disc,
        ] {
            for tile in [0., 0.7] {
                let surface = Surface3D {
                    tile,
                    ..surface.clone()
                };
                let mut shapes = detail::Shapes::default();
                let mut meshes = Assets::<Mesh>::default();
                let wrap = Wrap::new(&surface, vec3(2., 0.5, 1.));
                let (mesh, _) = shapes.start(shape, wrap, &mut meshes);
                let mesh = meshes.get(&mesh).unwrap();
                let Some(VertexAttributeValues::Float32x4(tangents)) =
                    mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
                else {
                    panic!("{shape:?} has no tangents");
                };
                let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!();
                };
                for (t, n) in tangents.iter().zip(normals) {
                    let (t, w, n) = (vec3(t[0], t[1], t[2]), t[3], Vec3::from(*n));
                    assert!(
                        (t.length() - 1.).abs() < 1e-3 && t.dot(n).abs() < 1e-2 && w.abs() == 1.,
                        "{shape:?} {tile} {t} {w} {n}"
                    );
                }
            }
        }
    }
}
