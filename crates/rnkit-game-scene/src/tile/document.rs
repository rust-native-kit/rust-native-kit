use super::{MAX_SCENE_CHUNKS, MAX_SCENE_MAPS, TileMap2D};
use crate::{
    Body, BodyKind, BodyShape, BodySpace, Edit, Model3D, Node, NodeId, PRIMITIVE_KEY, SceneError,
    SceneResult, Sprite2D, WidgetData,
};

#[derive(Default)]
pub(crate) struct Limits {
    layers: usize,
    chunks: usize,
    boxes: usize,
}

impl Limits {
    pub fn read(&mut self, id: NodeId, node: &Node, map: &TileMap2D) -> SceneResult<()> {
        let fail = |msg: String| {
            SceneError::Component(id, format!("{} · {} ({msg})", node.name, TileMap2D::KEY))
        };
        if let Some(other) = [PRIMITIVE_KEY, Sprite2D::KEY, Model3D::KEY, WidgetData::KEY]
            .into_iter()
            .find(|key| node.components.contains_key(*key))
        {
            return Err(fail(format!(
                "Move {other} to another object before adding terrain."
            )));
        }
        self.layers += 1;
        if self.layers > MAX_SCENE_MAPS {
            return Err(SceneError::Limit("256 tilemaps"));
        }
        self.chunks += map.chunk_count();
        if self.chunks > MAX_SCENE_CHUNKS {
            return Err(SceneError::Limit("8,192 tile chunks"));
        }
        if let Some(body) = node.read::<Body>(Body::KEY)? {
            map.check_body(body).map_err(fail)?;
            self.boxes += map.collision_rectangles().map_err(fail)?.len();
            if self.boxes > TileMap2D::MAX_SCENE_COLLIDERS {
                return Err(SceneError::Limit("65,536 merged tile collision boxes"));
            }
        }
        Ok(())
    }
}

impl TileMap2D {
    pub const MAX_SCENE_CHUNKS: usize = MAX_SCENE_CHUNKS;
    pub const MAX_SCENE_COLLIDERS: usize = 65_536;
    /// Terrain collision always uses the painted shapes in the XY world.
    pub fn check_body(&self, body: Body) -> Result<(), String> {
        if body.kind != BodyKind::Fixed
            || body.space != BodySpace::Planar
            || body.shape != BodyShape::Auto
        {
            return Err(
                "Tilemap collision needs a Fixed body in 2D with Collider set to Auto.".into(),
            );
        }
        Ok(())
    }
    pub fn has_solids(&self) -> bool {
        self.data
            .values()
            .any(|row| row.values().any(|chunk| chunk.solid != [0; super::SIDE]))
    }
}

impl Node {
    pub fn tilemap(&self) -> SceneResult<Option<TileMap2D>> {
        self.read(TileMap2D::KEY)
    }
}

impl Edit {
    /// Insert a visual layer. Use set_tile_collision to opt into physics.
    pub fn add_tilemap(&mut self, name: impl Into<String>, map: TileMap2D) -> SceneResult<NodeId> {
        let id = self.insert(name, None)?;
        self.set_tilemap(id, map)?;
        Ok(id)
    }
    /// Edit a batch of cells, serializing the layer once on success.
    pub fn edit_tiles<T>(
        &mut self,
        id: NodeId,
        edit: impl FnOnce(&mut TileMap2D) -> Result<T, String>,
    ) -> SceneResult<T> {
        let mut map = self
            .document()
            .tilemap(id)?
            .cloned()
            .ok_or_else(|| SceneError::Component(id, "Select a tilemap to paint.".into()))?;
        let value = edit(&mut map).map_err(|e| SceneError::Component(id, e))?;
        self.set_tilemap(id, map)?;
        Ok(value)
    }
    /// Enable a fixed collider for solid tiles, preserving existing material
    /// and layer settings. Disabling removes the associated Body component.
    pub fn set_tile_collision(&mut self, id: NodeId, enabled: bool) -> SceneResult<()> {
        let node = self.node(id)?;
        if !node.components.contains_key(TileMap2D::KEY) {
            return Err(SceneError::Component(
                id,
                "Select a tilemap to change terrain collision.".into(),
            ));
        }
        if !enabled {
            node.components.remove(Body::KEY);
        } else if !node.components.contains_key(Body::KEY) {
            node.set(Body::KEY, Body::fixed(BodySpace::Planar))?;
        }
        Ok(())
    }
}
