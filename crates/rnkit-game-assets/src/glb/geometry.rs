use super::{Document, invalid, label};
use crate::{ModelBounds, ModelScene};
use glam::{Mat4, Vec3};
use gltf::{
    accessor::{DataType as T, Dimensions as D},
    mesh::{Mode, Semantic},
};
use std::io;

#[derive(Clone, Copy)]
struct Aabb {
    min: Vec3,
    max: Vec3,
}
impl Aabb {
    fn empty() -> Self {
        Self {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        }
    }
    fn point(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    fn bounds(self) -> Option<ModelBounds> {
        let b = ModelBounds {
            center: (self.min * 0.5 + self.max * 0.5).to_array(),
            size: (self.max - self.min).to_array(),
        };
        b.is_valid().then_some(b)
    }
}
struct Mesh {
    local: Aabb,
    last_joint: Option<u16>,
}
pub(super) struct Meshes {
    models: Vec<Mesh>,
    pub vertices: usize,
    pub triangles: usize,
}

pub(super) fn meshes(doc: &Document, blob: &[u8]) -> io::Result<Meshes> {
    let mut out = Meshes {
        models: Vec::with_capacity(doc.meshes().len()),
        vertices: 0,
        triangles: 0,
    };
    let mut morph_vertices = 0;
    for mesh in doc.meshes() {
        let mut local = Aabb::empty();
        let mut last_joint = None;
        let mut morphs = None;
        for p in mesh.primitives() {
            let bad = |why: &str| {
                invalid(format!(
                    "mesh {}, primitive {}: {why}",
                    mesh.index(),
                    p.index()
                ))
            };
            let positions = p
                .get(&Semantic::Positions)
                .ok_or_else(|| bad("missing POSITION"))?;
            let n = positions.count();
            out.vertices += n;
            if out.vertices > 2_000_000 {
                return Err(bad("exceeds 2 million vertices. Split the model."));
            }
            if positions.data_type() != T::F32
                || positions.dimensions() != D::Vec3
                || positions.normalized()
            {
                return Err(bad("use uncompressed floating-point VEC3 positions"));
            }
            let reader = p.reader(|_| Some(blob));
            let mut actual = Aabb::empty();
            for pos in reader
                .read_positions()
                .ok_or_else(|| bad("unreadable positions"))?
            {
                actual.point(Vec3::from_array(pos));
            }
            let declared = p.bounding_box();
            let epsilon = actual.min.abs().max(actual.max.abs()).max(Vec3::ONE) * 1e-5;
            if !Vec3::from_array(declared.min)
                .cmple(actual.min + epsilon)
                .all()
                || !Vec3::from_array(declared.max)
                    .cmpge(actual.max - epsilon)
                    .all()
            {
                return Err(bad(
                    "POSITION min/max do not enclose the vertices. Re-export the mesh.",
                ));
            }
            local.point(actual.min);
            local.point(actual.max);
            let mut joints = false;
            let mut weights = false;
            for (semantic, a) in p.attributes() {
                if a.count() != n {
                    return Err(bad("vertex attribute count differs from POSITION"));
                }
                let floats = a.data_type() == T::F32;
                let unsigned = matches!(a.data_type(), T::U8 | T::U16);
                let normal = floats || (a.normalized() && unsigned);
                let valid = match semantic {
                    Semantic::Positions => true,
                    Semantic::Normals => floats && a.dimensions() == D::Vec3,
                    Semantic::Tangents => floats && a.dimensions() == D::Vec4,
                    Semantic::TexCoords(_) => normal && a.dimensions() == D::Vec2,
                    Semantic::Colors(_) => normal && matches!(a.dimensions(), D::Vec3 | D::Vec4),
                    Semantic::Joints(set) => {
                        joints |= set == 0;
                        unsigned && a.dimensions() == D::Vec4 && !a.normalized()
                    }
                    Semantic::Weights(set) => {
                        weights |= set == 0;
                        normal && a.dimensions() == D::Vec4
                    }
                    #[allow(unreachable_patterns)]
                    _ => true,
                };
                if !valid {
                    return Err(bad(&format!("invalid format for {semantic:?}")));
                }
            }
            if joints != weights {
                return Err(bad("provide both JOINTS_0 and WEIGHTS_0"));
            }
            if joints {
                let max = reader
                    .read_joints(0)
                    .ok_or_else(|| bad("missing joints"))?
                    .into_u16()
                    .flatten()
                    .max();
                last_joint = last_joint.max(max);
            }
            let index_count = if let Some(indices) = p.indices() {
                if indices.dimensions() != D::Scalar
                    || !matches!(indices.data_type(), T::U8 | T::U16 | T::U32)
                    || indices.normalized()
                    || indices.count() > 6_000_000
                {
                    return Err(bad(
                        "use unsigned scalar indices, at most 6 million per primitive",
                    ));
                }
                if reader
                    .read_indices()
                    .ok_or_else(|| bad("unreadable indices"))?
                    .into_u32()
                    .any(|index| index as usize >= n)
                {
                    return Err(bad("index refers to a missing vertex"));
                }
                indices.count()
            } else {
                n
            };
            out.triangles += match p.mode() {
                Mode::Triangles if index_count % 3 == 0 => index_count / 3,
                Mode::TriangleStrip if index_count >= 3 => index_count - 2,
                Mode::Lines if index_count % 2 == 0 => 0,
                Mode::LineStrip if index_count >= 2 => 0,
                Mode::Points => 0,
                _ => {
                    return Err(bad(
                        "unsupported topology or incomplete face. Triangulate before export.",
                    ));
                }
            };
            if out.triangles > 2_000_000 {
                return Err(bad("exceeds 2 million triangles. Split the model."));
            }
            let count = p.morph_targets().len();
            morph_vertices += count * n;
            if count > 64
                || morph_vertices > 2_000_000
                || morphs.replace(count).is_some_and(|prev| prev != count)
            {
                return Err(bad("inconsistent or excessive morph targets"));
            }
            for target in p.morph_targets() {
                for a in [target.positions(), target.normals(), target.tangents()]
                    .into_iter()
                    .flatten()
                {
                    if a.count() != n || a.data_type() != T::F32 || a.dimensions() != D::Vec3 {
                        return Err(bad("invalid morph target"));
                    }
                }
            }
        }
        if mesh.weights().is_some_and(|w| Some(w.len()) != morphs) || morphs.is_none() {
            return Err(invalid(format!(
                "mesh {} has missing primitives or incorrect morph weights",
                mesh.index()
            )));
        }
        out.models.push(Mesh { local, last_joint });
    }
    Ok(out)
}

pub(super) struct Hierarchy {
    pub scenes: Vec<ModelScene>,
    /// All scenes containing each node. Bounded at 128 scenes.
    pub membership: Vec<u128>,
}

pub(super) fn scenes(doc: &Document, meshes: &Meshes) -> io::Result<Hierarchy> {
    let n = doc.nodes().len();
    let mut parent = vec![None; n];
    let mut locals = Vec::with_capacity(n);
    for skin in doc.skins() {
        let joints = skin.joints().len();
        if !(1..=256).contains(&joints)
            || skin.inverse_bind_matrices().is_some_and(|a| {
                a.dimensions() != D::Mat4 || a.data_type() != T::F32 || a.count() != joints
            })
        {
            return Err(invalid(format!(
                "skin {} needs 1 to 256 joints and matching bind matrices",
                skin.index()
            )));
        }
    }
    for node in doc.nodes() {
        let id = node.index();
        for child in node.children() {
            if parent[child.index()].replace(id).is_some() {
                return Err(invalid(format!(
                    "node {} has more than one parent",
                    child.index()
                )));
            }
        }
        let local = Mat4::from_cols_array_2d(&node.transform().matrix());
        if !local.is_finite()
            || local.x_axis.w != 0.
            || local.y_axis.w != 0.
            || local.z_axis.w != 0.
            || local.w_axis.w != 1.
        {
            return Err(invalid(format!("node {id} has an invalid transform")));
        }
        locals.push(local);
        if let Some(skin) = node.skin() {
            let last = node
                .mesh()
                .and_then(|m| meshes.models[m.index()].last_joint);
            if last.is_none_or(|last| usize::from(last) >= skin.joints().len()) {
                return Err(invalid(format!(
                    "node {id} has missing skin attributes or an invalid joint"
                )));
            }
        }
        if let Some(weights) = node.weights() {
            let count = node
                .mesh()
                .and_then(|m| m.primitives().next().map(|p| p.morph_targets().len()));
            if count != Some(weights.len()) {
                return Err(invalid(format!("node {id} has incorrect morph weights")));
            }
        }
    }
    // Also check disconnected branches. The renderer processes every node.
    for id in 0..n {
        let mut current = Some(id);
        for _ in 0..128 {
            current = current.and_then(|index| parent[index]);
            if current.is_none() {
                break;
            }
        }
        if current.is_some() {
            return Err(invalid(format!(
                "node {id} has cyclic ancestry or more than 128 levels"
            )));
        }
    }
    let mut membership = vec![0u128; n];
    let mut scenes = Vec::new();
    let mut budget = 65536usize;
    for scene in doc.scenes() {
        let bit = 1u128 << scene.index();
        let mut world = Aabb::empty();
        let mut stack = Vec::new();
        for root in scene.nodes() {
            if parent[root.index()].is_some() {
                return Err(invalid(format!(
                    "scene {} refers to child node {} as a root",
                    scene.index(),
                    root.index()
                )));
            }
            stack.push((root, Mat4::IDENTITY));
        }
        while let Some((node, pose)) = stack.pop() {
            let id = node.index();
            if membership[id] & bit != 0 {
                return Err(invalid(format!(
                    "duplicate node {id} in scene {}",
                    scene.index()
                )));
            }
            membership[id] |= bit;
            budget = budget
                .checked_sub(1)
                .ok_or_else(|| invalid("over 65536 nodes across all scenes"))?;
            let pose = pose * locals[id];
            if !pose.is_finite() {
                return Err(invalid(format!(
                    "node {id} transform exceeds numeric range"
                )));
            }
            if let Some(mesh) = node.mesh() {
                let a = meshes.models[mesh.index()].local;
                for x in [a.min.x, a.max.x] {
                    for y in [a.min.y, a.max.y] {
                        for z in [a.min.z, a.max.z] {
                            let point = pose.transform_point3(Vec3::new(x, y, z));
                            if !point.is_finite() {
                                return Err(invalid(format!("node {id} has out-of-range bounds")));
                            }
                            world.point(point);
                        }
                    }
                }
            }
            stack.extend(node.children().map(|c| (c, pose)));
        }
        scenes.push(ModelScene {
            name: label(scene.name()),
            bounds: world.bounds(),
        });
    }
    for node in doc.nodes() {
        if let Some(skin) = node.skin() {
            let scope = membership[node.index()];
            if skin
                .joints()
                .any(|j| membership[j.index()] & scope != scope)
            {
                return Err(invalid(format!(
                    "node {} references joints outside its scene. Export the full armature.",
                    node.index()
                )));
            }
        }
    }
    Ok(Hierarchy { scenes, membership })
}
