//! Scene history owns immutable snapshots. Mutating a node detaches just
//! that node, and any derived data has the same lifetime as its source.
use super::{Edit, Node, NodeId, SceneDocument, SceneError, SceneResult};
use crate::TileMap2D;
use serde::{Deserialize, Serialize, Serializer};
use std::{
    fmt,
    ops::{Deref, DerefMut},
    sync::{Arc, OnceLock},
};

#[derive(Clone)]
pub(super) struct StoredNode(Arc<Snapshot>);

struct Snapshot {
    node: Node,
    tiles: OnceLock<Box<TileMap2D>>,
}

impl Clone for Snapshot {
    // Arc::make_mut is used only when exposing the raw, editable node.
    fn clone(&self) -> Self {
        Self {
            node: self.node.clone(),
            tiles: OnceLock::new(),
        }
    }
}

impl From<Node> for StoredNode {
    fn from(node: Node) -> Self {
        Self(Arc::new(Snapshot {
            node,
            tiles: OnceLock::new(),
        }))
    }
}

impl Deref for StoredNode {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.0.node
    }
}
impl DerefMut for StoredNode {
    fn deref_mut(&mut self) -> &mut Node {
        let snapshot = Arc::make_mut(&mut self.0);
        snapshot.tiles.take();
        &mut snapshot.node
    }
}
impl PartialEq for StoredNode {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.node == other.0.node
    }
}
impl fmt::Debug for StoredNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.node.fmt(f)
    }
}
impl Serialize for StoredNode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.node.serialize(serializer)
    }
}

// Keep the same pretty-JSON budget as save() without allocating a full
// scene file each time a drag is committed.
#[derive(Default)]
struct Size(usize);
impl std::io::Write for Size {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 = self.0.saturating_add(bytes.len());
        if self.0 > super::MAX_SCENE_BYTES {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl SceneDocument {
    pub(crate) fn encoded_len(&self) -> SceneResult<usize> {
        self.hierarchy()?;
        let mut count = Size::default();
        let written = serde_json::to_writer_pretty(&mut count, self);
        if count.0 > super::MAX_SCENE_BYTES {
            return Err(SceneError::Limit("16 MiB"));
        }
        written?;
        Ok(count.0)
    }
    /// Borrow the validated layer without decoding it for every inspection.
    /// Returns None if the node exists but has no tilemap.
    pub fn tilemap(&self, id: NodeId) -> SceneResult<Option<&TileMap2D>> {
        let stored = self.nodes.get(&id).ok_or(SceneError::Missing(id))?;
        let cache = &stored.0.tiles;
        if let Some(map) = cache.get() {
            return Ok(Some(map));
        }
        let Some(raw) = stored.components.get(TileMap2D::KEY) else {
            return Ok(None);
        };
        let map = TileMap2D::deserialize(raw).map_err(|e| {
            SceneError::Component(id, format!("{} · {} ({e})", stored.name, TileMap2D::KEY))
        })?;
        Ok(Some(cache.get_or_init(|| Box::new(map))))
    }
}

impl Edit {
    /// Replace a tile layer, retaining the typed chunks for editing and Play.
    /// The transaction still validates scene limits, body and asset references.
    pub fn set_tilemap(&mut self, id: NodeId, map: TileMap2D) -> SceneResult<()> {
        let stored = self.doc.nodes.get_mut(&id).ok_or(SceneError::Missing(id))?;
        let raw = match stored
            .0
            .tiles
            .get()
            .zip(stored.components.get(TileMap2D::KEY))
        {
            Some((previous, original)) => map.snapshot_value(previous, original)?,
            None => serde_json::to_value(&map)?,
        };
        // A shared layer can contain several MiB of run strings. Avoid
        // deep-copying the previous component just to discard it.
        if Arc::get_mut(&mut stored.0).is_none() {
            let old: &Node = stored;
            *stored = Node {
                name: old.name.clone(),
                parent: old.parent,
                local: old.local,
                visible: old.visible,
                components: old
                    .components
                    .iter()
                    .filter(|(k, _)| k.as_str() != TileMap2D::KEY)
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            }
            .into();
        }
        let snapshot = Arc::get_mut(&mut stored.0).expect("detached node");
        snapshot
            .node
            .components
            .insert(TileMap2D::KEY.to_owned(), raw);
        snapshot.tiles = OnceLock::from(Box::new(map));
        Ok(())
    }
}
