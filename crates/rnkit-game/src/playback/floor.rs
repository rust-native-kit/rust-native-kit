//! Horizontal paths over a fixed spatial box. All sampling uses the
//! simulation's collision shapes. No pose is read from a rendered frame.
use super::*;
use crate::{
    navigation::{
        FloorRect, MeshPath, NavError, NavMesh, NavQuery, QueryOptions, WalkBaker, WalkError,
        WalkLink, WalkMap, WalkSettings,
    },
    scene::{BodyShape, FloorNavigation, NavigationLink, SceneError},
};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FloorPathError {
    MissingFloor,
    InvalidSettings,
    InvalidBody(NodeId),
    InclinedFloor,
    Complexity,
    Navigation(NavError),
}
impl fmt::Display for FloorPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingFloor => f.write_str("Choose a fixed, solid 3D box for Floor."),
            Self::InclinedFloor => f.write_str("Level the chosen floor. Rotate around Y only."),
            Self::InvalidBody(id) => write!(
                f,
                "Check the collision shape and parent scale of body #{id}."
            ),
            Self::InvalidSettings => f.write_str("Set a nonnegative Radius and a positive Height."),
            Self::Complexity => {
                f.write_str("Too many walls or turns. Split this floor into smaller areas.")
            }
            Self::Navigation(NavError::StartOutside) => {
                f.write_str("The actor is outside the floor or too close to a wall.")
            }
            Self::Navigation(NavError::GoalOutside) => {
                f.write_str("The destination is outside the floor or too close to a wall.")
            }
            Self::Navigation(NavError::NoWalkableFaces) => {
                f.write_str("No room to walk. Check the floor size, walls, Radius and Height.")
            }
            Self::Navigation(NavError::NoRoute) => {
                f.write_str("No passage. Check wall spacing and Radius.")
            }
            Self::Navigation(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for FloorPathError {}
impl From<WalkError> for FloorPathError {
    fn from(error: WalkError) -> Self {
        match error {
            WalkError::InvalidSettings => Self::InvalidSettings,
            WalkError::NoGround => NavError::NoWalkableFaces.into(),
            WalkError::StartOutside => NavError::StartOutside.into(),
            WalkError::GoalOutside => NavError::GoalOutside.into(),
            WalkError::NoRoute => NavError::NoRoute.into(),
            WalkError::SearchLimit => Self::Complexity,
        }
    }
}
impl From<NavError> for FloorPathError {
    fn from(error: NavError) -> Self {
        Self::Navigation(error)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum FloorPathState {
    #[default]
    Idle,
    Following,
    Queued,
    Blocked(FloorPathError),
}

/// A world-space route. Movement keeps the actor's original Y coordinate.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorPath {
    pub points: Vec<Vec3>,
    pub length: f64,
    pub visited: usize,
    /// Index of the point where a ladder or jump begins, and its node. It
    /// ends at the next point.
    pub links: Vec<(usize, NodeId)>,
}

/// A ladder or jump while playing.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SceneLink {
    pub settings: NavigationLink,
}

/// One open link with the places of both ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Passage {
    pub node: NodeId,
    pub settings: NavigationLink,
    pub ends: [Vec3; 2],
}
impl Passage {
    fn ways(self) -> impl Iterator<Item = WalkLink> {
        let [a, b] = self.ends;
        let way = move |from, to| WalkLink {
            id: self.node.0,
            from,
            to,
            extra: self.settings.extra,
        };
        let back = self.settings.both_ways.then(|| way(b, a));
        std::iter::once(way(a, b)).chain(back)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Volume {
    pub id: NodeId,
    pub origin: Vec3,
    pub rotation: Quat,
    pub shape: ColliderGeometry,
    /// Points and scale of a hull or mesh.
    pub mesh: Option<(std::sync::Arc<crate::scene::CollisionMesh>, Vec3)>,
    pub terrain: Option<(Ground3D, Vec3)>,
}
/// The same ground is the same place in memory.
#[derive(Clone, Debug)]
pub(super) struct Ground3D(pub std::sync::Arc<crate::scene::Terrain>);
impl PartialEq for Ground3D {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Volume {
    fn center(&self) -> Vec3 {
        self.origin + self.rotation * self.shape.center
    }
    /// Support distance along a unit axis. Capsules and balls use the
    /// collider's true support before fitting the conservative rectangle.
    fn extent(&self, axis: Vec3) -> f32 {
        let normal = (self.rotation.inverse() * axis).abs();
        let size = self.shape.size;
        match self.shape.shape {
            BodyShape::Ball => size.x * 0.5,
            BodyShape::Capsule => (size.x + (size.y - size.x) * normal.y) * 0.5,
            _ => normal.dot(size) * 0.5,
        }
    }
}

/// One immutable geometry snapshot. Keep it for multiple queries until
/// your fixed colliders change. Patrols also refresh it automatically.
#[derive(Debug)]
pub struct FloorSurface {
    ground: Ground,
    obstacles: usize,
}
#[derive(Debug)]
enum Ground {
    /// The top of one level box, with walls cut out exactly.
    Level {
        mesh: NavMesh,
        origin: Vec3,
        x: Vec3,
        z: Vec3,
    },
    /// Sampled ground of any shape.
    Uneven(WalkMap),
}

/// A surface that is still being sampled.
pub(super) struct Baking {
    #[cfg(feature = "physics3d")]
    baker: WalkBaker,
    #[cfg(feature = "physics3d")]
    columns: super::body::Columns,
}
pub(super) enum Bake {
    Done(Result<FloorSurface, FloorPathError>),
    Started(Box<Baking>),
}
impl Baking {
    /// Columns sampled in one tick, about a millisecond of work.
    pub const BUDGET: u32 = 2048;
    pub fn advance(&mut self, budget: u32) -> bool {
        #[cfg(feature = "physics3d")]
        {
            let columns = &mut self.columns;
            self.baker
                .advance(budget, |at, out| columns.sample(at, out));
            self.baker.finished()
        }
        #[cfg(not(feature = "physics3d"))]
        {
            let _ = budget;
            true
        }
    }
    pub fn finish(self) -> Result<FloorSurface, FloorPathError> {
        #[cfg(feature = "physics3d")]
        {
            Ok(FloorSurface {
                obstacles: self.columns.len().saturating_sub(1),
                ground: Ground::Uneven(self.baker.finish()?),
            })
        }
        #[cfg(not(feature = "physics3d"))]
        Err(FloorPathError::MissingFloor)
    }
}

impl FloorSurface {
    pub const MAX_WALLS: usize = 128;
    pub const MAX_VISITS: usize = 4096;
    pub const MAX_TURNS: usize = 1024;
    pub(super) fn begin(volumes: &[Volume], settings: FloorNavigation) -> Bake {
        let floor = volumes.iter().find(|v| Some(v.id) == settings.floor);
        let uneven = floor.is_some_and(|v| {
            settings.climb
                || v.shape.shape != BodyShape::Box
                || !FloorNavigation::horizontal(Mat4::from_quat(v.rotation))
        });
        if !uneven || settings.validate().is_err() {
            return Bake::Done(Self::level(volumes, settings));
        }
        #[cfg(feature = "physics3d")]
        {
            let floor = floor.expect("checked");
            let half = Vec2::new(floor.extent(Vec3::X), floor.extent(Vec3::Z));
            let center = Vec2::new(floor.center().x, floor.center().z);
            let walk = WalkSettings {
                min: center - half,
                max: center + half,
                radius: settings.radius,
                height: settings.height,
                step: settings.step,
                slope: settings.slope.to_radians(),
            };
            match WalkBaker::new(walk) {
                Ok(baker) => Bake::Started(Box::new(Baking {
                    baker,
                    columns: super::body::Columns::new(volumes, walk.min, walk.max),
                })),
                Err(e) => Bake::Done(Err(e.into())),
            }
        }
        #[cfg(not(feature = "physics3d"))]
        Bake::Done(Err(FloorPathError::MissingFloor))
    }
    fn level(volumes: &[Volume], settings: FloorNavigation) -> Result<Self, FloorPathError> {
        settings
            .validate()
            .map_err(|_| FloorPathError::InvalidSettings)?;
        let floor = volumes
            .iter()
            .find(|v| Some(v.id) == settings.floor && v.shape.shape == BodyShape::Box)
            .ok_or(FloorPathError::MissingFloor)?;
        if !FloorNavigation::horizontal(Mat4::from_quat(floor.rotation)) {
            return Err(FloorPathError::InclinedFloor);
        }
        let side = floor.rotation * Vec3::X;
        let x = Vec3::new(side.x, 0., side.z).normalize();
        let z = Vec3::new(-x.z, 0., x.x);
        let origin = floor.center() + Vec3::Y * (floor.shape.size.y * 0.5);
        let top = origin.y + settings.height;
        let half = Vec2::new(floor.shape.size.x, floor.shape.size.z) * 0.5;
        if !origin.is_finite() || !top.is_finite() || top <= origin.y || !half.is_finite() {
            return Err(FloorPathError::InvalidBody(floor.id));
        }
        let mut blocked = Vec::new();
        for v in volumes {
            if v.id == floor.id {
                continue;
            }
            let world = v.center();
            let vertical = v.extent(Vec3::Y);
            if !world.is_finite() || !vertical.is_finite() {
                return Err(FloorPathError::InvalidBody(v.id));
            }
            if world.y + vertical <= origin.y || world.y - vertical >= top {
                continue;
            }
            let delta = world - origin;
            let pos = Vec2::new(delta.dot(x), delta.dot(z));
            let extent = Vec2::new(v.extent(x), v.extent(z));
            if !pos.is_finite() || !extent.is_finite() {
                return Err(FloorPathError::InvalidBody(v.id));
            }
            if (pos.abs() - extent).cmpge(half).any() {
                continue;
            }
            if blocked.len() >= Self::MAX_WALLS {
                return Err(FloorPathError::Complexity);
            }
            blocked.push(FloorRect::new(pos - extent, pos + extent));
        }
        let mesh = NavMesh::bake_floor(FloorRect::new(-half, half), 0., &blocked, settings.radius)?;
        Ok(Self {
            ground: Ground::Level { mesh, origin, x, z },
            obstacles: blocked.len(),
        })
    }
    /// Triangles of a level floor, or cells of uneven ground.
    pub fn face_count(&self) -> usize {
        match &self.ground {
            Ground::Level { mesh, .. } => mesh.face_count(),
            Ground::Uneven(map) => map.cell_count(),
        }
    }
    /// Use these links from now on. Returns those without ground at an end.
    pub(super) fn connect(&self, links: &[Passage]) -> Vec<NodeId> {
        let Ground::Uneven(map) = &self.ground else {
            return Vec::new();
        };
        let ways: Vec<_> = links.iter().flat_map(|link| link.ways()).collect();
        let mut lost: Vec<_> = map.set_links(&ways).into_iter().map(NodeId).collect();
        lost.dedup();
        lost
    }
    pub fn obstacle_count(&self) -> usize {
        self.obstacles
    }
    /// World coordinates on the upper face of a level floor. None on uneven
    /// ground, which has no triangles.
    pub fn triangle(&self, index: u32) -> Option<[Vec3; 3]> {
        let Ground::Level { mesh, .. } = &self.ground else {
            return None;
        };
        mesh.triangle(index)
            .map(|points| points.map(|p| self.world(p)))
    }
    /// The floor outline and the edges of its expanded obstacles in world space.
    /// Only run this when the surface changes, e.g. to refresh editor guides.
    pub fn boundary_edges(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        let (level, uneven) = match &self.ground {
            Ground::Level { mesh, .. } => (Some(mesh), None),
            Ground::Uneven(map) => (None, Some(map)),
        };
        level
            .into_iter()
            .flat_map(|mesh| mesh.boundary_edges())
            .map(|edge| edge.map(|point| self.world(point)))
            .chain(uneven.into_iter().flat_map(WalkMap::boundary_edges))
    }
    fn local(&self, world: Vec3) -> Vec3 {
        let Ground::Level { origin, x, z, .. } = &self.ground else {
            return world;
        };
        let d = world - origin;
        Vec3::new(x.dot(d), 0., z.dot(d))
    }
    fn world(&self, p: Vec3) -> Vec3 {
        let Ground::Level { origin, x, z, .. } = &self.ground else {
            return p;
        };
        origin + x * p.x + z * p.z
    }
    /// Check horizontal clearance. On a level floor the Y coordinate does not
    /// matter. On uneven ground it selects the floor below.
    pub fn contains(&self, world: Vec3) -> bool {
        world.is_finite()
            && match &self.ground {
                Ground::Level { mesh, .. } => mesh.project(self.local(world), 0.).is_some(),
                Ground::Uneven(map) => map.ground(world).is_some(),
            }
    }
    /// Whether routes go up and down, so that Y has a meaning.
    pub(super) fn uneven(&self) -> bool {
        matches!(self.ground, Ground::Uneven(_))
    }
    /// Change in height of a walker who moves this far over uneven ground.
    pub(super) fn rise(&self, at: Vec3, offset: Vec3) -> f32 {
        let Ground::Uneven(map) = &self.ground else {
            return 0.;
        };
        match (map.ground(at), map.ground(at + offset)) {
            (Some(a), Some(b)) => b - a,
            _ => 0.,
        }
    }
    /// A waypoint across a thin wall cannot count as an arrival just
    /// because the coordinate delta fell below the follower's tolerance.
    pub(super) fn admits(&self, at: Vec3, goal: Vec3) -> Result<bool, FloorPathError> {
        match &self.ground {
            Ground::Level { mesh, .. } => {
                let a = mesh
                    .project(self.local(at), 0.)
                    .ok_or(NavError::StartOutside)?;
                let b = mesh
                    .project(self.local(goal), 0.)
                    .ok_or(NavError::GoalOutside)?;
                Ok(a.face == b.face)
            }
            // Directly above the goal on another level is not there yet.
            Ground::Uneven(map) => Ok(map.straight(at, goal)),
        }
    }
    /// The head and tail preserve the caller's exact horizontal endpoints.
    /// On a level floor all points have the start height. On uneven ground
    /// they keep the start's height above the ground.
    pub fn find(
        &self,
        query: &mut NavQuery,
        from: Vec3,
        to: Vec3,
    ) -> Result<FloorPath, FloorPathError> {
        match &self.ground {
            Ground::Level { mesh, .. } => {
                let path =
                    query.find_with(mesh, self.local(from), self.local(to), Self::options())?;
                self.to_world(path, from, to)
            }
            Ground::Uneven(map) => {
                let mut route = map.find(from, to, Self::MAX_CELLS)?;
                if route.points.len() > Self::MAX_TURNS + 2 {
                    return Err(FloorPathError::Complexity);
                }
                let pivot = from.y - route.points[0].y;
                for p in &mut route.points {
                    p.y += pivot;
                }
                route.points[0] = from;
                Ok(FloorPath {
                    points: route.points,
                    length: route.length,
                    visited: route.visited,
                    links: route
                        .links
                        .into_iter()
                        .map(|(i, id)| (i, NodeId(id)))
                        .collect(),
                })
            }
        }
    }
    /// Cells of uneven ground are smaller than the faces of a level floor.
    const MAX_CELLS: usize = 65_536;
    fn options() -> QueryOptions {
        QueryOptions {
            max_visited: Self::MAX_VISITS,
            ..Default::default()
        }
    }

    pub(super) fn try_reuse(
        &self,
        query: &mut NavQuery,
        from: Vec3,
        to: Vec3,
    ) -> Option<Result<FloorPath, FloorPathError>> {
        let Ground::Level { mesh, .. } = &self.ground else {
            return None;
        };
        let path = query.try_reuse(mesh, self.local(from), self.local(to), Self::options())?;
        Some(self.to_world(path, from, to))
    }

    fn to_world(
        &self,
        path: MeshPath<'_>,
        from: Vec3,
        to: Vec3,
    ) -> Result<FloorPath, FloorPathError> {
        if path.waypoints.len() > Self::MAX_TURNS + 2 {
            return Err(FloorPathError::Complexity);
        }
        let mut points = Vec::with_capacity(path.waypoints.len().max(2));
        points.push(from);
        for &v in path
            .waypoints
            .iter()
            .skip(1)
            .take(path.waypoints.len().saturating_sub(2))
        {
            let mut world = self.world(v);
            world.y = from.y;
            points.push(world);
        }
        let end = Vec3::new(to.x, from.y, to.z);
        if points.last() != Some(&end) {
            points.push(end);
        }
        if !points.iter().all(|p| p.is_finite()) {
            return Err(NavError::InvalidQuery.into());
        }
        Ok(FloorPath {
            points,
            length: path.length,
            visited: path.visited,
            links: Vec::new(),
        })
    }
}
impl ScenePlayer {
    /// Bake a reusable, flat walkable area from the current simulation
    /// poses. A queued edit becomes visible here after the next game tick.
    pub fn floor_surface(&self, settings: FloorNavigation) -> Result<FloorSurface, FloorPathError> {
        let sources = body::FixedSolids::new(self).map_err(|_| FloorPathError::MissingFloor)?;
        let mut solids = Vec::new();
        sources
            .sample(self.world(), &mut solids)
            .map_err(FloorPathError::InvalidBody)?;
        let surface = match FloorSurface::begin(&solids, settings) {
            Bake::Done(result) => result,
            Bake::Started(mut baking) => {
                baking.advance(u32::MAX);
                baking.finish()
            }
        }?;
        surface.connect(&self.passages());
        Ok(surface)
    }
    /// Place in the world after the last tick, never between two of them.
    fn fixed_place(&self, i: usize) -> Vec3 {
        let mut place = self.poses[i].current.translation;
        let mut parent = self.poses[i].parent;
        while let Some(i) = parent {
            place = self.poses[i].current.transform_point(place);
            parent = self.poses[i].parent;
        }
        place
    }
    /// Characters climb the ladders of this list in the next tick.
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    pub(super) fn offer_ladders(&mut self) {
        if self.link_nodes.is_empty() {
            return;
        }
        let ladders = self.passages();
        let mut offered = self
            .sim
            .world_mut()
            .get_resource_or_init::<super::body::climb::Ladders>();
        if offered.0 != ladders {
            offered.0 = ladders;
        }
    }
    /// Ladders and jumps that are open and visible right now.
    pub(super) fn passages(&self) -> Vec<Passage> {
        self.link_nodes
            .iter()
            .filter_map(|&i| {
                let settings = self
                    .world()
                    .get::<SceneLink>(self.poses[i].entity)?
                    .settings;
                let to = *self.index.get(&settings.to?)?;
                let ends = [i, to];
                (settings.open && ends.iter().all(|&i| self.frame[i].visible)).then(|| Passage {
                    node: self.frame[i].id,
                    settings,
                    ends: ends.map(|i| self.fixed_place(i)),
                })
            })
            .collect()
    }
    /// Open or close a ladder or jump. Actors already on it arrive.
    pub fn open_link(&mut self, id: NodeId, open: bool) -> Result<(), SceneError> {
        let mut link = self
            .instance()
            .entity(id)
            .and_then(|e| self.sim.world_mut().get_mut::<SceneLink>(e))
            .ok_or_else(|| {
                let missing = "This object is no ladder or jump.";
                SceneError::Component(id, format!("{} ({missing})", NavigationLink::KEY))
            })?;
        link.settings.open = open;
        Ok(())
    }
}
