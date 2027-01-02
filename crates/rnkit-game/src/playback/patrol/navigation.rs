//! Reuse solved grid turns between agents and across fixed steps.
//! Searches, including unsuccessful ones, have a per-scene CPU budget.
use super::*;
use crate::navigation::Pathfinder;
use crate::playback::tile_path::{Bends, Request, Space};
use crate::scene::TileNavigation;
use std::collections::VecDeque;

#[derive(Component)]
#[component(immutable)]
pub(super) struct Walls(pub TileNavigation);

/// Work performed by tile-bound patrols during the most recent fixed tick.
/// Queued actors retry before the next batch of new requests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TilePathStats {
    pub searches: u32,
    pub visited: u32,
    /// Includes retained paths and shared cache hits, including known failures.
    pub reused: u32,
    pub queued: u32,
    pub blocked: u32,
}
impl TilePathStats {
    pub const MAX_SEARCHES: u32 = 4;
}

struct Entry {
    key: Request,
    path: Result<Bends, TilePathError>,
}

#[derive(Default)]
pub(super) struct Planner {
    search: Pathfinder,
    recent: VecDeque<Arc<Entry>>,
    pub stats: TilePathStats,
    first: Option<usize>,
}
impl Planner {
    pub fn begin(&mut self) -> usize {
        self.stats = TilePathStats::default();
        self.first.take().unwrap_or(0)
    }
    fn lookup(&mut self, key: Request, layer: &SceneTileMap) -> Option<Arc<Entry>> {
        if let Some(entry) = self.recent.iter().rev().find(|e| e.key == key) {
            self.stats.reused += 1;
            return Some(Arc::clone(entry));
        }
        if self.stats.searches >= TilePathStats::MAX_SEARCHES {
            return None;
        }
        self.stats.searches += 1;
        let path = key.solve(layer, &mut self.search);
        if !matches!(
            path,
            Err(TilePathError::AreaLimit | TilePathError::InvalidSettings)
        ) {
            self.stats.visited += self.search.visited() as u32;
        }
        let entry = Arc::new(Entry { key, path });
        if self.recent.len() >= 64 {
            self.recent.pop_front();
        }
        self.recent.push_back(Arc::clone(&entry));
        Some(entry)
    }
    pub fn track(&mut self, index: usize, status: TilePathState) {
        match status {
            TilePathState::Queued => {
                self.first.get_or_insert(index);
                self.stats.queued += 1;
            }
            TilePathState::Blocked(_) => self.stats.blocked += 1,
            _ => {}
        }
    }
}

struct Cursor {
    entry: Arc<Entry>,
    turn: usize,
    space: Space,
    at: Vec2,
    predicted: Vec2,
}
impl Cursor {
    fn accepts(&self, key: Request, space: Space, at: Vec2) -> bool {
        let old = self.entry.key;
        if self.space != space || old.revision != key.revision || old.to != key.to {
            return false;
        }
        if self.entry.path.is_err() {
            return old.from == key.from;
        }
        // The same position also covers Game code actors whose controller
        // rejected the previous offset. A teleport starts a fresh path.
        at == self.at
            || at == self.predicted
            || (at.abs_diff_eq(self.predicted, 1e-5)
                && space.cell(self.predicted) == Some(key.from))
    }

    fn advance(&mut self, at: Vec2, goal: Vec2, max_step: f64) -> Result<Vec2, TilePathError> {
        let turns = &self.entry.path.as_ref().map_err(|e| *e)?.turns;
        self.at = at;
        let aim = loop {
            let Some(&cell) = turns.get(self.turn) else {
                break goal;
            };
            let bend = self.space.center(cell)?;
            if !at.abs_diff_eq(bend, 1e-5) || self.space.cell(at) != Some(cell) {
                break bend;
            }
            self.turn += 1;
        };
        // Stop at a bend. A single world-space displacement across multiple
        // bends could cut straight through the wall we are avoiding.
        let delta = aim.as_dvec2() - at.as_dvec2();
        let offset = if delta.length_squared() > max_step * max_step {
            (delta.normalize() * max_step).as_vec2()
        } else {
            delta.as_vec2()
        };
        self.predicted = at + offset;
        if !self.predicted.is_finite() || (self.predicted == at && aim != at && max_step > 0.) {
            return Err(TilePathError::LayerTransform);
        }
        Ok(offset)
    }
}

pub(super) struct Trail {
    pub layer: usize,
    settings: TileNavigation,
    cursor: Option<Cursor>,
}
impl Trail {
    pub fn new(layer: usize, settings: TileNavigation) -> Self {
        Self {
            layer,
            settings,
            cursor: None,
        }
    }
    /// Queried only for stops already within the arrival tolerance.
    /// A wall can close after planning but before the next observed tick.
    pub fn admits(
        &self,
        sample: &Observation,
        world: &World,
        at: Vec2,
        goal: Vec2,
    ) -> Result<bool, TilePathError> {
        use crate::navigation::GridError;
        let layer = world
            .get::<SceneTileMap>(sample.entity)
            .filter(|_| sample.alive)
            .ok_or(TilePathError::MissingLayer)?;
        let space = Space::new(sample.world, layer)?;
        let here = space
            .cell(at)
            .ok_or(TilePathError::Grid(GridError::StartOutside))?;
        if space.cell(goal) != Some(here) {
            // Let the regular bounded search handle the remaining gap.
            return Ok(false);
        }
        if !layer.map.walkable(here, self.settings.clearance) {
            return Err(TilePathError::Grid(GridError::StartBlocked));
        }
        Ok(true)
    }
    pub fn steer(
        &mut self,
        planner: &mut Planner,
        sample: &Observation,
        world: &World,
        at: Vec3,
        intent: &mut PatrolIntent,
    ) -> TilePathState {
        let Some(goal) = intent.destination.filter(|_| intent.offset != Vec3::ZERO) else {
            return TilePathState::Idle;
        };
        let distance = intent.offset.as_dvec3().length();
        intent.offset = Vec3::ZERO;
        let layer = world
            .get::<SceneTileMap>(sample.entity)
            .filter(|_| sample.alive);
        let step = layer.ok_or(TilePathError::MissingLayer).and_then(|layer| {
            let space = Space::new(sample.world, layer)?;
            self.follow(
                planner,
                layer,
                space,
                at.truncate(),
                goal.truncate(),
                distance,
            )
        });
        match step {
            Ok(Some(offset)) => {
                intent.offset = offset.extend(0.);
                intent.facing = intent.offset.normalize_or_zero();
                TilePathState::Following
            }
            Ok(None) => TilePathState::Queued,
            Err(e) => TilePathState::Blocked(e),
        }
    }
    fn follow(
        &mut self,
        planner: &mut Planner,
        layer: &SceneTileMap,
        space: Space,
        at: Vec2,
        goal: Vec2,
        distance: f64,
    ) -> Result<Option<Vec2>, TilePathError> {
        let key = Request::new(layer, self.settings, space, at, goal)?;
        if self
            .cursor
            .as_ref()
            .is_some_and(|c| c.accepts(key, space, at))
        {
            planner.stats.reused += 1;
        } else {
            self.cursor = None;
            let Some(entry) = planner.lookup(key, layer) else {
                return Ok(None);
            };
            self.cursor = Some(Cursor {
                entry,
                turn: 0,
                space,
                at,
                predicted: at,
            });
        }
        self.cursor
            .as_mut()
            .expect("created or reused")
            .advance(at, goal, distance)
            .map(Some)
    }
}
