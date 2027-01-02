//! Light markers use the light's own color. The selected light also shows
//! where it ends, which decides both its look and its cost.
use super::*;
use rnkit_game::scene::{Light2D, Light3D, LightKind};
use std::f32::consts::TAU;

const DARK: Ink = Ink::srgba(0.06, 0.08, 0.11, 0.86);

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens) {
    let selected = e.selected();
    let flat = e.rig.mode == ViewMode::Planar;
    for (id, [r, g, b], p) in e.light_markers(lens) {
        let color = Ink::srgb_u8(r, g, b);
        if selected == Some(id) {
            if let Some(light) = e.player().light(id).filter(|_| !flat) {
                reach(d, e, lens, id, light, color);
            } else if let Some(light) = e.player().light_2d(id).filter(|_| flat) {
                reach_2d(d, e, lens, id, light, color);
            }
        }
        if !e.rig.contains(p) {
            continue;
        }
        d.circle(p, 10., DARK);
        d.circle(p, 3.6, color);
        for i in 0..8 {
            let ray = Vec2::from_angle(i as f32 * TAU / 8.);
            d.line(p + ray * 5.4, p + ray * 7.8, 1.4, color);
        }
    }
}

fn reach_2d(d: &mut Draw2D, e: &Editor, lens: SceneLens, id: NodeId, light: Light2D, color: Ink) {
    use rnkit_game::bevy::color::Alpha;
    let Some(node) = e.player().node(id) else {
        return;
    };
    let origin = node.world.w_axis.truncate();
    let middle = node.world.x_axis.truncate().truncate().to_angle();
    let full = light.cone >= 360.;
    let half = light.cone.to_radians() * 0.5;
    let at = |angle: f32| {
        let ray = Vec2::from_angle(middle + angle) * light.range;
        lens.project(origin + ray.extend(0.))
    };
    let color = color.with_alpha(0.8);
    for i in 0..64 {
        let angle = |i: i32| half * (i as f32 / 32. - 1.);
        if let (Some(a), Some(b)) = (at(angle(i)), at(angle(i + 1))) {
            d.line(a, b, 1.4, color);
        }
    }
    if let Some(p) = lens.project(origin).filter(|_| !full) {
        for angle in [-half, half] {
            if let Some(q) = at(angle) {
                d.line(p, q, 1.4, color);
            }
        }
    }
}

fn reach(d: &mut Draw2D, e: &Editor, lens: SceneLens, id: NodeId, light: Light3D, color: Ink) {
    use rnkit_game::bevy::color::Alpha;
    let Some(node) = e.player().node(id) else {
        return;
    };
    let (_, rotation, origin) = node.world.to_scale_rotation_translation();
    let size = d.size();
    let mut line = |a: Vec3, b: Vec3, width: f32, alpha: f32| {
        if let (Some(a), Some(b)) = (lens.project(a), lens.project(b))
            && a.max(b).min_element() >= 0.
            && a.min(b).cmple(size).all()
            && a.distance(b) < size.max_element() * 2.
        {
            d.line(a, b, width, color.with_alpha(alpha));
        }
    };
    let (x, y, forward) = (
        rotation * Vec3::X,
        rotation * Vec3::Y,
        rotation * Vec3::NEG_Z,
    );
    let mut rings = Vec::new();
    match light.kind {
        LightKind::Point => {
            let r = light.range;
            rings.push((origin, Vec3::X * r, Vec3::Z * r, 0.8));
            rings.push((origin, Vec3::X * r, Vec3::Y * r, 0.35));
            rings.push((origin, Vec3::Z * r, Vec3::Y * r, 0.35));
        }
        LightKind::Spot => {
            // Points on the edge of the cone, at the distance of the range.
            let (sin, cos) = (light.cone / 2.).to_radians().sin_cos();
            let (center, r) = (origin + forward * light.range * cos, light.range * sin);
            rings.push((center, x * r, y * r, 0.8));
            for side in [x, -x, y, -y] {
                line(origin, center + side * r, 1.4, 0.5);
            }
        }
        LightKind::Sun => {
            // Parallel rays. Their length has no meaning, keep it readable.
            let length = e.rig.distance * 0.35;
            for side in [Vec3::ZERO, x, -x, y, -y] {
                let start = origin + side * length * 0.16;
                line(start, start + forward * length, 1.6, 0.75);
            }
        }
    }
    for (center, u, v, alpha) in rings {
        let at = |i: usize| {
            let a = Vec2::from_angle(i as f32 * TAU / 64.);
            center + u * a.x + v * a.y
        };
        for i in 0..64 {
            line(at(i), at(i + 1), 1.4, alpha);
        }
    }
}
