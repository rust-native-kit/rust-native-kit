//! Rest-pose triangles for collision. Uses the same preflight as rendering.
use super::{Document, invalid};
use glam::{Mat4, Vec3};
use gltf::mesh::Mode;
use std::{collections::HashMap, io};

/// Points and triangles of one scene in its own space, with equal points merged.
pub type Surface = (Vec<[f32; 3]>, Vec<[u32; 3]>);

pub(super) fn read(doc: &Document, blob: &[u8], scene: u16) -> io::Result<Surface> {
    let scene = doc
        .scenes()
        .nth(usize::from(scene))
        .ok_or_else(|| invalid(format!("no scene {scene}")))?;
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    let mut known = HashMap::new();
    let mut stack: Vec<_> = scene.nodes().map(|n| (n, Mat4::IDENTITY)).collect();
    while let Some((node, parent)) = stack.pop() {
        let pose = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
        // A mirrored node turns its triangles inside out.
        let mirrored = pose.determinant() < 0.;
        for p in node.mesh().iter().flat_map(|m| m.primitives()) {
            let reader = p.reader(|_| Some(blob));
            let Some(positions) = reader.read_positions() else {
                continue;
            };
            let ids: Vec<u32> = positions
                .map(|v| {
                    // Adding zero turns -0 into 0, which has different bits.
                    let v = pose.transform_point3(Vec3::from_array(v)) + Vec3::ZERO;
                    *known
                        .entry(v.to_array().map(f32::to_bits))
                        .or_insert_with(|| {
                            points.push(v.to_array());
                            points.len() as u32 - 1
                        })
                })
                .collect();
            let order: Vec<u32> = match reader.read_indices() {
                Some(indices) => indices.into_u32().collect(),
                None => (0..ids.len() as u32).collect(),
            };
            let mut add = |[a, b, c]: [u32; 3]| {
                let [a, b, c] = [a, b, c].map(|i| ids[i as usize]);
                if a != b && b != c && a != c {
                    triangles.push(if mirrored { [a, c, b] } else { [a, b, c] });
                }
            };
            match p.mode() {
                Mode::Triangles => {
                    for t in order.chunks_exact(3) {
                        add([t[0], t[1], t[2]]);
                    }
                }
                Mode::TriangleStrip => {
                    for (i, t) in order.windows(3).enumerate() {
                        add(if i % 2 == 0 {
                            [t[0], t[1], t[2]]
                        } else {
                            [t[1], t[0], t[2]]
                        });
                    }
                }
                _ => {}
            }
        }
        stack.extend(node.children().map(|c| (c, pose)));
    }
    if triangles.is_empty() {
        return Err(invalid("the scene has no triangles"));
    }
    Ok((points, triangles))
}
