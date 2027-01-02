//! Temporary grid, paint cursor and swatches. These never enter Play.
use super::*;
use rnkit_studio::TileBrush;

const MINT: Ink = Ink::srgb(0.44, 0.90, 0.75);
const INK: Ink = Ink::srgb(0.9, 0.94, 1.);
const DARK: Ink = Ink::srgba(0.04, 0.06, 0.09, 0.88);
fn padded(rect: Rect, amount: f32) -> Rect {
    Rect::from_corners(
        rect.min - Vec2::splat(amount),
        rect.max + Vec2::splat(amount),
    )
}
fn border(d: &mut Draw2D, p: [Vec2; 4], width: f32, color: Ink) {
    for i in 0..4 {
        d.line(p[i], p[(i + 1) % 4], width, color);
    }
}
fn swatch(d: &mut Draw2D, map: &TileMap2D, tile: u16, vertices: [Vec2; 4], alpha: u8) {
    if let Some(s) = map.sheet()
        && let Some(uv) = s.uv(tile)
    {
        d.texture_quad(
            &s.image.id,
            vertices,
            uv,
            Ink::srgba_u8(255, 255, 255, alpha),
        );
    } else if let Some(style) = map.style(tile) {
        let [r, g, b] = style.color;
        d.polygon(&vertices, Ink::srgba_u8(r, g, b, alpha));
    }
}

pub(super) fn shelf(d: &mut Draw2D, e: &Editor) {
    let (Some(s), Some(p)) = (e.tile_shelf(), e.tile_panel()) else {
        return;
    };
    d.rounded_rect(padded(s.area, 1.), 9., Ink::srgb_u8(83, 93, 111));
    d.rounded_rect(s.area, 8., Ink::srgb_u8(30, 34, 42));
    if s.paged {
        for (next, enabled) in [(false, s.previous.is_some()), (true, s.next.is_some())] {
            let center = s.arrow(next).center();
            let dx = if next { 3. } else { -3. };
            let color = if enabled {
                INK
            } else {
                Ink::srgb_u8(94, 104, 122)
            };
            for y in [-5., 5.] {
                d.line(center + vec2(-dx, y), center + vec2(dx, 0.), 1.8, color);
            }
        }
    }
    for tile in s.first..=s.last {
        let rect = s.button(tile).unwrap();
        let frame = if p.tile == tile {
            MINT
        } else {
            Ink::srgb_u8(69, 76, 91)
        };
        d.rounded_rect(padded(rect, 1.), 5., frame);
        d.rounded_rect(padded(rect, -1.), 4., DARK);
    }
    for tile in s.first..=s.last {
        let rect = padded(s.button(tile).unwrap(), -3.);
        let [tl, br] = [rect.min, rect.max];
        swatch(
            d,
            &p.map,
            tile,
            [tl, vec2(br.x, tl.y), br, vec2(tl.x, br.y)],
            255,
        );
    }
    for tile in s.first..=s.last {
        let r = s.button(tile).unwrap();
        let width = tile.ilog10() as f32 * 6. + 13.;
        let center = vec2(r.min.x + width * 0.5 + 2., r.max.y - 7.);
        d.rounded_rect(Rect::from_center_size(center, vec2(width, 13.)), 2., DARK);
        d.text(
            tile.to_string(),
            center,
            10.,
            if tile == p.tile { MINT } else { INK },
        );
    }
}

fn guides(d: &mut Draw2D, grid: TileProjection) {
    let bounds = grid.visible();
    if bounds.is_empty() {
        return;
    }
    // At distant zooms retain major divisions without drawing thousands
    // of subpixel lines. All coordinates stay aligned to the layer origin.
    for axis in 0..2 {
        let lo = bounds.min[axis];
        let hi = bounds.max[axis];
        let mut step = 1i32;
        while (hi - lo) / step > 256
            || ((hi - lo) as f32 / step as f32) > d.size().max_element().max(10.) / 10.
        {
            step *= 2;
        }
        let at = |i, j| {
            if axis == 0 {
                vec2(i as f32, j as f32)
            } else {
                vec2(j as f32, i as f32)
            }
        };
        let first = lo.div_euclid(step) * step;
        for n in (first..=hi).step_by(step as usize) {
            let color = if n == 0 {
                Ink::srgba_u8(122, 211, 231, 145)
            } else if n.rem_euclid(step * 4) == 0 {
                Ink::srgba_u8(150, 190, 222, 73)
            } else {
                Ink::srgba_u8(157, 186, 216, 39)
            };
            let a = grid.screen(at(n, bounds.min[1 - axis]));
            let b = grid.screen(at(n, bounds.max[1 - axis]));
            d.line(a, b, if n == 0 { 1.5 } else { 1. }, color);
        }
    }
}

pub(super) fn collision(d: &mut Draw2D, e: &Editor, lens: SceneLens, node: &RenderNode) {
    let Some(layer) = e.player().tile_layer(node.id) else {
        return;
    };
    let Some(body) = e.player().body(node.id) else {
        return;
    };
    let settings = body.settings();
    let mut shifted = *node;
    shifted.world.w_axis = node.world.transform_point3(settings.offset).extend(1.);
    let Some(grid) = lens.tile_projection(&shifted, layer.tiles()) else {
        return;
    };
    let view = grid.visible();
    let color = if settings.sensor {
        Ink::srgb_u8(205, 162, 249)
    } else {
        MINT
    };
    for &rect in layer.collision_boxes() {
        if !view.intersection(rect).is_empty() {
            let points = grid.corners(rect);
            border(d, points, 3.5, DARK);
            border(d, points, 1.5, color);
        }
    }
}

pub(super) fn draw(d: &mut Draw2D, e: &Editor, lens: SceneLens, grid_enabled: bool) {
    let Some(p) = e.tile_panel() else {
        return;
    };
    let Some(brush) = p.brush else {
        return;
    };
    let Some(node) = e.player().node(p.id) else {
        return;
    };
    let Some(grid) = lens.tile_projection(node, &p.map) else {
        return;
    };
    if grid_enabled {
        guides(d, grid);
    }
    if p.outlines && p.collision && !p.drawing {
        collision(d, e, lens, node);
    }
    if let Some(cell) = e.tile_cursor() {
        let vertices = grid.corners(cell);
        let color = match brush {
            TileBrush::Erase => Ink::srgb_u8(255, 128, 128),
            TileBrush::Pick => Ink::srgb_u8(255, 200, 128),
            _ => INK,
        };
        if matches!(brush, TileBrush::Paint | TileBrush::Rectangle)
            && cell.max == cell.min.map(|v| v + 1)
        {
            swatch(d, &p.map, p.tile, vertices, 149);
        } else {
            use rnkit_game::bevy::color::Alpha;
            d.polygon(&vertices, color.with_alpha(0.14));
        }
        border(d, vertices, 3.5, DARK);
        border(d, vertices, 1.6, color);
    }
    shelf(d, e);
}
