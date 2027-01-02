//! Tile layers are immutable ECS components. Gameplay edits replace a
//! snapshot; ordinary ticks never walk the grid or recompute collision.
use super::*;
use crate::scene::{SceneError, SceneLens, TileLoadStats, TileMap2D, TileRect, TileStream};
use std::sync::Arc;

/// Resident terrain, including hidden layers. No per-cell traversal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneTileStats {
    pub layers: usize,
    pub tiles: usize,
    pub chunks: usize,
    /// Merged rectangles on collision layers, before visibility filtering.
    pub boxes: usize,
}

#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SceneTileMap {
    pub(crate) map: TileMap2D,
    pub(crate) solids: Arc<[TileRect]>,
    pub(crate) revision: u64,
    // Visual-only layers can act as walls without a physics revision.
    pub(super) navigation_revision: u64,
    bounds: std::sync::OnceLock<Option<TileRect>>,
    outline: std::sync::OnceLock<Box<[crate::scene::TileEdge]>>,
}
impl SceneTileMap {
    /// Tight bounds of collider parts. Independent of non-solid decorations.
    pub fn collision_bounds(&self) -> Option<TileRect> {
        *self.bounds.get_or_init(|| {
            self.solids.iter().copied().reduce(|a, b| TileRect {
                min: [a.min[0].min(b.min[0]), a.min[1].min(b.min[1])],
                max: [a.max[0].max(b.max[0]), a.max[1].max(b.max[1])],
            })
        })
    }
    /// Bounds in the same rotated, scaled frame as SceneBody::geometry().
    pub fn box_geometry(&self, rect: TileRect, scale: Vec3, offset: Vec3) -> ColliderGeometry {
        let axes = scale.truncate() * self.map.cell_size();
        let lo = Vec2::from_array(rect.min.map(|v| v as f32));
        let hi = Vec2::from_array(rect.max.map(|v| v as f32));
        ColliderGeometry {
            shape: crate::scene::BodyShape::Box,
            center: ((lo + hi) * 0.5 * axes + (offset * scale).truncate()).extend(0.),
            size: ((hi - lo) * axes.abs()).extend(0.),
        }
    }
    /// Border of the solid cells. Computed when a light first needs it.
    pub fn outline(&self) -> &[crate::scene::TileEdge] {
        self.outline
            .get_or_init(|| self.map.collision_outline().into())
    }
    pub fn tiles(&self) -> &TileMap2D {
        &self.map
    }
    /// Local cell rectangles. Empty for visual-only layers.
    pub fn collision_boxes(&self) -> &[TileRect] {
        &self.solids
    }
}
pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_decoder::<TileMap2D, _, _>(
            TileMap2D::KEY,
            |raw, source| match source {
                Some((scene, id)) => scene
                    .tilemap(id)
                    .map_err(|e| e.to_string())?
                    .cloned()
                    .ok_or_else(|| "tilemap missing".to_owned()),
                None => TileMap2D::deserialize(raw).map_err(|e| e.to_string()),
            },
            |m, e, _| {
                e.insert(SceneTileMap {
                    map: m.clone(),
                    solids: Arc::default(),
                    revision: 0,
                    navigation_revision: 0,
                    bounds: Default::default(),
                    outline: Default::default(),
                });
            },
        )
        .expect("reserved tilemap component");
}
pub(super) fn install(world: &mut World, entity: Entity, id: NodeId) -> SceneResult<()> {
    if let Some(body) = world.get::<SceneBody>(entity) {
        let mut data = world.get::<SceneTileMap>(entity).expect("layer").clone();
        data.map
            .check_body(*body.settings())
            .map_err(|e| SceneError::Component(id, e))?;
        data.solids = data
            .map
            .collision_rectangles()
            .map_err(|e| SceneError::Component(id, e))?
            .into();
        world.entity_mut(entity).insert(data);
    }
    Ok(())
}

impl ScenePlayer {
    pub fn has_tilemaps(&self) -> bool {
        !self.tile_nodes.is_empty()
    }
    /// Count a scene's loaded terrain in O(number of tile layers).
    pub fn tile_stats(&self) -> SceneTileStats {
        let mut stats = SceneTileStats::default();
        for (_, layer) in self.tile_layers() {
            stats.layers += 1;
            stats.tiles += layer.map.len();
            stats.chunks += layer.map.chunk_count();
            stats.boxes += layer.solids.len();
        }
        stats
    }
    pub fn tile_layer(&self, id: NodeId) -> Option<&SceneTileMap> {
        self.world().get::<SceneTileMap>(self.instance.entity(id)?)
    }
    pub fn tilemap(&self, id: NodeId) -> Option<&TileMap2D> {
        self.tile_layer(id).map(SceneTileMap::tiles)
    }
    pub fn tilemaps(&self) -> impl DoubleEndedIterator<Item = (NodeId, &TileMap2D)> {
        self.tile_layers().map(|(node, map)| (node.id, map.tiles()))
    }
    pub(crate) fn tile_layers(
        &self,
    ) -> impl DoubleEndedIterator<Item = (&RenderNode, &SceneTileMap)> {
        self.tile_nodes
            .iter()
            .filter_map(|&i| Some((&self.frame[i], self.world().get(self.poses[i].entity)?)))
    }
    /// Update a visual layer from a local cell window. Call every frame, using
    /// one stream per layer. While loading, the last complete map stays active.
    /// Do not bind a body: use a separate gameplay layer with explicit lifetime.
    /// Errors are delivered once. Call stream.retry() after correcting a failed read.
    pub fn update_tile_stream(
        &mut self,
        id: NodeId,
        stream: &mut TileStream,
        area: TileRect,
    ) -> SceneResult<Option<TileLoadStats>> {
        let error = |s: &str| SceneError::Component(id, s.to_owned());
        let map = self
            .tilemap(id)
            .ok_or_else(|| error("Choose a tile layer to stream."))?;
        if self.body(id).is_some() {
            return Err(error(
                "This layer has collision. Keep the floor active and stream a separate visual layer.",
            ));
        }
        if !map.same_layout(stream.layout()) {
            return Err(error(
                "The grid, sheet, palette or draw order differs. Use the tile archive's layout for the streamed layer.",
            ));
        }
        stream.request(area);
        let Some(window) = stream
            .poll()
            .map_err(|err| SceneError::Component(id, format!("Tile stream · {err}")))?
        else {
            return Ok(None);
        };
        self.edit_tiles(id, |map| {
            *map = window.map;
            Ok(())
        })?;
        Ok(Some(window.stats))
    }

    /// Follow a 2D camera including parent transforms. Start with a margin
    /// of one chunk (16 cells) and increase it for a fast camera.
    pub fn stream_visible_tiles(
        &mut self,
        id: NodeId,
        stream: &mut TileStream,
        lens: SceneLens,
        margin: u32,
    ) -> SceneResult<Option<TileLoadStats>> {
        let node = self.node(id).ok_or(SceneError::Missing(id))?;
        let projection = lens.tile_projection(node, stream.layout()).ok_or_else(|| {
            SceneError::Component(
                id,
                "Choose a 2D camera and a tile layer with nonzero scale.".to_owned(),
            )
        })?;
        self.update_tile_stream(id, stream, projection.visible().expanded(margin))
    }

    /// Edits affect this running instance only. The callback may combine
    /// operations. On error all changes are discarded, including physics.
    /// The next solver step sees the new terrain. Preload replacement images.
    pub fn edit_tiles<T>(
        &mut self,
        id: NodeId,
        edit: impl FnOnce(&mut TileMap2D) -> Result<T, String>,
    ) -> SceneResult<T> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let fail = |s| SceneError::Component(id, s);
        let old = self
            .tile_layer(id)
            .ok_or_else(|| fail("Add a tilemap to this node first.".into()))?;
        let mut map = old.map.clone();
        let result = edit(&mut map).map_err(fail)?;
        if map == old.map {
            return Ok(result);
        }
        let solids: Arc<[TileRect]> = if self.body(id).is_some() {
            map.collision_rectangles().map_err(fail)?.into()
        } else {
            Arc::default()
        };
        let (chunks, boxes) = self
            .tile_layers()
            .filter(|(n, _)| n.id != id)
            .fold((map.chunk_count(), solids.len()), |(c, b), (_, d)| {
                (c + d.map.chunk_count(), b + d.solids.len())
            });
        if chunks > TileMap2D::MAX_SCENE_CHUNKS || boxes > TileMap2D::MAX_SCENE_COLLIDERS {
            return Err(fail(
                "Scene terrain is limited to 8,192 chunks and 65,536 merged collision boxes."
                    .into(),
            ));
        }
        let reload = old.map.sheet() != map.sheet();
        let reshape =
            old.solids != solids || (!solids.is_empty() && old.map.cell_size() != map.cell_size());
        let revision = old.revision.wrapping_add(u64::from(reshape));
        let navigation_revision = old.navigation_revision.wrapping_add(1);
        self.sim
            .world_mut()
            .entity_mut(entity)
            .insert(SceneTileMap {
                map,
                solids,
                revision,
                navigation_revision,
                bounds: Default::default(),
                outline: Default::default(),
            });
        if reload {
            self.sprite_revision = self.sprite_revision.wrapping_add(1);
        }
        if reshape {
            self.dirty_collider(self.index[&id]);
        }
        Ok(result)
    }
    pub(super) fn tile_geometry(&self, mut node: RenderNode) -> RenderNode {
        if let Some(map) = self.tilemap(node.id)
            && let Some(b) = map.bounds()
        {
            let lo = Vec2::from_array(b.min.map(|n| n as f32)) * map.cell_size();
            let hi = Vec2::from_array(b.max.map(|n| n as f32)) * map.cell_size();
            let center = (lo + hi) * 0.5;
            node.world.w_axis = node.world.transform_point3(center.extend(0.)).extend(1.);
            node.world.x_axis *= hi.x - lo.x;
            node.world.y_axis *= hi.y - lo.y;
            node.primitive = Some(Primitive::new(Shape::Rectangle, [110, 181, 197]));
        }
        node
    }
}
