//! Built-in HUD paint pass for authored 2D and overlaid 3D scenes.
//! For custom skins, iterate WidgetTree::views in the same order.
use crate::{
    scene::{NodeId, ScenePlayer, Sprite2D},
    sprites::Draw2D,
    ui::{Arrangement, TextAlign, WidgetId, WidgetKind, WidgetTree, WidgetView, rich_text},
};
use bevy::prelude::*;

fn color(rgb: [u8; 3], opacity: f32) -> Color {
    let [r, g, b] = rgb.map(|v| f32::from(v) / 255.);
    Color::srgba(r, g, b, opacity)
}

/// Width of a line in font sizes, rather too wide than too narrow.
fn ems(line: &str) -> f32 {
    line.chars()
        .map(|c| if c.is_ascii() { 0.68 } else { 1. })
        .sum()
}
/// The authored size, or the largest at which all wrapped lines fit.
fn fit_lines(text: &str, wanted: f32, width: f32, height: f32) -> f32 {
    let mut px = wanted.min(height * 0.8);
    while px >= 1. {
        let columns = (width / px).max(1.);
        let mut lines = 0.;
        for paragraph in text.split('\n') {
            lines += 1.;
            let mut used = 0.;
            for word in paragraph.split_inclusive(' ') {
                // Prose is narrower than the widest letters of a short label.
                let size = ems(word) * 0.8;
                if used > 0. && used + size > columns {
                    lines += 1.;
                    used = 0.;
                }
                lines += ((used + size) / columns).ceil().max(1.) - 1.;
                used = (used + size) % columns;
            }
        }
        if lines * px * 1.2 <= height {
            return px;
        }
        px *= 0.94;
    }
    0.
}

/// The image of a widget, and the part of its sheet to show.
type Shown = (Sprite2D, [[f32; 2]; 2]);

pub fn draw_hud(tree: &WidgetTree, canvas: &mut Draw2D) {
    paint(tree, canvas, |_| None);
}

/// Draw an image inside a control, as large as it fits without stretching.
fn draw_image(canvas: &mut Draw2D, view: &WidgetView, (sprite, uv): &Shown, alpha: f32) {
    let w = view.widget;
    let inset = Vec2::splat(w.padding * view.scale).min(view.rect.size() * 0.5);
    let room = view.rect.size() - inset * 2.;
    if room.min_element() <= 0. {
        return;
    }
    let size = if sprite.aspect == 0. {
        room
    } else {
        let size = Vec2::from(sprite.size());
        size * (room / size).min_element()
    };
    let full = Rect::from_center_size(view.rect.center(), size);
    // A list cuts its rows. Cut the image by as much.
    let part = Rect {
        min: full.min.max(view.visible_rect.min),
        max: full.max.min(view.visible_rect.max),
    };
    if part.max.cmple(part.min).any() {
        return;
    }
    let at = |p: Vec2| {
        let share = (p - full.min) / size;
        [
            uv[0][0] + (uv[1][0] - uv[0][0]) * share.x,
            uv[0][1] + (uv[1][1] - uv[0][1]) * share.y,
        ]
    };
    let [r, g, b] = sprite.tint;
    let opacity = f32::from(sprite.opacity) / 255. * alpha;
    canvas.texture_quad(
        &sprite.image.id,
        [
            part.min,
            Vec2::new(part.max.x, part.min.y),
            part.max,
            Vec2::new(part.min.x, part.max.y),
        ],
        [at(part.min), at(part.max)],
        color([r, g, b], opacity),
    );
}

fn paint(tree: &WidgetTree, canvas: &mut Draw2D, image: impl Fn(WidgetId) -> Option<Shown>) {
    for (i, view) in tree.views().enumerate() {
        let w = view.widget;
        let bounds = view.visible_rect;
        let alpha = if view.enabled {
            w.opacity
        } else {
            w.opacity * 0.46
        };
        let fill = color(if view.pressed { w.accent } else { w.fill }, alpha);
        let accent = color(w.accent, alpha);
        // A place that takes what is held over it gets a bright edge.
        let (bounds, radius) = if view.target {
            let edge = (3. * view.scale).min(bounds.size().min_element() * 0.5);
            canvas.rounded_rect(bounds, view.radius, color(w.accent, 1.));
            let inner = Rect {
                min: bounds.min + Vec2::splat(edge),
                max: bounds.max - Vec2::splat(edge),
            };
            (inner, (view.radius - edge).max(0.))
        } else {
            (bounds, view.radius)
        };
        match w.kind {
            WidgetKind::Label => {}
            WidgetKind::Panel => canvas.rounded_rect(bounds, radius, fill),
            WidgetKind::Button => {
                if view.focused && !view.pressed {
                    let inset =
                        Vec2::splat((2. * view.scale).min(bounds.size().min_element() * 0.5));
                    canvas.rounded_rect(bounds, radius, accent);
                    let inner = Rect {
                        min: bounds.min + inset,
                        max: bounds.max - inset,
                    };
                    canvas.rounded_rect(inner, (radius - inset.x).max(0.), fill);
                } else {
                    canvas.rounded_rect(bounds, radius, fill);
                }
            }
            WidgetKind::Stick => {
                // A clipped base has square corners, like the other widgets.
                // Do not project the thumb outside a clipped panel.
                canvas.rounded_rect(bounds, radius, color(w.fill, alpha));
                let r = view.rect.size().min_element() * 0.5;
                let thumb = r * 0.38;
                let axis = tree.stick(view.id).unwrap_or_default();
                let center = view.rect.center() + axis * (r - thumb);
                let knob = Rect {
                    min: (center - Vec2::splat(thumb)).max(bounds.min),
                    max: (center + Vec2::splat(thumb)).min(bounds.max),
                };
                if knob.size().min_element() > 0. {
                    let corner = thumb.min(knob.size().min_element() * 0.5);
                    canvas.rounded_rect(
                        knob,
                        corner,
                        color(w.accent, if view.pressed { alpha } else { alpha * 0.8 }),
                    );
                }
            }
            WidgetKind::Meter => {
                canvas.rounded_rect(bounds, radius, fill);
                let stop = (view.rect.min.x + view.rect.width() * w.value).min(bounds.max.x);
                if stop > bounds.min.x {
                    let mut bar = bounds;
                    bar.max.x = stop;
                    canvas.rounded_rect(bar, radius.min(bar.width() * 0.5), accent);
                }
            }
        }
        if let Some(shown) = image(view.id) {
            draw_image(canvas, &view, &shown, alpha);
        }
        if w.label.is_empty() || !view.caption_visible {
            continue;
        }
        let rich = rich_text(&w.label);
        let caption = rich.as_ref().map_or(&w.label, |rich| &rich.text);
        // Bevy text is retained in a pass above vector geometry. Do not
        // overdraw a sibling's clip with an unbounded or half-visible label.
        let available = (bounds.width() - 8. * view.scale).max(0.);
        let px = if w.wrap {
            let height = (view.rect.height() - 4. * view.scale).max(0.);
            fit_lines(caption, w.font_size * view.scale, available, height)
        } else {
            let ems = caption.lines().map(ems).fold(1., f32::max);
            (w.font_size * view.scale)
                .min(view.rect.height() * 0.68 / caption.lines().count().max(1) as f32)
                .min(available / ems)
        };
        if px >= 1. {
            let label =
                canvas.text_ref(caption, view.rect.center(), px, color(w.text_color, alpha));
            label.z = 101. + i as f32 * 0.001;
            if let Some(rich) = &rich {
                label.colored(
                    rich.parts
                        .iter()
                        .map(|&(end, own)| (end, color(own.unwrap_or(w.text_color), alpha))),
                );
            }
            if w.wrap || w.align != TextAlign::Center {
                label.wrapped(available).align(match w.align {
                    TextAlign::Start => Justify::Left,
                    TextAlign::Center => Justify::Center,
                    TextAlign::End => Justify::Right,
                });
            }
        }
    }
    // Above the rows, which usually fill the panel up to its edge.
    for view in tree.views() {
        let Some((start, length)) = view.scroll else {
            continue;
        };
        let r = view.visible_rect;
        let width = 3. * view.scale;
        let row = view.widget.children == Arrangement::Row;
        let axis = usize::from(!row);
        let track = r.size()[axis] - 2. * width;
        // Always long enough to be seen.
        let bar = (track * length).max(8. * width).min(track);
        let at = r.min[axis] + width + (track - bar) * start / (1. - length).max(1e-6);
        let mut rect = Rect {
            min: r.max - Vec2::splat(width * 2.),
            max: r.max - Vec2::splat(width),
        };
        rect.min[axis] = at;
        rect.max[axis] = at + bar;
        let tint = color(view.widget.text_color, view.widget.opacity * 0.5);
        canvas.rounded_rect(rect, width * 0.5, tint);
    }
}
impl ScenePlayer {
    pub fn draw_ui(&self, canvas: &mut Draw2D) {
        if !self.has_sprites() {
            return draw_hud(self.ui(), canvas);
        }
        paint(self.ui(), canvas, |id| {
            if let Some(icon) = self.icon(id) {
                // Icons are square. Another shape is fitted in by its sprite.
                let mut sprite = Sprite2D::new(icon.clone());
                sprite.aspect = 1.;
                return Some((sprite.clone(), sprite.uv_of(0)));
            }
            let id = NodeId(id);
            let sprite = self.sprite(id)?;
            let cell = self.sprite_frame(id)?;
            Some((sprite.clone(), sprite.uv_of(cell)))
        });
    }
}
