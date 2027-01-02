use super::*;
use std::{cmp::Ordering, collections::BinaryHeap};

#[path = "funnel.rs"]
mod funnel;
use funnel::Portal;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueryOptions {
    /// Maximum vertical projection of the start and goal onto a floor.
    pub height_tolerance: f32,
    /// Reject portals narrower than this in XZ. This does not replace
    /// baking a walkable surface inset by the physical character radius.
    pub min_portal_width: f32,
    /// Maximum number of faces removed from the A* frontier. Unweighted
    /// generated floors first test at most min(max_visited, 512) faces
    /// for a straight corridor without consuming the detour allowance.
    pub max_visited: usize,
}
impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            height_tolerance: 1.,
            min_portal_width: 0.,
            max_visited: MAX_TRIANGLES,
        }
    }
}

/// A corridor and its surface-following path, valid until the next query.
/// Copy the waypoints and check the map revision when caching a long route.
#[derive(Debug)]
pub struct MeshPath<'a> {
    pub faces: &'a [u32],
    pub waypoints: &'a [Vec3],
    pub visited: usize,
    /// Weighted sum from face centers via portal midpoints. On a generated
    /// floor with default costs a clear straight segment takes precedence.
    /// Otherwise A* optimizes this measure before pulling the path taut.
    pub search_cost: f64,
    /// Physical length along the recovered waypoints, in world units.
    pub length: f64,
    pub generation: u64,
    revision: Arc<()>,
}
impl MeshPath<'_> {
    pub fn valid(&self, mesh: &NavMesh) -> bool {
        Arc::ptr_eq(&self.revision, &mesh.revision)
    }
    /// Own a copy for an agent while reusing the query buffer elsewhere.
    pub fn to_route(&self) -> MeshRoute {
        MeshRoute {
            revision: self.revision.clone(),
            waypoints: self.waypoints.to_vec(),
            length: self.length,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MeshRoute {
    revision: Arc<()>,
    waypoints: Vec<Vec3>,
    length: f64,
}
impl MeshRoute {
    pub fn valid(&self, mesh: &NavMesh) -> bool {
        Arc::ptr_eq(&self.revision, &mesh.revision)
    }
    pub fn length(&self) -> f64 {
        self.length
    }
    /// A stale route must be replanned before use.
    pub fn waypoints(&self, mesh: &NavMesh) -> Option<&[Vec3]> {
        self.valid(mesh).then_some(&self.waypoints)
    }
    /// Clamp to the route endpoints. Sample along the surface in world units.
    pub fn sample(&self, mesh: &NavMesh, distance: f64) -> Option<Vec3> {
        let points = self.waypoints(mesh)?;
        if !distance.is_finite() {
            return None;
        }
        if distance <= 0. {
            return points.first().copied();
        }
        if distance >= self.length {
            return points.last().copied();
        }
        let mut left = distance;
        for edge in points.windows(2) {
            let a = edge[0].as_dvec3();
            let b = edge[1].as_dvec3();
            let len = a.distance(b);
            if left <= len && len > 0. {
                return Some(a.lerp(b, left / len).as_vec3());
            }
            left -= len;
        }
        points.last().copied()
    }
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    estimate: f64,
    cost: f64,
    face: u32,
}
impl PartialEq for Candidate {
    fn eq(&self, rhs: &Self) -> bool {
        self.cmp(rhs) == Ordering::Equal
    }
}
impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
impl Ord for Candidate {
    fn cmp(&self, rhs: &Self) -> Ordering {
        // Min estimated cost, then prefer being closer to the goal, then
        // lowest face ID. All inputs to the metric use finite f64 values.
        rhs.estimate
            .total_cmp(&self.estimate)
            .then_with(|| self.cost.total_cmp(&rhs.cost))
            .then_with(|| rhs.face.cmp(&self.face))
    }
}
#[derive(Default, Clone, Copy)]
struct Record {
    cost: f64,
    from: u32,
    stamp: u32,
}

fn intersects(a: DVec2, b: DVec2, c: DVec2, d: DVec2) -> bool {
    let same_side = |x: f64, y: f64| (x < 0. && y < 0.) || (x > 0. && y > 0.);
    a.min(b).cmple(c.max(d)).all()
        && c.min(d).cmple(a.max(b)).all()
        && !same_side(area(a, b, c), area(a, b, d))
        && !same_side(area(c, d, a), area(c, d, b))
}

// Only graph decisions are shared. Projected positions, the direct-floor
// check and every funnel corner are specific to the current request.
struct Corridor {
    revision: Arc<()>,
    endpoints: [u32; 2],
    options: QueryOptions,
    // A direct segment alone is not evidence that another segment is clear.
    // An empty sequence means that only the direct check may be retried.
    faces: Box<[u32]>,
    cost: f64,
}
impl Corridor {
    fn matches(&self, mesh: &NavMesh, endpoints: [u32; 2], options: QueryOptions) -> bool {
        self.endpoints == endpoints
            && Arc::ptr_eq(&mesh.revision, &self.revision)
            && self.options == options
    }
}

#[derive(Default)]
struct Corridors {
    entries: std::collections::VecDeque<Corridor>,
    // Portals in NavQuery are still valid while this index matches. Any
    // insertion, removal or full search drops it before changing the deque.
    previous: Option<usize>,
    tail: Option<funnel::Suffix>,
}
impl Corridors {
    fn forget_portals(&mut self) {
        self.previous = None;
        self.tail = None;
    }
}

impl Corridors {
    const CAPACITY: usize = 64;
    const MAX_FACES: usize = 1024;
    fn remember(
        &mut self,
        mesh: &NavMesh,
        options: QueryOptions,
        faces: &[u32],
        straight: bool,
        cost: f64,
    ) {
        if faces.is_empty() || faces.len() > Self::MAX_FACES {
            return;
        }
        let endpoints = [faces[0], faces[faces.len() - 1]];
        if let Some(index) = self
            .entries
            .iter()
            .rposition(|entry| entry.matches(mesh, endpoints, options))
        {
            if straight || !self.entries[index].faces.is_empty() {
                return;
            }
            self.entries.remove(index);
        }
        if self.entries.len() >= Self::CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(Corridor {
            revision: mesh.revision.clone(),
            endpoints,
            options,
            faces: if straight {
                Box::default()
            } else {
                faces.into()
            },
            cost,
        });
    }
}

/// Reusable per-worker scratch. The high-water buffers are retained, and a
/// search stamp avoids clearing every triangle on each short local route.
#[derive(Default)]
pub struct NavQuery {
    corridors: Option<Box<Corridors>>,
    refinement_steps: usize,
    frontier: BinaryHeap<Candidate>,
    records: Vec<Record>,
    stamp: u32,
    visited: usize,
    faces: Vec<u32>,
    portals: Vec<Portal>,
    waypoints: Vec<Vec3>,
}
impl NavQuery {
    /// Keep up to 64 recent face corridors (at most 1,024 faces each).
    /// [`Self::route`] tries them automatically. Use [`Self::try_reuse`]
    /// directly to defer expensive misses. Default queries retain no corridors.
    pub fn with_corridors() -> Self {
        Self {
            corridors: Some(Box::default()),
            ..Self::default()
        }
    }
    /// Release corridor entries while keeping search scratch space.
    pub fn clear_corridors(&mut self) {
        if let Some(cache) = &mut self.corridors {
            cache.entries.clear();
            cache.forget_portals();
        }
    }
    /// Try a previous graph decision for new endpoints. This never runs A*.
    /// Returns None on a miss, invalid request, or after a cost/mesh change.
    /// Use find_with to search and obtain diagnostics after a miss.
    /// A hit uses the same endpoint tests and smoothing as a fresh search.
    pub fn try_reuse(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
        options: QueryOptions,
    ) -> Option<MeshPath<'_>> {
        self.visited = 0;
        self.refinement_steps = 0;
        if self.corridors.as_ref()?.entries.is_empty() {
            return None;
        }
        let (source, target) = self.endpoints(mesh, start, goal, options).ok()?;
        let endpoints = [source.face, target.face];
        let index = self
            .corridors
            .as_ref()?
            .entries
            .iter()
            .rposition(|e| e.matches(mesh, endpoints, options))?;
        // The cheapest A* corridor only depends on its endpoint faces, while
        // the straight path on a default flat floor depends on exact positions.
        if mesh.plain_floor
            && source.face != target.face
            && let Some(cost) = self.straight(mesh, source, target, options)
        {
            self.waypoints.extend([source.position, target.position]);
            return Some(self.complete(mesh, source, target, true, cost, None));
        }
        let entry = &self.corridors.as_ref()?.entries[index];
        if entry.faces.is_empty() {
            return None;
        }
        let cost = entry.cost;
        self.faces.clear();
        self.faces.extend_from_slice(&entry.faces);
        Some(self.complete(mesh, source, target, false, cost, Some(index)))
    }

    /// Work outside A* in the latest query. Counts straight segment probes,
    /// portals rebuilt and funnel iterations. Useful for deterministic budgets.
    pub fn refinement_steps(&self) -> usize {
        self.refinement_steps
    }

    pub fn visited(&self) -> usize {
        self.visited
    }

    /// Plan an owned route for an agent. Tries a compatible corridor when
    /// enabled, otherwise searches the mesh. Keep this query for the next
    /// agent and use [`MeshRoute::sample`] to reject obsolete routes.
    pub fn route(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
    ) -> Result<MeshRoute, NavError> {
        self.route_with(mesh, start, goal, QueryOptions::default())
    }

    /// Like [`Self::route`] with explicit height, portal and visit limits.
    pub fn route_with(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
        options: QueryOptions,
    ) -> Result<MeshRoute, NavError> {
        if let Some(path) = self.try_reuse(mesh, start, goal, options) {
            return Ok(path.to_route());
        }
        Ok(self.find_with(mesh, start, goal, options)?.to_route())
    }

    /// Borrow the result of a new search until the next query.
    pub fn find(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
    ) -> Result<MeshPath<'_>, NavError> {
        self.find_with(mesh, start, goal, QueryOptions::default())
    }
    pub fn find_with(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
        options: QueryOptions,
    ) -> Result<MeshPath<'_>, NavError> {
        let (source, target) = self.endpoints(mesh, start, goal, options)?;
        let direct = (mesh.plain_floor && source.face != target.face)
            .then(|| self.straight(mesh, source, target, options))
            .flatten();
        let cost = if source.face == target.face {
            self.faces.push(source.face);
            self.visited = 1;
            0.
        } else if let Some(cost) = direct {
            self.waypoints.extend([source.position, target.position]);
            cost
        } else {
            self.faces.clear();
            self.search(mesh, source.face, target.face, options)?
        };
        if let Some(cache) = self.corridors.as_mut() {
            cache.forget_portals();
            cache.remember(mesh, options, &self.faces, direct.is_some(), cost);
        }
        Ok(self.complete(mesh, source, target, direct.is_some(), cost, None))
    }

    fn endpoints(
        &mut self,
        mesh: &NavMesh,
        start: Vec3,
        goal: Vec3,
        options: QueryOptions,
    ) -> Result<(SurfacePoint, SurfacePoint), NavError> {
        self.visited = 0;
        self.refinement_steps = 0;
        self.faces.clear();
        self.frontier.clear();
        self.waypoints.clear();
        if !start.is_finite()
            || !goal.is_finite()
            || !options.height_tolerance.is_finite()
            || options.height_tolerance < 0.
            || !options.min_portal_width.is_finite()
            || options.min_portal_width < 0.
        {
            return Err(NavError::InvalidQuery);
        }
        let source = mesh
            .project(start, options.height_tolerance)
            .ok_or(NavError::StartOutside)?;
        let target = mesh
            .project(goal, options.height_tolerance)
            .ok_or(NavError::GoalOutside)?;
        if options.max_visited == 0 {
            return Err(NavError::VisitLimit);
        }
        Ok((source, target))
    }

    fn complete(
        &mut self,
        mesh: &NavMesh,
        source: SurfacePoint,
        target: SurfacePoint,
        straight: bool,
        cost: f64,
        corridor: Option<usize>,
    ) -> MeshPath<'_> {
        if !straight {
            let reuse =
                if let (Some(index), Some(cache)) = (corridor, self.corridors.as_deref_mut()) {
                    let same = cache.previous == Some(index);
                    if !same {
                        cache.previous = Some(index);
                        cache.tail = None;
                    }
                    same
                } else {
                    false
                };
            if reuse {
                self.portals[0] = Portal::point(source.position);
                *self.portals.last_mut().unwrap() = Portal::point(target.position);
            } else {
                self.refinement_steps += self.faces.len().saturating_sub(1);
                self.portals.clear();
                self.portals.push(Portal::point(source.position));
                for pair in self.faces.windows(2) {
                    let from = &mesh.surface.faces[pair[0] as usize];
                    let i = from
                        .neighbors
                        .iter()
                        .position(|&other| other == pair[1])
                        .expect("route must follow connected faces");
                    let points = mesh.surface.points(pair[0]);
                    self.portals.push(Portal {
                        left: points[(i + 1) % 3],
                        right: points[i],
                    });
                }
                self.portals.push(Portal::point(target.position));
            }
            let suffix = self
                .corridors
                .as_deref_mut()
                .filter(|_| corridor.is_some() && self.portals.len() > 12)
                .map(|cache| &mut cache.tail);
            self.refinement_steps += funnel::pull(&self.portals, &mut self.waypoints, suffix);
        }
        let length = self
            .waypoints
            .windows(2)
            .map(|p| p[0].as_dvec3().distance(p[1].as_dvec3()))
            .sum();
        MeshPath {
            faces: &self.faces,
            waypoints: &self.waypoints,
            length,
            visited: self.visited,
            search_cost: cost,
            generation: mesh.generation,
            revision: mesh.revision.clone(),
        }
    }
    fn prepare(&mut self, len: usize) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.records.fill(Record::default());
            self.stamp = 1;
        }
        if self.records.len() < len {
            self.records.resize(len, Record::default());
        }
        self.stamp
    }

    /// Every portal in this corridor intersects the closed start-goal
    /// segment. The triangles are convex and coplanar, so the chain covers
    /// the full segment. Branching at vertices also handles points exactly
    /// on a seam, without jumping from one disconnected corner to another.
    fn straight(
        &mut self,
        mesh: &NavMesh,
        source: SurfacePoint,
        target: SurfacePoint,
        options: QueryOptions,
    ) -> Option<f64> {
        let s = &mesh.surface;
        let stamp = self.prepare(s.faces.len());
        let start = xz(source.position);
        let end = xz(target.position);
        let width2 = f64::from(options.min_portal_width).powi(2);
        self.faces.push(source.face);
        self.records[source.face as usize] = Record {
            from: NONE,
            stamp,
            cost: 0.,
        };
        for i in 0..options.max_visited.min(512) {
            let face = *self.faces.get(i)?;
            self.refinement_steps += 1;
            let cost = self.records[face as usize].cost;
            if face == target.face {
                self.visited = i + 1;
                self.faces.clear();
                self.trace_faces(face);
                return Some(cost);
            }
            let from = &s.faces[face as usize];
            for (j, &next) in from.neighbors.iter().enumerate() {
                if next == NONE || self.records[next as usize].stamp == stamp {
                    continue;
                }
                let a = s.vertices[from.vertices[j] as usize];
                let b = s.vertices[from.vertices[(j + 1) % 3] as usize];
                if xz(a).distance_squared(xz(b)) < width2 || !intersects(start, end, xz(a), xz(b)) {
                    continue;
                }
                let mid = (a.as_dvec3() + b.as_dvec3()) * 0.5;
                let to = s.faces[next as usize].center.as_dvec3();
                self.records[next as usize] = Record {
                    cost: cost + from.center.as_dvec3().distance(mid) + mid.distance(to),
                    from: face,
                    stamp,
                };
                self.faces.push(next);
            }
        }
        None
    }

    fn trace_faces(&mut self, mut at: u32) {
        while at != NONE {
            self.faces.push(at);
            at = self.records[at as usize].from;
        }
        self.faces.reverse();
    }

    fn search(
        &mut self,
        mesh: &NavMesh,
        start: u32,
        goal: u32,
        options: QueryOptions,
    ) -> Result<f64, NavError> {
        let faces = &mesh.surface.faces;
        let stamp = self.prepare(faces.len());
        let target = faces[goal as usize].center.as_dvec3();
        self.records[start as usize] = Record {
            cost: 0.,
            from: NONE,
            stamp,
        };
        self.frontier.push(Candidate {
            face: start,
            estimate: 0.,
            cost: 0.,
        });
        let width2 = f64::from(options.min_portal_width).powi(2);
        while let Some(Candidate { face, cost, .. }) = self.frontier.pop() {
            if cost != self.records[face as usize].cost {
                continue;
            }
            if self.visited >= options.max_visited {
                return Err(NavError::VisitLimit);
            }
            self.visited += 1;
            if face == goal {
                self.trace_faces(goal);
                return Ok(cost);
            }
            let from = &faces[face as usize];
            for (i, &neighbor) in from.neighbors.iter().enumerate() {
                if neighbor == NONE || mesh.cost[neighbor as usize] == 0 {
                    continue;
                }
                let a = mesh.surface.vertices[from.vertices[i] as usize];
                let b = mesh.surface.vertices[from.vertices[(i + 1) % 3] as usize];
                if xz(a).distance_squared(xz(b)) < width2 {
                    continue;
                }
                let mid = (a.as_dvec3() + b.as_dvec3()) * 0.5;
                let to = faces[neighbor as usize].center.as_dvec3();
                let alternative = cost
                    + from.center.as_dvec3().distance(mid) * f64::from(mesh.cost[face as usize])
                    + mid.distance(to) * f64::from(mesh.cost[neighbor as usize]);
                let next = &mut self.records[neighbor as usize];
                if next.stamp != stamp || alternative < next.cost {
                    *next = Record {
                        cost: alternative,
                        from: face,
                        stamp,
                    };
                    self.frontier.push(Candidate {
                        face: neighbor,
                        cost: alternative,
                        estimate: alternative + target.distance(to),
                    });
                }
            }
        }
        Err(NavError::NoRoute)
    }
}
