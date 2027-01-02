//! The border between solid and open cells, for light and line of sight.
use super::*;
use std::collections::BTreeMap;

/// A straight piece of the border in cells. The solid side is on the left when
/// going from `a` to `b`, so a lit face can be told from a hidden one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileEdge {
    pub a: [i32; 2],
    pub b: [i32; 2],
}

impl TileMap2D {
    /// Merged along each line. Inner borders between solid tiles are left out.
    pub fn collision_outline(&self) -> Vec<TileEdge> {
        let mut out = Vec::new();
        let row = |cx: i32, y: i32| -> u16 {
            self.data
                .get(&y.div_euclid(EDGE))
                .and_then(|chunks| chunks.get(&cx))
                .map_or(0, |c| c.solid[y.rem_euclid(EDGE) as usize])
        };
        // Open runs of vertical borders by column and side.
        let mut open = BTreeMap::<(i32, bool), [i32; 2]>::new();
        for (&cy, chunks) in self.data.iter() {
            for y in cy * EDGE..(cy + 1) * EDGE {
                // Horizontal borders below and above this row. Runs may cross
                // chunks.
                for (above, neighbor) in [(false, y - 1), (true, y + 1)] {
                    let mut run: Option<[i32; 2]> = None;
                    for &cx in chunks.keys() {
                        let mut bits = u32::from(row(cx, y) & !row(cx, neighbor));
                        while bits != 0 {
                            let start = bits.trailing_zeros();
                            let end = start + (bits >> start).trailing_ones();
                            bits &= u32::MAX << end;
                            let [l, r] = [start, end].map(|v| cx * EDGE + v as i32);
                            match &mut run {
                                Some(last) if last[1] == l => last[1] = r,
                                _ => {
                                    out.extend(run.replace([l, r]).map(|v| level(v, y, above)));
                                }
                            }
                        }
                    }
                    out.extend(run.map(|v| level(v, y, above)));
                }
                for &cx in chunks.keys() {
                    let bits = u32::from(row(cx, y));
                    let left = u32::from(row(cx - 1, y) >> (EDGE - 1));
                    let right = u32::from(row(cx + 1, y) & 1) << (EDGE - 1);
                    for (right_side, mut faces) in [
                        (false, bits & !(bits << 1 | left)),
                        (true, bits & !(bits >> 1 | right)),
                    ] {
                        while faces != 0 {
                            let x = cx * EDGE + faces.trailing_zeros() as i32;
                            faces &= faces - 1;
                            let key = (x + i32::from(right_side), right_side);
                            match open.get_mut(&key) {
                                Some(run) if run[1] == y => run[1] = y + 1,
                                _ => {
                                    let old = open.insert(key, [y, y + 1]);
                                    out.extend(old.map(|v| upright(key, v)));
                                }
                            }
                        }
                    }
                }
            }
        }
        out.extend(open.into_iter().map(|(key, run)| upright(key, run)));
        out
    }
}
fn level([l, r]: [i32; 2], y: i32, above: bool) -> TileEdge {
    if above {
        TileEdge {
            a: [r, y + 1],
            b: [l, y + 1],
        }
    } else {
        TileEdge {
            a: [l, y],
            b: [r, y],
        }
    }
}
fn upright((x, right): (i32, bool), [lo, hi]: [i32; 2]) -> TileEdge {
    if right {
        TileEdge {
            a: [x, lo],
            b: [x, hi],
        }
    } else {
        TileEdge {
            a: [x, hi],
            b: [x, lo],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_matches_every_cell_border_and_merges_straight_runs() {
        let mut map = TileMap2D::new(1.).unwrap();
        // One floor across chunks and below zero is a single rectangle.
        map.rectangle([-20, -3], [40, -1], 1).unwrap();
        assert_eq!(map.collision_outline().len(), 4);
        let mut seed = 11u32;
        for _ in 0..500 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let cell = [(seed >> 8) as i32 % 50 - 25, (seed >> 20) as i32 % 40 - 20];
            // Style 1 is solid ground. Zero erases.
            map.paint(cell, ((seed >> 5) & 1) as u16).unwrap();
        }
        let mut expected = std::collections::BTreeSet::new();
        for y in -45..45 {
            for x in -45..60 {
                if !map.is_solid([x, y]) {
                    continue;
                }
                for (dx, dy, a, b) in [
                    (0, -1, [x, y], [x + 1, y]),
                    (1, 0, [x + 1, y], [x + 1, y + 1]),
                    (0, 1, [x + 1, y + 1], [x, y + 1]),
                    (-1, 0, [x, y + 1], [x, y]),
                ] {
                    if !map.is_solid([x + dx, y + dy]) {
                        expected.insert((a, b));
                    }
                }
            }
        }
        let mut actual = std::collections::BTreeSet::new();
        for edge in map.collision_outline() {
            let step = [0, 1].map(|i| (edge.b[i] - edge.a[i]).signum());
            let mut p = edge.a;
            while p != edge.b {
                let next = [p[0] + step[0], p[1] + step[1]];
                assert!(actual.insert((p, next)), "twice {p:?}");
                p = next;
            }
        }
        assert_eq!(actual, expected);
    }
}
