//! Reusable weighted navigation on a 2D grid or a 3D ground plane.
//! Zero is impassable. Other cells charge 10 × cost per cardinal step and
//! 14 × cost per diagonal step. Corner cutting between obstacles is forbidden.
mod follow;
mod search;
mod walk;
pub use search::{GridError, Pathfinder, Route};
pub use walk::{Span, WalkBaker, WalkError, WalkLink, WalkMap, WalkRoute, WalkSettings};
pub mod mesh;
pub use follow::{
    PatrolRoute, RouteError, RouteFollower, RoutePoint, RouteStep, TravelMode, TravelPlane,
};
use glam::{UVec2, Vec2, uvec2};
pub use mesh::{
    BakeReport, BakeSettings, FloorRect, MeshPath, MeshRoute, NavError, NavMesh, NavQuery,
    QueryOptions, SurfacePoint,
};
use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Clone, Debug)]
pub struct NavGrid {
    size: UVec2,
    cost: Vec<u16>,
    generation: u64,
    diagonal: bool,
    revision: std::sync::Arc<()>,
}
impl NavGrid {
    pub const MAX_CELLS: usize = 16_777_216;
    fn count(width: u32, height: u32) -> Option<usize> {
        let n = width.checked_mul(height)? as usize;
        (1..=Self::MAX_CELLS).contains(&n).then_some(n)
    }
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let n = Self::count(width, height)?;
        Self::from_costs(width, height, vec![1; n])
    }
    /// Consume a validated row-major buffer (x varies fastest, y starts at
    /// zero). Zero blocks entry. All other values are traversal multipliers.
    pub fn from_costs(width: u32, height: u32, cost: Vec<u16>) -> Option<Self> {
        if Self::count(width, height)? != cost.len() {
            return None;
        }
        Some(Self {
            size: uvec2(width, height),
            cost,
            generation: 0,
            diagonal: true,
            revision: std::sync::Arc::new(()),
        })
    }
    pub fn size(&self) -> UVec2 {
        self.size
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    pub fn allow_diagonal(&mut self, yes: bool) {
        if self.diagonal != yes {
            std::sync::Arc::make_mut(&mut self.revision);
            self.generation = self.generation.wrapping_add(1);
            self.diagonal = yes;
        }
    }
    pub fn locate(&self, world: Vec2, origin: Vec2, cell: f32) -> Option<UVec2> {
        if !cell.is_finite() || cell <= 0. {
            return None;
        }
        let q = (world - origin) / cell;
        (q.cmpge(Vec2::ZERO).all() && q.cmplt(self.size.as_vec2()).all()).then(|| q.as_uvec2())
    }
    pub fn center(p: UVec2, origin: Vec2, cell: f32) -> Vec2 {
        origin + (p.as_vec2() + Vec2::splat(0.5)) * cell
    }
    pub fn set(&mut self, p: UVec2, cost: u16) -> bool {
        let Some(index) = self.index(p) else {
            return false;
        };
        if self.cost[index] != cost {
            self.cost[index] = cost;
            std::sync::Arc::make_mut(&mut self.revision);
            self.generation = self.generation.wrapping_add(1);
        }
        true
    }
    pub fn cost(&self, p: UVec2) -> u16 {
        self.index(p).map_or(0, |i| self.cost[i])
    }
    fn index(&self, p: UVec2) -> Option<usize> {
        p.cmplt(self.size)
            .all()
            .then(|| (p.y * self.size.x + p.x) as usize)
    }
    fn coords(&self, index: usize) -> UVec2 {
        uvec2(index as u32 % self.size.x, index as u32 / self.size.x)
    }
    fn edges(&self, index: usize, mut visit: impl FnMut(usize, u64)) {
        let p = self.coords(index);
        for (dx, dy) in [
            (1, 0),
            (0, 1),
            (-1, 0),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, -1),
            (-1, 1),
        ] {
            let diagonal = dx != 0 && dy != 0;
            if diagonal && !self.diagonal {
                break;
            }
            let q = uvec2(p.x.wrapping_add_signed(dx), p.y.wrapping_add_signed(dy));
            let Some(n) = self.index(q) else {
                continue;
            };
            if self.cost[n] == 0 {
                continue;
            }
            if diagonal && (self.cost(uvec2(p.x, q.y)) == 0 || self.cost(uvec2(q.x, p.y)) == 0) {
                continue;
            }
            visit(n, if diagonal { 14 } else { 10 });
        }
    }
    fn distance(&self, a: UVec2, b: UVec2) -> u64 {
        let (dx, dy) = (a.x.abs_diff(b.x) as u64, a.y.abs_diff(b.y) as u64);
        if self.diagonal {
            10 * dx.max(dy) + 4 * dx.min(dy)
        } else {
            10 * (dx + dy)
        }
    }
}

/// One reverse Dijkstra search for many agents sharing a goal. A modified
/// grid invalidates the field, including changes to a cloned map.
pub struct FlowField {
    dist: Vec<u64>,
    next: Vec<usize>,
    version: std::sync::Arc<()>,
}
impl FlowField {
    pub fn build(grid: &NavGrid, goal: UVec2) -> Option<Self> {
        let target = grid.index(goal)?;
        if grid.cost[target] == 0 {
            return None;
        }
        let mut dist = vec![u64::MAX; grid.cost.len()];
        let mut next = vec![usize::MAX; grid.cost.len()];
        dist[target] = 0;
        next[target] = target;
        let mut queue = BinaryHeap::from([Reverse((0_u64, target))]);
        while let Some(Reverse((total, i))) = queue.pop() {
            if total != dist[i] {
                continue;
            }
            grid.edges(i, |from, len| {
                let alt = total + len * grid.cost[i] as u64;
                if alt < dist[from] {
                    dist[from] = alt;
                    next[from] = i;
                    queue.push(Reverse((alt, from)));
                }
            });
        }
        Some(Self {
            dist,
            next,
            version: grid.revision.clone(),
        })
    }
    pub fn valid(&self, grid: &NavGrid) -> bool {
        std::sync::Arc::ptr_eq(&self.version, &grid.revision)
    }
    pub fn next(&self, grid: &NavGrid, at: UVec2) -> Option<UVec2> {
        if !self.valid(grid) {
            return None;
        }
        let i = self.next[grid.index(at)?];
        (i != usize::MAX).then(|| grid.coords(i))
    }
    pub fn distance(&self, grid: &NavGrid, at: UVec2) -> Option<u64> {
        if !self.valid(grid) {
            return None;
        }
        let d = self.dist[grid.index(at)?];
        (d != u64::MAX).then_some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_corner_cut_and_scratch_recovers_after_failure() {
        let mut g = NavGrid::new(3, 3).unwrap();
        let mut search = Pathfinder::default();
        g.set(UVec2::X, 0);
        g.set(UVec2::Y, 0);
        assert!(search.find(&g, UVec2::ZERO, UVec2::ONE).is_none());
        g.set(UVec2::Y, 1);
        assert_eq!(search.find(&g, UVec2::ZERO, UVec2::ONE).unwrap().cost, 20);
        assert!(search.find(&g, UVec2::MAX, UVec2::ONE).is_none());
    }
    #[test]
    fn a_star_agrees_with_weighted_reverse_field_for_each_cell() {
        let mut g = NavGrid::new(16, 16).unwrap();
        for i in 1..255 {
            g.set(g.coords(i), ((i * 373 + 51) % 11) as u16);
        }
        let target = uvec2(15, 15);
        let mut search = Pathfinder::default();
        let field = FlowField::build(&g, target).unwrap();
        for i in 0..256 {
            let p = g.coords(i);
            let path = search.find(&g, p, target);
            assert_eq!(field.distance(&g, p), path.as_ref().map(|r| r.cost));
            if let Some(q) = field.next(&g, p)
                && q != p
            {
                assert!(field.distance(&g, q) < field.distance(&g, p));
            }
        }
        let old = g.clone();
        g.set(uvec2(3, 3), 27);
        assert!(field.valid(&old));
        assert!(!field.valid(&g));
        assert!(field.next(&g, UVec2::ZERO).is_none());
    }
}
