//! Pivot, connection and allowed movement of the selected joint. Drawn from
//! the authored values, so it is visible before the first Play.
use super::*;
use rnkit_game::scene::JointKind;

const LINE: Ink = Ink::srgb(1., 0.72, 0.36);

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens, node: &RenderNode) {
    use rnkit_game::bevy::color::Alpha;
    let player = e.player();
    let Some(state) = player.joint(node.id) else {
        return;
    };
    let j = *state.settings();
    let pivot = node.world.transform_point3(j.anchor);
    let target = j.target.and_then(|id| player.node(id));
    let other = target.map(|n| {
        let point = if j.kind.spans() {
            j.target_anchor
        } else {
            Vec3::ZERO
        };
        n.world.transform_point3(point)
    });
    let color = if state.broken() {
        Ink::srgb_u8(255, 103, 111)
    } else {
        LINE
    };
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
    if let Some(other) = other
        && !state.broken()
    {
        line(pivot, other, if j.kind.spans() { 2. } else { 1.2 }, 0.85);
    }
    let (_, rotation, _) = node.world.to_scale_rotation_translation();
    let flat = player
        .body(node.id)
        .is_some_and(|b| b.settings().space == rnkit_game::scene::BodySpace::Planar);
    let axis = if flat && j.kind == JointKind::Hinge {
        Vec3::Z
    } else {
        (rotation * j.axis).normalize_or(Vec3::Z)
    };
    // Keep the drawing readable at any zoom.
    let reach = e.rig.distance * 0.14;
    match j.kind {
        JointKind::Hinge => {
            // The arc opens from the middle of the object, which is 0 degrees.
            let toward = node.world.w_axis.truncate() - pivot;
            let start = (toward - axis * toward.dot(axis))
                .try_normalize()
                .unwrap_or_else(|| axis.any_orthonormal_vector());
            let side = axis.cross(start);
            let at = |degrees: f32| {
                let (sin, cos) = degrees.to_radians().sin_cos();
                pivot + (start * cos + side * sin) * reach
            };
            let (from, to) = if j.limited {
                (j.min, j.max)
            } else {
                (0., 360.)
            };
            let steps = (((to - from) / 6.).ceil() as usize).max(1);
            for i in 0..steps {
                let angle = |i: usize| from + (to - from) * i as f32 / steps as f32;
                line(at(angle(i)), at(angle(i + 1)), 1.8, 0.95);
            }
            if j.limited {
                line(pivot, at(from), 1.4, 0.7);
                line(pivot, at(to), 1.4, 0.7);
            }
            if !flat {
                line(
                    pivot - axis * reach * 0.5,
                    pivot + axis * reach * 0.5,
                    2.2,
                    1.,
                );
            }
        }
        JointKind::Slider => {
            let (from, to) = if j.limited {
                (j.min, j.max)
            } else {
                (-reach * 2., reach * 2.)
            };
            line(pivot + axis * from, pivot + axis * to, 2.2, 0.95);
            if j.limited {
                let cross = axis.any_orthonormal_vector() * reach * 0.18;
                for end in [from, to] {
                    let p = pivot + axis * end;
                    line(p - cross, p + cross, 2.2, 0.95);
                }
            }
        }
        _ => {}
    }
    for (point, radius) in [(Some(pivot), 5.), (other.filter(|_| j.kind.spans()), 4.)] {
        if let Some(p) = point.and_then(|p| lens.project(p)) {
            d.circle(p, radius + 1.6, Ink::srgb_u8(24, 26, 34));
            d.circle(p, radius, color);
            if j.kind == JointKind::Ball {
                d.circle(p, radius * 0.45, Ink::srgb_u8(24, 26, 34));
            }
        }
    }
}
