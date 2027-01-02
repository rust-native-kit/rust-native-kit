//! Panels that move their row or column of children. Offsets are logical
//! points, so a rotated screen or another scale keeps the same place.
use super::{
    Arrangement, Slot, UiSource, WidgetError, WidgetId, WidgetKind, WidgetTree,
    interaction::{Binding, Capture},
};
use bevy::math::Vec2;

/// Logical points a finger may tremble on a button before the list moves.
const SLOP: f32 = 8.;
/// Share of the speed a released list loses per second, as an exponent.
const FRICTION: f32 = 4.;
/// Points per second below which a list stands still.
const REST: f32 = 12.;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Motion {
    pub offset: f32,
    /// Largest offset, from the last layout.
    limit: f32,
    speed: f32,
    /// Moved by the finger during this tick.
    dragged: f32,
    held: bool,
}

impl Slot {
    fn scroll_axis(&self) -> Option<usize> {
        let w = &self.node.widget;
        if w.kind != WidgetKind::Panel || !w.scroll {
            return None;
        }
        match w.children {
            Arrangement::Overlay => None,
            Arrangement::Row => Some(0),
            Arrangement::Column => Some(1),
        }
    }
    pub(super) fn scroll_view(&self, scale: f32) -> Option<(f32, f32)> {
        let axis = self.scroll_axis()?;
        let hidden = self.placement.hidden;
        let shown = self.placement.content.size()[axis];
        (hidden > 0. && shown > 0.).then(|| {
            let all = hidden + shown;
            (self.motion.offset * scale / all, shown / all)
        })
    }
}

impl WidgetTree {
    /// Seconds per simulation tick. Only the glide of a released list uses it.
    pub fn set_tick(&mut self, seconds: f32) {
        self.tick = (seconds.is_finite() && seconds > 0.).then_some(seconds);
    }
    /// Logical points this panel is scrolled by.
    pub fn scroll_offset(&self, id: WidgetId) -> Option<f32> {
        let slot = &self.slots[*self.index.get(&id)?];
        slot.scroll_axis().map(|_| slot.motion.offset)
    }
    /// Jump to a place, for example 0 when a list gets new content. Values
    /// beyond the end stop there.
    pub fn set_scroll(&mut self, id: WidgetId, points: f32) -> Result<(), WidgetError> {
        let i = *self.index.get(&id).ok_or(WidgetError::Missing(id))?;
        if self.slots[i].scroll_axis().is_none() || !points.is_finite() {
            return Err(WidgetError::WrongKind(id));
        }
        self.slots[i].motion.speed = 0.;
        self.move_to(i, points);
        Ok(())
    }
    /// Mouse wheel in logical points, positive towards the end. Moves the list
    /// that holds the focus, or else the topmost one. Returns whether it moved.
    pub fn wheel(&mut self, points: f32) -> bool {
        let focus = self
            .focused()
            .and_then(|id| self.scroll_parent(self.index[&id]));
        let target = focus.or_else(|| {
            self.slots
                .iter()
                .rposition(|s| s.placement.visible && s.motion.limit > 0.)
        });
        target.is_some_and(|i| {
            self.slots[i].motion.speed = 0.;
            self.move_to(i, self.slots[i].motion.offset + points)
        })
    }

    fn move_to(&mut self, i: usize, points: f32) -> bool {
        let motion = &mut self.slots[i].motion;
        let next = points.clamp(0., motion.limit);
        if !next.is_finite() || next == motion.offset {
            return false;
        }
        motion.offset = next;
        self.reflow();
        true
    }
    /// Measure every scrolling panel. Returns whether an offset had to change.
    pub(super) fn fit_scroll(&mut self, scale: f32) -> bool {
        let mut changed = false;
        for slot in &mut self.slots {
            let Some(axis) = slot.scroll_axis() else {
                continue;
            };
            let p = &mut slot.placement;
            let gap = slot.node.widget.gap * scale;
            let content = (p.cursor - gap).max(0.);
            p.hidden = (content - p.content.size()[axis]).max(0.);
            // Half a pixel of rounding is not worth a scroll bar.
            if !p.visible || p.hidden < 0.5 {
                p.hidden = 0.;
            }
            let m = &mut slot.motion;
            m.limit = p.hidden / scale;
            let next = m.offset.clamp(0., m.limit);
            changed |= next != m.offset;
            m.offset = next;
        }
        changed
    }

    fn scroll_parent(&self, mut i: usize) -> Option<usize> {
        loop {
            if self.slots[i].motion.limit > 0. && self.slots[i].placement.visible {
                return Some(i);
            }
            i = self.slots[i].parent?;
        }
    }
    /// The list below a point, unless something else lies on top of it.
    pub(super) fn scrollable_at(&self, point: Vec2) -> Option<usize> {
        let top = self.slots.iter().rposition(|s| {
            s.placement.visible && s.node.widget.kind != WidgetKind::Label && s.contains(point)
        })?;
        self.scroll_parent(top)
    }
    /// The list to move once a finger that pressed `widget` went far enough.
    pub(super) fn scroll_from(&self, widget: WidgetId, down: Vec2, now: Vec2) -> Option<usize> {
        let i = self.scroll_parent(*self.index.get(&widget)?)?;
        let axis = self.slots[i].scroll_axis()?;
        let delta = now - down;
        let along = delta[axis].abs();
        let scale = self.hud?.scale;
        (along > SLOP * scale && along > delta[1 - axis].abs()).then_some(i)
    }
    pub(super) fn grab_scroll(&mut self, i: usize, source: UiSource, point: Vec2) {
        let Some(axis) = self.slots[i].scroll_axis() else {
            return;
        };
        let slot = &mut self.slots[i];
        slot.motion.held = true;
        slot.motion.speed = 0.;
        slot.motion.dragged = 0.;
        let capture = Capture {
            source,
            widget: slot.node.id,
            binding: Binding::Scroll(point[axis], slot.motion.offset),
            rect: slot.visible_rect(),
            inside: true,
            down: point,
        };
        self.input.captures.push(capture);
    }
    pub(super) fn drag_scroll(&mut self, id: WidgetId, from: f32, offset: f32, point: Vec2) {
        let i = self.index[&id];
        let (Some(axis), Some(hud)) = (self.slots[i].scroll_axis(), self.hud) else {
            return;
        };
        let before = self.slots[i].motion.offset;
        self.move_to(i, offset + (from - point[axis]) / hud.scale);
        let motion = &mut self.slots[i].motion;
        motion.dragged += motion.offset - before;
    }
    /// Returns whether the list was gliding.
    pub(super) fn stop_scroll(&mut self, i: usize) -> bool {
        std::mem::take(&mut self.slots[i].motion.speed) != 0.
    }

    pub(super) fn advance_scroll(&mut self) {
        let Some(dt) = self.tick else { return };
        for i in 0..self.slots.len() {
            if self.slots[i].scroll_axis().is_none() {
                continue;
            }
            let id = self.slots[i].node.id;
            let held = self
                .input
                .captures
                .iter()
                .any(|c| c.widget == id && matches!(c.binding, Binding::Scroll(..)));
            let m = &mut self.slots[i].motion;
            if held || m.held {
                // Average over a few ticks. The last event before a finger
                // leaves is often much shorter than the movement felt.
                let now = std::mem::take(&mut m.dragged) / dt;
                let share = (dt * 25.).min(1.);
                m.speed += (now - m.speed) * share;
                m.held = held;
                continue;
            }
            if m.speed == 0. {
                continue;
            }
            m.speed *= (-FRICTION * dt).exp();
            if m.speed.abs() < REST {
                m.speed = 0.;
                continue;
            }
            let next = m.offset + m.speed * dt;
            if !self.move_to(i, next) {
                self.slots[i].motion.speed = 0.;
            }
        }
    }

    /// Scroll every list around a widget until it can be seen.
    pub(super) fn reveal(&mut self, index: usize) {
        let mut parent = self.slots[index].parent;
        while let Some(i) = parent {
            parent = self.slots[i].parent;
            let (Some(axis), Some(hud)) = (self.slots[i].scroll_axis(), self.hud) else {
                continue;
            };
            let view = self.slots[i].placement.content;
            let rect = self.slots[index].placement.rect;
            let delta = if rect.min[axis] < view.min[axis] {
                rect.min[axis] - view.min[axis]
            } else {
                (rect.max[axis] - view.max[axis]).max(0.)
            };
            if delta != 0. {
                self.slots[i].motion.speed = 0.;
                self.move_to(i, self.slots[i].motion.offset + delta / hud.scale);
            }
        }
    }
}
