//! Platform characters in screen coordinates (+Y down). No renderer required.
//! Use the optional Rapier plugin for rigid bodies, joints and arbitrary shapes.
use bevy::math::{Rect, Vec2, vec2};
#[cfg(feature = "rapier")]
pub use bevy_rapier2d::*;

mod motor;
pub use motor::{Motion2d, Motor2d, Movement2d, Platformer};
mod tiles;
pub use tiles::{TileCollisions, TileKind};

/// The bounds are measured at the start of a step. Give each platform a stable
/// ID, even when the collision broad phase returns a different order.
#[derive(Debug, Clone, Copy)]
pub struct Platform {
    pub id: u32,
    pub bounds: Rect,
    pub delta: Vec2,
    pub one_way: bool,
}
impl Platform {
    pub fn solid(id: u32, bounds: Rect) -> Self {
        Self {
            id,
            bounds,
            delta: Vec2::ZERO,
            one_way: false,
        }
    }
    pub fn ledge(id: u32, top_left: Vec2, width: f32) -> Self {
        Self {
            one_way: true,
            ..Self::solid(id, Rect::from_corners(top_left, top_left + vec2(width, 1.)))
        }
    }
    pub fn moving(mut self, delta: Vec2) -> Self {
        self.delta = delta;
        self
    }
    pub fn at(self, t: f32) -> Rect {
        Rect {
            min: self.bounds.min + self.delta * t,
            max: self.bounds.max + self.delta * t,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact2d {
    pub id: u32,
    pub time: f32,
    pub normal: Vec2,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Sweep2d {
    pub displacement: Vec2,
    pub ground: Option<u32>,
    pub ceiling: Option<u32>,
    pub wall: Option<u32>,
    pub crushed: bool,
}
impl Sweep2d {
    fn contact(&mut self, id: u32, n: Vec2) {
        if n.y < 0. {
            self.ground = Some(id)
        } else if n.y > 0. {
            self.ceiling = Some(id)
        } else {
            self.wall = Some(id)
        }
    }
}
const EPS: f32 = 1e-5;
/// Sweep a box against a translating box. Returns the first time of impact in
/// [0,1]. The initial state must be separated or touching. Grazing a corner
/// while moving away never blocks motion along a surface.
pub fn cast_box(body: Rect, delta: Vec2, p: Platform) -> Option<Contact2d> {
    let d = delta - p.delta;
    let a = p.bounds;
    if !d.is_finite()
        || !body.min.is_finite()
        || !body.max.is_finite()
        || !a.min.is_finite()
        || !a.max.is_finite()
    {
        return None;
    }
    if p.one_way {
        if d.y <= 0. || body.max.y > a.min.y + EPS {
            return None;
        }
        let t = ((a.min.y - body.max.y) / d.y).max(0.);
        if t > 1. || body.min.x + t * d.x >= a.max.x || body.max.x + t * d.x <= a.min.x {
            return None;
        }
        return Some(Contact2d {
            id: p.id,
            time: t,
            normal: Vec2::NEG_Y,
        });
    }
    let lo = a.min - body.max;
    let hi = a.max - body.min;
    let mut enter = f32::NEG_INFINITY;
    let mut exit = f32::INFINITY;
    let mut normal = Vec2::ZERO;
    for axis in 0..2 {
        if d[axis] == 0. {
            if lo[axis] >= 0. || hi[axis] <= 0. {
                return None;
            }
        } else {
            let (s, e) = if d[axis] > 0. {
                (lo[axis], hi[axis])
            } else {
                (hi[axis], lo[axis])
            };
            let t = s / d[axis];
            exit = exit.min(e / d[axis]);
            if t >= enter {
                enter = t;
                normal = Vec2::ZERO;
                normal[axis] = -d[axis].signum();
            }
        }
    }
    ((-EPS..=1.).contains(&enter) && enter < exit && exit > 0.).then_some(Contact2d {
        id: p.id,
        time: enter.max(0.),
        normal,
    })
}
fn translated(rect: Rect, offset: Vec2) -> Rect {
    Rect {
        min: rect.min + offset,
        max: rect.max + offset,
    }
}

fn separate(body: Rect, bounds: Rect) -> Option<Vec2> {
    let left = bounds.min - body.max;
    let right = bounds.max - body.min;
    if left.max_element() >= 0. || right.min_element() <= 0. {
        return None;
    }
    let mut d = vec2(left.x, 0.);
    for e in [vec2(right.x, 0.), vec2(0., left.y), vec2(0., right.y)] {
        if e.length_squared() <= d.length_squared() {
            d = e;
        }
    }
    Some(d)
}

/// Resolve initial overlaps, sweep against relative platform motion and slide.
/// The bounded solver allocates nothing and reports unresolved compression.
pub fn move_box(body: Rect, delta: Vec2, platforms: &[Platform], ignore_ledges: bool) -> Sweep2d {
    let mut out = Sweep2d::default();
    if !delta.is_finite()
        || !body.min.is_finite()
        || !body.max.is_finite()
        || body.size().min_element() <= 0.
    {
        return out;
    }
    let start = body;
    let mut body = body;
    for _ in 0..4 {
        let mut pushed = false;
        for p in platforms {
            if !p.one_way
                && let Some(d) = separate(body, p.bounds)
            {
                body = translated(body, d);
                out.displacement += d;
                out.contact(p.id, d);
                pushed = true;
            }
        }
        if !pushed {
            break;
        }
    }
    let mut time = 0.;
    let mut remaining = delta;
    for _ in 0..6 {
        let mut nearest: Option<(Contact2d, &Platform)> = None;
        for p in platforms {
            if ignore_ledges && p.one_way {
                continue;
            }
            let at = Platform {
                bounds: p.at(time),
                delta: p.delta * (1. - time),
                ..*p
            };
            if let Some(hit) = cast_box(body, remaining, at)
                && nearest
                    .as_ref()
                    .is_none_or(|(prev, _)| (hit.time, hit.id) < (prev.time, prev.id))
            {
                nearest = Some((hit, p));
            }
        }
        let Some((hit, p)) = nearest else {
            out.displacement += remaining;
            break;
        };
        out.contact(hit.id, hit.normal);
        let n = hit.normal;
        time += (1. - time) * hit.time;
        let mut step = remaining * hit.time;
        let axis = usize::from(n.y != 0.);
        let a = p.at(time);
        step[axis] = if n[axis] < 0. {
            a.min[axis] - body.max[axis]
        } else {
            a.max[axis] - body.min[axis]
        };
        body = translated(body, step);
        remaining -= step;
        remaining[axis] = p.delta[axis] * (1. - time);
        out.displacement += step;
        if time >= 1. {
            break;
        }
    }
    let end = translated(start, out.displacement);
    out.crushed = platforms
        .iter()
        .any(|p| !p.one_way && separate(end, p.at(1.)).is_some_and(|d| d.length_squared() > 1e-6));
    if out.ground.is_some() {
        // A horizontal move may have left the original ledge or crossed a seam.
        out.ground = platforms
            .iter()
            .filter(|p| !p.one_way || !ignore_ledges)
            .filter(|p| {
                let a = p.at(1.);
                end.max.x > a.min.x && end.min.x < a.max.x && (end.max.y - a.min.y).abs() < 0.001
            })
            .min_by_key(|p| (Some(p.id) != out.ground, p.id))
            .map(|p| {
                // Reconstruct the resting coordinate from the final platform,
                // so rounding error cannot accumulate over thousands of steps.
                out.displacement.y = p.at(1.).min.y - start.max.y;
                p.id
            });
    }
    out
}
