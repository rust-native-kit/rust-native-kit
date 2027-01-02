//! Carry a widget to another one with a finger or the mouse.
use super::*;

/// Logical points before a press turns into carrying.
const START: f32 = 6.;

/// A widget that is being carried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiDrag {
    pub widget: WidgetId,
    /// Where the finger is, in physical pixels of the view.
    pub position: Vec2,
    /// The place below the finger that accepts it.
    pub over: Option<WidgetId>,
}
/// A widget that was let go in this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiDrop {
    pub widget: WidgetId,
    /// Where it was put. None beside every place that accepts it, or when the
    /// carrying was interrupted. It then lies in its old place again.
    pub target: Option<WidgetId>,
    pub position: Vec2,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Carry {
    pub at: Vec2,
    pub over: Option<WidgetId>,
}

/// Whether a comma separated list names this.
fn accepts(list: &str, name: &str) -> bool {
    list.split(',').map(str::trim).any(|entry| entry == name)
}

impl WidgetTree {
    /// What is carried right now, with several fingers also several.
    pub fn drags(&self) -> impl Iterator<Item = UiDrag> + '_ {
        self.input.captures.iter().filter_map(|c| match c.binding {
            Binding::Carry(carry) => Some(UiDrag {
                widget: c.widget,
                position: carry.at,
                over: carry.over,
            }),
            _ => None,
        })
    }
    /// What was let go in this tick. Change the scene for those with a target,
    /// for example by moving the item to its new place.
    pub fn drops(&self) -> &[UiDrop] {
        &self.input.drops
    }
    /// Shorter for games with one pointer: the first widget that was put
    /// somewhere, and where.
    pub fn dropped(&self) -> Option<(WidgetId, WidgetId)> {
        self.drops()
            .iter()
            .find_map(|d| Some((d.widget, d.target?)))
    }

    /// Put a widget into another one, in its middle or at the end of its row or
    /// column. Everything it contains comes along. Lists keep their position.
    pub fn put(&mut self, widget: WidgetId, place: WidgetId) -> Result<(), WidgetError> {
        for id in [widget, place] {
            if !self.index.contains_key(&id) {
                return Err(WidgetError::Missing(id));
            }
        }
        let (moved, rest): (Vec<_>, Vec<_>) = self
            .slots
            .iter()
            .map(|slot| slot.node.clone())
            .partition(|node| node.id == widget);
        let moved = moved.into_iter().map(|mut node| {
            node.parent = Some(place);
            node.widget.offset = Vec2::ZERO;
            (node.widget.anchor, node.widget.pivot) = (Vec2::splat(0.5), Vec2::splat(0.5));
            node
        });
        let mut next = Self::new(rest.into_iter().chain(moved))?;
        for slot in &mut next.slots {
            let old = &self.slots[self.index[&slot.node.id]];
            (slot.visible, slot.world_visible) = (old.visible, old.world_visible);
            slot.motion = old.motion;
        }
        next.tick = self.tick;
        if let Some(hud) = self.hud {
            next.layout(hud)?;
        }
        self.cancel_all();
        next.input = std::mem::take(&mut self.input);
        *self = next;
        Ok(())
    }
    /// What lies directly in a widget, in the order it is drawn.
    pub fn inside(&self, place: WidgetId) -> impl Iterator<Item = WidgetId> + '_ {
        let parent = self.index.get(&place).copied();
        let nodes = self
            .slots
            .iter()
            .filter(move |s| parent.is_some() && s.parent == parent);
        nodes.map(|s| s.node.id)
    }

    /// How far a widget is away from its place, with what it contains.
    pub(super) fn carried_by(&self, mut i: usize) -> Option<Vec2> {
        if self.input.captures.is_empty() {
            return None;
        }
        loop {
            let id = self.slots[i].node.id;
            let found = self.input.captures.iter().find_map(|c| match c.binding {
                Binding::Carry(carry) if c.widget == id => Some(carry.at - c.down),
                _ => None,
            });
            if found.is_some() {
                return found;
            }
            i = self.slots[i].parent?;
        }
    }
    fn place_below(&self, point: Vec2, widget: WidgetId) -> Option<WidgetId> {
        let name = self.slots[self.index[&widget]].node.widget.carry.as_str();
        self.slots
            .iter()
            .enumerate()
            .rev()
            .filter(|(i, s)| {
                s.placement.visible
                    && s.placement.enabled
                    && s.contains(point)
                    && self.carried_by(*i).is_none()
            })
            .find(|(_, s)| accepts(&s.node.widget.accept, name))
            .map(|(_, s)| s.node.id)
    }
    /// Turn a press into carrying once the finger has gone far enough.
    pub(super) fn lift(&mut self, capture: usize, point: Vec2) -> bool {
        let c = &self.input.captures[capture];
        let (widget, down) = (c.widget, c.down);
        let slot = &self.slots[self.index[&widget]];
        let scale = self.hud.map_or(1., |hud| hud.scale);
        if slot.node.widget.carry.is_empty() || down.distance(point) <= START * scale {
            return false;
        }
        // A button was already felt when it was pressed.
        if matches!(self.input.captures[capture].binding, Binding::Hold) {
            self.input.felt = self.input.felt.max(slot.node.widget.feel);
        }
        // A pressed button that is carried away was not clicked.
        self.input.release(capture);
        self.input.captures[capture].binding = Binding::Carry(Carry {
            at: point,
            over: None,
        });
        self.input.captures[capture].inside = false;
        self.carry(capture, point);
        true
    }
    pub(super) fn carry(&mut self, capture: usize, point: Vec2) {
        let over = self.place_below(point, self.input.captures[capture].widget);
        self.input.captures[capture].binding = Binding::Carry(Carry { at: point, over });
    }
}
