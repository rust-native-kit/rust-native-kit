//! Bounded preflight shared by Studio, the package compiler and runtime.
//! Read only buffer views from the supplied bytes. No resolver or I/O callback.
use crate::{MAX_GLB_BYTES, ModelInfo};
use gltf::Document;
use std::io;
mod data;
mod geometry;
mod surface;
mod timeline;
pub use surface::Surface;

fn invalid(msg: impl ToString) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("GLB: {}", msg.to_string()),
    )
}

fn label(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    Some(
        value
            .chars()
            .filter(|c| !c.is_control())
            .take(128)
            .collect(),
    )
}

fn le(bytes: &[u8]) -> usize {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize
}

fn chunk<'a>(data: &mut &'a [u8], kind: &[u8; 4]) -> io::Result<&'a [u8]> {
    if data.get(4..8) != Some(kind) {
        return Err(invalid(format!(
            "expected a {} chunk. Export binary glTF with embedded buffers.",
            String::from_utf8_lossy(kind)
        )));
    }
    let n = le(data);
    if n == 0 || !n.is_multiple_of(4) || n > data.len() - 8 {
        return Err(invalid("truncated or misaligned chunk"));
    }
    let (payload, rest) = data[8..].split_at(n);
    *data = rest;
    Ok(payload)
}

/// Check an embedded glTF 2.0 asset and return selectable scenes, rest
/// bounds and animation names. This reads vertex and animation streams
/// and checks embedded textures. Call it from the loading worker.
pub fn inspect_glb(bytes: &[u8]) -> io::Result<ModelInfo> {
    open(bytes).map(|(info, _, _)| info)
}

/// The rest pose of a scene as points and triangles, for collision shapes.
/// Checks the file like [`inspect_glb`].
pub fn glb_surface(bytes: &[u8], scene: u16) -> io::Result<Surface> {
    let (_, doc, blob) = open(bytes)?;
    surface::read(&doc, blob, scene)
}

/// The checked document with its embedded buffer.
pub(crate) fn parts(bytes: &[u8]) -> io::Result<(Document, &[u8])> {
    open(bytes).map(|(_, doc, blob)| (doc, blob))
}

/// Sorted, without names that stand for several nodes.
fn bones(doc: &Document) -> Vec<String> {
    let mut parent = vec![None; doc.nodes().len()];
    for node in doc.nodes() {
        for child in node.children() {
            parent[child.index()] = Some(node.index());
        }
    }
    let mut moved = vec![false; parent.len()];
    for channel in doc.animations().flat_map(|a| a.channels()) {
        let mut at = Some(channel.target().node().index());
        while let Some(i) = at.filter(|&i| !moved[i]) {
            moved[i] = true;
            at = parent[i];
        }
    }
    let mut count = std::collections::BTreeMap::<&str, (usize, bool)>::new();
    let nodes: Vec<_> = doc.nodes().collect();
    for (node, moved) in nodes.iter().zip(moved) {
        if let Some(name) = node.name().filter(|n| !n.is_empty() && n.len() <= 128) {
            let entry = count.entry(name).or_default();
            entry.0 += 1;
            entry.1 |= moved;
        }
    }
    count
        .into_iter()
        .filter(|(_, (n, moved))| *n == 1 && *moved)
        .map(|(name, _)| name.to_owned())
        .take(1024)
        .collect()
}

fn open(bytes: &[u8]) -> io::Result<(ModelInfo, Document, &[u8])> {
    if bytes.len() > MAX_GLB_BYTES {
        return Err(invalid(
            "exceeds 64 MiB. Split the model or reduce texture sizes.",
        ));
    }
    if bytes.len() < 12
        || &bytes[..4] != b"glTF"
        || le(&bytes[4..]) != 2
        || le(&bytes[8..]) != bytes.len()
    {
        return Err(invalid("expected a complete binary glTF 2.0 file (.glb)"));
    }
    let mut remaining = &bytes[12..];
    let json = chunk(&mut remaining, b"JSON")?;
    if json.len() > 4 << 20 {
        return Err(invalid("JSON metadata exceeds 4 MiB"));
    }
    let blob = chunk(&mut remaining, b"BIN\0")?;
    // The build adds lighter versions of the meshes in a chunk of its own.
    if remaining.get(4..8) == Some(crate::lighter::CHUNK) {
        chunk(&mut remaining, crate::lighter::CHUNK)?;
    }
    if !remaining.is_empty() {
        return Err(invalid("unexpected data after the embedded buffer"));
    }
    let root: gltf::json::Root = serde_json::from_slice(json).map_err(invalid)?;
    if root.asset.version != "2.0" {
        return Err(invalid("export glTF version 2.0"));
    }
    if root.buffers.len() != 1
        || root.buffers[0].uri.is_some()
        || root
            .images
            .iter()
            .any(|img| img.uri.is_some() || img.buffer_view.is_none())
    {
        return Err(invalid(
            "embed all buffers and images in one GLB. External and data URIs are not supported.",
        ));
    }
    if root.scenes.is_empty()
        || root.scenes.len() > 128
        || root.nodes.len() > 16384
        || root.meshes.len() > 4096
        || root
            .meshes
            .iter()
            .map(|m| m.primitives.len())
            .sum::<usize>()
            > 8192
        || root.accessors.len() > 65536
        || root.buffer_views.len() > 65536
        || root.textures.len() > 256
        || root.images.len() > 256
        || root.materials.len() > 4096
        || root.animations.len() > 512
        || root
            .animations
            .iter()
            .map(|a| a.channels.len())
            .sum::<usize>()
            > 16384
    {
        return Err(invalid(
            "expected 1–128 scenes with at most 16384 nodes, 4096 meshes, 8192 primitives, 256 textures and 512 clips. Split larger files.",
        ));
    }
    // gltf-json's bounds validator reads the POSITION accessor by index.
    // Reject absent accessors before invoking that validator.
    for (index, mesh) in root.meshes.iter().enumerate() {
        for primitive in &mesh.primitives {
            if primitive
                .attributes
                .values()
                .any(|a| a.value() >= root.accessors.len())
            {
                return Err(invalid(format!(
                    "mesh {index} references a missing accessor"
                )));
            }
        }
    }
    let doc = Document::from_json(root).map_err(invalid)?;
    data::buffers(&doc, blob)?;
    let texture_bytes = data::images(&doc, blob)?;
    let meshes = geometry::meshes(&doc, blob)?;
    let hierarchy = geometry::scenes(&doc, &meshes)?;
    let clips = timeline::clips(&doc, blob, &hierarchy.membership)?;
    let info = ModelInfo {
        default_scene: doc.default_scene().map_or(0, |s| s.index() as u16),
        scenes: hierarchy.scenes,
        clips,
        bones: bones(&doc),
        vertices: meshes.vertices,
        triangles: meshes.triangles,
        texture_bytes,
    };
    Ok((info, doc, blob))
}
