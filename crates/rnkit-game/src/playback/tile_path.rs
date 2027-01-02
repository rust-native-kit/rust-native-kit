//! World-space queries for an authored, possibly transformed tile layer.
//! The editor and fixed-step patrols share the same bounded search.
use super::*;
use crate::{
    navigation::{GridError, Pathfinder},
    scene::{TileNavigation, TileRect},
};
use bevy::math::{DMat2, DVec2};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TilePathError {
    MissingLayer,
    LayerTransform,
    InvalidSettings,
    AreaLimit,
    TurnLimit,
    Grid(GridError),
}
impl fmt::Display for TilePathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingLayer => "Choose a 2D tilemap for Walls.",
            Self::LayerTransform => {
                "The tile grid collapses in XY. Check scale, rotation and parent transforms."
            }
            Self::InvalidSettings => "Set Detour to 0–64 tiles and Clearance to 0–8 tiles.",
            Self::AreaLimit => {
                "Path covers more than 65,536 tiles. Add a closer waypoint or reduce Detour."
            }
            Self::TurnLimit => "More than 1,024 turns. Add a waypoint before the next bend.",
            Self::Grid(e) => return e.fmt(f),
        })
    }
}
impl std::error::Error for TilePathError {}

/// The last decision for one patrol. A queued actor has not searched yet.
/// Its offset is zero until budget becomes available.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TilePathState {
    #[default]
    Idle,
    Following,
    Queued,
    Blocked(TilePathError),
}

/// A snapshot for game code or editor previews. Vertices are in world XY.
/// Costs are in grid units (10 for cardinal, 14 for diagonal).
#[derive(Clone, Debug, PartialEq)]
pub struct TilePath {
    /// Exact start, centers at direction changes and the exact goal.
    pub points: Vec<Vec2>,
    pub cost: u64,
    pub visited: usize,
}
impl TilePath {
    pub const MAX_CELLS: usize = 65_536;
    pub const MAX_VISITS: usize = 4096;
    pub const MAX_TURNS: usize = 1024;
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Space {
    origin: DVec2,
    basis: DMat2,
    inverse: DMat2,
}
impl Space {
    pub(super) fn new(world: Mat4, layer: &SceneTileMap) -> Result<Self, TilePathError> {
        let xy = |v: Vec4| v.truncate().truncate().as_dvec2();
        let origin = xy(world.w_axis);
        let basis =
            DMat2::from_cols(xy(world.x_axis), xy(world.y_axis)) * f64::from(layer.map.cell_size());
        let product = basis.x_axis.length() * basis.y_axis.length();
        if !origin.is_finite()
            || !product.is_finite()
            || basis.determinant().abs() <= product * 1e-6
        {
            return Err(TilePathError::LayerTransform);
        }
        let inverse = basis.inverse();
        if !inverse.is_finite() {
            return Err(TilePathError::LayerTransform);
        }
        Ok(Self {
            origin,
            basis,
            inverse,
        })
    }
    pub(super) fn cell(self, world: Vec2) -> Option<[i32; 2]> {
        let p = (self.inverse * (world.as_dvec2() - self.origin)).floor();
        let cell = [p.x as i32, p.y as i32];
        (p.is_finite() && crate::scene::TileMap2D::DOMAIN.contains(cell)).then_some(cell)
    }
    pub(super) fn center(self, cell: [i32; 2]) -> Result<Vec2, TilePathError> {
        let local = DVec2::new(f64::from(cell[0]) + 0.5, f64::from(cell[1]) + 0.5);
        let point = (self.origin + self.basis * local).as_vec2();
        // At extreme scales adjacent cells can collapse to the same f32.
        if self.cell(point) != Some(cell) {
            return Err(TilePathError::LayerTransform);
        }
        Ok(point)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Request {
    pub settings: TileNavigation,
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub revision: u64,
}
pub(super) struct Bends {
    pub turns: Vec<[i32; 2]>,
    pub cost: u64,
    pub visited: usize,
}
impl Request {
    pub(super) fn new(
        layer: &SceneTileMap,
        settings: TileNavigation,
        space: Space,
        start: Vec2,
        goal: Vec2,
    ) -> Result<Self, TilePathError> {
        let from = space
            .cell(start)
            .ok_or(TilePathError::Grid(GridError::StartOutside))?;
        let to = space
            .cell(goal)
            .ok_or(TilePathError::Grid(GridError::GoalOutside))?;
        Ok(Self {
            settings,
            from,
            to,
            revision: layer.navigation_revision,
        })
    }

    pub(super) fn solve(
        self,
        layer: &SceneTileMap,
        finder: &mut Pathfinder,
    ) -> Result<Bends, TilePathError> {
        let settings = self.settings;
        settings
            .validate()
            .map_err(|_| TilePathError::InvalidSettings)?;
        let min = [0, 1].map(|i| self.from[i].min(self.to[i]));
        let max = [0, 1].map(|i| self.from[i].max(self.to[i]) + 1);
        let area = TileRect::new(min, max)
            .expanded(u32::from(settings.margin))
            .intersection(crate::scene::TileMap2D::DOMAIN);
        let [w, h] = [0, 1].map(|i| (area.max[i] - area.min[i]) as u64);
        if w * h > TilePath::MAX_CELLS as u64 {
            return Err(TilePathError::AreaLimit);
        }
        let mut grid = layer
            .map
            .navigation_with_clearance(area, settings.clearance)
            .map_err(|_| TilePathError::InvalidSettings)?;
        grid.allow_diagonal(settings.diagonal);
        let path = grid
            .find_with_limit(finder, self.from, self.to, TilePath::MAX_VISITS)
            .map_err(TilePathError::Grid)?;
        let mut turns = Vec::new();
        let mut cells = path.cells();
        let mut at = cells.next().expect("a valid path has at least one cell");
        let mut previous = None;
        for next in cells {
            let direction = [next[0] - at[0], next[1] - at[1]];
            if previous.is_some_and(|d| d != direction) {
                if turns.len() >= TilePath::MAX_TURNS {
                    return Err(TilePathError::TurnLimit);
                }
                turns.push(at);
            }
            previous = Some(direction);
            at = next;
        }
        Ok(Bends {
            turns,
            cost: path.cost,
            visited: path.visited,
        })
    }
}

impl ScenePlayer {
    /// Find an XY path using the current simulation transform. Use a
    /// single reusable finder for many independent requests. Changes to
    /// the layer after this call do not update an owned `TilePath`.
    pub fn tile_path(
        &self,
        search: &mut Pathfinder,
        settings: TileNavigation,
        start: Vec2,
        goal: Vec2,
    ) -> Result<TilePath, TilePathError> {
        let layer_id = settings.layer.ok_or(TilePathError::MissingLayer)?;
        let entity = self
            .instance
            .entity(layer_id)
            .ok_or(TilePathError::MissingLayer)?;
        let layer = self
            .world()
            .get::<SceneTileMap>(entity)
            .ok_or(TilePathError::MissingLayer)?;
        let world = self
            .world()
            .get::<GlobalTransform>(entity)
            .ok_or(TilePathError::LayerTransform)?;
        let space = Space::new(world.to_matrix(), layer)?;
        let request = Request::new(layer, settings, space, start, goal)?;
        let path = request.solve(layer, search)?;
        let mut points = Vec::with_capacity(path.turns.len() + 2);
        points.push(start);
        for cell in path.turns {
            points.push(space.center(cell)?);
        }
        points.push(goal);
        Ok(TilePath {
            points,
            cost: path.cost,
            visited: path.visited,
        })
    }
}
