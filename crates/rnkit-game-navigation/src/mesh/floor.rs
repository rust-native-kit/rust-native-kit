//! Exact rectangular footprints for flat XZ levels. Sweep along Z, merge
//! the blocked spans, and split both sides of each seam at the same Xs.
//! World coordinates are never converted to raster cell indices.
use super::*;
use glam::Vec2;
use std::collections::BTreeSet;

/// An axis-aligned rectangle in the floor's XZ coordinates.
/// Both dimensions must be positive. Touching edges do not form a passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorRect {
    pub min: Vec2,
    pub max: Vec2,
}
impl FloorRect {
    pub const fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }

    fn valid(self) -> bool {
        self.min.is_finite() && self.max.is_finite() && self.max.cmpgt(self.min).all()
    }

    fn cut(self, wall: Self, radius: f32) -> Option<Self> {
        let hit = Self {
            min: (wall.min - Vec2::splat(radius)).max(self.min),
            max: (wall.max + Vec2::splat(radius)).min(self.max),
        };
        hit.valid().then_some(hit)
    }
}

impl NavMesh {
    /// Bake one horizontal floor from rectangular obstacles. The accessible
    /// area is inset at its edges and every obstacle grows by `radius` on
    /// all sides. This gives conservative square clearance around corners.
    /// All coordinates and distances are in the same units.
    ///
    /// ```
    /// use glam::{vec2, vec3};
    /// use rnkit_game_navigation::{FloorRect, NavMesh, NavQuery};
    /// let floor = FloorRect::new(vec2(-5., -4.), vec2(5., 4.));
    /// let pillar = FloorRect::new(vec2(-1., -1.), vec2(1., 1.));
    /// let mesh = NavMesh::bake_floor(floor, 0., &[pillar], 0.3).unwrap();
    /// let mut query = NavQuery::default();
    /// let path = query.find(&mesh, vec3(-3.,0.,0.), vec3(3.,0.,0.)).unwrap();
    /// assert!(path.length > 6.);
    /// ```
    pub fn bake_floor(
        floor: FloorRect,
        y: f32,
        obstacles: &[FloorRect],
        radius: f32,
    ) -> Result<Self, NavError> {
        if !floor.valid() || !y.is_finite() || !radius.is_finite() || radius < 0. {
            return Err(NavError::InvalidFloor);
        }
        if obstacles.len() > Self::MAX_FLOOR_OBSTACLES {
            return Err(NavError::FloorLimit);
        }
        let inset = FloorRect::new(
            floor.min + Vec2::splat(radius),
            floor.max - Vec2::splat(radius),
        );
        if !inset.valid() {
            return Err(NavError::NoWalkableFaces);
        }
        let mut cuts = Vec::with_capacity(obstacles.len());
        for (i, &wall) in obstacles.iter().enumerate() {
            if !wall.valid() {
                return Err(NavError::InvalidObstacle(i));
            }
            if let Some(c) = inset.cut(wall, radius) {
                cuts.push(c);
            }
        }
        // Index order is left-to-right, independent of the input order.
        cuts.sort_unstable_by(|a, b| {
            a.min
                .x
                .total_cmp(&b.min.x)
                .then(a.max.x.total_cmp(&b.max.x))
                .then(a.min.y.total_cmp(&b.min.y))
                .then(a.max.y.total_cmp(&b.max.y))
        });
        cuts.dedup();
        let mut events = Vec::with_capacity(2 * cuts.len() + 1);
        for (i, c) in cuts.iter().enumerate() {
            events.push((c.min.y, i, true));
            events.push((c.max.y, i, false));
        }
        events.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut active = BTreeSet::new();
        let mut geometry = Geometry::default();
        let mut strips = Strips::default();
        let mut spans = Vec::new();
        let mut next = Vec::new();
        let mut cost = 0;
        let mut z = inset.min.y;
        for (to, index, begin) in events.into_iter().chain([(inset.max.y, usize::MAX, false)]) {
            if to > z {
                cost += active.len() + 1;
                if cost > Self::MAX_FLOOR_SPANS {
                    return Err(NavError::FloorLimit);
                }
                free(&mut next, inset, &active, &cuts);
                strips.advance(&spans, &next, z, y, &mut geometry)?;
                std::mem::swap(&mut spans, &mut next);
                z = to;
            }
            if begin {
                active.insert(index);
            } else {
                active.remove(&index);
            }
        }
        strips.advance(&spans, &[], z, y, &mut geometry)?;
        let mut mesh = Self::bake(
            &geometry.points,
            &geometry.triangles,
            BakeSettings::default(),
        )?;
        mesh.plain_floor = true;
        Ok(mesh)
    }
    /// Per floor before clipping and combining obstacles.
    pub const MAX_FLOOR_OBSTACLES: usize = 4096;
    /// Bound the work of overlapping interval sweeps as well as the
    /// resulting triangle count. Split complex levels into multiple floors.
    pub const MAX_FLOOR_SPANS: usize = 131_072;
}

// Free intervals are stored in pairs. They are disjoint and sorted,
// so either neighboring strip can find every vertex on its common edge.
fn free(out: &mut Vec<f32>, floor: FloorRect, active: &BTreeSet<usize>, cuts: &[FloorRect]) {
    out.clear();
    let mut start = floor.min.x;
    for &i in active {
        let cut = cuts[i];
        if cut.min.x > start {
            out.extend([start, cut.min.x]);
        }
        start = start.max(cut.max.x);
        if start >= floor.max.x {
            return;
        }
    }
    if start < floor.max.x {
        out.extend([start, floor.max.x]);
    }
}

// Walls in another corridor may start or end at hundreds of different
// heights along Z. An unchanged interval has neither a new doorway nor
// an interior seam vertex. Extend it rather than baking one quad per event.
struct Strip {
    left: f32,
    right: f32,
    lower: f32,
    bottom: Vec<f32>,
}

#[derive(Default)]
struct Strips {
    open: Vec<Strip>,
    buffer: Vec<Strip>,
}
fn interior(xs: &[f32], left: f32, right: f32) -> &[f32] {
    &xs[xs.partition_point(|&x| x <= left)..xs.partition_point(|&x| x < right)]
}
impl Strips {
    fn advance(
        &mut self,
        prev: &[f32],
        next: &[f32],
        z: f32,
        y: f32,
        geometry: &mut Geometry,
    ) -> Result<(), NavError> {
        let mut active = self.open.drain(..).peekable();
        for interval in next.chunks_exact(2) {
            let (left, right) = (interval[0], interval[1]);
            while active.peek().is_some_and(|s| s.left < left) {
                geometry.finish(active.next().unwrap(), next, z, y)?;
            }
            if active.peek().is_some_and(|s| s.left == left) {
                let old = active.next().unwrap();
                if old.right == right {
                    self.buffer.push(old);
                    continue;
                }
                geometry.finish(old, next, z, y)?;
            }
            self.buffer.push(Strip {
                left,
                right,
                lower: z,
                bottom: interior(prev, left, right).to_vec(),
            });
        }
        for rest in active {
            geometry.finish(rest, next, z, y)?;
        }
        std::mem::swap(&mut self.open, &mut self.buffer);
        Ok(())
    }
}

#[derive(Default)]
struct Geometry {
    points: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

impl Geometry {
    fn vertex(&mut self, x: f32, y: f32, z: f32) -> u32 {
        let n = self.points.len() as u32;
        self.points.push(Vec3::new(x, y, z));
        n
    }

    // Advance one vertex at a time on either side of a rectangle. This
    // avoids T junctions, even where several doors open onto one room.
    fn finish(&mut self, run: Strip, next: &[f32], hi: f32, y: f32) -> Result<(), NavError> {
        let Strip {
            left,
            right,
            lower: lo,
            bottom,
        } = run;
        let top = interior(next, left, right);
        let added = bottom.len() + top.len() + 2;
        if self.triangles.len() + added > MAX_TRIANGLES
            || self.points.len() + added + 2 > MAX_VERTICES
        {
            return Err(NavError::TooLarge);
        }
        let mut a = self.vertex(left, y, lo);
        let mut b = self.vertex(left, y, hi);
        let mut i = bottom.iter().copied().chain([right]).peekable();
        let mut j = top.iter().copied().chain([right]).peekable();
        loop {
            let choose_bottom = match (i.peek(), j.peek()) {
                (None, None) => break,
                (Some(x), Some(z)) => x <= z,
                (Some(_), None) => true,
                (None, Some(_)) => false,
            };
            let (x, z) = if choose_bottom {
                (i.next().unwrap(), lo)
            } else {
                (j.next().unwrap(), hi)
            };
            let c = self.vertex(x, y, z);
            self.triangles.push([a, b, c]);
            if choose_bottom {
                a = c;
            } else {
                b = c;
            }
        }
        Ok(())
    }
}
