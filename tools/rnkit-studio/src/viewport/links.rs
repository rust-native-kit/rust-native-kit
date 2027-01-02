//! Where the selected ladder or jump leads, and in which directions.
use super::*;
use rnkit_game::scene::{LinkKind, SceneLink};

const OPEN: Ink = Ink::srgb(0.45, 0.86, 0.72);
const CLOSED: Ink = Ink::srgb(0.6, 0.62, 0.68);

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens, node: &RenderNode) {
    let player = e.player();
    let link = player
        .instance()
        .entity(node.id)
        .and_then(|id| player.world().get::<SceneLink>(id));
    let Some(link) = link.map(|l| l.settings) else {
        return;
    };
    let Some(other) = link.to.and_then(|id| player.node(id)) else {
        return;
    };
    let [a, b] = [node, other].map(|n| n.world.w_axis.truncate());
    let color = if link.open { OPEN } else { CLOSED };
    let points: Vec<_> = (0..=24)
        .filter_map(|i| lens.project(link.point(a, b, i as f32 / 24.)))
        .collect();
    let size = d.size();
    let near = |p: Vec2| p.cmpgt(-size).all() && p.cmplt(size * 2.).all();
    for w in points.windows(2).filter(|w| near(w[0]) && near(w[1])) {
        d.line(w[0], w[1], 2., color);
    }
    // An arrow at each end that can be reached.
    let mut arrow = |from: Vec2, to: Vec2| {
        if let Some(way) = (to - from).try_normalize().filter(|_| near(to)) {
            for side in [-0.5_f32, 0.5] {
                d.line(to, to - Vec2::from_angle(side).rotate(way) * 11., 2., color);
            }
        }
    };
    if let [first, second, .., before, last] = points[..] {
        arrow(before, last);
        if link.both_ways {
            arrow(second, first);
        }
    }
    if link.kind == LinkKind::Climb
        && let (Some(p), Some(q)) = (lens.project(a), lens.project(b))
        && p.distance(q) < 1.
    {
        d.line(p - Vec2::X * 6., p + Vec2::X * 6., 2., color);
    }
}
