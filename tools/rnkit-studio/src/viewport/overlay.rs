//! Viewport-only helpers. Selection follows projected geometry rather than
//! the eight corners of a box for every shape.
use super::*;
#[path = "colliders.rs"]
mod colliders;
#[path = "guides.rs"]
mod guides;
use std::f32::consts::TAU;

fn axis_color(v: Vec3) -> Ink {
    if v.x != 0. {
        Ink::srgb_u8(251, 119, 129)
    } else if v.y != 0. {
        Ink::srgb_u8(149, 214, 117)
    } else {
        Ink::srgb_u8(112, 171, 255)
    }
}
fn hollow(d: &mut Draw2D, points: &[Vec2], width: f32, color: Ink) {
    if points.len() < 2 {
        return;
    }
    for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
        if a.distance(b) < d.size().max_element() * 8. {
            d.line(a, b, width, color);
        }
    }
}
fn hull(mut p: Vec<Vec2>) -> Vec<Vec2> {
    p.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let mut result = Vec::<Vec2>::with_capacity(p.len() + 2);
    for _ in 0..2 {
        let begin = result.len();
        for &c in &p {
            while result.len() >= begin + 2 {
                let n = result.len();
                let (a, b) = (result[n - 2], result[n - 1]);
                if (b - a).perp_dot(c - b) > 0. {
                    break;
                }
                result.pop();
            }
            result.push(c);
        }
        result.pop();
        p.reverse();
    }
    result
}
fn silhouette(e: &Editor, lens: SceneLens, n: &RenderNode, shape: Shape) -> Vec<Vec2> {
    let flat = e.rig.mode == ViewMode::Planar;
    let mut points = Vec::with_capacity(96);
    let mut add = |p| {
        if let Some(screen) = lens.project(n.world.transform_point3(p)) {
            points.push(screen);
        }
    };
    let circle = |i: usize| Vec2::from_angle(i as f32 * TAU / 64.);
    if shape == Shape::Disc || flat && shape == Shape::Sphere {
        for i in 0..64 {
            add((circle(i) * 0.5).extend(0.));
        }
    } else if shape == Shape::Sphere {
        let eye = n
            .world
            .inverse()
            .transform_point3(e.rig.center + e.rig.direction() * e.rig.distance);
        if eye.length_squared() <= 0.25 || !eye.is_finite() {
            return Vec::new();
        }
        let normal = eye.normalize();
        let u = normal.any_orthonormal_vector();
        let v = normal.cross(u);
        let center = eye * (0.25 / eye.length_squared());
        let radius = (0.25 - center.length_squared()).max(0.).sqrt();
        for i in 0..64 {
            let c = circle(i);
            add(center + (u * c.x + v * c.y) * radius);
        }
    } else if shape == Shape::Cylinder && !flat {
        for i in 0..64 {
            let c = circle(i) * 0.5;
            add(vec3(c.x, -0.5, c.y));
            add(vec3(c.x, 0.5, c.y));
        }
    } else {
        for x in [-0.5, 0.5] {
            for y in [-0.5, 0.5] {
                if flat || shape == Shape::Rectangle {
                    add(vec3(x, y, 0.));
                } else {
                    add(vec3(x, y, -0.5));
                    add(vec3(x, y, 0.5));
                }
            }
        }
    }
    hull(points)
}
fn outline(d: &mut Draw2D, e: &Editor, lens: SceneLens, n: &RenderNode) {
    let Some(p) = n.primitive else {
        return;
    };
    let mut points = silhouette(e, lens, n, p.shape);
    if points.len() < 3 {
        return;
    }
    let center = points.iter().copied().sum::<Vec2>() / points.len() as f32;
    for pt in &mut points {
        *pt += (*pt - center).normalize_or_zero() * 1.4;
    }
    hollow(d, &points, 3.1, Ink::srgba_u8(22, 19, 16, 170));
    hollow(d, &points, 1.65, Ink::srgb_u8(255, 177, 79));
}
fn rotation(d: &mut Draw2D, e: &Editor) {
    use rnkit_game::bevy::color::Alpha;
    let rings: Vec<_> = e.rings().collect();
    for front in [false, true] {
        for ring in &rings {
            let mut iter = ring.points();
            let Some((mut a, _)) = iter.next() else {
                continue;
            };
            let color = axis_color(ring.axis);
            for (b, depth) in iter {
                if (depth >= 0.) == front {
                    d.line(
                        a,
                        b,
                        if front { 2.6 } else { 1.6 },
                        if front { color } else { color.with_alpha(0.45) },
                    );
                }
                a = b;
            }
        }
    }
}
/// The other end of a tween, as an outline and the way there.
fn travel(d: &mut Draw2D, e: &Editor, lens: SceneLens, n: &RenderNode) {
    let Some(tween) = e.player().tween(n.id) else {
        return;
    };
    let Ok(local) = e.player().local(n.id) else {
        return;
    };
    // The parent's matrix, from this node's own world and local pose.
    let parent = n.world * local.matrix().inverse();
    let at = |progress: f32| parent * tween.settings().pose(local, progress).matrix();
    let color = Ink::srgba_u8(122, 190, 255, 190);
    let end = RenderNode {
        world: at(1.),
        ..*n
    };
    if let Some(primitive) = n.primitive {
        let points = silhouette(e, lens, &end, primitive.shape);
        hollow(d, &points, 1.4, color);
    }
    let point = |i: usize| lens.project(at(i as f32 / 12.).w_axis.truncate());
    for i in 0..12 {
        if i % 2 == 0
            && let (Some(a), Some(b)) = (point(i), point(i + 1))
        {
            d.line(a, b, 1.6, color);
        }
    }
    if let Some(p) = point(12) {
        d.circle(p, 3.2, color);
    }
}
fn origin(d: &mut Draw2D, p: Vec2) {
    d.circle(p, 6., Ink::srgb_u8(22, 25, 33));
    d.circle(p, 4.5, Ink::srgb_u8(249, 243, 225));
    d.circle(p, 2.7, Ink::srgb_u8(66, 70, 80));
}
pub(super) fn paused_collider(d: &mut Draw2D, e: &Editor, lens: SceneLens) {
    if let Some(node) = e
        .selected()
        .and_then(|id| e.player().node(id))
        .filter(|n| n.visible)
    {
        colliders::draw(d, e, lens, node);
        colliders::contacts(d, e, lens, node.id);
    }
}

pub(super) fn selection(d: &mut Draw2D, e: &Editor, lens: SceneLens, n: &RenderNode) {
    use rnkit_game::bevy::color::Alpha;
    let Some(p) = lens.project(n.world.w_axis.truncate()) else {
        return;
    };
    guides::draw(d, e, lens, n);
    travel(d, e, lens, n);
    let footprint = match lens {
        SceneLens::Planar(_) => e.player().planar_node(n.id),
        SceneLens::Spatial(_) => e.player().spatial_node(n.id),
    };
    outline(d, e, lens, footprint.as_ref().unwrap_or(n));
    colliders::draw(d, e, lens, n);
    if let Some(state) = e.transform_status() {
        if let Some(axis) = state.axis {
            let mut direction = axis.unit();
            if state.local {
                direction = n.world.transform_vector3(direction).normalize_or_zero();
            }
            if let Some(q) = lens.project(n.world.w_axis.truncate() + direction * 0.1) {
                let delta = (q - p).normalize_or_zero() * d.size().length();
                d.line(
                    p - delta,
                    p + delta,
                    1.2,
                    axis_color(axis.unit()).with_alpha(0.9),
                );
            }
        }
        let delta = state.pointer - p;
        let u = delta.normalize_or_zero();
        for i in 0..((delta.length() / 10.).min(256.) as usize) {
            let a = p + u * i as f32 * 10.;
            d.line(a, a + u * 4.5, 1.3, Ink::srgb_u8(242, 244, 250));
        }
        origin(d, p);
        return;
    }
    if let Some(handles) = e.rect_handles() {
        let col = Ink::srgb_u8(122, 190, 255);
        let points = [
            handles[0].point,
            handles[2].point,
            handles[4].point,
            handles[6].point,
        ];
        hollow(d, &points, 1.7, col);
        d.line(handles[1].point, handles[8].point, 1.5, col);
        for h in handles {
            d.circle(h.point, 5., Ink::srgb_u8(27, 38, 50));
            if h.rotation {
                d.circle(h.point, 4., col);
            } else {
                d.rect(Rect::from_center_size(h.point, Vec2::splat(7.)), col);
            }
        }
        origin(d, p);
        return;
    }
    if matches!(e.tool, Tool::Rotate | Tool::Transform) {
        rotation(d, e);
    }
    if e.tool != Tool::Rotate {
        for plane in e.planes() {
            let color = axis_color(plane.normal);
            d.polygon(&plane.corners, color.with_alpha(0.52));
            hollow(d, &plane.corners, 1.15, color);
        }
        for (axis, a, b) in e.gizmo() {
            let color = axis_color(axis);
            let u = (b - a).normalize_or_zero();
            let v = u.perp();
            let tail = a + u * 5.;
            let base = b - u * 10.;
            d.line(tail, base, 4.6, Ink::srgba_u8(10, 13, 19, 172));
            d.line(tail, base, 2.6, color);
            if e.tool == Tool::Transform {
                let c = a.lerp(b, 0.56);
                d.rect(
                    Rect::from_center_size(c, Vec2::splat(12.)),
                    Ink::srgb_u8(20, 25, 32),
                );
                d.rect(Rect::from_center_size(c, Vec2::splat(10.)), color);
            }
            if e.tool == Tool::Scale {
                let x = u * 5.7;
                let y = v * 5.7;
                let c = b - x;
                let points = [c - x - y, c + x - y, c + x + y, c - x + y];
                d.polygon(&points, color);
                hollow(d, &points, 1., Ink::srgb_u8(25, 30, 39));
            } else {
                let points = [b + u * 4., base + v * 5.8, base - v * 5.8];
                d.polygon(&points, color);
                hollow(d, &points, 0.9, Ink::srgb_u8(25, 30, 39));
            }
        }
    }
    origin(d, p);
}
/// Draw the matte last so geometry, grid lines and editing handles stay
/// inside the same area used for picking. No extra render target is needed.
pub(super) fn screen(d: &mut Draw2D, e: &Editor) {
    let Some(frame) = e.rig.frame() else { return };
    for band in frame.margins() {
        d.rect(band, Ink::srgb_u8(17, 19, 25));
    }
    let area = frame.bounds();
    if !e.rig.screen.guides || area.size().min_element() < 24. {
        return;
    }
    let guide = Ink::srgba_u8(198, 214, 235, 56);
    for fraction in [1. / 3., 2. / 3.] {
        let p = area.min + area.size() * fraction;
        d.line(vec2(p.x, area.min.y), vec2(p.x, area.max.y), 1., guide);
        d.line(vec2(area.min.x, p.y), vec2(area.max.x, p.y), 1., guide);
    }
    let safe = frame.safe_area();
    let inset = safe.min != area.min || safe.max != area.max;
    let tint = if inset {
        Ink::srgba_u8(94, 220, 190, 210)
    } else {
        Ink::srgba_u8(147, 191, 255, 184)
    };
    let bar = Ink::srgba_u8(108, 222, 194, 82);
    let offset = Vec2::splat(1.);
    let start = safe.min + offset;
    let end = safe.max - offset;
    if inset {
        if safe.min.y > area.min.y {
            d.line(start, vec2(end.x, start.y), 1., bar);
        }
        if safe.max.y < area.max.y {
            d.line(vec2(start.x, end.y), end, 1., bar);
        }
        if safe.min.x > area.min.x {
            d.line(start, vec2(start.x, end.y), 1., bar);
        }
        if safe.max.x < area.max.x {
            d.line(vec2(end.x, start.y), end, 1., bar);
        }
    }
    let length = (safe.size().min_element() * 0.08).min(13.);
    for (x, dx) in [(start.x, length), (end.x, -length)] {
        for (y, dy) in [(start.y, length), (end.y, -length)] {
            let p = vec2(x, y);
            d.line(p, p + vec2(dx, 0.), 1.5, tint);
            d.line(p, p + vec2(0., dy), 1.5, tint);
        }
    }
}

pub(super) fn orientation(d: &mut Draw2D, e: &Editor) {
    use rnkit_game::bevy::color::Alpha;
    if !e.rig.shows_orientation() {
        return;
    }
    let center = e.rig.orientation_center();
    let axes = e.rig.orientation();
    let shadow = Ink::srgb_u8(22, 25, 32);
    d.circle(center, 47., Ink::srgba_u8(18, 21, 29, 96));
    for (axis, p, _) in axes {
        let positive = axis.max_element() > 0.;
        let c = axis_color(axis);
        d.line(
            center,
            p,
            if positive { 2.2 } else { 1.45 },
            if positive { c } else { c.with_alpha(0.5) },
        );
    }
    d.circle(center, 3., Ink::srgb_u8(200, 206, 220));
    for (axis, p, depth) in axes {
        let c = axis_color(axis);
        if axis.max_element() <= 0. {
            d.circle(p, 5.7, c.with_alpha(0.68));
            d.circle(p, 4., shadow);
            if depth > 0.97 {
                d.line(p - Vec2::X * 2.5, p + Vec2::X * 2.5, 1., c);
            }
            continue;
        }
        d.circle(p, 10.1, shadow);
        d.circle(p, 9., c);
        let line = |d: &mut Draw2D, x1, y1, x2, y2| {
            d.line(p + vec2(x1, y1), p + vec2(x2, y2), 1.7, shadow)
        };
        if axis == Vec3::X {
            line(d, -3., -4., 3., 4.);
            line(d, 3., -4., -3., 4.);
        } else if axis == Vec3::Y {
            line(d, -3., -4., 0., 0.);
            line(d, 3., -4., 0., 0.);
            line(d, 0., 0., 0., 4.);
        } else {
            line(d, -3.5, -3.5, 3.5, -3.5);
            line(d, 3., -3.5, -3., 3.5);
            line(d, -3.5, 3.5, 3.5, 3.5);
        }
    }
}
