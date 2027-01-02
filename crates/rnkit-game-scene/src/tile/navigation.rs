//! Navigation snapshots keep signed tile coordinates at the API boundary.
//! The path itself borrows the existing navigation scratch space.
use super::{TileMap2D, TileRect, TileStyle};
use glam::UVec2;
use rnkit_game_navigation::{GridError, NavGrid, Pathfinder};

/// An owned snapshot of a finite rectangle in a tile layer. Recreate it
/// after terrain changes. The original map can be edited independently.
#[derive(Clone, Debug)]
pub struct TileGrid {
    bounds: TileRect,
    grid: NavGrid,
}

/// A path through signed tile coordinates, including both endpoints.
/// Iterate it before using the same `Pathfinder` for another request.
#[derive(Debug)]
pub struct TileRoute<'a> {
    pub cost: u64,
    pub visited: usize,
    origin: [i32; 2],
    path: &'a [UVec2],
}
impl TileRoute<'_> {
    pub fn cells(&self) -> impl ExactSizeIterator<Item = [i32; 2]> + DoubleEndedIterator + '_ {
        self.path.iter().map(|p| offset(self.origin, *p))
    }
}

fn offset([x, y]: [i32; 2], p: UVec2) -> [i32; 2] {
    [x + p.x as i32, y + p.y as i32]
}

impl TileMap2D {
    /// Query one cell with the same wall rule as `navigation_with_clearance`.
    /// Outside the layer domain or with more than eight cells of clearance
    /// this returns false. No grid is allocated.
    pub fn walkable(&self, cell: [i32; 2], clearance: u8) -> bool {
        if !Self::DOMAIN.contains(cell) || clearance > crate::TileNavigation::MAX_CLEARANCE {
            return false;
        }
        if clearance == 0 {
            let tile = self.at(cell);
            return tile == 0 || !self.styles[tile as usize - 1].solid;
        }
        let area = TileRect::new(cell, cell.map(|i| i + 1)).expanded(u32::from(clearance));
        !self
            .cells_in(area)
            .any(|(_, tile)| self.styles[tile as usize - 1].solid)
    }

    /// Use Solid tiles as walls. Empty and decorative cells cost one.
    /// Bounds include their minimum and exclude their maximum.
    pub fn navigation(&self, area: TileRect) -> Result<TileGrid, String> {
        self.navigation_with(area, 1, |_, _, style| u16::from(!style.solid))
    }

    /// Treat cells within `clearance` Chebyshev steps of a solid tile as
    /// blocked. Walls just outside the search region are included. Select
    /// zero for point agents. This is a grid rule, not a physics shape cast.
    pub fn navigation_with_clearance(
        &self,
        area: TileRect,
        clearance: u8,
    ) -> Result<TileGrid, String> {
        if clearance == 0 {
            return self.navigation(area);
        }
        if clearance > crate::TileNavigation::MAX_CLEARANCE {
            return Err("Choose a wall clearance between 0 and 8 tiles.".into());
        }
        let (width, height, len) = TileGrid::dimensions(area)?;
        let stride = width as usize;
        let mut walls = vec![0i32; len];
        let radius = i32::from(clearance);
        // Stamp the four corners of a clipped rectangle for each wall.
        // Two prefix sums cost O(area + painted tiles), independent of
        // how much the expanded rectangles overlap on dense layers.
        for ([x, y], tile) in self.cells_in(area.expanded(u32::from(clearance))) {
            if !self.styles[tile as usize - 1].solid {
                continue;
            }
            let [x, y] = [x - area.min[0], y - area.min[1]];
            let [x0, y0] = [x, y].map(|n| (n - radius).max(0) as usize);
            let [x1, y1] = [x, y].map(|n| (n + radius + 1) as usize);
            walls[y0 * stride + x0] += 1;
            if x1 < stride {
                walls[y0 * stride + x1] -= 1;
            }
            if y1 < height as usize {
                walls[y1 * stride + x0] -= 1;
                if x1 < stride {
                    walls[y1 * stride + x1] += 1;
                }
            }
        }
        let mut data = Vec::with_capacity(len);
        for y in 0..height as usize {
            let mut row = 0;
            for x in 0..stride {
                let i = y * stride + x;
                row += walls[i];
                walls[i] = if y == 0 { row } else { row + walls[i - stride] };
                data.push(u16::from(walls[i] == 0));
            }
        }
        let grid = NavGrid::from_costs(width, height, data).expect("checked tile grid size");
        Ok(TileGrid { bounds: area, grid })
    }

    /// Set a cost for the empty cells, then assign costs to the painted
    /// cells inside the rectangle. Return zero for impassable terrain.
    /// For example, set `empty` to zero for a floor layer with walkable
    /// painted paths surrounded by empty space.
    pub fn navigation_with(
        &self,
        area: TileRect,
        empty: u16,
        mut cost: impl FnMut([i32; 2], u16, TileStyle) -> u16,
    ) -> Result<TileGrid, String> {
        let (width, height, len) = TileGrid::dimensions(area)?;
        let mut data = vec![empty; len];
        for (cell, tile) in self.cells_in(area) {
            let [x, y] = cell;
            let index = (y - area.min[1]) as usize * width as usize + (x - area.min[0]) as usize;
            data[index] = cost(cell, tile, self.styles[tile as usize - 1]);
        }
        let grid = NavGrid::from_costs(width, height, data).expect("checked tile grid size");
        Ok(TileGrid { bounds: area, grid })
    }
}

impl TileGrid {
    fn dimensions(area: TileRect) -> Result<(u32, u32, usize), String> {
        if area.is_empty() || area.intersection(TileMap2D::DOMAIN) != area {
            return Err(
                "Choose a nonempty area inside the tilemap domain. The upper edge is exclusive."
                    .into(),
            );
        }
        let [width, height] = [0, 1].map(|d| (area.max[d] - area.min[d]) as u32);
        let len = width
            .checked_mul(height)
            .filter(|&n| n as usize <= NavGrid::MAX_CELLS)
            .ok_or_else(|| {
                format!(
                    "Limit the navigation area to {} cells. Split the layer into smaller regions.",
                    NavGrid::MAX_CELLS
                )
            })?;
        Ok((width, height, len as usize))
    }

    pub fn bounds(&self) -> TileRect {
        self.bounds
    }
    /// Use with `FlowField::build` to share one target across many actors.
    pub fn grid(&self) -> &NavGrid {
        &self.grid
    }
    pub fn allow_diagonal(&mut self, allow: bool) {
        self.grid.allow_diagonal(allow);
    }
    /// Convert a signed cell to the relative coordinate expected by the grid.
    pub fn index(&self, cell: [i32; 2]) -> Option<UVec2> {
        self.bounds.contains(cell).then(|| {
            UVec2::new(
                (cell[0] - self.bounds.min[0]) as u32,
                (cell[1] - self.bounds.min[1]) as u32,
            )
        })
    }
    pub fn cell(&self, p: UVec2) -> Option<[i32; 2]> {
        p.cmplt(self.grid.size())
            .all()
            .then(|| offset(self.bounds.min, p))
    }
    /// Outside the grid has zero cost, the same as a wall.
    pub fn cost(&self, cell: [i32; 2]) -> u16 {
        self.index(cell).map_or(0, |p| self.grid.cost(p))
    }
    /// Edit this snapshot alone. Flow fields become stale when a cost changes.
    pub fn set_cost(&mut self, cell: [i32; 2], cost: u16) -> bool {
        self.index(cell).is_some_and(|p| self.grid.set(p, cost))
    }
    pub fn find<'a>(
        &self,
        search: &'a mut Pathfinder,
        start: [i32; 2],
        goal: [i32; 2],
    ) -> Result<TileRoute<'a>, GridError> {
        self.find_with_limit(search, start, goal, usize::MAX)
    }
    pub fn find_with_limit<'a>(
        &self,
        search: &'a mut Pathfinder,
        start: [i32; 2],
        goal: [i32; 2],
        max_visited: usize,
    ) -> Result<TileRoute<'a>, GridError> {
        // Pass a sentinel even for invalid endpoints so visited() is reset.
        let route = search.find_with_limit(
            &self.grid,
            self.index(start).unwrap_or(UVec2::MAX),
            self.index(goal).unwrap_or(UVec2::MAX),
            max_visited,
        )?;
        Ok(TileRoute {
            cost: route.cost,
            visited: route.visited,
            origin: self.bounds.min,
            path: route.cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_game_navigation::FlowField;

    #[test]
    fn negative_tiles_and_costs_share_the_same_coordinates_as_the_flow() {
        let mut tiles = TileMap2D::default();
        tiles.paint([-1, 0], 1).unwrap();
        tiles.paint([-1, 1], 3).unwrap();
        let area = TileRect::new([-2, -1], [2, 2]);
        let mut grid = tiles.navigation(area).unwrap();
        assert_eq!(grid.index([-2, -1]), Some(UVec2::ZERO));
        assert_eq!(grid.cell(UVec2::ZERO), Some([-2, -1]));
        assert_eq!(grid.cell(UVec2::MAX), None);
        assert_eq!(grid.index([2, 0]), None);
        assert_eq!(grid.index([i32::MIN; 2]), None);
        assert_eq!(grid.cost([-1, 0]), 0);
        assert_eq!(grid.cost([-1, 1]), 1);
        let (start, goal) = ([-2, 0], [0, 0]);
        let mut search = Pathfinder::default();
        let route = grid.find(&mut search, start, goal).unwrap();
        assert_eq!(route.cost, 40);
        let path: Vec<_> = route.cells().collect();
        assert_eq!(path.first(), Some(&start));
        assert_eq!(path.last(), Some(&goal));
        assert!(path.iter().all(|&p| grid.cost(p) > 0));
        let field = FlowField::build(grid.grid(), grid.index(goal).unwrap()).unwrap();
        assert_eq!(
            field.distance(grid.grid(), grid.index(start).unwrap()),
            Some(route.cost)
        );
        assert!(grid.set_cost([-1, 0], 0));
        assert!(field.valid(grid.grid()));
        tiles.erase([-1, 0]).unwrap();
        assert_eq!(grid.cost([-1, 0]), 0);
        assert_eq!(tiles.navigation(area).unwrap().cost([-1, 0]), 1);
        assert!(grid.set_cost([-1, 0], 1));
        assert!(!field.valid(grid.grid()));
        assert_eq!(grid.find(&mut search, start, goal).unwrap().cost, 20);
        assert!(!grid.set_cost([2, 0], 0));
    }

    #[test]
    fn a_weighted_floor_can_treat_unpainted_tiles_as_the_void() {
        let mut tiles = TileMap2D::default();
        tiles.rectangle([-1, -1], [1, 0], 1).unwrap();
        tiles.paint([0, 0], 2).unwrap();
        let mut grid = tiles
            .navigation_with(TileRect::new([-1, -1], [2, 2]), 0, |_, tile, _| {
                if tile == 2 { 9 } else { 1 }
            })
            .unwrap();
        let mut query = Pathfinder::default();
        let route = grid.find(&mut query, [-1, 0], [1, 0]).unwrap();
        assert_eq!(route.cost, 28);
        assert_eq!(route.cells().nth(1), Some([0, -1]));
        grid.allow_diagonal(false);
        assert_eq!(grid.find(&mut query, [-1, 0], [1, 0]).unwrap().cost, 40);
        assert_eq!(
            grid.find(&mut query, [0, 0], [0, 1]).unwrap_err(),
            GridError::GoalBlocked
        );
        assert_eq!(
            grid.find_with_limit(&mut query, [-1, 0], [1, 0], 1)
                .unwrap_err(),
            GridError::VisitLimit { visited: 1 }
        );
        assert_eq!(
            grid.find(&mut query, [2, 0], [1, 0]).unwrap_err(),
            GridError::StartOutside
        );
        assert_eq!(query.visited(), 0);
    }

    #[test]
    fn expanded_walls_match_brute_force_even_just_outside_the_request() {
        let mut tiles = TileMap2D::default();
        for y in -10..=13 {
            for x in -14..=11 {
                if (x * 31 + y * 37) % 11 == 0 {
                    tiles
                        .paint([x, y], if (x + y) % 5 == 0 { 3 } else { 1 })
                        .unwrap();
                }
            }
        }
        let area = TileRect::new([-7, -2], [5, 8]);
        for radius in 0..=8 {
            let grid = tiles.navigation_with_clearance(area, radius).unwrap();
            let r = i32::from(radius);
            for x in -7..5 {
                for y in -2..8 {
                    let clear =
                        !(x - r..=x + r).any(|i| (y - r..=y + r).any(|j| tiles.at([i, j]) == 1));
                    assert_eq!(
                        grid.cost([x, y]),
                        u16::from(tiles.walkable([x, y], radius)),
                        "snapshot vs single cell [{x},{y}], radius {r}"
                    );
                    assert_eq!(
                        grid.cost([x, y]),
                        u16::from(clear),
                        "cell [{x},{y}], radius {r}"
                    );
                }
            }
        }
        assert!(tiles.navigation_with_clearance(area, 9).is_err());
        assert!(!tiles.walkable([0, 0], 9));
        assert!(!tiles.walkable([i32::MAX, i32::MIN], 2));
    }

    #[test]
    fn invalid_areas_fail_before_allocating_or_invoking_a_cost_callback() {
        for area in [
            TileRect::default(),
            TileMap2D::DOMAIN,
            TileRect::new([i32::MIN; 2], [i32::MAX; 2]),
            TileRect::new([2, 1], [1, 3]),
            TileRect::new([0; 2], [4097, 4096]),
            TileRect::new([-524_289, -1], [-524_287, 1]),
        ] {
            assert!(
                TileMap2D::default()
                    .navigation_with(area, 1, |_, _, _| unreachable!())
                    .is_err()
            );
        }
        assert!(NavGrid::from_costs(0, 0, vec![]).is_none());
        assert!(NavGrid::from_costs(1, 2, vec![1]).is_none());
        assert!(NavGrid::from_costs(u32::MAX, 2, vec![]).is_none());
    }
}
