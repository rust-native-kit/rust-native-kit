//! Per-tick UI actions and captures. All termination paths release the
//! matching owner, including cancellation, invalidation and lost input.
use super::*;
use rnkit_game_input::{Action, Actions, Contact, PointerEvent};

pub const MAX_TOUCHES: usize = 32;
pub const MAX_EVENTS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiSource {
    Pointer(u64),
    Keyboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEventKind {
    Pressed,
    Released,
    Clicked,
    Cancelled,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiEvent {
    pub widget: WidgetId,
    pub action: Action,
    pub source: UiSource,
    pub kind: UiEventKind,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiCommand {
    Next,
    Previous,
    Left,
    Right,
    Up,
    Down,
    Activate(bool),
    Cancel,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Binding {
    Button(Action),
    Stick(Vec2),
    /// Moves a panel. Pointer position and scroll offset at the start.
    Scroll(f32, f32),
    /// Pressed, and waiting whether it is carried away. Not a button.
    Hold,
    Carry(drag::Carry),
    // A second finger on the same stick is consumed until release. It
    // cannot take over the axis when the original finger is lifted.
    Ignored,
}

fn stick_axis(rect: Rect, point: Vec2) -> Vec2 {
    const DEAD: f32 = 0.12;
    let delta = point - rect.center();
    let length = delta.length();
    let radius = rect.size().min_element() * 0.5;
    if !length.is_finite() || length <= DEAD * radius || radius <= 0. {
        return Vec2::ZERO;
    }
    delta / length * ((length / radius - DEAD) / (1. - DEAD)).min(1.)
}

pub(super) struct Capture {
    pub(super) source: UiSource,
    pub(super) widget: WidgetId,
    pub(super) binding: Binding,
    pub(super) rect: Rect,
    pub(super) inside: bool,
    pub(super) down: Vec2,
}
#[derive(Default)]
pub(super) struct Interaction {
    focus: Option<WidgetId>,
    pub(super) captures: Vec<Capture>,
    claimed: Vec<u64>,
    events: Vec<UiEvent>,
    pub(super) drops: Vec<UiDrop>,
    dropped: u64,
    actions: Actions,
    /// The strongest of this tick.
    pub(super) felt: crate::Feel,
}

impl Interaction {
    fn record(&mut self, widget: WidgetId, action: Action, source: UiSource, kind: UiEventKind) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(UiEvent {
                widget,
                action,
                source,
                kind,
            });
        } else {
            self.dropped = self.dropped.saturating_add(1);
        }
    }
    fn start(&mut self, slot: &Slot, source: UiSource) {
        let widget = slot.node.id;
        let action = Action::new(slot.node.widget.action);
        if !self.actions.held(action) {
            self.actions.press(action);
        }
        self.captures.push(Capture {
            source,
            widget,
            binding: Binding::Button(action),
            rect: slot.visible_rect(),
            inside: true,
            down: Vec2::NAN,
        });
        self.felt = self.felt.max(slot.node.widget.feel);
        self.record(widget, action, source, UiEventKind::Pressed);
    }
    /// The button below a finger that starts to carry it.
    pub(super) fn release(&mut self, index: usize) {
        let c = &self.captures[index];
        let (widget, source, binding) = (c.widget, c.source, c.binding);
        let Binding::Button(action) = binding else {
            return;
        };
        let same = self.captures.iter().filter(|c| c.binding == binding);
        if same.count() == 1 {
            self.actions.release(action);
        }
        self.record(widget, action, source, UiEventKind::Cancelled);
    }
    fn end(&mut self, index: usize, clicked: bool) {
        let c = self.captures.remove(index);
        if let Binding::Carry(carry) = c.binding
            && self.drops.len() < MAX_EVENTS
        {
            self.drops.push(UiDrop {
                widget: c.widget,
                target: carry.over.filter(|_| clicked),
                position: carry.at,
            });
        }
        if let UiSource::Pointer(id) = c.source
            && self.claimed.len() < MAX_EVENTS
        {
            self.claimed.push(id);
        }
        let Binding::Button(action) = c.binding else {
            return;
        };
        if !self.captures.iter().any(|other| other.binding == c.binding) {
            self.actions.release(action);
        }
        if clicked {
            self.record(c.widget, action, c.source, UiEventKind::Released);
            self.record(c.widget, action, c.source, UiEventKind::Clicked);
        } else {
            self.record(c.widget, action, c.source, UiEventKind::Cancelled);
        }
    }
    fn capture(&self, source: UiSource) -> Option<usize> {
        self.captures.iter().position(|c| c.source == source)
    }
    fn focus(&mut self, id: Option<WidgetId>) {
        if self.focus == id {
            return;
        }
        if let Some(i) = self.capture(UiSource::Keyboard) {
            self.end(i, false);
        }
        self.focus = id;
    }
}

impl WidgetTree {
    /// Once per simulation tick, before processing cancellations and changes.
    pub fn begin_tick(&mut self) {
        self.input.events.clear();
        self.input.drops.clear();
        self.input.felt = crate::Feel::None;
        self.input.claimed.clear();
        self.input.dropped = 0;
        self.input.actions.finish_tick();
        self.advance_scroll();
    }
    /// The strongest feeling of the controls that were pressed or picked up in
    /// this tick.
    pub fn felt(&self) -> crate::Feel {
        self.input.felt
    }
    pub fn actions(&self) -> Actions {
        self.input.actions
    }
    pub fn events(&self) -> &[UiEvent] {
        &self.input.events
    }
    pub fn dropped_events(&self) -> u64 {
        self.input.dropped
    }
    pub fn clicked(&self, id: WidgetId) -> bool {
        self.events()
            .iter()
            .any(|e| e.widget == id && e.kind == UiEventKind::Clicked)
    }
    pub fn pressed(&self, id: WidgetId) -> bool {
        self.input
            .captures
            .iter()
            .any(|c| c.widget == id && c.inside)
    }
    pub fn captured(&self, id: u64) -> bool {
        self.input.capture(UiSource::Pointer(id)).is_some()
    }
    /// Also includes touches released during this tick. Suppress default
    /// tap zones even if the button or stick is no longer held.
    pub fn claimed(&self, id: u64) -> bool {
        self.captured(id)
            || self.input.claimed.contains(&id)
            || self.input.claimed.len() == MAX_EVENTS
    }
    /// Current axis of this stick. A held, centered thumb returns Some(ZERO).
    pub fn stick(&self, id: WidgetId) -> Option<Vec2> {
        self.input.captures.iter().find_map(|c| match c.binding {
            Binding::Stick(v) if c.widget == id => Some(v),
            _ => None,
        })
    }
    /// Axis of the first active stick, in capture order. Positive Y is down.
    pub fn movement(&self) -> Option<Vec2> {
        self.input.captures.iter().find_map(|c| match c.binding {
            Binding::Stick(v) => Some(v),
            _ => None,
        })
    }
    pub fn focused(&self) -> Option<WidgetId> {
        self.input.focus
    }
    pub fn focus(&mut self, id: Option<WidgetId>) -> bool {
        if let Some(id) = id
            && !self
                .index
                .get(&id)
                .is_some_and(|i| self.slots[*i].interactive())
        {
            return false;
        }
        self.input.focus(id);
        true
    }
    pub fn cancel_all(&mut self) {
        while !self.input.captures.is_empty() {
            self.input.end(0, false);
        }
        self.input.focus = None;
    }
    pub(super) fn reconcile(&mut self) {
        for i in (0..self.input.captures.len()).rev() {
            let c = &self.input.captures[i];
            if !self.index.get(&c.widget).is_some_and(|i| {
                let slot = &self.slots[*i];
                let usable = match c.binding {
                    Binding::Scroll(..) => slot.placement.visible,
                    _ => slot.pointer_target(),
                };
                usable && slot.visible_rect() == c.rect
            }) {
                self.input.end(i, false);
            }
        }
        if !self.focus(self.focused()) {
            self.input.focus(None);
        }
    }
    /// Returns whether this pointer belongs to the HUD. Forward only the
    /// unhandled events to a camera, touch pad or world-space hit test.
    pub fn pointer(&mut self, p: PointerEvent) -> bool {
        let source = UiSource::Pointer(p.id);
        let captured = self.input.capture(source);
        if p.phase == Contact::Down {
            if let Some(i) = captured {
                self.input.end(i, false);
            }
            let panel = self.scrollable_at(p.position);
            // A finger on a moving list stops it instead of pressing a button.
            let caught = panel.is_some_and(|i| self.stop_scroll(i));
            let hit = self.hit_test(p.position).filter(|_| !caught);
            let Some(id) = hit.or(panel.map(|i| self.slots[i].node.id)) else {
                return false;
            };
            if self
                .input
                .captures
                .iter()
                .filter(|c| matches!(c.source, UiSource::Pointer(_)))
                .count()
                >= MAX_TOUCHES
            {
                self.input.dropped = self.input.dropped.saturating_add(1);
                return false;
            }
            if hit.is_none()
                && let Some(i) = panel
            {
                self.grab_scroll(i, source, p.position);
                return true;
            }
            let slot = &self.slots[self.index[&id]];
            if slot.node.widget.kind == WidgetKind::Stick {
                let rect = slot.visible_rect();
                let binding = if self.stick(id).is_some() {
                    Binding::Ignored
                } else {
                    Binding::Stick(stick_axis(slot.placement.rect, p.position))
                };
                self.input.captures.push(Capture {
                    source,
                    widget: id,
                    binding,
                    rect,
                    inside: binding != Binding::Ignored,
                    down: p.position,
                });
            } else if slot.node.widget.kind != WidgetKind::Button {
                self.input.captures.push(Capture {
                    source,
                    widget: id,
                    binding: Binding::Hold,
                    rect: slot.visible_rect(),
                    inside: false,
                    down: p.position,
                });
            } else {
                self.input.focus(Some(id));
                self.input.start(slot, source);
                if let Some(c) = self.input.captures.last_mut() {
                    c.down = p.position;
                }
            }
            return true;
        }
        let Some(i) = captured else { return false };
        let current = self.input.captures[i].widget;
        if let Binding::Scroll(from, offset) = self.input.captures[i].binding {
            if p.phase == Contact::Move && p.position.is_finite() {
                self.drag_scroll(current, from, offset, p.position);
            } else {
                self.input.end(i, false);
            }
            return true;
        }
        let carried = matches!(self.input.captures[i].binding, Binding::Carry(_));
        if carried || self.input.captures[i].binding == Binding::Hold {
            if !p.position.is_finite() || p.phase == Contact::Cancel {
                self.input.end(i, false);
            } else if !carried {
                let down = self.input.captures[i].down;
                if p.phase != Contact::Move {
                    self.input.end(i, false);
                } else if let Some(panel) = self.scroll_from(current, down, p.position) {
                    self.input.end(i, false);
                    self.grab_scroll(panel, source, p.position);
                } else {
                    self.lift(i, p.position);
                }
            } else {
                self.carry(i, p.position);
                if p.phase != Contact::Move {
                    self.input.end(i, true);
                }
            }
            return true;
        }
        if !matches!(self.input.captures[i].binding, Binding::Button(_)) {
            if p.phase != Contact::Move || !p.position.is_finite() {
                self.input.end(i, false);
            } else if let Binding::Stick(axis) = &mut self.input.captures[i].binding {
                *axis = stick_axis(self.slots[self.index[&current]].placement.rect, p.position);
            }
            return true;
        }
        let inside = p.phase != Contact::Cancel && self.hit_test(p.position) == Some(current);
        if p.phase == Contact::Move {
            // Past a short distance the finger means the list, not the button.
            if let Some(panel) = self.scroll_from(current, self.input.captures[i].down, p.position)
            {
                self.input.end(i, false);
                self.grab_scroll(panel, source, p.position);
                return true;
            }
            if self.lift(i, p.position) {
                return true;
            }
            self.input.captures[i].inside = inside;
        } else {
            self.input.end(i, inside);
        }
        true
    }
    /// Keyboard/gamepad focus traversal and activation. Repeated key-down
    /// events do not generate repeated clicks.
    pub fn command(&mut self, key: UiCommand) -> bool {
        use UiCommand::*;
        let current = self.focused().and_then(|id| self.index.get(&id)).copied();
        match key {
            Cancel => {
                let active = self.focused().is_some();
                self.input.focus(None);
                return active;
            }
            Activate(down) => {
                if let Some(i) = self.input.capture(UiSource::Keyboard) {
                    if !down {
                        self.input.end(i, true);
                    }
                    return true;
                }
                if !down {
                    return false;
                }
                let Some(i) = current else { return false };
                self.input.start(&self.slots[i], UiSource::Keyboard);
                return true;
            }
            _ => {}
        }
        let slots = &self.slots;
        let index = match (key, current) {
            (Next, Some(i)) => ((i + 1)..slots.len())
                .chain(0..=i)
                .find(|j| slots[*j].reachable()),
            (Previous, Some(i)) => (0..i)
                .rev()
                .chain((i..slots.len()).rev())
                .find(|j| slots[*j].reachable()),
            (Previous, None) => slots.iter().rposition(Slot::reachable),
            (_, None) => slots.iter().position(Slot::reachable),
            (direction, Some(i)) => {
                let axis = match direction {
                    Left => Vec2::NEG_X,
                    Right => Vec2::X,
                    Up => Vec2::NEG_Y,
                    Down => Vec2::Y,
                    _ => unreachable!(),
                };
                let origin = slots[i].placement.rect.center();
                slots
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.reachable())
                    .filter_map(|(j, s)| {
                        let delta = s.placement.rect.center() - origin;
                        let forward = delta.dot(axis);
                        (forward > 0.).then(|| (j, forward + delta.perp_dot(axis).abs() * 2.))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(j, _)| j)
            }
        };
        if let Some(index) = index {
            let id = slots[index].node.id;
            self.reveal(index);
            self.focus(Some(id))
        } else {
            false
        }
    }
}
