//! Pull an XZ funnel through consistently oriented portals. Recover the
//! height at each crossing so a straight XZ segment cannot cut through a
//! ridge. If projection folds back or precision is insufficient, following
//! the original edge midpoints still stays inside the chosen triangles.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Portal {
    pub(super) left: Vec3,
    pub(super) right: Vec3,
}
impl Portal {
    pub(super) fn point(p: Vec3) -> Self {
        Self { left: p, right: p }
    }
    fn middle(self) -> Vec3 {
        ((self.left.as_dvec3() + self.right.as_dvec3()) * 0.5).as_vec3()
    }
}
fn push(out: &mut Vec<Vec3>, point: Vec3) {
    if out.last() != Some(&point) {
        out.push(point);
    }
}
fn follow(chain: &[Portal], out: &mut Vec<Vec3>) {
    for portal in chain {
        push(out, portal.middle());
    }
}

// After a turn the funnel restarts at exactly that portal. If a second
// route has the same apex and destination in the same corridor, the rest
// is identical, provided we have enough iterations for the same work.
pub(super) struct Suffix {
    start: usize,
    apex: Vec3,
    goal: Vec3,
    steps: usize,
    points: Box<[Vec3]>,
}
pub(super) fn pull(
    portals: &[Portal],
    out: &mut Vec<Vec3>,
    suffix: Option<&mut Option<Suffix>>,
) -> usize {
    let mut first = None;
    let goal = portals.last().unwrap().left;
    let mut apex = portals[0].left;
    out.push(apex);
    let mut start = 0;
    let mut left = (apex, 0);
    let mut right = (apex, 0);
    let mut i = 1;
    // Restarting a simple funnel is usually linear but can repeatedly
    // rescan a long fan of triangles. Bound work even for hostile inputs.
    let limit = portals.len() * 6;
    let mut budget = limit;
    while i < portals.len() {
        if budget == 0 {
            follow(&portals[start + 1..], out);
            return limit;
        }
        budget -= 1;
        let p = portals[i];
        let origin = xz(apex);
        let mut turn = None;
        if area(origin, xz(right.0), xz(p.right)) >= 0. {
            if xz(right.0) == origin
                || xz(left.0) == origin
                || area(origin, xz(left.0), xz(p.right)) <= 0.
            {
                right = (p.right, i);
            } else {
                turn = Some(left);
            }
        }
        if turn.is_none() && area(origin, xz(left.0), xz(p.left)) <= 0. {
            if xz(left.0) == origin
                || xz(right.0) == origin
                || area(origin, xz(right.0), xz(p.left)) >= 0.
            {
                left = (p.left, i);
            } else {
                turn = Some(right);
            }
        }
        if let Some((corner, end)) = turn {
            if end <= start {
                follow(&portals[start + 1..], out);
                return limit - budget + portals.len() - start;
            }
            trace(apex, corner, &portals[start + 1..end], out);
            if start == 0
                && let Some(cached) = suffix.as_deref()
            {
                if let Some(s) = cached
                    && s.start == end
                    && s.apex == corner
                    && s.goal == goal
                    && budget >= s.steps
                {
                    out.extend_from_slice(&s.points);
                    return limit - budget;
                }
                first = Some((end, corner, budget, out.len()));
            }
            apex = corner;
            start = end;
            left = (apex, start);
            right = left;
            i = start + 1;
        } else {
            i += 1;
        }
    }
    let end = portals.len() - 1;
    if start < end {
        trace(apex, portals[end].left, &portals[start + 1..end], out);
    }
    if let (Some((start, apex, remaining, index)), Some(cache)) = (first, suffix)
        && (1..=128).contains(&(out.len() - index))
    {
        *cache = Some(Suffix {
            start,
            apex,
            goal,
            steps: remaining - budget,
            points: out[index..].into(),
        });
    }
    limit - budget
}

fn trace(start: Vec3, end: Vec3, chain: &[Portal], out: &mut Vec<Vec3>) {
    let saved = out.len();
    let mut previous = 0.;
    let mut straight = true;
    for &portal in chain {
        let Some((t, at)) = crossing(xz(start), xz(end), portal, previous) else {
            out.truncate(saved);
            follow(chain, out);
            push(out, end);
            return;
        };
        let linear = f64::from(start.y) + (f64::from(end.y) - f64::from(start.y)) * t;
        straight &= (linear - f64::from(at.y)).abs() <= 2e-7 * linear.abs().max(1.);
        previous = t;
        push(out, at);
    }
    if straight {
        out.truncate(saved);
    }
    push(out, end);
}

// Both coordinates are clamped only for round-off at a shared vertex.
// A segment touching multiple portals at one corner is legal.
fn crossing(a: DVec2, b: DVec2, portal: Portal, prev: f64) -> Option<(f64, Vec3)> {
    const EPS: f64 = 1e-9;
    let c = xz(portal.left);
    let d = xz(portal.right);
    let r = b - a;
    let s = d - c;
    let cross = r.perp_dot(s);
    let (t, u) = if cross.abs() > 1e-14 * r.length() * s.length() {
        ((c - a).perp_dot(s) / cross, (c - a).perp_dot(r) / cross)
    } else {
        if (a - c).perp_dot(s).abs() > EPS * s.length_squared() {
            return None;
        }
        let t = if r.length_squared() == 0. {
            prev
        } else {
            let x = (c - a).dot(r) / r.length_squared();
            let y = (d - a).dot(r) / r.length_squared();
            prev.max(x.min(y))
        };
        (t, (a + r * t - c).dot(s) / s.length_squared())
    };
    if !(prev - EPS..=1. + EPS).contains(&t) || !(-EPS..=1. + EPS).contains(&u) {
        return None;
    }
    let p = portal
        .left
        .as_dvec3()
        .lerp(portal.right.as_dvec3(), u.clamp(0., 1.));
    Some((t.clamp(prev, 1.), p.as_vec3()))
}
