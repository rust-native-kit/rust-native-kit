use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TileKind {
    #[default]
    Empty,
    Solid,
    Ledge,
}
/// Convert row-major collision layers into solid rectangles and thin ledges.
/// Matching solid spans merge vertically. Adjacent ledges merge horizontally
/// only, so that every reachable row remains a distinct landing height.
#[derive(Default, Debug)]
pub struct TileCollisions {
    pub platforms: Vec<Platform>,
    pub occupied: usize,
}
impl TileCollisions {
    pub fn bake(
        cells: &[TileKind],
        columns: usize,
        origin: Vec2,
        tile: Vec2,
        first_id: u32,
    ) -> Option<Self> {
        if columns == 0
            || !cells.len().is_multiple_of(columns)
            || !origin.is_finite()
            || !tile.is_finite()
            || tile.min_element() <= 0.
        {
            return None;
        }
        let mut result = Self::default();
        let mut prev = BTreeMap::<(usize, usize), usize>::new();
        let mut next = BTreeMap::new();
        for (y, row) in cells.chunks_exact(columns).enumerate() {
            let top = origin.y + y as f32 * tile.y;
            let mut x = 0;
            while x < columns {
                let kind = row[x];
                let start = x;
                while x < columns && row[x] == kind {
                    x += 1;
                }
                if kind == TileKind::Empty {
                    continue;
                }
                result.occupied += x - start;
                let key = (start, x);
                if kind == TileKind::Solid {
                    if let Some(&i) = prev.get(&key) {
                        result.platforms[i].bounds.max.y = top + tile.y;
                        next.insert(key, i);
                        continue;
                    }
                    next.insert(key, result.platforms.len());
                }
                let id = first_id.checked_add(result.platforms.len().try_into().ok()?)?;
                let l = vec2(origin.x + start as f32 * tile.x, top);
                let r = vec2(origin.x + x as f32 * tile.x, top + tile.y);
                if !l.is_finite() || !r.is_finite() {
                    return None;
                }
                result.platforms.push(if kind == TileKind::Ledge {
                    Platform::ledge(id, l, r.x - l.x)
                } else {
                    Platform::solid(id, Rect::from_corners(l, r))
                });
            }
            std::mem::swap(&mut prev, &mut next);
            next.clear();
        }
        Some(result)
    }
}
