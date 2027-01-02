use super::{Arc, TileMap2D, chunk_key, in_chunk};
use std::collections::{BTreeSet, HashSet};

fn check(cell: [i32; 2]) -> Result<(), String> {
    if TileMap2D::DOMAIN.contains(cell) {
        Ok(())
    } else {
        Err(format!(
            "Cell {cell:?} is outside the tilemap. Use -524288 through 524287 on each axis."
        ))
    }
}
fn too_many() -> String {
    format!(
        "Paint at most {} cells at a time. Split the area into smaller edits.",
        TileMap2D::MAX_EDIT_CELLS
    )
}
fn full() -> String {
    format!(
        "This layer uses up to {} chunks. Clear unused cells or add another tilemap.",
        TileMap2D::MAX_CHUNKS
    )
}

impl TileMap2D {
    fn check_brush(&self, tile: u16) -> Result<(), String> {
        if tile > self.tile_count() {
            return Err(format!(
                "Tile {tile} is missing. Choose 1 to {} or 0 to erase.",
                self.tile_count()
            ));
        }
        Ok(())
    }
    fn has_chunk(&self, [x, y]: [i32; 2]) -> bool {
        self.data.get(&y).is_some_and(|row| row.contains_key(&x))
    }
    fn write_cell(&mut self, cell: [i32; 2], tile: u16) -> bool {
        if self.at(cell) == tile {
            return false;
        }
        self.bounds.take();
        let [x, y] = chunk_key(cell);
        let data = Arc::make_mut(&mut self.data);
        let row = Arc::make_mut(data.entry(y).or_default());
        let chunk = Arc::make_mut(row.entry(x).or_insert_with(|| {
            self.chunks += 1;
            Default::default()
        }));
        self.len = self.len.saturating_add_signed(chunk.set(
            in_chunk(cell),
            tile,
            tile != 0 && self.styles[usize::from(tile - 1)].solid,
        ) as isize);
        if chunk.count == 0 {
            self.chunks -= 1;
            row.remove(&x);
            if row.is_empty() {
                data.remove(&y);
            }
        }
        true
    }
    /// Returns true only when a cell actually changes. Painting 0 erases.
    pub fn paint(&mut self, cell: [i32; 2], tile: u16) -> Result<bool, String> {
        check(cell)?;
        self.check_brush(tile)?;
        if tile != 0 && self.chunks == Self::MAX_CHUNKS && !self.has_chunk(chunk_key(cell)) {
            return Err(full());
        }
        Ok(self.write_cell(cell, tile))
    }
    pub fn erase(&mut self, cell: [i32; 2]) -> Result<bool, String> {
        self.paint(cell, 0)
    }

    fn apply(
        &mut self,
        cells: impl Iterator<Item = [i32; 2]> + Clone,
        tile: u16,
        count: usize,
    ) -> Result<usize, String> {
        self.check_brush(tile)?;
        if count > Self::MAX_EDIT_CELLS {
            return Err(too_many());
        }
        let capacity = Self::MAX_CHUNKS - self.chunks;
        if tile != 0 && count > capacity {
            let mut to_add = BTreeSet::new();
            for key in cells.clone().map(chunk_key) {
                if !self.has_chunk(key) && to_add.insert(key) && to_add.len() > capacity {
                    return Err(full());
                }
            }
        }
        Ok(cells.filter(|&p| self.write_cell(p, tile)).count())
    }

    /// Draw a continuous stroke, including both endpoints. Returns the
    /// number of changed cells. Long strokes are rejected before any writes.
    pub fn line(&mut self, from: [i32; 2], to: [i32; 2], tile: u16) -> Result<usize, String> {
        check(from)?;
        check(to)?;
        // Canonical direction also makes a reversed stroke cover exactly the same cells.
        let (a, b) = if from <= to { (from, to) } else { (to, from) };
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let count = dx.max(dy) as usize + 1;
        let sy = if b[1] >= a[1] { 1 } else { -1 };
        let [mut x, mut y] = a;
        let mut error = dx - dy;
        let cells = (0..count).map(move |_| {
            let cell = [x, y];
            let twice = 2 * error;
            if twice > -dy {
                error -= dy;
                x += 1;
            }
            if twice < dx {
                error += dx;
                y += sy;
            }
            cell
        });
        self.apply(cells, tile, count)
    }
    /// Fill a rectangle. Both corner cells are included, in either order.
    pub fn rectangle(&mut self, a: [i32; 2], b: [i32; 2], tile: u16) -> Result<usize, String> {
        check(a)?;
        check(b)?;
        let xs = a[0].min(b[0])..=a[0].max(b[0]);
        let ys = a[1].min(b[1])..=a[1].max(b[1]);
        let count = xs.size_hint().0.saturating_mul(ys.size_hint().0);
        self.apply(
            ys.flat_map(move |y| xs.clone().map(move |x| [x, y])),
            tile,
            count,
        )
    }
    /// Replace the four-connected painted area containing a cell. An empty
    /// background has no implicit border, so use rectangle to fill it.
    pub fn fill(&mut self, seed: [i32; 2], tile: u16) -> Result<usize, String> {
        check(seed)?;
        self.check_brush(tile)?;
        let old = self.at(seed);
        if old == tile {
            return Ok(0);
        }
        if old == 0 {
            return Err(
                "Use Rectangle on empty space. Fill replaces a connected patch of painted tiles."
                    .into(),
            );
        }
        let mut seen = HashSet::new();
        seen.insert(seed);
        let mut area = vec![seed];
        let mut next = 0;
        while next < area.len() {
            let [x, y] = area[next];
            next += 1;
            for p in [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]] {
                if self.at(p) == old && seen.insert(p) {
                    if area.len() == Self::MAX_EDIT_CELLS {
                        return Err(too_many());
                    }
                    area.push(p);
                }
            }
        }
        let count = area.len();
        for p in area {
            self.write_cell(p, tile);
        }
        Ok(count)
    }
}
