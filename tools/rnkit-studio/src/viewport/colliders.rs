//! Wire geometry for the active selection in Edit and Pause. This path never
//! creates a Rapier object or touches the game camera. Each segment projects
//! independently so geometry behind the eye does not span the viewport.
use super::*;
use std::sync::LazyLock;

const SEGMENTS: usize = 48;
static CIRCLE: LazyLock<[Vec2; SEGMENTS]> =
    LazyLock::new(|| std::array::from_fn(|i| Vec2::from_angle(TAU * i as f32 / SEGMENTS as f32)));

/// A body with all of its shapes, or the selected child collider alone.
pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens, n: &RenderNode) {
    for id in e.player().collider_nodes(n.id) {
        if id == n.id {
            shape(d, e, lens, n);
        } else if let Some(part) = e.player().node(id) {
            shape(d, e, lens, part);
        }
    }
}

/// Touching points of a paused game. The line grows with the force.
pub(super) fn contacts(d: &mut Draw2D, e: &Editor, lens: SceneLens, id: NodeId) {
    let rate = e.player().tick_rate().hz() as f32;
    for c in e.player().contacts(id) {
        let force = c.impulse * rate;
        let length = 0.2 + 0.15 * (1. + force).ln();
        let Some(p) = lens.project(c.point) else {
            continue;
        };
        if let Some(q) = lens.project(c.point + c.normal * length) {
            d.line(p, q, 4., Ink::srgba_u8(9, 14, 21, 190));
            d.line(p, q, 2., Ink::srgb_u8(255, 190, 84));
        }
        d.circle(p, 4.5, Ink::srgb_u8(9, 14, 21));
        d.circle(p, 3., Ink::srgb_u8(255, 190, 84));
    }
}

fn shape(d: &mut Draw2D, e: &Editor, lens: SceneLens, n: &RenderNode) {
    let Some(settings) = e.player().collider_settings(n.id) else {
        return;
    };
    if e.player().terrain(n.id).is_some() {
        // It collides exactly where it is drawn.
        return;
    }
    if e.player().has_tilemaps() && e.player().tile_layer(n.id).is_some() {
        if e.playback() == Playback::Paused || e.tile_panel().is_some_and(|p| p.outlines) {
            super::super::tiles::collision(d, e, lens, n);
        }
        return;
    }
    let s = &settings;
    let flat = s.space == BodySpace::Planar;
    let axes = [
        n.world.x_axis.truncate(),
        n.world.y_axis.truncate(),
        n.world.z_axis.truncate(),
    ];
    let scale = vec3(axes[0].length(), axes[1].length(), axes[2].length());
    let axes = axes.map(Vec3::normalize_or_zero);
    // Refit from the current matrix so dragging scale handles gives immediate
    // feedback even with the simulation stopped. Signs are in the basis.
    let geometry = ColliderGeometry::fit_with_model(
        s,
        n.primitive.map(|p| p.shape),
        e.player().sprite(n.id),
        e.player().model(n.id),
        scale,
    );
    let broken = e.player().body(n.id).is_some_and(|b| b.issue().is_some());
    let color = if broken {
        Ink::srgb_u8(255, 103, 111)
    } else if s.sensor {
        Ink::srgb_u8(204, 150, 255)
    } else {
        Ink::srgb_u8(100, 235, 188)
    };
    if let Some(mesh) = e.player().collision_mesh(n.id)
        && matches!(geometry.shape, BodyShape::Hull | BodyShape::Mesh)
    {
        let points: Vec<_> = mesh
            .points
            .iter()
            .map(|p| lens.project(n.world.transform_point3(*p)))
            .collect();
        if geometry.shape == BodyShape::Hull {
            let outline = hull(points.into_iter().flatten().collect());
            hollow(d, &outline, 2.5, Ink::srgba_u8(9, 14, 21, 165));
            hollow(d, &outline, 1.3, color);
            return;
        }
        // Each edge once. Large meshes show a sample instead of a solid block.
        let step = (mesh.triangles.len() / 1500).max(1);
        for t in mesh.triangles.iter().step_by(step) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if (a < b || step > 1)
                    && let (Some(a), Some(b)) = (points[a as usize], points[b as usize])
                    && a.distance(b) < d.size().max_element() * 2.
                {
                    d.line(a, b, 1., color);
                }
            }
        }
        return;
    }
    let project = |p: Vec3| {
        let v = geometry.center + p;
        lens.project(n.world.w_axis.truncate() + axes[0] * v.x + axes[1] * v.y + axes[2] * v.z)
    };
    let mut segment = |a: Vec3, b: Vec3| {
        if let (Some(a), Some(b)) = (project(a), project(b))
            && a.distance_squared(b) > 0.001
        {
            d.line(a, b, 2.5, Ink::srgba_u8(9, 14, 21, 165));
            d.line(a, b, 1.3, color);
        }
    };
    edges(geometry, flat, &mut segment);
}

fn edges(g: ColliderGeometry, flat: bool, line: &mut impl FnMut(Vec3, Vec3)) {
    let half = g.size * 0.5;
    if matches!(g.shape, BodyShape::Box | BodyShape::Auto) {
        let signs = if flat { 1 } else { 2 };
        for z in 0..signs {
            let h = if z == 0 { -half.z } else { half.z };
            for sign in [-1., 1.] {
                line(
                    vec3(-half.x, half.y * sign, h),
                    vec3(half.x, half.y * sign, h),
                );
                line(
                    vec3(half.x * sign, -half.y, h),
                    vec3(half.x * sign, half.y, h),
                );
            }
        }
        if !flat {
            for x in [-half.x, half.x] {
                for y in [-half.y, half.y] {
                    line(vec3(x, y, -half.z), vec3(x, y, half.z));
                }
            }
        }
        return;
    }
    let r = half.x;
    let h = (half.y - r).max(0.);
    let mut arc = |center: Vec3, x: Vec3, y: Vec3, start: usize, count: usize| {
        let point = |i: usize| {
            let p = CIRCLE[i % SEGMENTS] * r;
            center + x * p.x + y * p.y
        };
        for i in start..start + count {
            line(point(i), point(i + 1));
        }
    };
    let axes = if flat {
        &[Vec3::X][..]
    } else {
        &[Vec3::X, Vec3::Z][..]
    };
    for &x in axes {
        arc(h * Vec3::Y, x, Vec3::Y, 0, SEGMENTS / 2);
        arc(-h * Vec3::Y, x, Vec3::Y, SEGMENTS / 2, SEGMENTS / 2);
    }
    if !flat {
        arc(h * Vec3::Y, Vec3::X, Vec3::Z, 0, SEGMENTS);
        if h > 0. {
            arc(-h * Vec3::Y, Vec3::X, Vec3::Z, 0, SEGMENTS);
        }
    }
    if h > 0. {
        for &x in axes {
            for dx in [-r, r] {
                line(x * dx - h * Vec3::Y, x * dx + h * Vec3::Y);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_wire_uses_the_same_full_extents_as_simulation() {
        for flat in [true, false] {
            for shape in [BodyShape::Ball, BodyShape::Box, BodyShape::Capsule] {
                let s = Body {
                    space: if flat {
                        BodySpace::Planar
                    } else {
                        BodySpace::Spatial
                    },
                    shape,
                    size: vec3(2., 5., 3.),
                    ..Default::default()
                };
                let g = ColliderGeometry::fit(&s, None, None, Vec3::ONE);
                let mut max = Vec3::splat(f32::MIN);
                let mut min = Vec3::splat(f32::MAX);
                let mut count = 0;
                edges(g, flat, &mut |a, b| {
                    count += 1;
                    max = max.max(a).max(b);
                    min = min.min(a).min(b);
                });
                assert!(count > 0);
                assert!(max.abs_diff_eq(g.size * 0.5, 1e-5));
                assert!(min.abs_diff_eq(-g.size * 0.5, 1e-5));
            }
        }
    }
}
