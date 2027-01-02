//! Fixed-step movement for authored patrols. Render interpolation never feeds
//! the decision process. The observation list contains only actors, watched
//! targets and their ancestors, in parent-first order.
use super::floor::Passage;
use super::*;
use crate::{
    ai::{Agent, Behavior, Tactics},
    navigation::{PatrolRoute, RouteFollower, RoutePoint},
    scene::{
        FloorNavigation, NavigationLink, Patrol, PatrolDrive, SceneError, TileNavigation, Waypoint,
    },
};
use std::sync::Arc;
mod floor;
mod mind;
pub use mind::{BrainEvent, SceneBrain};
use mind::{Mind, Order};
mod navigation;
pub use floor::FloorPathStats;
use floor::{Floor, FloorPlanner, FloorTrail};
pub use navigation::TilePathStats;
use navigation::{Planner, Trail, Walls};

/// Read this during the fixed step or immediately after it. A direct actor
/// already applied the offset. For intent-driven actors the game owns motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatrolIntent {
    /// Idle means the actor is free to follow its patrol route.
    pub behavior: Behavior,
    pub destination: Option<Vec3>,
    /// Desired displacement in world units for this fixed tick.
    pub offset: Vec3,
    pub facing: Vec3,
    /// One tick at the start of a strike. Damage is project-defined.
    pub attack: bool,
    pub remaining: u16,
    pub waypoint: Option<NodeId>,
    pub arrived: Option<NodeId>,
    pub arrivals: u8,
    pub waiting_seconds: f32,
    pub finished: bool,
    pub budget_exhausted: bool,
    /// The ladder or jump the actor is on. The offset then leads through the
    /// air, so a character needs to move without gravity.
    pub link: Option<NodeId>,
}
impl Default for PatrolIntent {
    fn default() -> Self {
        Self {
            behavior: Behavior::Idle,
            destination: None,
            offset: Vec3::ZERO,
            facing: Vec3::ZERO,
            attack: false,
            remaining: 0,
            waypoint: None,
            arrived: None,
            arrivals: 0,
            waiting_seconds: 0.,
            finished: false,
            budget_exhausted: false,
            link: None,
        }
    }
}

/// Runtime controls and read-only decisions for one actor in one player.
#[derive(Component, Debug)]
pub struct ScenePatrol {
    settings: Patrol,
    /// Freeze this actor's route and timers while disabled.
    pub enabled: bool,
    /// Set to false when a project ray test occludes the target.
    pub sight: bool,
    last: PatrolIntent,
    path_state: TilePathState,
    floor_state: FloorPathState,
}
impl ScenePatrol {
    pub fn settings(&self) -> &Patrol {
        &self.settings
    }
    /// Detour progress for a tile-bound actor. The destination in intent()
    /// is still the authored waypoint or the pursuit target.
    pub fn path_state(&self) -> TilePathState {
        self.path_state
    }
    pub fn floor_state(&self) -> FloorPathState {
        self.floor_state
    }
    pub fn intent(&self) -> PatrolIntent {
        self.last
    }
}

/// Typed component installed on the route group's direct children.
#[derive(Component, Debug, Clone, Copy)]
pub struct SceneWaypoint(pub Waypoint);

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Patrol, _, _>(Patrol::KEY, Patrol::validate, |p, e, _| {
            e.insert(ScenePatrol {
                settings: *p,
                enabled: p.enabled,
                sight: true,
                last: PatrolIntent::default(),
                path_state: TilePathState::Idle,
                floor_state: FloorPathState::Idle,
            });
        })
        .expect("reserved patrol type");
    mind::register(registry);
    registry
        .register_with::<TileNavigation, _, _>(
            TileNavigation::KEY,
            TileNavigation::validate,
            |settings, e, _| {
                e.insert(Walls(*settings));
            },
        )
        .expect("reserved tile navigation type");
    registry
        .register_with::<FloorNavigation, _, _>(
            FloorNavigation::KEY,
            FloorNavigation::validate,
            |s, e, _| {
                e.insert(Floor(*s));
            },
        )
        .expect("reserved floor navigation type");
    registry
        .register_with::<NavigationLink, _, _>(
            NavigationLink::KEY,
            NavigationLink::validate,
            |s, e, _| {
                e.insert(SceneLink { settings: *s });
            },
        )
        .expect("reserved navigation link type");
    registry
        .register_with::<Waypoint, _, _>(Waypoint::KEY, Waypoint::validate, |point, e, _| {
            e.insert(SceneWaypoint(*point));
        })
        .expect("reserved waypoint type");
}

struct Path {
    nodes: Arc<[NodeId]>,
    route: PatrolRoute,
}

struct Observation {
    entity: Entity,
    parent: Option<usize>,
    world: Mat4,
    alive: bool,
    visible: bool,
}
struct ParentSpace {
    source: usize,
    inverse: Option<Mat4>,
}
struct Actor {
    source: usize,
    space: Option<usize>,
    target: Option<usize>,
    follower: Option<RouteFollower>,
    nodes: Arc<[NodeId]>,
    agent: Agent,
    tactics: Tactics,
    trail: Option<Box<Trail>>,
    floor: Option<Box<FloorTrail>>,
    mind: Option<Box<Mind>>,
    order: Option<Order>,
}
pub(super) struct Patrols {
    samples: Vec<Observation>,
    actors: Vec<Actor>,
    spaces: Vec<ParentSpace>,
    routes: BTreeMap<NodeId, Path>,
    planner: Option<Box<Planner>>,
    floors: Option<Box<FloorPlanner>>,
    /// Node and both ends of each ladder or jump.
    links: Vec<(NodeId, usize, usize)>,
}

fn tactics(id: NodeId, p: Patrol, rate: TickRate) -> SceneResult<Tactics> {
    let ticks = |seconds: f32| {
        let count = (f64::from(seconds) * f64::from(rate.hz())).round();
        if p.target.is_some() && count > f64::from(u16::MAX) {
            return Err(SceneError::Component(
                id,
                format!(
                    "Patrol duration {seconds}s exceeds 65535 ticks at {} Hz. Shorten the duration or lower the tick rate.",
                    rate.hz()
                ),
            ));
        }
        Ok(count as u16)
    };
    Ok(Tactics {
        notice: p.notice,
        reach: p.reach,
        leash: p.leash,
        memory: ticks(p.memory_seconds)?,
        windup: ticks(p.windup_seconds)?,
        strike: ticks(p.strike_seconds)?,
        recover: ticks(p.recover_seconds)?,
    })
}

fn routes(player: &ScenePlayer) -> SceneResult<BTreeMap<NodeId, Path>> {
    let mut points = BTreeMap::<NodeId, Vec<(u16, NodeId, RoutePoint)>>::new();
    for (pose, frame) in player.poses.iter().zip(&player.frame) {
        let Some(parent) = pose.parent else { continue };
        let Some(point) = player.world().get::<SceneWaypoint>(pose.entity) else {
            continue;
        };
        let stop = RoutePoint {
            position: frame.world.w_axis.truncate(),
            wait_seconds: point.0.wait_seconds,
        };
        points
            .entry(player.frame[parent].id)
            .or_default()
            .push((point.0.order, frame.id, stop));
    }
    points
        .into_iter()
        .map(|(id, mut stops)| {
            stops.sort_unstable_by_key(|(order, node, _)| (*order, *node));
            let route = PatrolRoute::new(stops.iter().map(|(_, _, v)| *v))
                .map_err(|e| SceneError::Component(id, e.to_string()))?;
            let nodes = stops.into_iter().map(|(_, node, _)| node).collect();
            Ok((id, Path { nodes, route }))
        })
        .collect()
}

impl Patrols {
    pub(super) fn build(player: &ScenePlayer, indices: &[usize]) -> SceneResult<Box<Self>> {
        let routes = routes(player)?;
        // A route can be authored or shared before any actor follows it.
        if indices.is_empty() {
            return Ok(Box::new(Self {
                samples: Vec::new(),
                actors: Vec::new(),
                spaces: Vec::new(),
                routes,
                planner: None,
                floors: None,
                links: Vec::new(),
            }));
        }
        // Build the closure over parent transforms once. Actors observing the
        // same target reuse its world matrix even under a deep hierarchy.
        let mut slots = vec![usize::MAX; player.poses.len()];
        let mut selected = Vec::with_capacity(indices.len());
        let mut planner = None;
        let mut floors = None;
        for &i in indices {
            let actor = player
                .world()
                .get::<ScenePatrol>(player.poses[i].entity)
                .expect("selected by component");
            let target = actor.settings.target.map(|id| player.index[&id]);
            let walls = player
                .world()
                .get::<Walls>(player.poses[i].entity)
                .and_then(|n| n.0.layer.map(|id| (player.index[&id], n.0)));
            for mut cursor in [Some(i), target, walls.map(|(j, _)| j)] {
                while let Some(j) = cursor {
                    if slots[j] != usize::MAX {
                        break;
                    }
                    slots[j] = 0;
                    cursor = player.poses[j].parent;
                }
            }
            selected.push((i, actor.settings, target, walls));
        }
        // Links can move with their parents, so observe both of their ends.
        let mut links = Vec::new();
        for &i in &player.link_nodes {
            let entity = player.poses[i].entity;
            let Some(link) = player.world().get::<SceneLink>(entity) else {
                continue;
            };
            let Some(to) = link.settings.to.and_then(|id| player.index.get(&id)) else {
                continue;
            };
            for mut cursor in [Some(i), Some(*to)] {
                while let Some(j) = cursor.filter(|&j| slots[j] == usize::MAX) {
                    slots[j] = 0;
                    cursor = player.poses[j].parent;
                }
            }
            links.push((player.frame[i].id, i, *to));
        }
        let mut samples = Vec::with_capacity(indices.len());
        for (i, pose) in player.poses.iter().enumerate() {
            if slots[i] == usize::MAX {
                continue;
            }
            slots[i] = samples.len();
            samples.push(Observation {
                entity: pose.entity,
                parent: pose.parent.map(|p| slots[p]),
                world: player.frame[i].world,
                alive: true,
                visible: player.frame[i].visible,
            });
        }
        let links = links
            .into_iter()
            .map(|(id, from, to)| (id, slots[from], slots[to]))
            .collect();
        // Only distinct parents with directly moving children need an
        // inverse. Actor order, including interleaved siblings, is irrelevant.
        let mut spaces = Vec::new();
        let mut parents = BTreeMap::new();
        let mut actors = Vec::with_capacity(indices.len());
        for (i, p, target, walls) in selected {
            let frame = &player.frame[i];
            let path = p
                .route
                .map(|id| {
                    routes.get(&id).ok_or_else(|| {
                        let message = format!(
                            "Missing waypoints for route #{id}. Register the waypoint component."
                        );
                        SceneError::Component(frame.id, message)
                    })
                })
                .transpose()?;
            let space = samples[slots[i]]
                .parent
                .filter(|_| p.drive == PatrolDrive::Direct)
                .map(|source| {
                    *parents.entry(source).or_insert_with(|| {
                        spaces.push(ParentSpace {
                            source,
                            inverse: None,
                        });
                        spaces.len() - 1
                    })
                });
            let settings = player
                .world()
                .get::<Floor>(player.poses[i].entity)
                .map(|f| f.0)
                .filter(|s| s.floor.is_some());
            if settings.is_some() && floors.is_none() {
                floors = Some(FloorPlanner::new(player)?);
            }
            actors.push(Actor {
                floor: settings.map(|s| FloorTrail::new(s, p.drive == PatrolDrive::Intent)),
                mind: Mind::new(player, i)?,
                order: None,
                source: slots[i],
                space,
                target: target.map(|j| slots[j]),
                follower: path.map(|path| path.route.follower(p.mode, p.plane)),
                nodes: path.map_or_else(Arc::default, |path| path.nodes.clone()),
                agent: Agent::new(frame.world.w_axis.truncate()),
                tactics: tactics(frame.id, p, player.tick_rate())?,
                trail: walls.map(|(j, settings)| {
                    planner.get_or_insert_with(Box::<Planner>::default);
                    Box::new(Trail::new(slots[j], settings))
                }),
            });
        }
        Ok(Box::new(Self {
            samples,
            actors,
            spaces,
            routes,
            planner,
            floors,
            links,
        }))
    }

    pub(super) fn step(&mut self, world: &mut World, dt: f32) {
        for i in 0..self.samples.len() {
            let (parents, rest) = self.samples.split_at_mut(i);
            let sample = &mut rest[0];
            let parent = sample.parent.map(|j| &parents[j]);
            let local = world.get::<Transform>(sample.entity);
            sample.alive = local.is_some() && parent.is_none_or(|p| p.alive);
            if let Some(local) = local.filter(|_| sample.alive) {
                let m = local.to_matrix();
                sample.world = parent.map_or(m, |p| p.world * m);
                sample.alive = sample.world.is_finite();
            }
            sample.visible = sample.alive
                && parent.is_none_or(|p| p.visible)
                && world.get::<NodeVisible>(sample.entity).is_none_or(|v| v.0);
        }
        for space in &mut self.spaces {
            let parent = &self.samples[space.source];
            space.inverse = if parent.alive {
                parent.world.try_inverse().filter(|m| m.is_finite())
            } else {
                None
            };
        }
        if let Some(floors) = &mut self.floors {
            let samples = &self.samples;
            floors.connect(self.links.iter().filter_map(|&(node, from, to)| {
                let ends = [&samples[from], &samples[to]];
                let settings = world.get::<SceneLink>(ends[0].entity)?.settings;
                (settings.open && ends.iter().all(|e| e.visible)).then(|| Passage {
                    node,
                    settings,
                    ends: ends.map(|e| e.world.w_axis.truncate()),
                })
            }));
        }
        let tiles_queued = self.planner.as_ref().is_some_and(|p| p.stats.queued > 0);
        let first = self.planner.as_mut().map_or(0, |planner| planner.begin());
        let first = self
            .floors
            .as_mut()
            .map_or(first, |f| f.begin(world, first, tiles_queued));
        // All decisions use the observations captured above. Start with the
        // oldest queued actor so a moving target cannot starve other agents.
        for index in (first..self.actors.len()).chain(0..first) {
            let actor = &mut self.actors[index];
            let me = &self.samples[actor.source];
            if let Some(mind) = &mut actor.mind
                && let Some(control) = world.get::<ScenePatrol>(me.entity)
                && me.alive
                && control.enabled
            {
                let seen = actor.target.map(|i| &self.samples[i]);
                let target = seen
                    .filter(|other| control.sight && other.visible)
                    .map(|other| other.world.w_axis.truncate());
                let at = me.world.w_axis.truncate();
                actor.order = Some(mind.think(world, me.entity, at, target));
            }
            let Some(mut control) = world.get_mut::<ScenePatrol>(me.entity) else {
                continue;
            };
            if !(me.alive && control.enabled) {
                control.last = PatrolIntent::default();
                control.path_state = TilePathState::Idle;
                control.floor_state = FloorPathState::Idle;
                continue;
            }
            let target = actor.target.and_then(|i| {
                let other = &self.samples[i];
                (control.sight && other.visible).then_some(other.world.w_axis.truncate())
            });
            let at = me.world.w_axis.truncate();
            let p = control.settings;
            // A custom system may temporarily flatten the parent. Freeze the
            // follower too, so a failed move never consumes a stop or wait.
            let inverse = actor.space.and_then(|i| self.spaces[i].inverse.as_ref());
            if actor.space.is_some() && inverse.is_none() {
                control.last = PatrolIntent::default();
                control.path_state = TilePathState::Idle;
                control.floor_state = FloorPathState::Idle;
                continue;
            }
            let crossing = actor
                .floor
                .as_mut()
                .and_then(|trail| trail.cross(at, p.speed, dt));
            let intent = if let Some(intent) = crossing {
                // Finish it, whatever happens around. A change of mind in the
                // middle of a jump has to wait for the ground.
                control.last = intent;
                control.floor_state = FloorPathState::Following;
                intent
            } else if let Some(settings) = actor.floor.as_ref().map(|trail| trail.settings) {
                let planner = self.floors.as_mut().expect("floor patrol");
                let (intent, state) = match planner.surface(settings) {
                    None => (PatrolIntent::default(), FloorPathState::Queued),
                    Some(Err(reason)) => (PatrolIntent::default(), FloorPathState::Blocked(reason)),
                    Some(Ok(surface)) => {
                        let mut blocked = None;
                        // Movement ignores height. On uneven ground it tells
                        // one floor from the other.
                        let level = surface
                            .uneven()
                            .then(|| actor.goal_height(target))
                            .flatten();
                        let storey = surface.uneven().then_some(settings.height);
                        let raise = |goal: Vec3| goal.with_y(level.unwrap_or(goal.y));
                        let mut refused = false;
                        let mut reached = false;
                        let mut intent = actor.decide(p, at, target, dt, storey, |_, goal| {
                            // The height belongs to one stop. The next one may
                            // be on another floor of the same place.
                            if reached && level.is_some() {
                                return false;
                            }
                            match surface.admits(at, raise(goal)) {
                                Ok(value) => {
                                    refused |= !value;
                                    reached |= value;
                                    value
                                }
                                Err(reason) => {
                                    blocked = Some(reason);
                                    false
                                }
                            }
                        });
                        let state = if let Some(reason) = blocked {
                            intent.offset = Vec3::ZERO;
                            FloorPathState::Blocked(reason)
                        } else {
                            intent.destination = intent.destination.map(raise);
                            if refused && level.is_some() && intent.offset == Vec3::ZERO {
                                // The goal is straight above or below. Only the
                                // length matters, the route gives the direction.
                                intent.offset = Vec3::X * (p.speed * dt);
                            }
                            actor.floor.as_mut().expect("floor patrol").steer(
                                planner,
                                &surface,
                                at,
                                &mut intent,
                            )
                        };
                        (intent, state)
                    }
                };
                control.last = intent;
                control.floor_state = state;
                planner.track(index, state);
                intent
            } else if let Some(trail) = actor.trail.as_ref() {
                let planner = self.planner.as_mut().expect("tile-bound patrol");
                let layer = &self.samples[trail.layer];
                let mut blocked = None;
                let mut intent = actor.decide(p, at, target, dt, None, |trail, goal| {
                    match trail.expect("tile patrol").admits(
                        layer,
                        world,
                        at.truncate(),
                        goal.truncate(),
                    ) {
                        Ok(allowed) => allowed,
                        Err(e) => {
                            blocked = Some(e);
                            false
                        }
                    }
                });
                let status = if let Some(reason) = blocked {
                    intent.offset = Vec3::ZERO;
                    TilePathState::Blocked(reason)
                } else {
                    actor.trail.as_mut().expect("tile-bound patrol").steer(
                        planner,
                        layer,
                        world,
                        at,
                        &mut intent,
                    )
                };
                planner.track(index, status);
                let mut control = world
                    .get_mut::<ScenePatrol>(me.entity)
                    .expect("observed patrol");
                control.path_state = status;
                control.last = intent;
                intent
            } else {
                let intent = actor.decide(p, at, target, dt, None, |_, _| true);
                control.last = intent;
                intent
            };
            if p.drive == PatrolDrive::Direct && intent.offset != Vec3::ZERO {
                let offset = inverse.map_or(intent.offset, |m| m.transform_vector3(intent.offset));
                if let Some(mut transform) = world.get_mut::<Transform>(me.entity) {
                    let next = transform.translation + offset;
                    if next.is_finite() {
                        transform.translation = next;
                    }
                }
            }
        }
    }
}

impl Actor {
    /// Height of the next stop, or of what is being chased.
    fn goal_height(&self, target: Option<Vec3>) -> Option<f32> {
        if let Some(Order::Go(goal)) = self.order {
            return Some(goal.y);
        }
        match (self.agent.state(), target) {
            (Behavior::Idle, _) => {}
            (Behavior::Return, _) => return Some(self.agent.home.y),
            (_, Some(target)) => return Some(target.y),
            (_, None) => return Some(self.agent.last_seen().y),
        }
        let route = self.follower.as_ref()?;
        Some(route.route().points()[route.next_index()?].position.y)
    }
    fn decide(
        &mut self,
        p: Patrol,
        at: Vec3,
        target: Option<Vec3>,
        dt: f32,
        storey: Option<f32>,
        mut admit: impl FnMut(Option<&Trail>, Vec3) -> bool,
    ) -> PatrolIntent {
        let mut result = PatrolIntent::default();
        match self.order {
            Some(Order::Stand) => return result,
            Some(Order::Go(goal)) => {
                let goal = p.plane.project(at, goal);
                result.destination = Some(goal);
                let delta = goal.as_dvec3() - at.as_dvec3();
                let distance = delta.length();
                if distance > 0. {
                    let share = (f64::from(p.speed * dt) / distance).min(1.);
                    result.offset = (delta * share).as_vec3();
                    result.facing = delta.normalize().as_vec3();
                } else {
                    // Another floor of the same place counts as not there.
                    admit(self.trail.as_deref(), goal);
                }
                return result;
            }
            Some(Order::Route) | None => {}
        }
        if p.target.is_some() && self.order.is_none() {
            if self.follower.is_some() && self.agent.state() == Behavior::Idle {
                self.agent.home = at;
            }
            // Never steer against a change in the locked depth or height. With
            // several floors, another one is as far away as it really is.
            let seen = |goal: Vec3| match storey {
                Some(height) if (goal.y - at.y).abs() >= height => goal,
                _ => p.plane.project(at, goal),
            };
            let home = self.agent.home;
            self.agent.home = seen(home);
            let intent = self.agent.step(at, target.map(seen), &self.tactics);
            if storey.is_some() {
                self.agent.home = home;
            }
            if intent.state != Behavior::Idle {
                result.behavior = intent.state;
                result.destination = intent.destination.map(seen);
                result.attack = intent.attack;
                result.remaining = intent.remaining;
                result.facing = match storey {
                    Some(_) => intent.facing.with_y(0.).normalize_or_zero(),
                    None => intent.facing,
                };
                if let Some(dest) = result.destination {
                    let delta = dest.as_dvec3() - at.as_dvec3();
                    let distance = delta.length();
                    if distance > 0. {
                        result.offset =
                            (delta * (f64::from(p.speed * dt) / distance).min(1.)).as_vec3();
                    }
                }
                return result;
            }
        }
        if let Some(route) = &mut self.follower {
            let step = match (self.trail.is_some() || self.floor.is_some(), p.drive) {
                (false, PatrolDrive::Direct) => route.advance(at, p.speed, dt),
                (false, PatrolDrive::Intent) => route.steer(at, p.speed, dt, 0.0001),
                // A detour can take many ticks. Observe arrival on the same
                // walkable cell even when the remaining distance is tiny.
                (true, _) => route.steer_if(at, p.speed, dt, 0.0001, |goal| {
                    admit(self.trail.as_deref(), goal)
                }),
            }
            .expect("validated speed, finite observed position and fixed delta");
            result.destination = route.destination(at);
            result.facing = step.offset.normalize_or_zero();
            result.offset = step.offset;
            result.arrived = step.arrived.map(|i| self.nodes[i]);
            result.arrivals = step.arrivals;
            result.budget_exhausted = step.budget_exhausted;
            result.waypoint = route.next_index().map(|i| self.nodes[i]);
            result.waiting_seconds = route.waiting_seconds();
            result.finished = route.finished();
        }
        result
    }
}

impl ScenePlayer {
    /// Navigation settings authored on an XZ patrol.
    pub fn floor_navigation(&self, id: NodeId) -> Option<&FloorNavigation> {
        self.world()
            .get::<Floor>(self.instance.entity(id)?)
            .map(|v| &v.0)
    }
    pub fn has_floor_navigation(&self) -> bool {
        self.patrols.as_ref().is_some_and(|p| p.floors.is_some())
    }
    pub fn floor_path_stats(&self) -> FloorPathStats {
        self.patrols
            .as_ref()
            .and_then(|p| p.floors.as_ref())
            .map_or_else(Default::default, |f| f.stats)
    }
    /// Tile navigation settings authored on this node, if any.
    pub fn tile_navigation(&self, id: NodeId) -> Option<&TileNavigation> {
        self.world()
            .get::<Walls>(self.instance.entity(id)?)
            .map(|w| &w.0)
    }
    /// True when this scene has an actor with a selected wall layer.
    pub fn has_tile_navigation(&self) -> bool {
        self.patrols.as_ref().is_some_and(|p| p.planner.is_some())
    }
    /// Per-tick navigation counters. Querying these does not search the map.
    pub fn tile_path_stats(&self) -> TilePathStats {
        self.patrols
            .as_ref()
            .and_then(|p| p.planner.as_ref())
            .map_or_else(TilePathStats::default, |p| p.stats)
    }
    pub fn patrol(&self, id: NodeId) -> Option<&ScenePatrol> {
        self.world().get(self.instance.entity(id)?)
    }
    /// Use before stepping to suspend a patrol or supply a line-of-sight result.
    pub fn patrol_mut(&mut self, id: NodeId) -> Option<Mut<'_, ScenePatrol>> {
        self.sim.world_mut().get_mut(self.instance.entity(id)?)
    }
    /// Stop IDs in playback order for a route group, resolved at load time.
    pub fn waypoints(&self, group: NodeId) -> &[NodeId] {
        self.patrols
            .as_ref()
            .and_then(|p| p.routes.get(&group))
            .map_or(&[], |path| &path.nodes)
    }
}
