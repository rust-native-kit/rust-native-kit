//! One set of physics observations per player and fixed tick. Cached
//! surfaces and routes are snapshots and do not own any ECS world handles.
use super::*;
use crate::{
    navigation::{NavError, NavQuery},
    playback::{
        body::FixedSolids,
        floor::{Bake, Baking, Passage, Volume},
    },
    scene::{FloorNavigation, NavigationLink},
};
use std::collections::VecDeque;

#[derive(Component)]
#[component(immutable)]
pub(super) struct Floor(pub FloorNavigation);

/// Most recent fixed tick. Both successful and failed requests count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorPathStats {
    pub bakes: u32,
    pub searches: u32,
    pub visited: u32,
    pub reused: u32,
    pub queued: u32,
    pub blocked: u32,
}
impl FloorPathStats {
    pub const MAX_BAKES: u32 = 1;
    pub const MAX_SEARCHES: u32 = 4;
    /// Refresh fewer corridors with long, divergent paths. Each check
    /// reprojects both endpoints and may re-run the funnel, never A*.
    pub const MAX_REFINEMENTS: usize = 256;
    pub const MAX_SURFACES: usize = FloorNavigation::MAX_SURFACES;
}

type Baked = Result<Arc<FloorSurface>, FloorPathError>;
struct Entry {
    generation: u64,
    settings: FloorNavigation,
    from: Vec3,
    to: Vec3,
    path: Result<FloorPath, FloorPathError>,
}
pub(super) struct FloorPlanner {
    sources: FixedSolids,
    volumes: Vec<Volume>,
    revision: Option<u64>,
    invalid: Option<NodeId>,
    generation: u64,
    floors: Vec<(FloorNavigation, Baked)>,
    /// At most one uneven surface is sampled at a time.
    baking: Option<(FloorNavigation, Box<Baking>)>,
    paths: VecDeque<Arc<Entry>>,
    query: NavQuery,
    refinement_budget: usize,
    pub stats: FloorPathStats,
    first: Option<usize>,
    prefer_floor: bool,
    links: Vec<Passage>,
    current: Vec<Passage>,
}

impl FloorPlanner {
    pub fn new(player: &ScenePlayer) -> SceneResult<Box<Self>> {
        Ok(Box::new(Self {
            sources: FixedSolids::new(player)?,
            volumes: Vec::new(),
            revision: None,
            invalid: None,
            generation: 0,
            floors: Vec::new(),
            baking: None,
            paths: VecDeque::new(),
            query: NavQuery::with_corridors(),
            refinement_budget: 0,
            stats: Default::default(),
            first: None,
            prefer_floor: true,
            links: Vec::new(),
            current: Vec::new(),
        }))
    }
    /// The open links of this tick. Only a change costs anything, and the
    /// ground is never sampled again for it.
    pub fn connect(&mut self, links: impl Iterator<Item = Passage>) {
        self.current.clear();
        self.current.extend(links);
        if self.current == self.links {
            return;
        }
        std::mem::swap(&mut self.current, &mut self.links);
        for surface in self.floors.iter().filter_map(|(_, s)| s.as_ref().ok()) {
            surface.connect(&self.links);
        }
        self.generation = self.generation.wrapping_add(1);
        self.paths.clear();
        self.query.clear_corridors();
    }
    fn link(&self, node: NodeId) -> Option<Passage> {
        self.links.iter().find(|l| l.node == node).copied()
    }

    pub fn begin(&mut self, world: &World, tile_first: usize, tiles_queued: bool) -> usize {
        self.stats = Default::default();
        self.refinement_budget = FloorPathStats::MAX_REFINEMENTS * 128;
        let revision = world
            .get_resource::<SceneCollisions>()
            .and_then(|s| s.static_revision);
        if revision.is_none() || self.revision != revision {
            let update = self.sources.sample(world, &mut self.volumes);
            let invalid = update.as_ref().err().copied();
            if update.unwrap_or(false) || self.invalid != invalid {
                self.generation = self.generation.wrapping_add(1);
                self.floors.clear();
                self.baking = None;
                self.paths.clear();
                self.query.clear_corridors();
            }
            self.revision = revision;
            self.invalid = invalid;
        }
        match self.first.take() {
            Some(index) if tiles_queued => {
                let first = if self.prefer_floor { index } else { tile_first };
                self.prefer_floor = !self.prefer_floor;
                first
            }
            Some(index) => index,
            None => tile_first,
        }
    }

    pub fn surface(&mut self, settings: FloorNavigation) -> Option<Baked> {
        if let Some(id) = self.invalid {
            return Some(Err(FloorPathError::InvalidBody(id)));
        }
        if let Some((_, mesh)) = self.floors.iter().find(|(s, _)| *s == settings) {
            return Some(mesh.clone());
        }
        if self.floors.len() >= FloorPathStats::MAX_SURFACES {
            return Some(Err(FloorPathError::Complexity));
        }
        if self.stats.bakes >= FloorPathStats::MAX_BAKES {
            return None;
        }
        self.stats.bakes += 1;
        let (current, mut baking) = match self.baking.take() {
            Some(work) => work,
            None => match FloorSurface::begin(&self.volumes, settings) {
                Bake::Done(result) => {
                    let mesh = result.map(Arc::new);
                    self.floors.push((settings, mesh.clone()));
                    return Some(mesh);
                }
                Bake::Started(baking) => (settings, baking),
            },
        };
        if !baking.advance(Baking::BUDGET) {
            self.baking = Some((current, baking));
            return None;
        }
        let mesh = baking.finish().map(Arc::new);
        if let Ok(surface) = &mesh {
            surface.connect(&self.links);
        }
        self.floors.push((current, mesh.clone()));
        // Another actor may have started it.
        (current == settings).then_some(mesh)
    }

    pub fn track(&mut self, index: usize, result: FloorPathState) {
        match result {
            FloorPathState::Queued => {
                self.stats.queued += 1;
                self.first.get_or_insert(index);
            }
            FloorPathState::Blocked(_) => self.stats.blocked += 1,
            _ => {}
        }
    }
    fn lookup(
        &mut self,
        surface: &FloorSurface,
        settings: FloorNavigation,
        from: Vec3,
        to: Vec3,
    ) -> Option<Arc<Entry>> {
        if let Some(entry) = self
            .paths
            .iter()
            .rev()
            .find(|e| e.settings == settings && e.from == from && e.to == to)
        {
            self.stats.reused += 1;
            return Some(Arc::clone(entry));
        }
        // Charge the actual traversal, not the area of the whole map.
        // Reserve a minimum per attempt for endpoint checks and cache misses.
        let shared = if !self.paths.is_empty() {
            if self.refinement_budget < 128 {
                return None;
            }
            let result = surface.try_reuse(&mut self.query, from, to);
            let charge = self.query.refinement_steps().max(128);
            self.refinement_budget = self.refinement_budget.saturating_sub(charge);
            result
        } else {
            None
        };
        let path = if let Some(result) = shared {
            self.stats.reused += 1;
            result
        } else {
            if self.stats.searches >= FloorPathStats::MAX_SEARCHES {
                return None;
            }
            self.stats.searches += 1;
            surface.find(&mut self.query, from, to)
        };
        self.stats.visited += self.query.visited() as u32;
        let entry = Arc::new(Entry {
            generation: self.generation,
            settings,
            from,
            to,
            path,
        });
        if self.paths.len() >= 64 {
            self.paths.pop_front();
        }
        self.paths.push_back(Arc::clone(&entry));
        Some(entry)
    }
}

/// On a ladder or in the air. It ends at the other side, even if the goal or
/// the link changes meanwhile.
struct Crossing {
    node: NodeId,
    settings: NavigationLink,
    start: Vec3,
    end: Vec3,
    share: f32,
}

struct Cursor {
    entry: Arc<Entry>,
    turn: usize,
    last: Vec3,
    predicted: Vec3,
}
impl Cursor {
    fn accepts(&self, generation: u64, from: Vec3, to: Vec3) -> bool {
        // An intent may be ignored by the game. Never advance on the
        // assumption that a requested move actually happened.
        self.entry.generation == generation
            && self.entry.to == to
            && (self.last == from || self.predicted.abs_diff_eq(from, 1e-5))
    }
    /// The link that begins here, with the ends on the route.
    fn link(&mut self, at: Vec3, reach: f32) -> Option<(NodeId, Vec3, Vec3)> {
        let path = self.entry.path.as_ref().ok()?;
        if path.links.is_empty() {
            return None;
        }
        let near = |p: Vec3| at.with_y(p.y).abs_diff_eq(p, 1e-4);
        while self.turn + 1 < path.points.len()
            && near(path.points[self.turn])
            && path.links.iter().all(|l| l.0 != self.turn)
        {
            self.turn += 1;
        }
        // The turn before the current one is where the actor stands at first.
        let here = path.links.iter().find(|l| {
            (l.0 == self.turn || l.0 + 1 == self.turn)
                && at.with_y(0.).distance(path.points[l.0].with_y(0.)) <= reach
        })?;
        Some((here.1, path.points[here.0], path.points[here.0 + 1]))
    }
    fn advance(
        &mut self,
        at: Vec3,
        max_step: f64,
        surface: &FloorSurface,
    ) -> Result<Vec3, FloorPathError> {
        let path = self.entry.path.as_ref().map_err(|err| *err)?;
        // Stop at each turn, even on large time steps. A displacement that
        // spans several turns could cross the very wall we routed around.
        let near = |p: Vec3| at.with_y(p.y).abs_diff_eq(p, 1e-5);
        while self.turn + 1 < path.points.len() && near(path.points[self.turn]) {
            self.turn += 1;
        }
        let aim = path.points.get(self.turn).copied().unwrap_or(self.entry.to);
        let aim = aim.with_y(at.y);
        let delta = aim.as_dvec3() - at.as_dvec3();
        let mut offset = if delta.length_squared() > max_step * max_step {
            (delta.normalize() * max_step).as_vec3()
        } else {
            delta.as_vec3()
        };
        offset.y = surface.rise(at, offset.with_y(0.));
        self.last = at;
        self.predicted = at + offset;
        if !self.predicted.is_finite() || (self.predicted == at && aim != at && max_step > 0.) {
            return Err(NavError::InvalidQuery.into());
        }
        Ok(offset)
    }
}

pub(super) struct FloorTrail {
    pub settings: FloorNavigation,
    cursor: Option<Cursor>,
    crossing: Option<Crossing>,
    /// How close to a ladder counts as there. Something that moves by its own
    /// rules never stands on the exact point.
    near: f32,
}

impl FloorTrail {
    pub fn new(settings: FloorNavigation, loose: bool) -> Box<Self> {
        Box::new(Self {
            settings,
            cursor: None,
            crossing: None,
            near: if loose {
                settings.radius.max(0.15)
            } else {
                1e-4
            },
        })
    }
    /// The next move on a ladder or jump, if the actor is on one.
    pub fn cross(&mut self, at: Vec3, speed: f32, dt: f32) -> Option<PatrolIntent> {
        let crossing = self.crossing.as_mut()?;
        let speed = if crossing.settings.speed > 0. {
            crossing.settings.speed
        } else {
            speed
        };
        let length = crossing.start.distance(crossing.end).max(1e-3);
        // Something carried the actor far away. Find a new way from there.
        if at.distance(
            crossing
                .settings
                .point(crossing.start, crossing.end, crossing.share),
        ) > 1. + length * 0.5
        {
            self.crossing = None;
            return None;
        }
        crossing.share = (crossing.share + speed * dt / length).min(1.);
        let to = crossing
            .settings
            .point(crossing.start, crossing.end, crossing.share);
        let flat = (crossing.end - crossing.start).with_y(0.);
        let intent = PatrolIntent {
            destination: Some(crossing.end),
            offset: to - at,
            facing: flat.normalize_or_zero(),
            link: Some(crossing.node),
            ..PatrolIntent::default()
        };
        if crossing.share >= 1. {
            self.crossing = None;
        }
        Some(intent)
    }
    pub fn steer(
        &mut self,
        planner: &mut FloorPlanner,
        surface: &FloorSurface,
        from: Vec3,
        intent: &mut PatrolIntent,
    ) -> FloorPathState {
        let Some(to) = intent.destination.filter(|_| intent.offset != Vec3::ZERO) else {
            return FloorPathState::Idle;
        };
        let max_step = intent.offset.as_dvec3().length();
        intent.offset = Vec3::ZERO;
        if self
            .cursor
            .as_ref()
            .is_some_and(|c| c.accepts(planner.generation, from, to))
        {
            planner.stats.reused += 1;
        } else {
            self.cursor = None;
            let Some(entry) = planner.lookup(surface, self.settings, from, to) else {
                return FloorPathState::Queued;
            };
            self.cursor = Some(Cursor {
                entry,
                turn: 1,
                last: from,
                predicted: from,
            });
        }
        let cursor = self.cursor.as_mut().expect("reused or created cursor");
        if let Some((node, start, end)) = cursor.link(from, self.near)
            && let Some(link) = planner.link(node)
        {
            // Keep the height of the actor's center above the ground.
            let above = from.y - start.y;
            self.cursor = None;
            self.crossing = Some(Crossing {
                node: link.node,
                settings: link.settings,
                start: from,
                end: end + Vec3::Y * above,
                share: 0.,
            });
            let step = max_step as f32;
            if let Some(next) = self.cross(from, step, 1.) {
                *intent = PatrolIntent {
                    waypoint: intent.waypoint,
                    ..next
                };
            }
            return FloorPathState::Following;
        }
        match cursor.advance(from, max_step, surface) {
            Err(e) => FloorPathState::Blocked(e),
            Ok(offset) => {
                intent.offset = offset;
                intent.facing = offset.normalize_or_zero();
                FloorPathState::Following
            }
        }
    }
}
