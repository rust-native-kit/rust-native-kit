//! The same layout drives hit testing and the in-viewport texture swatches.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct TileShelf {
    pub area: Rect,
    pub first: u16,
    pub last: u16,
    pub previous: Option<u16>,
    pub next: Option<u16>,
    pub paged: bool,
}
impl TileShelf {
    const STEP: f32 = 42.;
    const ARROW: f32 = 27.;
    pub fn button(&self, tile: u16) -> Option<Rect> {
        if !(self.first..=self.last).contains(&tile) {
            return None;
        }
        let left = self.area.min.x + 6. + if self.paged { Self::ARROW } else { 0. };
        let center = vec2(
            left + (f32::from(tile - self.first) + 0.5) * Self::STEP,
            self.area.center().y,
        );
        Some(Rect::from_center_size(center, Vec2::splat(36.)))
    }
    pub fn arrow(&self, next: bool) -> Rect {
        let half = Self::ARROW * 0.5;
        let x = if next {
            self.area.max.x - 6. - half
        } else {
            self.area.min.x + 6. + half
        };
        Rect::from_center_size(vec2(x, self.area.center().y), vec2(Self::ARROW, 38.))
    }
    pub fn hit(&self, p: Vec2) -> Option<u16> {
        if self.paged {
            for (next, target) in [(false, self.previous), (true, self.next)] {
                if self.arrow(next).contains(p) {
                    return target;
                }
            }
        }
        (self.first..=self.last).find(|&i| self.button(i).is_some_and(|r| r.contains(p)))
    }
}
impl Editor {
    pub fn tile_shelf(&self) -> Option<TileShelf> {
        self.tile_brush()?;
        let id = self.selected()?;
        let map = self.editing.tilemap(id)?;
        let count = map.tile_count();
        let view = self.rig.edit_bounds();
        if view.height() < 180. || view.width() < 136. {
            return None;
        }
        let available = (view.width() - 32.).min(8. * TileShelf::STEP + 2. * TileShelf::ARROW);
        let paged = count > 8 || f32::from(count) * TileShelf::STEP > available;
        let margin = if paged { TileShelf::ARROW * 2. } else { 0. };
        let capacity = (((available - margin) / TileShelf::STEP).floor() as u16)
            .clamp(1, 8)
            .min(count);
        let first = (self.tile_number(id, map) - 1) / capacity * capacity + 1;
        let last = (first + capacity - 1).min(count);
        // Keep the width fixed when a sheet ends with a partial page.
        let size = vec2(f32::from(capacity) * TileShelf::STEP + 12. + margin, 50.);
        let area = Rect::from_center_size(vec2(view.center().x, view.max.y - 39.).round(), size);
        Some(TileShelf {
            area,
            first,
            last,
            paged,
            previous: (first > 1).then(|| first - 1),
            next: (last < count).then(|| last + 1),
        })
    }
}
