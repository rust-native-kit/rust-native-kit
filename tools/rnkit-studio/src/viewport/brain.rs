//! The behavior rules during play, with the line being carried out and the
//! values it depends on.
use super::*;
use rnkit_game::{bevy::text::Justify, scene::Brain};

const ROW: f32 = 15.;

pub(super) fn draw(d: &mut Draw2D, e: &Editor, id: NodeId) {
    let Some(brain) = e.player().brain(id) else {
        return;
    };
    let Ok(Some(source)) = e
        .history()
        .scene()
        .node(id)
        .map(|n| n.read::<Brain>(Brain::KEY).ok().flatten())
    else {
        return;
    };
    let lines: Vec<_> = source.rules.lines().collect();
    let values: Vec<_> = brain
        .values()
        .map(|(name, v)| {
            if v.is_finite() {
                format!("{name} {v:.1}")
            } else {
                format!("{name} –")
            }
        })
        .collect();
    let room = ((d.height() * 0.6 - 34.) / ROW).max(0.) as usize;
    let width = (d.width() * 0.4).min(250.);
    if room == 0 || width < 100. {
        return;
    }
    // Keep the current line in sight in a long text.
    let current = brain.line().map(|l| l - 1);
    let start = current
        .unwrap_or(0)
        .saturating_sub(room / 2)
        .min(lines.len().saturating_sub(room));
    let shown = &lines[start..lines.len().min(start + room)];
    let size = vec2(width, shown.len() as f32 * ROW + 30.);
    let corner = vec2(d.width() - width - 10., d.height() - size.y - 10.);
    d.rounded_rect(
        Rect::from_corners(corner, corner + size),
        7.,
        Ink::srgba_u8(15, 18, 25, 214),
    );
    for (i, line) in shown.iter().enumerate() {
        let y = corner.y + 13. + i as f32 * ROW;
        let on = current == Some(start + i);
        if on {
            let bar =
                Rect::from_center_size(vec2(corner.x + width * 0.5, y), vec2(width - 8., ROW));
            d.rounded_rect(bar, 4., Ink::srgb_u8(38, 92, 78));
        }
        let ink = if on {
            Ink::srgb_u8(238, 244, 248)
        } else {
            Ink::srgb_u8(160, 171, 191)
        };
        let indent = (line.len() - line.trim_start().len()) as f32 * 5.;
        let inner = width - 20. - indent;
        // One row each. The rest of a long line is in the inspector.
        let fits = (inner / 6.6) as usize;
        let text: String = line.trim().chars().take(fits).collect();
        d.text(
            text,
            vec2(corner.x + 10. + indent + inner * 0.5, y),
            11.,
            ink,
        )
        .wrapped(inner)
        .align(Justify::Left);
    }
    let mut text = values.join("   ");
    text.truncate(text.floor_char_boundary(((width - 20.) / 6.) as usize));
    d.text(
        text,
        vec2(corner.x + width * 0.5, corner.y + size.y - 11.),
        10.,
        Ink::srgb_u8(100, 235, 188),
    );
}
