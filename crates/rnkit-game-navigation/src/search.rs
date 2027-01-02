//! Weighted A* scratch space. The grid is never mutated by a query.
use super::{NavGrid, Reverse, UVec2};
use std::{collections::BinaryHeap, fmt};

/// Why a bounded search stopped. A budget failure does not mean the goal
/// is unreachable. A later search with a larger limit can still succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridError {
    StartOutside,
    GoalOutside,
    StartBlocked,
    GoalBlocked,
    Unreachable,
    VisitLimit { visited: usize },
}
impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::StartOutside => "Start is outside the grid. Move it or expand the search area.",
            Self::GoalOutside => "Goal is outside the grid. Move it or expand the search area.",
            Self::StartBlocked => "Start is blocked. Move it to an open cell.",
            Self::GoalBlocked => "Goal is blocked. Move it to an open cell.",
            Self::Unreachable => "No path in this area. Open a gap or expand the search area.",
            Self::VisitLimit { visited } => return write!(f, "Stopped after {visited} cells. Increase the visit limit or add a closer waypoint."),
        })
    }
}
impl std::error::Error for GridError {}

// NavGrid caps cell count at 2^24, so the tag shares the old 64-bit
// parent's space. A nearby query only writes cells it actually discovers.
#[derive(Default, Clone, Copy)]
struct Record {
    cost: u64,
    parent: u32,
    stamp: u32,
}

type Frontier = BinaryHeap<Reverse<(u64, u64, usize)>>;
#[derive(Default)]
pub struct Pathfinder {
    open: Frontier,
    records: Vec<Record>,
    stamp: u32,
    route: Vec<UVec2>,
    visited: usize,
}
/// A borrowed path is valid until the next search on this scratch space.
#[derive(Debug)]
pub struct Route<'a> {
    pub cost: u64,
    pub generation: u64,
    pub cells: &'a [UVec2],
    pub visited: usize,
}
impl Pathfinder {
    fn start(&mut self, cells: usize) {
        if cells > self.records.len() {
            self.records.resize(cells, Record::default());
        }
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            // Clear even the tail retained from previously larger maps.
            self.records.fill(Record::default());
            self.stamp = 1;
        }
    }

    /// Number of settled cells in the last call, including failed searches.
    pub fn visited(&self) -> usize {
        self.visited
    }

    pub fn find(&mut self, grid: &NavGrid, start: UVec2, goal: UVec2) -> Option<Route<'_>> {
        self.find_with_limit(grid, start, goal, usize::MAX).ok()
    }

    /// Visit at most `max_visited` cells, including the start and goal.
    /// Zero allows endpoint validation only. The returned route includes
    /// both ends, and one cell for a valid start equal to the goal.
    pub fn find_with_limit(
        &mut self,
        grid: &NavGrid,
        start: UVec2,
        goal: UVec2,
        max_visited: usize,
    ) -> Result<Route<'_>, GridError> {
        self.open.clear();
        self.route.clear();
        self.visited = 0;
        let src = grid.index(start).ok_or(GridError::StartOutside)?;
        let dst = grid.index(goal).ok_or(GridError::GoalOutside)?;
        if grid.cost[src] == 0 {
            return Err(GridError::StartBlocked);
        }
        if grid.cost[dst] == 0 {
            return Err(GridError::GoalBlocked);
        }
        if max_visited == 0 {
            return Err(GridError::VisitLimit { visited: 0 });
        }
        self.start(grid.cost.len());
        self.open
            .push(Reverse((grid.distance(start, goal), 0, src)));
        self.records[src] = Record {
            cost: 0,
            stamp: self.stamp,
            parent: src as u32,
        };
        while let Some(Reverse((_, cost, i))) = self.open.pop() {
            if cost != self.records[i].cost {
                continue;
            }
            if self.visited >= max_visited {
                return Err(GridError::VisitLimit {
                    visited: self.visited,
                });
            }
            self.visited += 1;
            if i == dst {
                let mut j = i;
                loop {
                    self.route.push(grid.coords(j));
                    if j == src {
                        break;
                    }
                    j = self.records[j].parent as usize;
                }
                self.route.reverse();
                return Ok(Route {
                    cost,
                    generation: grid.generation,
                    cells: &self.route,
                    visited: self.visited,
                });
            }
            grid.edges(i, |next, len| {
                let next_cost = cost + len * grid.cost[next] as u64;
                let entry = &mut self.records[next];
                if entry.stamp != self.stamp || next_cost < entry.cost {
                    *entry = Record {
                        stamp: self.stamp,
                        parent: i as u32,
                        cost: next_cost,
                    };
                    let remaining = grid.distance(grid.coords(next), goal);
                    self.open
                        .push(Reverse((next_cost + remaining, next_cost, next)));
                }
            });
        }
        Err(GridError::Unreachable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::uvec2;

    #[test]
    fn invalid_endpoints_do_not_count_toward_the_budget() {
        let mut map = NavGrid::new(4, 4).unwrap();
        let a = UVec2::ZERO;
        let b = uvec2(3, 3);
        let mut finder = Pathfinder::default();
        assert_eq!(
            finder.find_with_limit(&map, a, b, 3).unwrap_err(),
            GridError::VisitLimit { visited: 3 }
        );
        assert_eq!(finder.visited(), 3);
        assert_eq!(finder.find_with_limit(&map, a, b, 4).unwrap().cost, 42);
        assert_eq!(finder.find_with_limit(&map, b, b, 1).unwrap().cells, &[b]);
        assert_eq!(
            finder.find_with_limit(&map, a, a, 0).unwrap_err(),
            GridError::VisitLimit { visited: 0 }
        );
        map.set(UVec2::X, 0);
        map.set(UVec2::Y, 0);
        for (start, end, expected) in [
            (UVec2::MAX, b, GridError::StartOutside),
            (a, UVec2::MAX, GridError::GoalOutside),
            (UVec2::X, b, GridError::StartBlocked),
            (a, UVec2::Y, GridError::GoalBlocked),
        ] {
            assert_eq!(
                finder.find_with_limit(&map, start, end, 0).unwrap_err(),
                expected
            );
            assert_eq!(finder.visited(), 0);
        }
        assert_eq!(
            finder.find_with_limit(&map, a, b, 1).unwrap_err(),
            GridError::Unreachable
        );
        assert_eq!(finder.visited(), 1);
    }

    #[test]
    fn wrap_after_a_large_search_invalidates_even_the_unused_tail() {
        let map = NavGrid::new(32, 32).unwrap();
        let small = NavGrid::new(2, 2).unwrap();
        let (a, b) = (uvec2(10, 10), uvec2(14, 14));
        let mut finder = Pathfinder::default();
        assert_eq!(finder.find(&map, a, b).unwrap().cost, 56);
        finder.stamp = u32::MAX - 1;
        assert!(finder.find_with_limit(&map, b, a, 2).is_err());
        assert_eq!(
            finder.find(&small, UVec2::ZERO, UVec2::ONE).unwrap().cost,
            14
        );
        assert_eq!(finder.stamp, 1);
        assert!(finder.records[100..].iter().all(|r| r.stamp == 0));
        assert_eq!(finder.find(&map, a, b).unwrap().cost, 56);
        assert_eq!(std::mem::size_of::<Record>(), 16);
    }
}
