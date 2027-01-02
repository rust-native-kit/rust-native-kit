//! The brush of the terrain tool as a ring on the ground.
use super::*;
use rnkit_studio::TerrainBrush;

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens) {
    let (Some(brush), Some(ring)) = (e.terrain_brush(), e.terrain_cursor()) else {
        return;
    };
    let color = match brush {
        TerrainBrush::Raise => Ink::srgb_u8(120, 226, 164),
        TerrainBrush::Lower => Ink::srgb_u8(255, 148, 118),
        TerrainBrush::Smooth => Ink::srgb_u8(132, 196, 255),
        TerrainBrush::Flatten => Ink::srgb_u8(255, 212, 118),
        TerrainBrush::Paint => {
            let panel = e.terrain_panel();
            let layer = panel.and_then(|p| Some(p.layers.get(usize::from(p.layer))?.color));
            let [r, g, b] = layer.unwrap_or([255; 3]);
            // Dark ground colors must stay visible on dark ground.
            Ink::srgb_u8(r / 2 + 127, g / 2 + 127, b / 2 + 127)
        }
    };
    let points: Vec<_> = ring.iter().map(|p| lens.project(*p)).collect();
    for pair in points.windows(2) {
        if let [Some(a), Some(b)] = pair {
            d.line(*a, *b, 4., Ink::srgba(0., 0., 0., 0.35));
            d.line(*a, *b, 2., color);
        }
    }
}
