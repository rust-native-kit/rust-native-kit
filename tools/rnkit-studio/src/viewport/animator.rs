//! The animation rules as a small map. During play it shows which state is
//! active, how far a fade is, and the values the rules are waiting for.
use super::*;
use rnkit_game::scene::AnimatorGraph;

const CELL: Vec2 = vec2(92., 44.);
const PILL: Vec2 = vec2(76., 22.);

pub(super) fn draw(d: &mut Draw2D, e: &Editor, id: NodeId) {
    let Some(actor) = e.player().animator(id) else {
        return;
    };
    let graph: &AnimatorGraph = actor.settings();
    let n = graph.states.len();
    let live = e.playback() != Playback::Editing;
    // Large graphs are easier to read as the list in the inspector.
    if n == 0 || n > 16 {
        return;
    }
    let columns = ((n as f32).sqrt().ceil() as usize).max(2).min(n);
    let rows = n.div_ceil(columns);
    let values: Vec<_> = if live {
        actor.values().collect()
    } else {
        Vec::new()
    };
    let size = vec2(
        columns as f32 * CELL.x + 14.,
        rows as f32 * CELL.y + 12. + values.len().min(4) as f32 * 14.,
    );
    if size.x > d.width() * 0.6 || size.y > d.height() * 0.6 {
        return;
    }
    let corner = vec2(10., d.height() - size.y - 10.);
    let rect = Rect::from_corners(corner, corner + size);
    d.rounded_rect(rect, 7., Ink::srgba_u8(15, 18, 25, 214));
    let place = |i: usize| {
        corner + vec2(7., 6.) + CELL * vec2((i % columns) as f32 + 0.5, (i / columns) as f32 + 0.5)
    };
    let current = graph.state(actor.state());
    for t in &graph.transitions {
        let Some(to) = graph.state(&t.to) else {
            continue;
        };
        let color = Ink::srgba_u8(130, 142, 166, 170);
        let Some(from) = graph.state(&t.from) else {
            // From anywhere: a short arrow into the state.
            let tip = place(to) - vec2(0., PILL.y * 0.5);
            arrow(d, tip - vec2(0., 9.), tip, color);
            continue;
        };
        let (a, b) = (place(from), place(to));
        let way = (b - a).normalize_or_zero();
        // Both directions stay apart.
        let side = way.perp() * 4.;
        let edge = |way: Vec2| {
            let reach = (PILL * 0.5 + 1.) / way.abs().max(Vec2::splat(1e-4));
            way * reach.min_element()
        };
        arrow(d, a + side + edge(way), b + side - edge(way), color);
    }
    for (i, state) in graph.states.iter().enumerate() {
        let at = place(i);
        let on = current == Some(i);
        let pill = Rect::from_center_size(at, PILL);
        let fill = if on && live {
            Ink::srgb_u8(38, 92, 78)
        } else {
            Ink::srgb_u8(43, 49, 62)
        };
        d.rounded_rect(pill, 6., fill);
        if on && live {
            // One round of the animation.
            let round = actor.progress();
            let share = if state.repeat == rnkit_game::scene::AnimatorRepeat::Once {
                round.min(1.)
            } else {
                round.rem_euclid(1.)
            };
            let bar = Rect::from_corners(
                vec2(pill.min.x + 5., pill.max.y - 4.),
                vec2(pill.min.x + 5. + (PILL.x - 10.) * share, pill.max.y - 2.),
            );
            d.rect(bar, Ink::srgb_u8(100, 235, 188));
        }
        let name: String = if state.name.chars().count() > 11 {
            state.name.chars().take(10).chain(['…']).collect()
        } else {
            state.name.clone()
        };
        let ink = if on {
            Ink::srgb_u8(238, 244, 248)
        } else {
            Ink::srgb_u8(176, 186, 204)
        };
        d.text(name, at - vec2(0., 1.), 11., ink);
    }
    for (i, (name, value)) in values.into_iter().take(4).enumerate() {
        let y = corner.y + rows as f32 * CELL.y + 12. + i as f32 * 14.;
        d.text(
            format!("{name}  {value:.2}"),
            vec2(corner.x + size.x * 0.5, y),
            11.,
            Ink::srgb_u8(150, 162, 184),
        );
    }
}

fn arrow(d: &mut Draw2D, a: Vec2, b: Vec2, color: Ink) {
    let Some(way) = (b - a).try_normalize() else {
        return;
    };
    let side = way.perp() * 3.;
    d.line(a, b - way * 4., 1.3, color);
    d.polygon(&[b, b - way * 6. + side, b - way * 6. - side], color);
}
