//! Lighter versions of the meshes in a GLB, made once when a game is built.
//! They travel in a chunk of their own at the end of the file, which the glTF
//! format reserves for this. Other programs skip it.
use crate::{MAX_GLB_BYTES, glb};
use gltf::mesh::Mode;
use std::{collections::HashMap, io};

mod simplify;
pub use simplify::{LighterMesh, lighter_meshes};

/// Meshes with fewer triangles are cheap enough as they are.
pub const LEAST_TRIANGLES: usize = 200;
pub(crate) const CHUNK: &[u8; 4] = b"RNKL";
const VERSION: u32 = 1;

/// Versions by mesh and primitive index of the file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LighterFile(HashMap<(u32, u32), LighterPart>);
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LighterPart {
    /// Vertices of the primitive in the file. A renderer that split or joined
    /// them has to make its own versions.
    pub vertices: u32,
    pub versions: Vec<LighterMesh>,
}
impl LighterFile {
    pub fn get(&self, mesh: usize, primitive: usize) -> Option<&LighterPart> {
        let key = (u32::try_from(mesh).ok()?, u32::try_from(primitive).ok()?);
        self.0.get(&key)
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn bad() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "GLB: damaged lighter versions. Build the assets again.",
    )
}

/// Add the versions to a checked GLB. The file stays as it is if there is
/// nothing to add or if it would become too large.
pub fn embed_lighter(mut glb: Vec<u8>) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    let mut put = |v: u32| data.extend_from_slice(&v.to_le_bytes());
    let mut parts = 0;
    {
        let (doc, blob) = glb::parts(&glb)?;
        let mut all = Vec::new();
        for mesh in doc.meshes() {
            for p in mesh.primitives() {
                if p.mode() != Mode::Triangles || p.morph_targets().next().is_some() {
                    continue;
                }
                let reader = p.reader(|_| Some(blob));
                let (Some(positions), Some(indices)) =
                    (reader.read_positions(), reader.read_indices())
                else {
                    continue;
                };
                let indices: Vec<u32> = indices.into_u32().collect();
                if indices.len() < LEAST_TRIANGLES * 3 {
                    continue;
                }
                let positions: Vec<_> = positions.collect();
                let versions = lighter_meshes(&positions, &indices);
                if !versions.is_empty() {
                    all.push((mesh.index(), p.index(), positions.len(), versions));
                }
            }
        }
        put(VERSION);
        put(all.len() as u32);
        for (mesh, primitive, vertices, versions) in all {
            parts += 1;
            for v in [mesh, primitive, vertices, versions.len()] {
                put(v as u32);
            }
            for version in versions {
                put(version.error.to_bits());
                put(version.indices.len() as u32);
                version.indices.into_iter().for_each(&mut put);
            }
        }
    }
    if parts == 0 || glb.len() + data.len() + 8 > MAX_GLB_BYTES {
        return Ok(glb);
    }
    glb.extend_from_slice(&(data.len() as u32).to_le_bytes());
    glb.extend_from_slice(CHUNK);
    glb.extend_from_slice(&data);
    let length = glb.len() as u32;
    glb[8..12].copy_from_slice(&length.to_le_bytes());
    Ok(glb)
}

/// Take the versions out again, which leaves the original file.
pub fn take_lighter(mut glb: Vec<u8>) -> io::Result<(Vec<u8>, LighterFile)> {
    let word = |at: usize| -> Option<u32> {
        let bytes = glb.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    // Header, then each chunk with its length and kind.
    let mut at = 12;
    while let (Some(length), Some(kind)) = (word(at), glb.get(at + 4..at + 8)) {
        if kind != CHUNK {
            at = at.saturating_add(8).saturating_add(length as usize);
            continue;
        }
        let end = (at + 8).checked_add(length as usize).ok_or_else(bad)?;
        let file = read(glb.get(at + 8..end).ok_or_else(bad)?)?;
        if end != glb.len() {
            return Err(bad());
        }
        glb.truncate(at);
        glb[8..12].copy_from_slice(&(at as u32).to_le_bytes());
        return Ok((glb, file));
    }
    Ok((glb, LighterFile::default()))
}
fn read(data: &[u8]) -> io::Result<LighterFile> {
    let mut words = data
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let mut next = || words.next().ok_or_else(bad);
    if next()? != VERSION {
        // Made by another version of the engine. The game makes its own.
        return Ok(LighterFile::default());
    }
    let mut file = LighterFile::default();
    for _ in 0..next()? {
        let key = (next()?, next()?);
        let vertices = next()?;
        let mut versions = Vec::new();
        for _ in 0..next()? {
            let error = f32::from_bits(next()?);
            let count = next()? as usize;
            // Never reserve more than the data can hold.
            if !(0. ..f32::INFINITY).contains(&error)
                || !count.is_multiple_of(3)
                || count > data.len() / 4
            {
                return Err(bad());
            }
            let indices = (0..count)
                .map(|_| next().and_then(|i| if i < vertices { Ok(i) } else { Err(bad()) }))
                .collect::<io::Result<Vec<u32>>>()?;
            versions.push(LighterMesh { indices, error });
        }
        file.0.insert(key, LighterPart { vertices, versions });
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wavy sheet with an index buffer, as an exporter writes it.
    fn sheet() -> Vec<u8> {
        let side = 32_u32;
        let mut blob = Vec::new();
        for i in 0..(side + 1) * (side + 1) {
            let (x, z) = ((i % (side + 1)) as f32, (i / (side + 1)) as f32);
            for v in [x, (x * 0.4).sin(), z] {
                blob.extend_from_slice(&v.to_le_bytes());
            }
        }
        let split = blob.len();
        for a in (0..side).flat_map(|z| (0..side).map(move |x| z * (side + 1) + x)) {
            let b = a + side + 1;
            for v in [a, b, a + 1, a + 1, b, b + 1] {
                blob.extend_from_slice(&v.to_le_bytes());
            }
        }
        let json = serde_json::json!({
            "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
            "buffers": [{"byteLength": blob.len()}],
            "bufferViews": [{"buffer": 0, "byteLength": split},
                {"buffer": 0, "byteOffset": split, "byteLength": blob.len() - split}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": split / 12, "type": "VEC3",
                 "min": [0, -1, 0], "max": [32, 1, 32]},
                {"bufferView": 1, "componentType": 5125, "count": (blob.len() - split) / 4, "type": "SCALAR"}]
        });
        let mut json = serde_json::to_vec(&json).unwrap();
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut glb = b"glTF\x02\0\0\0".to_vec();
        glb.extend_from_slice(&((28 + json.len() + blob.len()) as u32).to_le_bytes());
        for (kind, data) in [(b"JSON", &json), (b"BIN\0", &blob)] {
            glb.extend_from_slice(&(data.len() as u32).to_le_bytes());
            glb.extend_from_slice(kind);
            glb.extend_from_slice(data);
        }
        glb
    }

    #[test]
    fn versions_survive_the_trip_and_leave_the_original() {
        let original = sheet();
        let info = crate::inspect_glb(&original).unwrap();
        let packed = embed_lighter(original.clone()).unwrap();
        assert!(packed.len() > original.len());
        assert_eq!(crate::inspect_glb(&packed).unwrap(), info);
        assert_eq!(
            embed_lighter(original.clone()).unwrap(),
            packed,
            "repeatable"
        );
        let (plain, file) = take_lighter(packed.clone()).unwrap();
        assert_eq!(plain, original);
        let part = file.get(0, 0).unwrap();
        assert!(part.versions.len() >= 3 && part.vertices == 33 * 33);
        assert!(file.get(0, 1).is_none() && file.len() == 1);
        // A file without them comes back as it is.
        let (same, none) = take_lighter(original.clone()).unwrap();
        assert!(same == original && none.is_empty());
    }

    #[test]
    fn damaged_versions_are_errors_and_never_panics() {
        let packed = embed_lighter(sheet()).unwrap();
        let start = sheet().len();
        for at in (start..start + 400).chain([packed.len() - 4]) {
            for value in [0xff, 0x7f, 0] {
                let mut broken = packed.clone();
                broken[at] = value;
                if let Ok((_, file)) = take_lighter(broken) {
                    for part in file.0.values() {
                        for version in &part.versions {
                            assert!(version.indices.iter().all(|i| *i < part.vertices));
                        }
                    }
                }
            }
        }
        for cut in [1, 4, 100, packed.len() - start - 9] {
            let _ = take_lighter(packed[..packed.len() - cut].to_vec());
        }
        assert!(take_lighter(Vec::new()).unwrap().1.is_empty());
    }
}
