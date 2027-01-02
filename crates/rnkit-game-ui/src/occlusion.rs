//! Text is composed after fills. Cull captions hidden by a later fill
//! when geometry changes. All final decisions use the original rectangles.
use super::{Rect, Slot, Widget, WidgetKind, intersect};

fn covers(other: &Slot, rect: Rect) -> bool {
    other.placement.visible
        && other.node.widget.kind != WidgetKind::Label
        && intersects(other.visible_rect(), rect)
}
fn intersects(a: Rect, b: Rect) -> bool {
    intersect(a, b).size().min_element() > 0.
}

/// Text cannot be cut in half. In a scrolling panel it appears as soon as its
/// line fits, even while an edge of the button is still outside.
fn caption(s: &Slot, scale: f32) -> Option<Rect> {
    let rect = s.placement.rect;
    if !s.placement.visible || s.node.widget.label.is_empty() {
        return None;
    }
    let shown = s.visible_rect();
    if shown == rect {
        return Some(rect);
    }
    let line = s.node.widget.font_size * scale * 0.65;
    let middle = rect.center().y;
    (s.placement.scrolls
        && shown.min.x == rect.min.x
        && shown.max.x == rect.max.x
        && middle - line >= shown.min.y
        && middle + line <= shown.max.y)
        .then_some(shown)
}

/// Changing one string cannot affect the coverage of any other caption.
pub(super) fn update_one(slots: &mut [Slot], i: usize, scale: f32) {
    let (s, higher) = slots[i..].split_first_mut().unwrap();
    s.placement.caption_visible =
        caption(s, scale).is_some_and(|rect| !higher.iter().any(|a| covers(a, rect)));
}

pub(super) fn update(slots: &mut [Slot], safe: Rect, scale: f32) {
    for i in 0..slots.len() {
        let (s, higher) = slots[i..].split_first_mut().unwrap();
        // Layout initially clears caption_visible. A short scan costs less
        // for small trees and consecutive, visibly stacked controls.
        let Some(rect) = caption(s, scale) else {
            continue;
        };
        if higher.len() < 48 {
            s.placement.caption_visible = !higher.iter().any(|a| covers(a, rect));
        } else if !covers(&higher[0], rect) {
            indexed(&mut slots[i..], safe, scale);
            return;
        }
    }
}

// Separate x/y masks bound scratch storage to 8 KiB even for 1024 widgets.
// Rounding out to the same bucket at an edge is conservative: a false
// positive still has to pass the exact positive-area intersection above.
const BINS: usize = 32;
const WORDS: usize = Widget::LIMIT.div_ceil(64);
type Bands = [[u64; WORDS]; BINS];

fn bucket(value: f32) -> usize {
    ((value * BINS as f32) as usize).min(BINS - 1)
}

#[inline(never)]
fn indexed(slots: &mut [Slot], safe: Rect, scale: f32) {
    let mut columns: Bands = [[0; WORDS]; BINS];
    let mut rows: Bands = [[0; WORDS]; BINS];
    let words = slots.len().div_ceil(64);
    let extent = safe.size();
    for i in (0..slots.len()).rev() {
        let s = &slots[i];
        if !s.placement.visible {
            continue;
        }
        let visible = s.visible_rect();
        if visible.size().min_element() <= 0. {
            continue;
        }
        let min = (visible.min - safe.min) / extent;
        let max = (visible.max - safe.min) / extent;
        let cells_x = &mut columns[bucket(min.x)..=bucket(max.x)];
        let cells_y = &mut rows[bucket(min.y)..=bucket(max.y)];
        let word = i / 64;
        let fill = s.node.widget.kind != WidgetKind::Label;
        if caption(s, scale).is_some() {
            // Only fills in front of this widget have been inserted.
            let blocked = (word..words).any(|w| {
                let x = cells_x.iter().fold(0, |m, c| m | c[w]);
                if x == 0 {
                    return false;
                }
                let mut candidates = x & cells_y.iter().fold(0, |m, c| m | c[w]);
                while candidates != 0 {
                    let j = w * 64 + candidates.trailing_zeros() as usize;
                    if intersects(visible, slots[j].visible_rect()) {
                        return true;
                    }
                    candidates &= candidates - 1;
                }
                false
            });
            slots[i].placement.caption_visible = !blocked;
        }
        if fill {
            let bit = 1u64 << (i % 64);
            for cell in cells_x.iter_mut().chain(cells_y) {
                cell[word] |= bit;
            }
        }
    }
}
