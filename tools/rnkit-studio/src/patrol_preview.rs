//! Route guides cache world coordinates, including failed searches. Repainting
//! or orbiting the camera only projects these coordinates. No geometry is saved.
use super::*;
use rnkit_game::{
    bevy::math::Mat4,
    navigation::{NavError, NavQuery},
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub struct PatrolLeg<P = TilePath, E = TilePathError> {
    pub from: NodeId,
    pub to: NodeId,
    pub path: std::result::Result<P, E>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PatrolPreview {
    pub actor: NodeId,
    pub layer: NodeId,
    pub total: usize,
    pub legs: Vec<PatrolLeg>,
}

pub type FloorLeg = PatrolLeg<FloorPath, FloorPathError>;

#[derive(Clone, Debug, PartialEq)]
pub struct FloorPreview {
    pub actor: NodeId,
    pub floor: NodeId,
    pub total: usize,
    pub legs: Vec<FloorLeg>,
    /// None when baking failed, or the whole outline exceeds MAX_EDGES.
    pub boundary: Option<Vec<[Vec3; 2]>>,
    pub obstacles: Option<usize>,
}

impl PatrolLeg {
    /// Identify the blocked endpoint. Other failures refer to this leg's destination.
    pub fn problem(&self) -> Option<(NodeId, TilePathError)> {
        use rnkit_game::navigation::GridError;
        let error = *self.path.as_ref().err()?;
        let node = match error {
            TilePathError::Grid(GridError::StartBlocked | GridError::StartOutside) => self.from,
            _ => self.to,
        };
        Some((node, error))
    }
}

impl FloorLeg {
    pub fn problem(&self) -> Option<(NodeId, FloorPathError)> {
        let error = *self.path.as_ref().err()?;
        let node = match error {
            FloorPathError::Navigation(NavError::StartOutside) => self.from,
            FloorPathError::InvalidBody(id) => id,
            _ => self.to,
        };
        Some((node, error))
    }
}

impl PatrolPreview {
    /// Long patrols show a window around the selected point.
    pub const MAX_LEGS: usize = 8;
    pub fn problem(&self) -> Option<(NodeId, TilePathError)> {
        self.legs.iter().find_map(|leg| leg.problem())
    }
}
impl FloorPreview {
    pub const MAX_EDGES: usize = 512;
    pub fn problem(&self) -> Option<(NodeId, FloorPathError)> {
        self.legs
            .iter()
            .find_map(|leg| leg.problem())
            .map(|(node, reason)| {
                let id = if self.obstacles.is_none()
                    && !matches!(reason, FloorPathError::InvalidBody(_))
                {
                    self.floor
                } else {
                    node
                };
                (id, reason)
            })
    }
}

#[derive(Clone)]
enum Guide {
    Tile(Arc<PatrolPreview>),
    Floor(Arc<FloorPreview>),
}
#[derive(Default)]
struct Cache {
    key: Option<(u64, NodeId, Mat4)>,
    preview: Option<Guide>,
    search: Pathfinder,
    query: NavQuery,
}

#[derive(Default)]
pub(super) struct Guides(Mutex<Cache>);

impl Editor {
    /// The selected patrol's actual XY detour. If multiple actors share the
    /// route, select an actor to choose its own wall layer and settings.
    pub fn patrol_preview(&self) -> Option<Arc<PatrolPreview>> {
        if !self.editing.has_tile_navigation() {
            return None;
        }
        match self.navigation_guide()? {
            Guide::Tile(g) => Some(g),
            Guide::Floor(_) => None,
        }
    }

    /// The same XZ route and clearance used by the fixed-tick simulation.
    pub fn floor_preview(&self) -> Option<Arc<FloorPreview>> {
        if !self.editing.has_floor_navigation() {
            return None;
        }
        match self.navigation_guide()? {
            Guide::Floor(g) => Some(g),
            Guide::Tile(_) => None,
        }
    }

    fn navigation_guide(&self) -> Option<Guide> {
        if self.playback() != Playback::Editing
            || (!self.editing.has_tile_navigation() && !self.editing.has_floor_navigation())
        {
            return None;
        }
        let id = self.selected()?;
        let key = (self.history.revision(), id, self.editing.node(id)?.world);
        let mut cache = self.guides.0.lock().unwrap_or_else(|e| e.into_inner());
        if cache.key != Some(key) {
            cache.preview = self.trace_patrol(id, &mut cache);
            cache.key = Some(key);
        }
        cache.preview.clone()
    }

    fn trace_patrol(&self, selected: NodeId, cache: &mut Cache) -> Option<Guide> {
        let group = self.active_route()?;
        let player = &self.editing;
        let actor = if player.patrol(selected).is_some() {
            selected
        } else {
            let mut actors = player.nodes().iter().filter_map(|node| {
                (player.patrol(node.id)?.settings().route == Some(group)).then_some(node.id)
            });
            let first = actors.next()?;
            if actors.next().is_some() {
                return None;
            }
            first
        };
        let stops = player.waypoints(group);
        if stops.is_empty() {
            return None;
        }
        let looped = stops.len() > 2 && player.patrol(actor)?.settings().mode == TravelMode::Loop;
        let total = stops.len() + usize::from(looped);
        let first = stops
            .iter()
            .position(|&id| id == selected)
            .unwrap_or(0)
            .saturating_sub(PatrolPreview::MAX_LEGS / 2)
            .min(total.saturating_sub(PatrolPreview::MAX_LEGS));
        let range = first..total.min(first + PatrolPreview::MAX_LEGS);
        let xyz = |id| player.node(id).map(|n| n.world.w_axis.truncate());
        let endpoints = |i: usize| {
            let from = if i == 0 { actor } else { stops[i - 1] };
            let to = stops[i % stops.len()];
            (from, to)
        };
        if let Some(settings) = player.floor_navigation(actor).filter(|s| s.floor.is_some()) {
            let floor = settings.floor?;
            let surface = player.floor_surface(*settings);
            let y = xyz(actor)?.y;
            let mut legs = Vec::with_capacity(range.len());
            for i in range {
                let (from, to) = endpoints(i);
                let mut start = xyz(from)?;
                start.y = y;
                let path = match &surface {
                    Ok(area) => area.find(&mut cache.query, start, xyz(to)?),
                    Err(e) => Err(*e),
                };
                legs.push(FloorLeg { from, to, path });
            }
            let obstacles = surface.as_ref().ok().map(|s| s.obstacle_count());
            let boundary = surface.ok().and_then(|s| {
                let lines: Vec<_> = s
                    .boundary_edges()
                    .take(FloorPreview::MAX_EDGES + 1)
                    .collect();
                (lines.len() <= FloorPreview::MAX_EDGES).then_some(lines)
            });
            return Some(Guide::Floor(Arc::new(FloorPreview {
                actor,
                floor,
                total,
                legs,
                boundary,
                obstacles,
            })));
        }
        let settings = *player.tile_navigation(actor)?;
        let layer = settings.layer?;
        let mut legs = Vec::with_capacity(range.len());
        for i in range {
            let (from, to) = endpoints(i);
            let path = player.tile_path(
                &mut cache.search,
                settings,
                xyz(from)?.truncate(),
                xyz(to)?.truncate(),
            );
            legs.push(PatrolLeg { from, to, path });
        }
        Some(Guide::Tile(Arc::new(PatrolPreview {
            actor,
            layer,
            total,
            legs,
        })))
    }

    pub(super) fn patrol_note(&self) -> Option<String> {
        let (shown, total, issue) = match self.navigation_guide()? {
            Guide::Tile(g) => (
                g.legs.len(),
                g.total,
                g.problem().map(|(id, e)| (id, e.to_string())),
            ),
            Guide::Floor(g) => (
                g.legs.len(),
                g.total,
                g.problem().map(|(id, e)| (id, e.to_string())),
            ),
        };
        if let Some((id, error)) = issue {
            let name = &self.history.scene().node(id).ok()?.name;
            return Some(format!("{name} · {error}"));
        }
        (shown < total).then(|| {
            format!("Showing {shown} of {total} paths. Select a waypoint to inspect its neighbors.")
        })
    }
}

impl Inspector {
    /// Route diagnostic or the preview limit, when relevant to this selection.
    pub fn patrol_note(&self) -> Option<&str> {
        self.patrol_note.as_deref()
    }
}
