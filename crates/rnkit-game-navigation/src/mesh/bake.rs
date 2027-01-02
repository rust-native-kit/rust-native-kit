use super::*;
use std::collections::HashMap;

impl NavMesh {
    /// Bake an indexed triangle soup. Coplanar partial edges and T-junctions
    /// must be split in the source. A shared point alone never creates a door.
    /// Invalid geometry fails before a new mesh is returned to the caller.
    pub fn bake(
        vertices: &[Vec3],
        triangles: &[[u32; 3]],
        settings: BakeSettings,
    ) -> Result<Self, NavError> {
        if !(0.0..90.0).contains(&settings.max_slope_degrees)
            || !settings.snap.is_finite()
            || settings.snap < 0.
        {
            return Err(NavError::InvalidBakeSettings);
        }
        if vertices.len() > MAX_VERTICES || triangles.len() > MAX_TRIANGLES {
            return Err(NavError::TooLarge);
        }
        let (points, remap) = weld(vertices, settings.snap)?;
        let mut report = BakeReport {
            welded_vertices: vertices.len() - points.len(),
            ..Default::default()
        };
        let mut faces = Vec::with_capacity(triangles.len());
        let min_y = f64::from(settings.max_slope_degrees).to_radians().cos();
        for (index, &triangle) in triangles.iter().enumerate() {
            let mut ids = [0; 3];
            for (slot, vertex) in ids.iter_mut().zip(triangle) {
                *slot = *remap.get(vertex as usize).ok_or(NavError::MissingVertex {
                    triangle: index,
                    vertex,
                })?;
            }
            let pts = ids.map(|v| points[v as usize]);
            let [a, b, c] = pts.map(|v| v.as_dvec3());
            let ab = b - a;
            let ac = c - a;
            let normal = ab.cross(ac);
            let length = normal.length();
            if length <= f64::EPSILON * ab.length() * ac.length() {
                report.degenerate += 1;
                continue;
            }
            if !settings.two_sided && normal.y < 0. {
                report.back_faces += 1;
                continue;
            }
            if normal.y == 0. || normal.y.abs() < (min_y - 1e-12) * length {
                report.steep += 1;
                continue;
            }
            if normal.y > 0. {
                ids.swap(1, 2);
            }
            faces.push(Face {
                vertices: ids,
                neighbors: [NONE; 3],
                source: index as u32,
                center: mean(pts),
            });
        }
        if faces.is_empty() {
            return Err(NavError::NoWalkableFaces);
        }
        report.accepted = faces.len();
        report.connected_edges = join(&mut faces)?;
        let index = index::Index::build(&points, &faces);
        Ok(Self {
            plain_floor: false,
            cost: vec![1; faces.len()],
            surface: Arc::new(Surface {
                vertices: points,
                faces,
                report,
                index,
            }),
            revision: Arc::new(()),
            generation: 0,
        })
    }
}

fn weld(input: &[Vec3], interval: f32) -> Result<(Vec<Vec3>, Vec<u32>), NavError> {
    let mut vertices = Vec::with_capacity(input.len());
    let mut remap = Vec::with_capacity(input.len());
    let mut unique = HashMap::with_capacity(input.len());
    let step = f64::from(interval);
    for (i, &point) in input.iter().enumerate() {
        let p = if step > 0. {
            ((point.as_dvec3() / step).round() * step).as_vec3()
        } else {
            point
        };
        if !p.is_finite() {
            return Err(NavError::InvalidVertex(i));
        }
        let key = p.to_array().map(|x| if x == 0. { 0 } else { x.to_bits() });
        let id = unique.entry(key).or_insert_with(|| {
            let id = vertices.len() as u32;
            vertices.push(p);
            id
        });
        remap.push(*id);
    }
    Ok((vertices, remap))
}

fn join(faces: &mut [Face]) -> Result<usize, NavError> {
    // Sorting also gives the same diagnostics regardless of the random
    // seed of the vertex table. Peak storage is bounded by 3 edges/face.
    let mut edges = Vec::with_capacity(faces.len() * 3);
    for (i, face) in faces.iter().enumerate() {
        for edge in 0..3 {
            let a = face.vertices[edge];
            let b = face.vertices[(edge + 1) % 3];
            edges.push(((a.min(b), a.max(b)), i as u32, edge as u8));
        }
    }
    edges.sort_unstable();
    let mut joined = 0;
    for group in edges.chunk_by(|a, b| a.0 == b.0) {
        if group.len() < 2 {
            continue;
        }
        if group.len() > 2 {
            return Err(NavError::NonManifoldEdge {
                triangle: faces[group[2].1 as usize].source as usize,
            });
        }
        let (_, a, i) = group[0];
        let (_, b, j) = group[1];
        if faces[a as usize].vertices[i as usize] == faces[b as usize].vertices[j as usize] {
            return Err(NavError::OverlappingFaces {
                triangle: faces[b as usize].source as usize,
            });
        }
        faces[a as usize].neighbors[i as usize] = b;
        faces[b as usize].neighbors[j as usize] = a;
        joined += 1;
    }
    Ok(joined)
}
