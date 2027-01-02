//! Editing guides use world distances, independent of the mesh scale.
//! These are direct sound ranges. A game's acoustic model may attenuate
//! further. No file I/O, decoding, playback or physics in this path.
use super::*;
use std::sync::LazyLock;

const SEGMENTS: usize = 96;
static CIRCLE: LazyLock<[Vec2; SEGMENTS]> =
    LazyLock::new(|| std::array::from_fn(|i| Vec2::from_angle(TAU * (i as f32 / SEGMENTS as f32))));

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens, node: &RenderNode) {
    let player = e.player();
    if player.decal(node.id).is_some() {
        decal(d, lens, node);
    }
    let probe = player.instance().entity(node.id);
    if probe.is_some_and(|id| {
        player
            .world()
            .get::<rnkit_game::scene::SceneProbe>(id)
            .is_some()
    }) {
        decal(d, lens, node);
    }
    let entity = player.instance().entity(node.id);
    let reverb = entity
        .and_then(|id| player.world().get::<rnkit_game::scene::SceneReverb>(id))
        .map(|room| (room.zone.radius, room.zone.fade));
    let sound = entity
        .and_then(|id| player.world().get::<rnkit_game::scene::SceneSoundZone>(id))
        .map(|sound| (sound.zone.radius, sound.zone.fade));
    for (radius, fade) in [reverb, sound].into_iter().flatten().filter(|z| z.0 > 0.) {
        // The same picture as a sound: full inside, gone at the dashed ring.
        let settings = SoundSettings {
            near: radius,
            far: radius + fade,
            ..SoundSettings::default()
        };
        ranges(d, lens, node.world.w_axis.truncate(), None, settings);
    }
    let Some(source) = player
        .instance()
        .entity(node.id)
        .and_then(|id| player.world().get::<SoundSource>(id))
    else {
        return;
    };
    if !source.settings.spatial {
        return;
    }
    let origin = node.world.w_axis.truncate();
    let listener = player
        .sound_listener()
        .and_then(|id| player.node(id))
        .filter(|n| n.visible && n.id != node.id)
        .map(|n| n.world.w_axis.truncate());
    ranges(d, lens, origin, listener, source.settings);
}

fn ranges(
    d: &mut Draw2D,
    lens: SceneLens,
    origin: Vec3,
    listener: Option<Vec3>,
    settings: SoundSettings,
) {
    let Some(center) = lens.project(origin) else {
        return;
    };
    let size = d.size();
    let color = Ink::srgb_u8(93, 218, 195);
    let secondary = Ink::srgb_u8(148, 185, 247);
    for (radius, dashed) in [(settings.near, false), (settings.far, true)] {
        if !radius.is_finite() || radius <= 0. {
            continue;
        }
        let ring = |d: &mut Draw2D, u: Vec3, v: Vec3, minor: bool| {
            let stroke = match (dashed, minor) {
                (false, false) => Ink::srgba_u8(93, 218, 195, 210),
                (false, true) => Ink::srgba_u8(93, 218, 195, 64),
                (true, false) => Ink::srgba_u8(148, 185, 247, 198),
                (true, true) => Ink::srgba_u8(148, 185, 247, 85),
            };
            let point = |p: Vec2| lens.project(origin + (u * p.x + v * p.y) * radius);
            let mut last = point(CIRCLE[SEGMENTS - 1]);
            for (i, &angle) in CIRCLE.iter().enumerate() {
                let next = point(angle);
                if (!dashed || i % 2 == 0)
                    && let (Some(a), Some(b)) = (last, next)
                    && a.max(b).min_element() >= 0.
                    && a.min(b).cmple(size).all()
                    && a.distance(b) < size.max_element() * 2.
                {
                    d.line(a, b, if minor { 1. } else { 1.55 }, stroke);
                }
                last = next;
            }
        };
        if matches!(lens, SceneLens::Spatial(_)) {
            ring(d, Vec3::X, Vec3::Y, true);
            ring(d, Vec3::Z, Vec3::Y, true);
            ring(d, Vec3::X, Vec3::Z, false);
        } else {
            ring(d, Vec3::X, Vec3::Y, false);
        }
    }
    if let Some(ear) = listener.and_then(|p| lens.project(p))
        && ear.cmpge(Vec2::ZERO).all()
        && ear.cmple(size).all()
        && (18. ..size.max_element() * 2.).contains(&ear.distance(center))
    {
        let dir = (center - ear).normalize();
        d.line(ear, center, 1.25, Ink::srgba_u8(134, 217, 206, 180));
        d.circle(ear, 6., Ink::srgb_u8(25, 44, 52));
        d.circle(ear, 4., color);
        d.line(ear + dir * 10., ear + dir * 15., 2., color);
    }
    // Same legend in both projections. Keep small editing surfaces unobstructed.
    if size.x >= 310. && size.y >= 190. {
        let p = vec2(12., size.y - 24.);
        d.rounded_rect(
            Rect::from_center_size(p + vec2(69., 0.), vec2(138., 24.)),
            6.,
            Ink::srgba_u8(20, 24, 32, 224),
        );
        d.line(p + vec2(10., 0.), p + vec2(28., 0.), 2., color);
        for i in 0..3 {
            let start = p + vec2(80. + i as f32 * 7., 0.);
            d.line(start, start + vec2(4., 0.), 2., secondary);
        }
        let white = Ink::srgb_u8(217, 226, 236);
        d.text("Near", p + vec2(49., 0.), 12., white);
        d.text("Far", p + vec2(116., 0.), 12., white);
    }
}

/// The box in which a decal finds surfaces, with its picture side on top, or
/// the room of a reflection probe.
fn decal(d: &mut Draw2D, lens: SceneLens, node: &RenderNode) {
    let corner = |i: usize| {
        let sign = |bit: usize| if i & bit == 0 { -0.5 } else { 0.5 };
        let p = vec3(sign(1), sign(2), sign(4));
        lens.project(node.world.transform_point3(p))
    };
    for a in 0..8usize {
        for bit in [1, 2, 4] {
            let b = a | bit;
            if a != b
                && let (Some(p), Some(q)) = (corner(a), corner(b))
            {
                let top = a & 2 != 0;
                let color = Ink::srgba(0.55, 0.85, 1., if top { 0.95 } else { 0.4 });
                d.line(p, q, if top { 2. } else { 1.2 }, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planar_radii_are_culled_outside_the_view_and_listener_is_optional() {
        let size = Vec2::splat(180.);
        let lens = SceneCamera::Planar {
            center: Vec2::ZERO,
            points_per_unit: 10.,
        }
        .lens(size)
        .unwrap();
        let mut d = Draw2D::new(size);
        let mut s = SoundSettings {
            near: 1.,
            far: 5.,
            spatial: true,
            ..Default::default()
        };
        ranges(&mut d, lens, Vec3::ZERO, None, s);
        assert_eq!(d.triangles(), SEGMENTS * 3);
        d.begin(size);
        s.far = 1e30;
        ranges(&mut d, lens, Vec3::ZERO, None, s);
        assert_eq!(d.triangles(), SEGMENTS * 2);
        d.begin(size);
        s.near = 0.;
        ranges(&mut d, lens, Vec3::ZERO, None, s);
        assert!(d.is_empty());
        ranges(&mut d, lens, Vec3::ZERO, Some(Vec3::X * 4.), s);
        assert!(d.triangles() > 0);
    }
}
