//! Walkable ground of any shape: ramps, stairs, hills and several floors above
//! each other. Every column of a grid holds the levels one can stand on.
use glam::{UVec2, Vec2, Vec3, uvec2, vec2, vec3};
use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    sync::{Mutex, RwLock},
};

/// A solid piece of a column, seen from the side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub bottom: f32,
    pub top: f32,
    /// Surface normal at the top.
    pub normal: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkSettings {
    /// Corners of the area in world XZ.
    pub min: Vec2,
    pub max: Vec2,
    /// Free space around and above the center of a walker.
    pub radius: f32,
    pub height: f32,
    /// Highest single step up or down.
    pub step: f32,
    /// Steepest ground in radians.
    pub slope: f32,
}
/// A way that is not walked, such as a ladder or a jump over a gap. It leads
/// in one direction. Its ends stand on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkLink {
    pub id: u64,
    pub from: Vec3,
    pub to: Vec3,
    /// Meters added to its length when ways are compared.
    pub extra: f32,
}
#[derive(Clone, Copy, Debug)]
struct Leap {
    id: u64,
    from: u32,
    to: u32,
    start: Vec3,
    end: Vec3,
    cost: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkError {
    InvalidSettings,
    NoGround,
    StartOutside,
    GoalOutside,
    NoRoute,
    SearchLimit,
}

const NONE: u32 = u32::MAX;
/// Neighbors in the order +X, +Z, -X, -Z.
const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Clone, Copy, Debug)]
struct Cell {
    y: f32,
    /// Rise per meter along X and Z, exact on a plane.
    tilt: Vec2,
    links: [u32; 4],
    at: UVec2,
}

/// Samples a limited number of columns at a time, so that a large area does
/// not hold up a frame.
#[derive(Debug)]
pub struct WalkBaker {
    settings: WalkSettings,
    size: UVec2,
    cell: f32,
    next: u32,
    starts: Vec<u32>,
    cells: Vec<Cell>,
    spans: Vec<Span>,
}
impl WalkBaker {
    /// Columns along the longer side at most. Larger areas get larger cells.
    pub const SIDE: u32 = 256;

    pub fn new(settings: WalkSettings) -> Result<Self, WalkError> {
        let s = &settings;
        let area = s.max - s.min;
        if ![s.radius, s.height, s.step, s.slope, area.x, area.y]
            .iter()
            .all(|v| v.is_finite())
            || !s.min.is_finite()
            || area.min_element() <= 0.
            || s.radius < 0.
            || s.height <= 0.
            || s.step < 0.
            || !(0. ..std::f32::consts::FRAC_PI_2).contains(&s.slope)
        {
            return Err(WalkError::InvalidSettings);
        }
        let longest = area.max_element();
        // Half a radius resolves the gaps a walker fits through.
        let wanted = (s.radius * 0.5).clamp(longest / 4096., longest);
        let cell = wanted.max(longest / Self::SIDE as f32);
        let size = (area / cell).ceil().as_uvec2().max(UVec2::ONE);
        Ok(Self {
            settings,
            size,
            cell,
            next: 0,
            starts: Vec::with_capacity((size.x * size.y + 1) as usize),
            cells: Vec::new(),
            spans: Vec::new(),
        })
    }
    pub fn columns(&self) -> u32 {
        self.size.x * self.size.y
    }
    pub fn finished(&self) -> bool {
        self.next == self.columns()
    }
    /// `column` appends the solids at a place in any order.
    pub fn advance(&mut self, budget: u32, mut column: impl FnMut(Vec2, &mut Vec<Span>)) {
        let end = self.columns().min(self.next.saturating_add(budget));
        let flattest = self.settings.slope.cos() - 1e-4;
        for i in self.next..end {
            let at = uvec2(i % self.size.x, i / self.size.x);
            self.starts.push(self.cells.len() as u32);
            self.spans.clear();
            let center = self.settings.min + (at.as_vec2() + 0.5) * self.cell;
            column(center, &mut self.spans);
            self.spans
                .retain(|s| s.bottom.is_finite() && s.top.is_finite() && s.normal.is_finite());
            self.spans
                .sort_unstable_by(|a, b| a.bottom.total_cmp(&b.bottom));
            // Solids that overlap or touch are one, with the highest top.
            let mut ground: Option<Span> = None;
            let mut close = |ground: Option<Span>, ceiling: f32| {
                if let Some(g) = ground
                    && g.normal.y >= flattest
                    && ceiling - g.top >= self.settings.height
                {
                    self.cells.push(Cell {
                        y: g.top,
                        tilt: -vec2(g.normal.x, g.normal.z) / g.normal.y,
                        links: [NONE; 4],
                        at,
                    });
                }
            };
            for s in &self.spans {
                match &mut ground {
                    Some(g) if s.bottom <= g.top + 1e-3 => {
                        if s.top > g.top {
                            g.top = s.top;
                            g.normal = s.normal;
                        }
                    }
                    _ => close(ground.replace(*s), s.bottom),
                }
            }
            close(ground, f32::INFINITY);
        }
        self.next = end;
    }

    pub fn finish(mut self) -> Result<WalkMap, WalkError> {
        if !self.finished() {
            return Err(WalkError::InvalidSettings);
        }
        self.starts.push(self.cells.len() as u32);
        self.link();
        self.shrink();
        if self.cells.is_empty() {
            return Err(WalkError::NoGround);
        }
        Ok(WalkMap {
            settings: self.settings,
            size: self.size,
            cell: self.cell,
            starts: self.starts,
            scratch: Mutex::new(Scratch::default()),
            leaps: RwLock::default(),
            cells: self.cells,
        })
    }
    fn link(&mut self) {
        for i in 0..self.cells.len() {
            let c = self.cells[i];
            for (side, (dx, dz)) in SIDES.into_iter().enumerate() {
                let to = c.at.as_ivec2() + glam::ivec2(dx, dz);
                if to.min_element() < 0 || !to.as_uvec2().cmplt(self.size).all() {
                    continue;
                }
                let column = (to.y as u32 * self.size.x + to.x as u32) as usize;
                let half = vec2(dx as f32, dz as f32) * self.cell * 0.5;
                let near = (self.starts[column]..self.starts[column + 1])
                    .map(|n| {
                        // Compare both surfaces where the two cells meet.
                        let other = &self.cells[n as usize];
                        let edge = c.y + c.tilt.dot(half);
                        (n, (other.y - other.tilt.dot(half) - edge).abs())
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((n, rise)) = near
                    && rise <= self.settings.step + 1e-3
                {
                    self.cells[i].links[side] = n;
                }
            }
        }
        // Both ways or not at all.
        for i in 0..self.cells.len() {
            for side in 0..4 {
                let n = self.cells[i].links[side];
                if n != NONE && self.cells[n as usize].links[(side + 2) % 4] != i as u32 {
                    self.cells[i].links[side] = NONE;
                }
            }
        }
    }
    /// Remove what is closer than the radius to a wall or an edge.
    fn shrink(&mut self) {
        let limit = self.settings.radius / self.cell;
        if limit <= 0.5 {
            return;
        }
        // Nearest border as an offset in cells, spread twice over the grid.
        let mut away = vec![Vec2::splat(1e6); self.cells.len()];
        for (cell, away) in self.cells.iter().zip(&mut away) {
            for (side, (dx, dz)) in SIDES.into_iter().enumerate() {
                if cell.links[side] == NONE {
                    let border = vec2(dx as f32, dz as f32) * 0.5;
                    if border.length_squared() < away.length_squared() {
                        *away = border;
                    }
                }
            }
        }
        let relax = |away: &mut Vec<Vec2>, i: usize, cells: &[Cell], sides: [usize; 2]| {
            for side in sides {
                let n = cells[i].links[side];
                if n == NONE {
                    continue;
                }
                let step = vec2(SIDES[side].0 as f32, SIDES[side].1 as f32);
                // The neighbor, and the ones beside it for diagonals.
                let mut try_from = |n: u32, step: Vec2| {
                    let found = away[n as usize] + step;
                    if found.length_squared() < away[i].length_squared() {
                        away[i] = found;
                    }
                };
                try_from(n, step);
                for turn in [(side + 1) % 4, (side + 3) % 4] {
                    let d = cells[n as usize].links[turn];
                    if d != NONE {
                        try_from(d, step + vec2(SIDES[turn].0 as f32, SIDES[turn].1 as f32));
                    }
                }
            }
        };
        for _ in 0..2 {
            for i in 0..self.cells.len() {
                relax(&mut away, i, &self.cells, [2, 3]);
                relax(&mut away, i, &self.cells, [0, 1]);
            }
            for i in (0..self.cells.len()).rev() {
                relax(&mut away, i, &self.cells, [0, 1]);
                relax(&mut away, i, &self.cells, [2, 3]);
            }
        }
        // The center of a cell on the border is half a cell away from it.
        let keep: Vec<bool> = away.iter().map(|v| v.length() + 1e-3 >= limit).collect();
        let mut names = vec![NONE; self.cells.len()];
        let mut kept = 0;
        for (name, keep) in names.iter_mut().zip(&keep) {
            if *keep {
                *name = kept;
                kept += 1;
            }
        }
        let mut before = 0;
        for start in &mut self.starts {
            let end = *start as usize;
            let count = keep[before..end].iter().filter(|k| **k).count() as u32;
            before = end;
            *start = count;
        }
        let mut total = 0;
        for start in &mut self.starts {
            total += *start;
            *start = total;
        }
        let mut i = 0;
        self.cells.retain_mut(|c| {
            for link in &mut c.links {
                *link = names.get(*link as usize).copied().unwrap_or(NONE);
            }
            i += 1;
            keep[i - 1]
        });
    }
}

#[derive(Debug, Default)]
struct Scratch {
    round: u32,
    /// Round, cost so far, the cell before, and the link used from there.
    seen: Vec<(u32, f32, u32, u32)>,
    open: BinaryHeap<Reverse<(u64, u32)>>,
}

#[derive(Debug)]
pub struct WalkMap {
    settings: WalkSettings,
    size: UVec2,
    cell: f32,
    starts: Vec<u32>,
    cells: Vec<Cell>,
    scratch: Mutex<Scratch>,
    /// Sorted by the cell where they begin.
    leaps: RwLock<Vec<Leap>>,
}
/// Corners from the start to the goal, on the ground.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkRoute {
    pub points: Vec<Vec3>,
    pub length: f64,
    pub visited: usize,
    /// Index of the point where a link begins, and which one. It ends at the
    /// next point.
    pub links: Vec<(usize, u64)>,
}

impl WalkMap {
    /// Bake in one go. Use [`WalkBaker`] to spread it over several frames.
    pub fn bake(
        settings: WalkSettings,
        column: impl FnMut(Vec2, &mut Vec<Span>),
    ) -> Result<Self, WalkError> {
        let mut baker = WalkBaker::new(settings)?;
        baker.advance(u32::MAX, column);
        baker.finish()
    }
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }
    pub fn cell_size(&self) -> f32 {
        self.cell
    }
    /// Replace all links. The ground stays as it is, so that a door or a
    /// ladder can change at any time. Returns the links without ground at
    /// both ends, which are left out.
    pub fn set_links(&self, links: &[WalkLink]) -> Vec<u64> {
        let reach = self.settings.radius + self.cell * 2.;
        let mut lost = Vec::new();
        let mut leaps = Vec::with_capacity(links.len());
        for link in links {
            let ends = (self.locate(link.from, reach), self.locate(link.to, reach));
            let (Some(from), Some(to)) = ends else {
                lost.push(link.id);
                continue;
            };
            let (start, end) = (self.place(from, link.from), self.place(to, link.to));
            leaps.push(Leap {
                id: link.id,
                from,
                to,
                start,
                end,
                cost: start.distance(end) + link.extra.max(0.),
            });
        }
        leaps.sort_by_key(|l| l.from);
        *self.leaps.write().unwrap_or_else(|e| e.into_inner()) = leaps;
        lost
    }
    /// A point on the ground of this cell. One beside it moves inside.
    fn place(&self, n: u32, p: Vec3) -> Vec3 {
        let c = &self.cells[n as usize];
        let half = Vec2::splat(self.cell * 0.499);
        let inside = vec2(p.x, p.z).clamp(self.center(c) - half, self.center(c) + half);
        vec3(inside.x, self.height_in(c, inside), inside.y)
    }
    fn center(&self, c: &Cell) -> Vec2 {
        self.settings.min + (c.at.as_vec2() + 0.5) * self.cell
    }
    /// Outline of the walkable area, for a guide. Straight runs are one line.
    pub fn boundary_edges(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        SIDES
            .into_iter()
            .enumerate()
            .flat_map(move |(side, (dx, dz))| {
                let out = vec2(dx as f32, dz as f32) * self.cell * 0.5;
                let along = out.perp();
                // The neighbor in the direction in which the edges run.
                let next = (side + 1) % 4;
                let open = move |c: &Cell| c.links[side] == NONE;
                let corner = move |c: &Cell, v: Vec2| {
                    let p = self.center(c) + v;
                    vec3(p.x, c.y + c.tilt.dot(v), p.y)
                };
                let continues = move |c: &Cell| {
                    let n = self.cells.get(c.links[next] as usize).filter(|n| open(n))?;
                    // Bends and steps start a new line.
                    let close = corner(n, out - along).distance(corner(c, out + along));
                    (close < 1e-3 && n.tilt.distance(c.tilt) < 1e-3).then_some(n)
                };
                self.cells.iter().filter_map(move |first| {
                    let before = self.cells.get(first.links[(next + 2) % 4] as usize);
                    if !open(first) || before.is_some_and(|b| open(b) && continues(b).is_some()) {
                        return None;
                    }
                    let mut last = first;
                    while let Some(n) = continues(last) {
                        last = n;
                    }
                    Some([corner(first, out - along), corner(last, out + along)])
                })
            })
    }

    /// The highest ground at or below a point, but reachable with one step.
    /// `reach` also looks that far to the side.
    fn locate(&self, p: Vec3, reach: f32) -> Option<u32> {
        if !p.is_finite() {
            return None;
        }
        let flat = vec2(p.x, p.z);
        let grid = (flat - self.settings.min) / self.cell;
        let around = (reach / self.cell).ceil() as i32;
        let here = grid.floor().as_ivec2();
        let mut best: Option<(f32, u32)> = None;
        for dz in -around..=around {
            for dx in -around..=around {
                let at = here + glam::ivec2(dx, dz);
                if at.min_element() < 0 || !at.as_uvec2().cmplt(self.size).all() {
                    continue;
                }
                let column = (at.y as u32 * self.size.x + at.x as u32) as usize;
                let side = self.settings.min + (at.as_vec2() + 0.5) * self.cell - flat;
                let distance = (side.abs() - self.cell * 0.5).max(Vec2::ZERO).length();
                // Rounding may put a point just beside its own cell.
                if distance > reach + self.cell * 1e-3 {
                    continue;
                }
                // Levels are ordered from low to high.
                let level = (self.starts[column]..self.starts[column + 1])
                    .rev()
                    .find(|&n| self.cells[n as usize].y <= p.y + self.settings.step + 1e-3)
                    // A point just below the ground still means it.
                    .or_else(|| {
                        let lowest = self.starts[column];
                        (lowest < self.starts[column + 1]
                            && self.cells[lowest as usize].y - p.y <= self.settings.height)
                            .then_some(lowest)
                    });
                if let Some(n) = level {
                    let drop = (p.y - self.cells[n as usize].y).abs();
                    let score = distance * 4. + drop;
                    if best.is_none_or(|(s, _)| score < s) {
                        best = Some((score, n));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }
    fn height_in(&self, c: &Cell, p: Vec2) -> f32 {
        c.y + c
            .tilt
            .dot((p - self.center(c)).clamp(Vec2::splat(-self.cell), Vec2::splat(self.cell)))
    }
    /// Height of the ground below a point.
    pub fn ground(&self, p: Vec3) -> Option<f32> {
        let c = &self.cells[self.locate(p, 0.)? as usize];
        Some(self.height_in(c, vec2(p.x, p.z)))
    }
    /// Whether one can walk from one point straight to the other.
    pub fn straight(&self, from: Vec3, to: Vec3) -> bool {
        match (self.locate(from, 0.), self.locate(to, 0.)) {
            (Some(a), Some(b)) => self.sees(a, vec2(from.x, from.z), b, vec2(to.x, to.z)),
            _ => false,
        }
    }
    /// Follow a straight line from cell to cell.
    fn sees(&self, mut a: u32, from: Vec2, b: u32, to: Vec2) -> bool {
        let way = to - from;
        let goal = self.cells[b as usize].at;
        // Enough for the longest line across the grid.
        for _ in 0..=(self.size.x + self.size.y) * 2 {
            let c = &self.cells[a as usize];
            if c.at == goal {
                return a == b;
            }
            let low = self.settings.min + c.at.as_vec2() * self.cell - from;
            // Share of the way at which the line leaves through each side.
            let leave = |low: f32, way: f32| {
                if way > 1e-9 {
                    (low + self.cell) / way
                } else if way < -1e-9 {
                    low / way
                } else {
                    f32::INFINITY
                }
            };
            let (tx, tz) = (leave(low.x, way.x), leave(low.y, way.y));
            if tx.min(tz) > 1. - 1e-4 {
                // The end lies on the line between two cells.
                return c.links.contains(&b);
            }
            let x = if way.x > 0. { 0 } else { 2 };
            let z = if way.y > 0. { 1 } else { 3 };
            if (tx - tz).abs() < 1e-5 && tx.is_finite() {
                // Through a corner: both ways around it must be open.
                let via = |first: usize, second: usize| {
                    let n = c.links[first];
                    (n != NONE).then(|| self.cells[n as usize].links[second])
                };
                match (via(x, z), via(z, x)) {
                    (Some(p), Some(q)) if p == q && p != NONE => a = p,
                    _ => return false,
                }
            } else {
                let n = c.links[if tx < tz { x } else { z }];
                if n == NONE {
                    return false;
                }
                a = n;
            }
        }
        false
    }

    /// Shortest way over the ground. The ends may be a little outside, as
    /// when a walker was pushed against a wall.
    pub fn find(&self, from: Vec3, to: Vec3, limit: usize) -> Result<WalkRoute, WalkError> {
        let reach = self.settings.radius + self.cell * 2.;
        let start = self.locate(from, reach).ok_or(WalkError::StartOutside)?;
        let goal = self.locate(to, reach).ok_or(WalkError::GoalOutside)?;
        let (first, last) = (self.place(start, from), self.place(goal, to));
        let flat = |p: Vec3| vec2(p.x, p.z);
        let leaps = self.leaps.read().unwrap_or_else(|e| e.into_inner());
        let (nodes, visited) = if self.sees(start, flat(first), goal, flat(last)) {
            (vec![(start, NONE), (goal, NONE)], 0)
        } else {
            self.search(start, goal, limit, &leaps)?
        };
        let mut points = vec![first];
        let mut links = Vec::new();
        // Walk from link to link.
        let mut begin = 0;
        let mut at = first;
        for (i, &(_, via)) in nodes.iter().enumerate().skip(1) {
            if via != NONE {
                let leap = leaps[via as usize];
                self.pull(&mut points, &nodes[begin..i], at, leap.start);
                links.push((points.len() - 1, leap.id));
                points.push(leap.end);
                at = leap.end;
                begin = i;
            }
        }
        self.pull(&mut points, &nodes[begin..], at, last);
        // A goal on the border of a cell was moved inside by a hair. End at
        // the goal itself, or a walker would never quite arrive.
        if let Some(end) = points.last_mut()
            && flat(*end).distance(vec2(to.x, to.z)) <= self.cell * 0.01
        {
            (end.x, end.z) = (to.x, to.z);
        }
        let length = points
            .windows(2)
            .map(|w| f64::from(w[0].distance(w[1])))
            .sum();
        Ok(WalkRoute {
            points,
            length,
            visited,
            links,
        })
    }

    /// Pull the string tight around the corners of a walk through cells.
    fn pull(&self, points: &mut Vec<Vec3>, nodes: &[(u32, u32)], from: Vec3, to: Vec3) {
        let flat = |p: Vec3| vec2(p.x, p.z);
        if nodes.len() < 2 {
            if from.distance_squared(to) > 1e-8 {
                points.push(to);
            }
            return;
        }
        let mut anchor = (nodes[0].0, flat(from));
        let mut i = 1;
        let place = |i: usize| {
            let n = nodes[i].0;
            if i + 1 == nodes.len() {
                (n, flat(to))
            } else {
                (n, self.center(&self.cells[n as usize]))
            }
        };
        while i < nodes.len() {
            // Gallop to the last visible one, then close in on it.
            let (mut far, mut step, mut closing) = (i, 1, false);
            while step > 0 {
                let next = far + step;
                let seen = next < nodes.len() && {
                    let (n, p) = place(next);
                    self.sees(anchor.0, anchor.1, n, p)
                };
                if seen {
                    far = next;
                }
                closing |= !seen;
                step = if closing { step / 2 } else { step * 2 };
            }
            anchor = place(far);
            let c = &self.cells[anchor.0 as usize];
            points.push(vec3(anchor.1.x, self.height_in(c, anchor.1), anchor.1.y));
            i = far + 1;
        }
    }

    /// Cells on the way, each with the link that led there.
    fn search(
        &self,
        start: u32,
        goal: u32,
        limit: usize,
        leaps: &[Leap],
    ) -> Result<(Vec<(u32, u32)>, usize), WalkError> {
        let mut scratch = self
            .scratch
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Scratch { round, seen, open } = &mut *scratch;
        if seen.len() != self.cells.len() || *round == u32::MAX {
            seen.clear();
            seen.resize(self.cells.len(), (0, 0., NONE, NONE));
            *round = 0;
        }
        *round += 1;
        open.clear();
        let end = self.cells[goal as usize];
        let left = |n: u32| {
            let c = &self.cells[n as usize];
            let d = (c.at.as_vec2() - end.at.as_vec2()).abs();
            // Octile distance, never more than the real way.
            (d.max_element() + d.min_element() * 0.414_213_5) * self.cell
        };
        let key = |cost: f32| u64::from((cost / self.cell * 1024.) as u32);
        seen[start as usize] = (*round, 0., NONE, NONE);
        // Prefer the cell nearer to the goal among equals.
        open.push(Reverse((key(left(start)) << 32 | key(left(start)), start)));
        let mut visited = 0;
        while let Some(Reverse((order, n))) = open.pop() {
            let cost = seen[n as usize].1;
            if order >> 32 > key(cost + left(n)) {
                continue;
            }
            if n == goal {
                let mut nodes = Vec::new();
                let mut at = goal;
                while at != start {
                    let (_, _, before, via) = seen[at as usize];
                    nodes.push((at, via));
                    at = before;
                }
                nodes.push((start, NONE));
                nodes.reverse();
                if nodes.len() == 1 {
                    nodes.push((goal, NONE));
                }
                return Ok((nodes, visited));
            }
            visited += 1;
            if visited > limit {
                return Err(WalkError::SearchLimit);
            }
            let c = &self.cells[n as usize];
            for side in 0..4 {
                let straight = c.links[side];
                if straight == NONE {
                    continue;
                }
                let turn = (side + 1) % 4;
                let beside = c.links[turn];
                // A diagonal needs both cells next to it.
                let diagonal = if beside == NONE {
                    NONE
                } else {
                    let one = self.cells[straight as usize].links[turn];
                    let two = self.cells[beside as usize].links[side];
                    if one == two { one } else { NONE }
                };
                for (to, length) in [(straight, 1.), (diagonal, std::f32::consts::SQRT_2)] {
                    if to == NONE {
                        continue;
                    }
                    let flat = length * self.cell;
                    let rise = self.cells[to as usize].y - c.y;
                    let total = cost + flat.hypot(rise);
                    let entry = &mut seen[to as usize];
                    if entry.0 != *round || total + 1e-5 < entry.1 {
                        *entry = (*round, total, n, NONE);
                        let left = left(to);
                        open.push(Reverse((key(total + left) << 32 | key(left), to)));
                    }
                }
            }
            let first = leaps.partition_point(|l| l.from < n);
            for (i, leap) in leaps.iter().enumerate().skip(first) {
                if leap.from != n {
                    break;
                }
                // The cost up to the middle of this cell is close enough, but
                // a link is never cheaper than the way the estimate assumes.
                let total = cost + leap.cost.max(left(n) - left(leap.to));
                let entry = &mut seen[leap.to as usize];
                if entry.0 != *round || total + 1e-5 < entry.1 {
                    *entry = (*round, total, n, i as u32);
                    let left = left(leap.to);
                    open.push(Reverse((key(total + left) << 32 | key(left), leap.to)));
                }
            }
        }
        Err(WalkError::NoRoute)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(size: f32) -> WalkSettings {
        WalkSettings {
            min: Vec2::splat(-size),
            max: Vec2::splat(size),
            radius: 0.3,
            height: 1.8,
            step: 0.3,
            slope: 45_f32.to_radians(),
        }
    }
    fn slab(out: &mut Vec<Span>, bottom: f32, top: f32) {
        out.push(Span {
            bottom,
            top,
            normal: Vec3::Y,
        });
    }

    #[test]
    fn stairs_lead_to_an_upper_floor_and_walls_keep_their_distance() {
        // A floor, stairs along X at z > 3, and an upper floor for x > 4.
        let map = WalkMap::bake(area(10.), |p, out| {
            slab(out, -1., 0.);
            if p.y > 3. && (0. ..4.).contains(&p.x) {
                slab(out, 0., (p.x / 0.4).floor() * 0.25 + 0.25);
            }
            if p.x >= 4. {
                slab(out, 2.3, 2.5);
            }
        })
        .unwrap();
        let below = vec3(8., 0.9, -5.);
        let above = vec3(8., 3.4, -5.);
        assert_eq!(map.ground(below), Some(0.));
        assert_eq!(map.ground(above), Some(2.5));
        let route = map.find(below, above, 100_000).unwrap();
        assert!(route.length > 20., "around by the stairs, {route:?}");
        assert!(route.points.iter().any(|p| p.z > 3.2 && p.x < 0.5));
        assert_eq!(route.points.last().unwrap().y, 2.5);
        assert!(!map.straight(below, above));
        // Straight up is impossible without the stairs.
        let cliff = WalkMap::bake(area(10.), |p, out| {
            slab(out, -1., if p.x < 0. { 0. } else { 2.5 });
        })
        .unwrap();
        let (low, high) = (vec3(-3., 0., 0.), vec3(3., 2.5, 0.));
        assert_eq!(cliff.find(low, high, 100_000), Err(WalkError::NoRoute));
        // Two rectangles, each with one line per side.
        assert_eq!(cliff.boundary_edges().count(), 8);
        // Every corner keeps the radius from the edge.
        for [a, b] in cliff.boundary_edges() {
            for p in [a, b] {
                assert!(p.x.abs() > 0.3 - cliff.cell_size(), "{p}");
            }
        }
    }

    #[test]
    fn routes_match_an_exhaustive_search_and_never_cross_a_wall() {
        let mut seed = 3u32;
        let mut random = |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 10) % n
        };
        let mut found = 0;
        for _ in 0..40 {
            let blocks: Vec<_> = (0..60).map(|_| (random(20), random(20))).collect();
            let solid = |p: Vec2| {
                let at = (p + 10.).floor().as_uvec2();
                blocks.contains(&(at.x, at.y))
            };
            let mut settings = area(10.);
            settings.radius = 0.;
            let mut baker = WalkBaker::new(settings).unwrap();
            // Whole meters, for a simple comparison.
            baker.cell = 1.;
            baker.size = UVec2::splat(20);
            while !baker.finished() {
                baker.advance(37, |p, out| {
                    slab(out, -1., 0.);
                    if solid(p) {
                        slab(out, 0., 3.);
                    }
                });
            }
            let map = baker.finish().unwrap();
            let (a, b) = ((random(20), random(20)), (random(20), random(20)));
            let center = |(x, z): (u32, u32)| vec3(x as f32 - 9.5, 0., z as f32 - 9.5);
            // Flood fill as the plain truth about connections.
            let mut reached = vec![a];
            let mut i = 0;
            while i < reached.len() {
                let (x, z) = reached[i];
                for (dx, dz) in SIDES {
                    let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                    let next = (nx as u32, nz as u32);
                    if (0..20).contains(&nx)
                        && (0..20).contains(&nz)
                        && !blocks.contains(&next)
                        && !reached.contains(&next)
                    {
                        reached.push(next);
                    }
                }
                i += 1;
            }
            if blocks.contains(&a) || blocks.contains(&b) {
                continue;
            }
            let route = map.find(center(a), center(b), 10_000);
            assert_eq!(route.is_ok(), reached.contains(&b), "{a:?} {b:?}");
            if let Ok(route) = route {
                found += 1;
                assert_eq!(route.points[0], center(a));
                assert_eq!(*route.points.last().unwrap(), center(b));
                for w in route.points.windows(2) {
                    for k in 0..=200 {
                        let p = w[0].lerp(w[1], k as f32 / 200.);
                        let q = vec2(p.x, p.z);
                        // Touching a corner exactly is allowed.
                        let inner = (q + 10.).fract() - 0.5;
                        assert!(!solid(q) || inner.abs().max_element() > 0.499, "{q}");
                    }
                }
            }
        }
        assert!(found > 15, "{found}");
    }

    #[test]
    fn a_ramp_is_exact_and_too_steep_ground_is_left_out() {
        let slope = |degrees: f32| {
            let t = degrees.to_radians().tan();
            WalkMap::bake(area(5.), move |p, out| {
                out.push(Span {
                    bottom: -20.,
                    top: p.x * t,
                    normal: vec3(-t, 1., 0.).normalize(),
                });
            })
        };
        let map = slope(30.).unwrap();
        for x in [-4.1_f32, 0.03, 2.77] {
            let y = x * 30_f32.to_radians().tan();
            assert!((map.ground(vec3(x, y + 1., 0.7)).unwrap() - y).abs() < 1e-4);
        }
        assert!(map.straight(vec3(-4., -2., 0.), vec3(4., 3., 1.)));
        assert_eq!(slope(50.).unwrap_err(), WalkError::NoGround);
        let bad = WalkSettings {
            height: 0.,
            ..area(1.)
        };
        assert_eq!(WalkBaker::new(bad).unwrap_err(), WalkError::InvalidSettings);
    }

    /// Two floors, the upper one 3 m higher, with nothing in between.
    fn towers() -> WalkMap {
        WalkMap::bake(area(10.), |p, out| {
            if p.x < -1. {
                slab(out, -1., 0.);
            } else if p.x > 1. {
                slab(out, -1., 3.);
            }
        })
        .unwrap()
    }

    #[test]
    fn links_join_what_no_ground_connects() {
        let map = towers();
        let (low, high) = (vec3(-8., 0., 4.), vec3(8., 3., 4.));
        assert_eq!(map.find(low, high, 99999), Err(WalkError::NoRoute));
        let link = |id, z: f32, extra| WalkLink {
            id,
            from: vec3(-2., 0., z),
            to: vec3(2., 3., z),
            extra,
        };
        let nowhere = WalkLink {
            id: 9,
            from: vec3(0., 0., 0.),
            ..link(9, 0., 0.)
        };
        assert_eq!(
            map.set_links(&[link(1, -6., 0.), link(2, 5., 0.), nowhere]),
            [9]
        );
        let way = map.find(low, high, 99999).unwrap();
        // The closer one, straight to it and straight on.
        assert_eq!(way.links, [(1, 2)]);
        assert_eq!(way.points.len(), 4, "{:?}", way.points);
        assert!(way.points[1].distance(vec3(-2., 0., 5.)) < 1e-3);
        assert!(way.points[2].distance(vec3(2., 3., 5.)) < 1e-3);
        let walked = |p: &[Vec3]| {
            p.windows(2)
                .map(|w| f64::from(w[0].distance(w[1])))
                .sum::<f64>()
        };
        assert!((way.length - walked(&way.points)).abs() < 1e-6);
        // One way only.
        assert_eq!(map.find(high, low, 99999), Err(WalkError::NoRoute));
        // A detour of up to the extra meters is better than an unloved link.
        map.set_links(&[link(1, -6., 0.), link(2, 5., 50.)]);
        assert_eq!(map.find(low, high, 99999).unwrap().links, [(1, 1)]);
        map.set_links(&[]);
        assert_eq!(map.find(low, high, 99999), Err(WalkError::NoRoute));
    }

    #[test]
    fn a_link_is_only_used_when_it_is_shorter_than_walking() {
        // A long wall with an opening at its end.
        let map = WalkMap::bake(area(10.), |p, out| {
            if p.x.abs() > 0.5 || p.y > 8. {
                slab(out, -1., 0.);
            }
        })
        .unwrap();
        let link = WalkLink {
            id: 1,
            from: vec3(-1.5, 0., 0.),
            to: vec3(1.5, 0., 0.),
            extra: 0.,
        };
        let find = |z: f32| map.find(vec3(-4., 0., z), vec3(4., 0., z), 99999).unwrap();
        let around = find(0.).length;
        map.set_links(&[link]);
        let over = find(0.);
        assert_eq!(over.links.len(), 1);
        assert!(over.length < around - 5. && (over.length - 8.).abs() < 0.2);
        assert!(find(9.).links.is_empty(), "the opening is right here");
    }

    #[test]
    fn open_ground_gives_one_straight_line_to_the_exact_goal() {
        let map = WalkMap::bake(area(10.), |_, out| slab(out, -1., 0.)).unwrap();
        // The second kind of goal is on the borders of the cells.
        for i in 0..400 {
            let p = |a: i32, b: i32| {
                let s = if i % 2 == 0 { 0.0437 } else { 0.15 };
                vec3((a * i % 60) as f32 * s, 0., (b * i % 60) as f32 * s)
            };
            let (from, to) = (p(7, 11) - vec3(4., 0., 4.), p(13, 17));
            let way = map.find(from, to, 99999).unwrap();
            assert_eq!(way.points.len(), 2, "{from} {to} {:?}", way.points);
            assert_eq!(way.points[1], to);
        }
    }

    #[test]
    fn a_route_never_has_a_corner_that_could_be_skipped() {
        // Pillars everywhere, so that most ways have several corners.
        let map = WalkMap::bake(area(10.), |p, out| {
            let near = p - (p / 4.).round() * 4.;
            slab(out, -1., if near.length() < 0.8 { 3. } else { 0. });
        })
        .unwrap();
        let mut corners = 0;
        for i in 1..200 {
            let at = |k: i32| ((k * i % 9) as f32 - 4.) * 2. + 1.;
            let (from, to) = (vec3(at(5), 0., at(7)), vec3(at(11), 0., at(2)));
            let way = map.find(from, to, 99999).unwrap();
            corners += way.points.len().saturating_sub(2);
            for w in way.points.windows(3) {
                let skipped = map.straight(w[0], w[2]) && w[0].distance(w[2]) > 0.3;
                let near = w[0].distance(w[1]) + w[1].distance(w[2]) - w[0].distance(w[2]);
                assert!(!skipped || near < 0.05, "{from} {to} {:?}", way.points);
            }
        }
        assert!(corners > 50);
    }
}
