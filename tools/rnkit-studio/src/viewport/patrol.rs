//! Guides are editor-only and use the same lens and positions as picking.
use super::*;
use rnkit_game::navigation::NavError;

fn point(e: &Editor, lens: SceneLens, id: NodeId) -> Option<Vec2> {
    let node = e.player().node(id).filter(|n| n.visible)?;
    lens.project(node.world.w_axis.truncate())
}

fn segment(d: &mut Draw2D, a: Vec2, b: Vec2, color: Ink) {
    let delta = b - a;
    let length = delta.length();
    if !length.is_finite()
        || !(1. ..=1e6).contains(&length)
        || a.max(b).cmplt(Vec2::ZERO).any()
        || a.min(b).cmpgt(d.size()).any()
    {
        return;
    }
    let outer = Ink::srgba_u8(13, 22, 31, 185);
    d.line(a, b, 4., outer);
    d.line(a, b, 1.75, color);
    if length >= 45. {
        let dir = delta / length;
        let head = (a + b) * 0.5 + dir * 4.;
        for side in [-1., 1.] {
            let wing = head - dir * 7. + dir.perp() * (side * 4.);
            d.line(wing, head, 2.5, color);
        }
    }
}

enum Problem {
    Tile(TilePathError),
    Floor(FloorPathError),
}

fn draw_legs<'a>(
    d: &mut Draw2D,
    e: &Editor,
    lens: SceneLens,
    actor: NodeId,
    legs: impl Iterator<Item = (NodeId, NodeId, std::result::Result<Polyline<'a>, Problem>)>,
) {
    let mut show_issue = true;
    for (from, to, path) in legs {
        let (Some(start), Some(end)) = (point(e, lens, from), point(e, lens, to)) else {
            continue;
        };
        let line = match path {
            Ok(line) => line,
            Err(reason) => {
                blocked(d, e, lens, start, end, show_issue.then_some(reason));
                show_issue = false;
                continue;
            }
        };
        let color = if from == actor {
            Ink::srgb_u8(126, 177, 240)
        } else {
            Ink::srgb_u8(95, 221, 193)
        };
        let mut previous = None;
        for index in 0..line.len() {
            let p = lens.project(line.at(index));
            if let (Some(a), Some(b)) = (previous, p) {
                segment(d, a, b, color);
                if index + 1 < line.len() && e.rig.contains(b) {
                    d.circle(b, 3.5, Ink::srgb_u8(18, 32, 42));
                    d.circle(b, 2., color);
                }
            }
            previous = p;
        }
    }
}

enum Polyline<'a> {
    Flat(&'a [Vec2], f32),
    Spatial(&'a [Vec3]),
}
impl Polyline<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Flat(points, _) => points.len(),
            Self::Spatial(points) => points.len(),
        }
    }
    fn at(&self, index: usize) -> Vec3 {
        match self {
            Self::Flat(points, z) => points[index].extend(*z),
            Self::Spatial(points) => points[index],
        }
    }
}

// Leave room for transform arrows, waypoint numbers and the orientation
// control. Never pin an offscreen error to an unrelated visible location.
fn label_position(
    area: Rect,
    anchor: Vec2,
    half: Vec2,
    free: impl Fn(Vec2) -> bool,
) -> Option<Vec2> {
    if !anchor.is_finite() || !anchor.cmpge(area.min).all() || !anchor.cmple(area.max).all() {
        return None;
    }
    let inset = half + Vec2::splat(5.);
    let lo = area.min + inset;
    let hi = area.max - inset;
    if lo.cmpgt(hi).any() {
        return None;
    }
    for gap in [20., 48., 98.] {
        for side in [Vec2::NEG_Y, Vec2::Y, Vec2::NEG_X, Vec2::X] {
            let center = (anchor + side * (half + Vec2::splat(gap))).clamp(lo, hi);
            if ((center - anchor).abs() - half).max_element() >= 16. && free(center) {
                return Some(center);
            }
        }
    }
    None
}
fn available(bounds: Rect, point: Vec2, radius: f32) -> bool {
    point.distance_squared(point.clamp(bounds.min, bounds.max)) > radius * radius
}

fn blocked(
    d: &mut Draw2D,
    e: &Editor,
    lens: SceneLens,
    start: Vec2,
    end: Vec2,
    error: Option<Problem>,
) {
    let delta = end - start;
    let distance = delta.length();
    if !distance.is_finite() || distance > 1e6 {
        return;
    }
    let alert = Ink::srgb_u8(254, 135, 107);
    let dark = Ink::srgb_u8(55, 33, 39);
    let pieces = (distance / 13.).ceil().clamp(1., 80.);
    let stride = delta / pieces;
    for i in 0..pieces as usize {
        let p = start + stride * i as f32;
        d.line(p, p + stride * 0.48, 2., alert);
    }
    // A single blocked stop also blocks the outgoing segment. Keep the
    // caption on the same first problem the inspector reports.
    let Some(error) = error else {
        return;
    };
    let (anchor, reason) = match error {
        Problem::Tile(error) => match error {
            TilePathError::Grid(GridError::GoalBlocked) => (end, "Goal blocked"),
            TilePathError::Grid(GridError::StartBlocked) => (start, "Start blocked"),
            TilePathError::Grid(GridError::Unreachable) => ((start + end) * 0.5, "No path"),
            TilePathError::AreaLimit => ((start + end) * 0.5, "Too far"),
            TilePathError::Grid(GridError::VisitLimit { .. }) => {
                ((start + end) * 0.5, "Search limit")
            }
            _ => ((start + end) * 0.5, "Check path"),
        },
        Problem::Floor(error) => match error {
            FloorPathError::Navigation(NavError::StartOutside) => (start, "Start blocked"),
            FloorPathError::Navigation(NavError::GoalOutside) => (end, "Goal blocked"),
            FloorPathError::Navigation(NavError::NoRoute) => ((start + end) * 0.5, "No passage"),
            FloorPathError::Navigation(NavError::VisitLimit) => {
                ((start + end) * 0.5, "Search limit")
            }
            FloorPathError::Navigation(NavError::NoWalkableFaces) => {
                ((start + end) * 0.5, "No space")
            }
            _ => ((start + end) * 0.5, "Check floor"),
        },
    };
    let size = vec2(28. + reason.len() as f32 * 6.5, 22.);
    let area = e
        .rig
        .frame()
        .map_or(Rect::from_corners(Vec2::ZERO, d.size()), |f| f.safe_area());
    let pivot = e.selected().and_then(|id| point(e, lens, id));
    let radius = match e.tool {
        Tool::Orbit | Tool::Pan => 16.,
        _ => 94.,
    };
    let corners = e
        .active_route()
        .map(|id| e.player().waypoints(id))
        .unwrap_or_default();
    let free = |center| {
        let bounds = Rect::from_center_size(center, size);
        pivot.is_none_or(|p| available(bounds, p, radius))
            && (!e.rig.shows_orientation() || available(bounds, e.rig.orientation_center(), 53.))
            && corners
                .iter()
                .step_by(corners.len().div_ceil(64).max(1))
                .all(|&id| point(e, lens, id).is_none_or(|p| available(bounds, p, 16.)))
    };
    if let Some(center) = label_position(area, anchor, size * 0.5, free) {
        let edge = anchor.clamp(center - size * 0.5, center + size * 0.5);
        let forward = (edge - anchor).normalize_or_zero();
        if anchor.distance(edge) > 36. {
            d.line(anchor + forward * 14., edge, 1.25, alert);
            d.circle(anchor + forward * 14., 2.5, alert);
        }
        d.rounded_rect(Rect::from_center_size(center, size), 6., dark);
        let dot = center + vec2(11. - size.x * 0.5, 0.);
        d.circle(dot, 3., alert);
        d.text_ref(reason, center + vec2(6., 0.), 11., alert);
    }
}

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens) {
    let Some(id) = e.selected() else { return };
    let patrol = e.player().patrol(id).map(|a| a.settings());
    let source = point(e, lens, id);
    if let (Some(start), Some(target)) = (
        source,
        patrol
            .and_then(|p| p.target)
            .and_then(|t| point(e, lens, t)),
    ) {
        let gold = Ink::srgb_u8(248, 175, 91);
        segment(d, start, target, gold);
        if e.rig.contains(target) {
            d.circle(target, 6., gold);
            d.circle(target, 3., Ink::srgb_u8(29, 34, 45));
        }
    }
    let Some(group) = e.active_route() else {
        return;
    };
    let stops = e.player().waypoints(group);
    let mint = Ink::srgb_u8(95, 221, 193);
    let dark = Ink::srgb_u8(18, 32, 42);
    let bright = Ink::srgb_u8(242, 250, 249);
    let guide = e.patrol_preview();
    let floor = e.floor_preview();
    let issue = guide
        .as_deref()
        .and_then(|g| g.problem())
        .map(|(id, _)| id)
        .or_else(|| floor.as_deref().and_then(|g| g.problem()).map(|(id, _)| id));
    if let Some(guide) = guide {
        let z = e
            .player()
            .node(guide.actor)
            .map_or(0., |n| n.world.w_axis.z);
        let legs = guide.legs.iter().map(|leg| {
            (
                leg.from,
                leg.to,
                leg.path
                    .as_ref()
                    .map(|v| Polyline::Flat(&v.points, z))
                    .map_err(|e| Problem::Tile(*e)),
            )
        });
        draw_legs(d, e, lens, guide.actor, legs);
    } else if let Some(guide) = floor {
        // Draw only the traversable outline, never internal triangle seams.
        if let Some(edges) = &guide.boundary {
            let ink = Ink::srgba_u8(107, 227, 205, 155);
            for &[a, b] in edges {
                if let (Some(start), Some(end)) = (lens.project(a), lens.project(b))
                    && start.distance_squared(end) < 1e12
                    && start.max(end).cmpge(Vec2::ZERO).all()
                    && start.min(end).cmple(d.size()).all()
                {
                    d.line(start, end, 2.75, Ink::srgba_u8(10, 28, 39, 100));
                    d.line(start, end, 1.25, ink);
                }
            }
        }
        let legs = guide.legs.iter().map(|leg| {
            (
                leg.from,
                leg.to,
                leg.path
                    .as_ref()
                    .map(|v| Polyline::Spatial(&v.points))
                    .map_err(|e| Problem::Floor(*e)),
            )
        });
        draw_legs(d, e, lens, guide.actor, legs);
    } else {
        if let Some(start) = source.filter(|_| patrol.is_some())
            && let Some(first) = stops.first().and_then(|&k| point(e, lens, k))
        {
            segment(d, start, first, Ink::srgb_u8(126, 177, 240));
        }
        let mut last = None;
        for &k in stops {
            let current = point(e, lens, k);
            if let (Some(a), Some(b)) = (last, current) {
                segment(d, a, b, mint);
            }
            last = current;
        }
        if stops.len() > 2
            && patrol.is_some_and(|p| p.mode == TravelMode::Loop)
            && let (Some(a), Some(b)) = (last, point(e, lens, stops[0]))
        {
            segment(d, a, b, mint);
        }
    }
    // Keep text entity counts bounded even for thousands of authored stops.
    let mut captions = 0;
    for (index, &k) in stops.iter().enumerate() {
        let Some(at) = point(e, lens, k).filter(|&p| e.rig.contains(p)) else {
            continue;
        };
        let mint = if issue == Some(k) {
            Ink::srgb_u8(254, 135, 107)
        } else {
            mint
        };
        if k == id {
            // Leave room for the selected waypoint's transform handles.
            let label = at + vec2(-14., 18.);
            if e.rig.contains(label) {
                d.text_ref(&(index + 1).to_string(), label, 12., bright);
            }
            continue;
        }
        if captions >= 64 || (stops.len() > 128 && index % stops.len().div_ceil(64) != 0) {
            d.rect(Rect::from_center_size(at, Vec2::splat(5.)), mint);
            continue;
        }
        captions += 1;
        let width = match index + 1 {
            0..=9 => 20.,
            10..=99 => 24.,
            100..=999 => 30.,
            _ => 36.,
        };
        let size = vec2(width, 20.);
        d.rounded_rect(Rect::from_center_size(at, size), 10., mint);
        d.rounded_rect(Rect::from_center_size(at, size - Vec2::splat(3.)), 9., dark);
        d.text_ref(&(index + 1).to_string(), at, 12., bright);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warnings_avoid_the_selected_gizmo_and_stay_in_the_camera() {
        let view = Rect::from_corners(vec2(0., 20.), vec2(590., 344.));
        let half = vec2(56., 11.);
        for anchor in [
            vec2(197., 108.),
            vec2(585., 322.),
            vec2(5., 22.),
            vec2(580., 35.),
            vec2(295., 182.),
        ] {
            let free = |center| available(Rect::from_center_size(center, half * 2.), anchor, 94.);
            let center = label_position(view, anchor, half, free).unwrap();
            assert!((center - half).cmpge(view.min).all() && (center + half).cmple(view.max).all());
            assert!(free(center));
        }
        assert_eq!(label_position(view, vec2(-1., 20.), half, |_| true), None);
        assert_eq!(
            label_position(view, vec2(200., 200.), half, |_| false),
            None
        );
    }
}
