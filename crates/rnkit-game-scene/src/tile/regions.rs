use super::{Chunk, EDGE, SIDE, TileMap2D, chunk_key};

/// Axis-aligned cell range. Includes min, excludes max.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct TileRect {
    pub min: [i32; 2],
    pub max: [i32; 2],
}
impl TileRect {
    pub const fn new(min: [i32; 2], max: [i32; 2]) -> Self {
        Self { min, max }
    }
    /// Grow each edge by a cell margin, saturating at the coordinate limits.
    /// An empty range stays empty, including a reversed one.
    pub fn expanded(self, cells: u32) -> Self {
        if self.is_empty() {
            return self;
        }
        Self::new(
            self.min.map(|v| v.saturating_sub_unsigned(cells)),
            self.max.map(|v| v.saturating_add_unsigned(cells)),
        )
    }
    /// Clip to the tile domain and include whole intersecting chunks.
    pub fn chunk_aligned(self) -> Self {
        let r = self.intersection(TileMap2D::DOMAIN);
        if r.is_empty() {
            return Self::default();
        }
        Self::new(
            chunk_key(r.min).map(|v| v * EDGE),
            chunk_key(r.max.map(|v| v - 1)).map(|v| (v + 1) * EDGE),
        )
    }
    pub fn contains(&self, [x, y]: [i32; 2]) -> bool {
        (self.min[0]..self.max[0]).contains(&x) && (self.min[1]..self.max[1]).contains(&y)
    }
    pub fn is_empty(&self) -> bool {
        self.min[0] >= self.max[0] || self.min[1] >= self.max[1]
    }
    pub fn intersection(self, other: Self) -> Self {
        Self {
            min: [self.min[0].max(other.min[0]), self.min[1].max(other.min[1])],
            max: [self.max[0].min(other.max[0]), self.max[1].min(other.max[1])],
        }
    }
    fn extend(&mut self, [x, y]: [i32; 2]) {
        self.min = [self.min[0].min(x), self.min[1].min(y)];
        self.max = [self.max[0].max(x + 1), self.max[1].max(y + 1)];
    }
}

/// A borrowed, clipped portion of a resident 16×16 chunk.
#[derive(Clone, Copy)]
pub struct TileChunk<'a> {
    origin: [i32; 2],
    clip: TileRect,
    data: &'a Chunk,
}
impl<'a> TileChunk<'a> {
    /// Lower left cell of the whole chunk, independent of the clip.
    pub fn origin(&self) -> [i32; 2] {
        self.origin
    }
    pub fn region(&self) -> TileRect {
        self.clip
    }
    /// Nonempty cells in the requested window, in layer coordinates.
    pub fn cells(self) -> impl Iterator<Item = ([i32; 2], u16)> + 'a {
        let [x, y] = self.origin;
        let [lo, bottom] = self.clip.min;
        let [hi, top] = self.clip.max;
        let mask = (u16::MAX << (lo - x)) & (u16::MAX >> (x + EDGE - hi));
        (bottom..top).flat_map(move |j| {
            let row = (j - y) as usize;
            let mut bits = self.data.filled[row] & mask;
            std::iter::from_fn(move || {
                if bits == 0 {
                    return None;
                }
                let i = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                Some(([x + i as i32, j], self.data.tiles[row][i]))
            })
        })
    }
}

impl TileMap2D {
    /// Visit only populated chunk rows and columns touching the window.
    /// A clipped edge chunk may contain no occupied cells inside the clip.
    pub fn chunks_in(&self, region: TileRect) -> impl Iterator<Item = TileChunk<'_>> {
        let clip = region.intersection(Self::DOMAIN);
        // Empty and reversed regions must not construct a backwards BTree range.
        let (a, b) = if clip.is_empty() {
            ([0; 2], [0; 2])
        } else {
            (
                chunk_key(clip.min),
                chunk_key(clip.max.map(|v| v - 1)).map(|v| v + 1),
            )
        };
        self.data.range(a[1]..b[1]).flat_map(move |(&cy, row)| {
            row.range(a[0]..b[0]).map(move |(&cx, data)| {
                let origin = [cx * EDGE, cy * EDGE];
                let chunk = TileRect::new(origin, origin.map(|v| v + EDGE));
                TileChunk {
                    origin,
                    clip: clip.intersection(chunk),
                    data,
                }
            })
        })
    }
    /// Clipped traversal in chunk order, then row order inside each chunk.
    pub fn cells_in(&self, region: TileRect) -> impl Iterator<Item = ([i32; 2], u16)> {
        self.chunks_in(region).flat_map(TileChunk::cells)
    }
    /// Tight bounds in cells. Empty layers have no bounds. Cached until the next edit.
    pub fn bounds(&self) -> Option<TileRect> {
        *self.bounds.get_or_init(|| {
            if self.len == 0 {
                return None;
            }
            let mut b = TileRect::new(Self::DOMAIN.max, Self::DOMAIN.min);
            for chunk in self.chunks_in(Self::DOMAIN) {
                let [x, y] = chunk.origin;
                for (j, &bits) in chunk.data.filled.iter().enumerate() {
                    if bits != 0 {
                        b.extend([x + bits.trailing_zeros() as i32, y + j as i32]);
                        b.extend([x + EDGE - 1 - bits.leading_zeros() as i32, y + j as i32]);
                    }
                }
            }
            Some(b)
        })
    }

    /// Merge solid neighbors across chunk and palette boundaries. Equivalent
    /// horizontal spans on consecutive rows share a single rectangle. The
    /// result depends only on this layer, never on camera or visibility.
    pub fn collision_rectangles(&self) -> Result<Vec<TileRect>, String> {
        let mut out = Vec::<TileRect>::new();
        let mut spans = Vec::<(i32, i32)>::new();
        let mut previous = Vec::<usize>::new();
        let mut current = Vec::new();
        for (&cy, chunks) in self.data.iter() {
            for row in 0..SIDE {
                let y = cy * EDGE + row as i32;
                spans.clear();
                for (&cx, chunk) in chunks.iter() {
                    let mut bits = u32::from(chunk.solid[row]);
                    while bits != 0 {
                        let start = bits.trailing_zeros();
                        let end = start + (bits >> start).trailing_ones();
                        bits &= u32::MAX << end;
                        let x = cx * EDGE + start as i32;
                        let right = cx * EDGE + end as i32;
                        if let Some(last) = spans.last_mut().filter(|last| last.1 == x) {
                            last.1 = right;
                        } else {
                            if spans.len() == Self::MAX_COLLIDERS {
                                return Err(too_complex());
                            }
                            spans.push((x, right));
                        }
                    }
                }
                current.clear();
                let mut prev = previous.iter().copied().peekable();
                for &(l, r) in &spans {
                    while prev.peek().is_some_and(|&i| out[i].min[0] < l) {
                        prev.next();
                    }
                    if let Some(&i) = prev.peek()
                        && out[i].min[0] == l
                        && out[i].max == [r, y]
                    {
                        out[i].max[1] = y + 1;
                        current.push(i);
                    } else {
                        if out.len() == Self::MAX_COLLIDERS {
                            return Err(too_complex());
                        }
                        current.push(out.len());
                        out.push(TileRect::new([l, y], [r, y + 1]));
                    }
                }
                std::mem::swap(&mut previous, &mut current);
            }
        }
        Ok(out)
    }
}
fn too_complex() -> String {
    format!(
        "This tilemap exceeds {} merged collision boxes. Mark decoration as non-solid or split the layer.",
        TileMap2D::MAX_COLLIDERS
    )
}

impl TileChunk<'_> {
    /// Painted cells in the complete chunk. Cheap upper bound for a clipped view.
    pub fn occupied(&self) -> usize {
        self.data.count as usize
    }

    /// Approximate distant terrain with aligned square blocks. Callback
    /// arguments are the block extent, a representative occupied tile and
    /// the number of occupied cells in it. Blocks are never clipped in half
    /// while panning. Use cells() for exact rendering or gameplay.
    pub fn overview(&self, block: u8, mut emit: impl FnMut(TileRect, u16, u16)) {
        let side = usize::from(block).clamp(1, SIDE).next_power_of_two();
        let [ox, oy] = self.origin;
        for j in (0..SIDE).step_by(side) {
            for i in (0..SIDE).step_by(side) {
                let l = ox + i as i32;
                let b = oy + j as i32;
                let rect = TileRect::new([l, b], [l + side as i32, b + side as i32]);
                if self.clip.intersection(rect).is_empty() {
                    continue;
                }
                if self.data.count as usize == super::CELLS {
                    emit(rect, self.data.tiles[j][i], (side * side) as u16);
                    continue;
                }
                let mask = (u16::MAX >> (SIDE - side)) << i;
                let mut tile = 0;
                let mut count = 0;
                for row in j..j + side {
                    let bits = self.data.filled[row] & mask;
                    if bits != 0 {
                        count += bits.count_ones() as u16;
                        if tile == 0 {
                            tile = self.data.tiles[row][bits.trailing_zeros() as usize];
                        }
                    }
                }
                if count != 0 {
                    emit(rect, tile, count);
                }
            }
        }
    }
}
