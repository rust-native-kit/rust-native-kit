//! Retained hierarchy in painter order. A layout pass only touches the
//! existing arrays, and is skipped when neither the tree nor the HUD changed.
use crate::{Arrangement, Hud, InvalidWidget, Widget, WidgetKind};
use bevy::{
    math::{Rect, Vec2},
    prelude::Resource,
};
use std::{
    collections::{BTreeMap, HashMap},
    fmt,
};

#[path = "drag.rs"]
mod drag;
#[path = "interaction.rs"]
mod interaction;
#[path = "occlusion.rs"]
mod occlusion;
#[path = "scroll.rs"]
mod scroll;
pub use drag::{UiDrag, UiDrop};
use interaction::{Binding, Interaction};
pub use interaction::{UiCommand, UiEvent, UiEventKind, UiSource};

pub type WidgetId = u64;

#[derive(Debug, Clone)]
pub struct WidgetNode {
    pub id: WidgetId,
    pub name: String,
    pub parent: Option<WidgetId>,
    pub widget: Widget,
}
impl WidgetNode {
    pub fn new(id: WidgetId, widget: Widget) -> Self {
        Self {
            id,
            name: widget.label.clone(),
            parent: None,
            widget,
        }
    }
    pub fn button(
        id: WidgetId,
        label: impl Into<String>,
        action: rnkit_game_input::Action,
    ) -> Self {
        Self::new(id, Widget::button(label, action.slot()))
    }
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    pub fn child_of(mut self, parent: WidgetId) -> Self {
        self.parent = Some(parent);
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetError {
    Invalid(WidgetId, InvalidWidget),
    Limit,
    Duplicate(WidgetId),
    Missing(WidgetId),
    Cycle,
    InvalidHud,
    WrongKind(WidgetId),
}
impl fmt::Display for WidgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(id, e) => write!(f, "Widget {id} has an invalid {} field", e.0),
            Self::Limit => write!(f, "HUD exceeds {} widgets", Widget::LIMIT),
            Self::Duplicate(id) => write!(f, "Duplicate widget ID {id}"),
            Self::Missing(id) => write!(f, "Missing widget {id}"),
            Self::Cycle => write!(f, "HUD parent cycle"),
            Self::InvalidHud => write!(f, "Invalid HUD bounds or scale"),
            Self::WrongKind(id) => write!(f, "Property does not apply to widget {id}"),
        }
    }
}
impl std::error::Error for WidgetError {}

#[derive(Clone, Copy, Debug, Default)]
struct Placement {
    rect: Rect,
    content: Rect,
    clip: Rect,
    cursor: f32,
    visible: bool,
    enabled: bool,
    radius: f32,
    caption_visible: bool,
    /// Hidden length of a scrolling panel in physical pixels.
    hidden: f32,
    /// Inside a scrolling panel, so a clipped widget can still be reached.
    scrolls: bool,
}

#[derive(Debug)]
struct Slot {
    node: WidgetNode,
    parent: Option<usize>,
    visible: bool,
    world_visible: bool,
    placement: Placement,
    motion: scroll::Motion,
}
impl Slot {
    /// Usable now, or after its panel scrolled to it.
    fn reachable(&self) -> bool {
        self.interactive()
            || self.placement.scrolls
                && self.node.widget.kind == WidgetKind::Button
                && self.placement.visible
                && self.placement.enabled
    }
    fn visible_rect(&self) -> Rect {
        intersect(self.placement.rect, self.placement.clip)
    }
    fn interactive(&self) -> bool {
        self.node.widget.kind == WidgetKind::Button && self.pointer_target()
    }
    fn pointer_target(&self) -> bool {
        let kind = self.node.widget.kind;
        (matches!(kind, WidgetKind::Button | WidgetKind::Stick)
            || !self.node.widget.carry.is_empty())
            && self.placement.visible
            && self.placement.enabled
            && self.visible_rect().size().min_element() > 0.
    }
    fn contains(&self, p: Vec2) -> bool {
        let r = self.visible_rect();
        if !self.placement.visible || !(p.cmpge(r.min).all() && p.cmplt(r.max).all()) {
            return false;
        }
        let radius = self.placement.radius;
        if radius == 0. {
            return true;
        }
        let bounds = self.placement.rect;
        let half = (bounds.size() * 0.5 - Vec2::splat(radius)).max(Vec2::ZERO);
        let delta = ((p - bounds.center()).abs() - half).max(Vec2::ZERO);
        delta.length_squared() <= radius * radius
    }
}
fn intersect(a: Rect, b: Rect) -> Rect {
    let min = a.min.max(b.min);
    Rect {
        min,
        max: a.max.min(b.max).max(min),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WidgetView<'a> {
    pub id: WidgetId,
    pub widget: &'a Widget,
    /// Full layout rectangle and its intersection with all active clips.
    pub rect: Rect,
    pub visible_rect: Rect,
    pub enabled: bool,
    pub focused: bool,
    pub pressed: bool,
    /// False for clipped controls and text covered by a later fill.
    pub caption_visible: bool,
    pub radius: f32,
    pub scale: f32,
    /// Start and length of the visible part of a scrolling panel, as shares of
    /// all of its content. `None` if everything fits.
    pub scroll: Option<(f32, f32)>,
    /// It follows a finger, and is drawn after everything else.
    pub carried: bool,
    /// Something is held over it that it accepts.
    pub target: bool,
}

#[derive(Resource, Default)]
pub struct WidgetTree {
    slots: Vec<Slot>,
    index: HashMap<WidgetId, usize>,
    names: HashMap<String, Option<WidgetId>>,
    hud: Option<Hud>,
    input: Interaction,
    has_stick: bool,
    /// Seconds of a simulation tick, for the glide of a released list.
    tick: Option<f32>,
}

impl WidgetTree {
    /// Accept any parent order. Stable sibling ordering is by layer then
    /// declaration order. Flatten once to keep each subtree contiguous.
    pub fn new(nodes: impl IntoIterator<Item = WidgetNode>) -> Result<Self, WidgetError> {
        let mut defs = BTreeMap::new();
        let mut children = BTreeMap::<Option<WidgetId>, Vec<WidgetId>>::new();
        for n in nodes {
            let id = n.id;
            if defs.len() >= Widget::LIMIT {
                return Err(WidgetError::Limit);
            }
            n.widget
                .validate()
                .map_err(|e| WidgetError::Invalid(id, e))?;
            children.entry(n.parent).or_default().push(id);
            if defs.insert(id, n).is_some() {
                return Err(WidgetError::Duplicate(id));
            }
        }
        for (parent, ids) in &mut children {
            if let Some(id) = parent
                && !defs.contains_key(id)
            {
                return Err(WidgetError::Missing(*id));
            }
            ids.sort_by_key(|id| defs[id].widget.layer);
        }
        let mut pending = children.remove(&None).unwrap_or_default();
        pending.reverse();
        let mut tree = Self {
            slots: Vec::with_capacity(defs.len()),
            index: HashMap::with_capacity(defs.len()),
            ..Self::default()
        };
        while let Some(id) = pending.pop() {
            let node = defs.remove(&id).expect("visited once");
            let parent = node.parent.map(|key| tree.index[&key]);
            if !node.name.is_empty() {
                tree.names
                    .entry(node.name.clone())
                    .and_modify(|id| *id = None)
                    .or_insert(Some(id));
            }
            tree.has_stick |= node.widget.kind == WidgetKind::Stick;
            tree.index.insert(id, tree.slots.len());
            tree.slots.push(Slot {
                node,
                parent,
                visible: true,
                world_visible: true,
                placement: Placement::default(),
                motion: Default::default(),
            });
            if let Some(kids) = children.remove(&Some(id)) {
                pending.extend(kids.into_iter().rev());
            }
        }
        if !defs.is_empty() {
            return Err(WidgetError::Cycle);
        }
        Ok(tree)
    }

    /// A rejected replacement keeps the original hierarchy and captures.
    pub fn replace(
        &mut self,
        nodes: impl IntoIterator<Item = WidgetNode>,
    ) -> Result<(), WidgetError> {
        let mut next = Self::new(nodes)?;
        if let Some(hud) = self.hud {
            next.layout(hud)?;
        }
        self.cancel_all();
        next.input = std::mem::take(&mut self.input);
        *self = next;
        Ok(())
    }
    pub fn len(&self) -> usize {
        self.slots.len()
    }
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
    /// Whether the layout defines explicit movement controls, including
    /// disabled or hidden ones. Changes only when replacing the tree.
    pub fn has_stick(&self) -> bool {
        self.has_stick
    }
    pub fn hud(&self) -> Option<Hud> {
        self.hud
    }
    /// Resolve a scene node name once at load. Visible captions can change
    /// or be localized without invalidating the binding.
    pub fn id(&self, name: &str) -> Result<WidgetId, String> {
        match self.names.get(name) {
            Some(Some(id)) => Ok(*id),
            Some(None) => {
                let ids = self
                    .slots
                    .iter()
                    .filter(|s| s.node.name == name)
                    .take(4)
                    .map(|s| format!("#{}", s.node.id))
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(format!(
                    "Several HUD nodes are named {name:?} ({ids}). Rename one in the scene tree or bind by ID."
                ))
            }
            None => {
                let mut names = self
                    .slots
                    .iter()
                    .map(|s| &s.node.name)
                    .filter(|n| !n.is_empty())
                    .take(6)
                    .map(|n| format!("{n:?}"))
                    .collect::<Vec<_>>();
                names.sort();
                let hint = if names.is_empty() {
                    "Add a HUD widget in Studio first.".into()
                } else {
                    format!("Available node names include {}.", names.join(", "))
                };
                Err(format!("No HUD node named {name:?}. {hint}"))
            }
        }
    }
    /// A widget by its name somewhere inside of another one. Several panels
    /// can have parts of the same name.
    pub fn find(&self, inside: WidgetId, name: &str) -> Option<WidgetId> {
        let root = *self.index.get(&inside)?;
        let within = |mut at: usize| {
            loop {
                match self.slots[at].parent {
                    Some(parent) if parent == root => return true,
                    Some(parent) => at = parent,
                    None => return false,
                }
            }
        };
        let mut all = self.slots.iter().enumerate();
        all.find(|(i, slot)| slot.node.name == name && within(*i))
            .map(|(_, slot)| slot.node.id)
    }
    pub fn button(&self, name: &str) -> Result<WidgetId, String> {
        let id = self.id(name)?;
        let kind = self.slots[self.index[&id]].node.widget.kind;
        if kind != WidgetKind::Button {
            return Err(format!(
                "HUD node {name:?} (#{id}) has role {kind:?}. Set Role to Button in the inspector."
            ));
        }
        Ok(id)
    }
    pub fn get(&self, id: WidgetId) -> Option<&Widget> {
        self.index.get(&id).map(|i| &self.slots[*i].node.widget)
    }
    fn slot_mut(&mut self, id: WidgetId) -> Result<&mut Slot, WidgetError> {
        let i = *self.index.get(&id).ok_or(WidgetError::Missing(id))?;
        Ok(&mut self.slots[i])
    }
    pub fn set_enabled(&mut self, id: WidgetId, enabled: bool) -> Result<(), WidgetError> {
        let v = &mut self.slot_mut(id)?.node.widget.enabled;
        if *v != enabled {
            *v = enabled;
            self.reflow();
        }
        Ok(())
    }
    pub fn set_visible(&mut self, id: WidgetId, visible: bool) -> Result<(), WidgetError> {
        let v = &mut self.slot_mut(id)?.visible;
        if *v != visible {
            *v = visible;
            self.reflow();
        }
        Ok(())
    }
    /// Batch world visibility changes, including non-widget ancestors.
    pub fn sync_visibility(&mut self, mut visible: impl FnMut(WidgetId) -> bool) {
        let mut changed = false;
        for s in &mut self.slots {
            let v = visible(s.node.id);
            changed |= s.world_visible != v;
            s.world_visible = v;
        }
        if changed {
            self.reflow();
        }
    }
    /// Apply a logical move and resize together. Invalid changes are atomic.
    pub fn set_geometry(
        &mut self,
        id: WidgetId,
        offset: Vec2,
        size: Vec2,
    ) -> Result<(), WidgetError> {
        for (name, value) in [("offset", offset), ("size", size)] {
            if !value.is_finite() || value.abs().max_element() > 65536. {
                return Err(WidgetError::Invalid(id, InvalidWidget(name)));
            }
        }
        let slot = self.slot_mut(id)?;
        if (slot.node.widget.offset, slot.node.widget.size) != (offset, size) {
            slot.node.widget.offset = offset;
            slot.node.widget.size = size;
            self.reflow();
        }
        Ok(())
    }
    /// Motion needed to keep the top left fixed when resizing. A row or
    /// column owns its layout axis, so pivot only matters on the cross axis.
    pub fn resize_pivot(&self, id: WidgetId) -> Option<Vec2> {
        let s = &self.slots[*self.index.get(&id)?];
        let mut pivot = s.node.widget.pivot;
        if let Some(p) = s.parent {
            match self.slots[p].node.widget.children {
                Arrangement::Row => pivot.x = 0.,
                Arrangement::Column => pivot.y = 0.,
                Arrangement::Overlay => {}
            }
        }
        Some(pivot)
    }
    pub fn set_value(&mut self, id: WidgetId, value: f32) -> Result<(), WidgetError> {
        if !(0.0..=1.0).contains(&value) {
            return Err(WidgetError::Invalid(id, InvalidWidget("value")));
        }
        let w = &mut self.slot_mut(id)?.node.widget;
        if w.kind != WidgetKind::Meter {
            return Err(WidgetError::WrongKind(id));
        }
        w.value = value;
        Ok(())
    }
    pub fn set_label(&mut self, id: WidgetId, label: &str) -> Result<(), WidgetError> {
        if !Widget::valid_label(label) {
            return Err(WidgetError::Invalid(id, InvalidWidget("label")));
        }
        let i = *self.index.get(&id).ok_or(WidgetError::Missing(id))?;
        let text = &mut self.slots[i].node.widget.label;
        if text != label {
            let changed_presence = text.is_empty() != label.is_empty();
            text.clear();
            text.push_str(label);
            if changed_presence {
                occlusion::update_one(&mut self.slots, i, self.hud.map_or(1., |h| h.scale));
            }
        }
        Ok(())
    }
    pub fn layout(&mut self, hud: Hud) -> Result<bool, WidgetError> {
        if !hud.safe.min.is_finite()
            || !hud.safe.max.is_finite()
            || !hud.safe.max.cmpgt(hud.safe.min).all()
            || !hud.safe.size().is_finite()
            || !hud.scale.is_finite()
            || hud.scale <= 0.
            || hud.scale > 65536.
        {
            return Err(WidgetError::InvalidHud);
        }
        if self.hud == Some(hud) {
            return Ok(false);
        }
        self.cancel_all();
        self.hud = Some(hud);
        self.reflow();
        Ok(true)
    }
    /// Hide all slots when a surface becomes empty, retaining definitions.
    pub fn suspend(&mut self) {
        self.cancel_all();
        self.hud = None;
        for slot in &mut self.slots {
            slot.placement = Placement::default();
        }
    }
    fn reflow(&mut self) {
        let Some(hud) = self.hud else { return };
        self.place(hud);
        // The content is only measured now. Shorter content moves back.
        if self.fit_scroll(hud.scale) {
            self.place(hud);
            self.fit_scroll(hud.scale);
        }
        occlusion::update(&mut self.slots, hud.safe, hud.scale);
        self.reconcile();
    }
    fn place(&mut self, hud: Hud) {
        for i in 0..self.slots.len() {
            let (previous, rest) = self.slots.split_at_mut(i);
            let s = &mut rest[0];
            let w = &s.node.widget;
            let parent = s.parent.map(|i| &mut previous[i]);
            let frame = match &parent {
                Some(p) => p.placement,
                None => Placement {
                    content: hud.safe,
                    clip: hud.safe,
                    enabled: true,
                    visible: true,
                    ..Default::default()
                },
            };
            let mut visible = s.visible && s.world_visible && frame.visible && w.opacity > 0.;
            let bounds = frame.content;
            let size = (bounds.size() * w.stretch + w.size * hud.scale).max(Vec2::ZERO);
            let mut min = bounds.min + bounds.size() * w.anchor - size * w.pivot;
            let mut clip = frame.clip;
            let mut scrolls = frame.scrolls;
            if let Some(p) = parent {
                let container = &p.node.widget;
                scrolls |= container.scroll;
                if container.clip || container.scroll {
                    clip = intersect(clip, frame.rect);
                }
                let axis = match container.children {
                    Arrangement::Overlay => None,
                    Arrangement::Row => Some(0),
                    Arrangement::Column => Some(1),
                };
                if let Some(axis) = axis {
                    min[axis] = bounds.min[axis] + frame.cursor;
                    if container.scroll {
                        min[axis] -= p.motion.offset * hud.scale;
                    }
                    if visible {
                        p.placement.cursor += size[axis] + container.gap * hud.scale;
                    }
                }
            }
            min += w.offset * hud.scale;
            let max = min + size;
            visible &= min.is_finite() && max.is_finite() && size.min_element() > 0.;
            let rect = if visible {
                Rect { min, max }
            } else {
                Rect::default()
            };
            let inset = Vec2::splat(w.padding * hud.scale).min(rect.size() * 0.5);
            let content = Rect {
                min: rect.min + inset,
                max: rect.max - inset,
            };
            let radius = if intersect(rect, clip) == rect {
                (w.radius * hud.scale).min(rect.size().min_element() * 0.5)
            } else {
                0.
            };
            s.placement = Placement {
                rect,
                content,
                clip,
                cursor: 0.,
                visible,
                enabled: frame.enabled && w.enabled,
                radius,
                caption_visible: false,
                hidden: 0.,
                scrolls,
            };
        }
    }
    pub fn views(&self) -> impl DoubleEndedIterator<Item = WidgetView<'_>> {
        // What is carried lies on top of the rest.
        let rest = (0..self.slots.len()).filter_map(|i| self.view(i, false));
        let carried = (0..self.slots.len()).filter_map(|i| self.view(i, true));
        rest.chain(carried)
    }
    fn view(&self, i: usize, carried: bool) -> Option<WidgetView<'_>> {
        let s = &self.slots[i];
        let moved = self.carried_by(i);
        if moved.is_some() != carried || !s.placement.visible {
            return None;
        }
        let scale = self.hud.map_or(1., |h| h.scale);
        let id = s.node.id;
        let (rect, visible_rect) = match moved {
            // Out of its list or panel, so nothing cuts it.
            Some(by) => {
                let r = s.placement.rect;
                let rect = Rect {
                    min: r.min + by,
                    max: r.max + by,
                };
                (rect, rect)
            }
            None => (s.placement.rect, s.visible_rect()),
        };
        if visible_rect.size().min_element() <= 0. {
            return None;
        }
        // Text is drawn above all shapes, also above one that is carried.
        let covered = !carried
            && self.input.captures.iter().any(|c| match c.binding {
                Binding::Carry(carry) => {
                    let r = self.slots[self.index[&c.widget]].placement.rect;
                    let by = carry.at - c.down;
                    let over = Rect {
                        min: r.min + by,
                        max: r.max + by,
                    };
                    let (size, middle) = (visible_rect.size() * 0.5, visible_rect.center());
                    let text = Rect {
                        min: middle - size * 0.5,
                        max: middle + size * 0.5,
                    };
                    intersect(over, text).size().min_element() > 0.
                }
                _ => false,
            });
        Some(WidgetView {
            id,
            widget: &s.node.widget,
            rect,
            visible_rect,
            enabled: s.placement.enabled,
            focused: self.focused() == Some(id),
            pressed: self.pressed(id),
            caption_visible: (s.placement.caption_visible || carried) && !covered,
            radius: s.placement.radius,
            scale,
            scroll: s.scroll_view(scale).filter(|_| !carried),
            carried,
            target: self.drags().any(|d| d.over == Some(id)),
        })
    }
    pub fn hit_test(&self, point: Vec2) -> Option<WidgetId> {
        self.slots
            .iter()
            .rev()
            .find(|s| s.pointer_target() && s.contains(point))
            .map(|s| s.node.id)
    }
}
