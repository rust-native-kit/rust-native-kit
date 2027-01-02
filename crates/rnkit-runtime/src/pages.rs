//! Tab selection never enters the detail history. A native page stays alive
//! while it belongs to any stack, including an inactive tab.
use crate::{Item, Runtime};
use rnkit_core::{Hook, PageState, ScopeId, ViewId};
use rnkit_navigation::host::{LinkedPage, Operation, Page};
use rnkit_renderer::{Kind, Layout, PageSwitch, Renderer, Transition};
use rnkit_view::{Alignment, Boundary, Node, PageContent};
use rnkit_view::{PageDetail, PageLinks, PageSlot, PageVisit, VisitKind};
use std::{
    collections::HashMap,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
};

struct Tab {
    first: Option<Node>,
    history: Vec<ViewId>,
}
/// Pages next to the tab bar live in `slot`. A covering detail lies above the
/// whole shell.
struct Frame {
    shell: ViewId,
    slot: ViewId,
    detail: std::rc::Rc<dyn Fn(PageDetail, PageSlot) -> Node>,
    inner: Option<(ViewId, PageState)>,
    covered: Option<bool>,
}
struct Deck {
    frame: Option<Frame>,
    covers: bool,
    motion: Transition,
    owner: ScopeId,
    tabs: Vec<Tab>,
    active: usize,
    selection: Option<rnkit_view::PageSelection>,
    transition: Option<rnkit_view::Environment>,
    links: Option<PageLinks>,
    inset: bool,
}
impl Deck {
    fn visible(&self) -> Option<ViewId> {
        self.tabs[self.active].history.last().copied()
    }
}

#[derive(Clone)]
struct Location {
    deck: ViewId,
    index: usize,
    previous: Option<ViewId>,
    title: std::rc::Rc<str>,
    path: Option<std::rc::Rc<str>>,
    dismissible: bool,
    covers: bool,
    /// The request's own choice. It also plays when this page closes.
    motion: Option<Transition>,
}

pub(super) struct Options {
    pub title: String,
    pub dismissible: bool,
    pub shell: Option<bool>,
    pub transition: Option<Transition>,
    pub path: Option<std::rc::Rc<str>>,
}

#[derive(Default)]
pub(super) struct Pages {
    /// The deck that is about to open keeps its pages clear of the bars.
    pub(super) inset: Option<ViewId>,
    opening: Option<(ViewId, Location)>,
    decks: HashMap<ViewId, Deck>,
    roots: HashMap<ViewId, Location>,
    scopes: HashMap<ScopeId, ViewId>,
    members: HashMap<ViewId, Page>,
    back: HashMap<Option<ViewId>, ViewId>,
}
impl Pages {
    /// The current page of the shell, also while a detail covers it.
    fn inner(&self, deck: &Deck) -> Option<ViewId> {
        let history = &deck.tabs[deck.active].history;
        history
            .iter()
            .rev()
            .find(|id| !self.roots[id].covers)
            .copied()
    }
    fn covers(&self, previous: Option<ViewId>, requested: bool) -> bool {
        previous.is_some_and(|id| requested || self.roots[&id].covers)
    }
    fn detail(&self, id: ViewId) -> Option<PageDetail> {
        let page = &self.roots[&id];
        page.previous.map(|_| PageDetail {
            title: page.title.clone(),
            back: page.dismissible.then_some(id),
        })
    }
    pub(super) fn accepts(&self, id: ViewId) -> bool {
        self.members.get(&id).is_none_or(Page::visible)
    }
    pub(super) fn parent(&self, parent: Option<ViewId>) -> Option<Page> {
        parent.and_then(|p| self.members.get(&p)).cloned()
    }
    pub(super) fn inherit(&mut self, id: ViewId, parent: Option<ViewId>) {
        if let Some(context) = self.parent(parent) {
            self.members.insert(id, context);
        }
    }
    pub(super) fn root_for(&self, scope: ScopeId) -> Option<ViewId> {
        self.scopes.get(&scope).copied()
    }
    pub(super) fn allows_back(&self, id: ViewId) -> bool {
        self.roots.get(&id).is_some_and(|r| r.dismissible)
            && self.back.values().any(|&current| current == id)
    }
    pub(super) fn removed(&mut self, id: ViewId) {
        self.back.remove(&Some(id));
        if let Some(deck) = self.decks.remove(&id)
            && let Some(selection) = deck.selection
        {
            selection.slot.set(None)
        }
        if let Some(page) = self.members.remove(&id)
            && id == page.id()
        {
            page.set_visible(false);
            self.scopes.remove(&page.owner());
            self.roots.remove(&id);
        }
    }
}

impl<R: Renderer> Runtime<R> {
    fn pages(&self) -> &Pages {
        self.routes.pages.as_deref().expect("mounted pages")
    }
    pub(super) fn pages_mut(&mut self) -> &mut Pages {
        self.routes.pages.get_or_insert_with(Box::default)
    }
    pub(super) fn make_deck(&mut self, owner: ScopeId, id: ViewId, pages: PageContent) {
        let PageContent {
            frame,
            covers,
            motion,
            roots,
            initial,
            selection,
            transition,
            links,
        } = pages;
        let inset = self.pages_mut().inset.take() == Some(id);
        if let Some(binding) = &selection {
            binding.slot.set(Some(id))
        }
        // Even a bare stack created before the window exists must read this
        // window's accessibility settings at the time of each navigation.
        let transition = transition.then(|| self.models.build(rnkit_view::environment));
        let frame = frame.map(|frame| self.make_shell(owner, id, frame));
        self.pages_mut().decks.insert(
            id,
            Deck {
                frame,
                covers,
                motion,
                owner,
                active: initial,
                selection,
                transition,
                links,
                inset,
                tabs: roots
                    .into_iter()
                    .map(|root| Tab {
                        first: Some(root),
                        history: Vec::new(),
                    })
                    .collect(),
            },
        );
        // A new deck can be built under a modal or in an inactive tab.
        // Build the initial page even while input to this layer is gated.
        self.activate_tab(id, initial);
    }

    fn make_shell(&mut self, owner: ScopeId, deck: ViewId, frame: rnkit_view::PageFrame) -> Frame {
        let shell = self.ids.view();
        self.pages_mut().inherit(shell, Some(deck));
        self.routes.inherit_layer(shell, Some(deck));
        self.renderer
            .create(shell, Some(deck), Kind::Overlay, full_size());
        self.instance(owner).items.push(Item::View(shell));
        self.stats.created += 1;
        let slot = PageSlot::default();
        let mut appeared = Vec::new();
        self.attach(
            (frame.shell)(slot.clone()),
            super::Owner::Scope(owner),
            Some(shell),
            Some((Alignment::Center, Default::default(), None)),
            false,
            &mut appeared,
        );
        for id in appeared {
            self.scopes[&id].lifecycle.appear()
        }
        Frame {
            shell,
            slot: slot.get().expect("a place for the tab roots"),
            detail: frame.detail,
            inner: None,
            covered: None,
        }
    }

    pub(super) fn select_tab(&mut self, deck: ViewId, index: usize) {
        if !self.routes.accepts(deck) {
            return;
        }
        self.activate_tab(deck, index);
    }
    fn activate_tab(&mut self, deck: ViewId, index: usize) {
        let Some(d) = self.pages_mut().decks.get_mut(&deck) else {
            return;
        };
        let old = d.visible();
        let Some(tab) = d.tabs.get_mut(index) else {
            return;
        };
        if let Some(root) = tab.first.take() {
            #[cfg(rnkit_vm_guest)]
            let saved = d
                .selection
                .as_ref()
                .map(|b| rnkit_reactive::untracked(|| b.history[index].get()))
                .unwrap_or_default();
            let path = d.links.as_ref().and_then(|l| l.roots[index].clone());
            self.mount_page(
                Location {
                    deck,
                    index,
                    previous: None,
                    path,
                    title: "".into(),
                    dismissible: true,
                    covers: false,
                    motion: None,
                },
                root,
                Operation::Push,
            );
            #[cfg(rnkit_vm_guest)]
            for (title, dismissible, path, covers, motion, node) in
                rnkit_navigation::guest::restore(&saved)
            {
                let Some(from) = self.pages().decks[&deck].visible() else {
                    break;
                };
                let location = Location {
                    deck,
                    index,
                    previous: Some(from),
                    title: title.into(),
                    dismissible,
                    covers: self.pages().covers(Some(from), covers),
                    motion: motion.map(Transition::from_parts),
                    path: path.map(Into::into),
                };
                self.mount_page(location, node, Operation::Push);
            }
        } else if let Some(&next) = tab.history.last()
            && old != Some(next)
        {
            d.active = index;
            self.swap_page(old, next, VisitKind::Tab);
        }
    }

    /// Resolve the complete destination in one transition. Reuse the common
    /// prefix, so back/forward within a tab keeps the root and prior inputs.
    pub(super) fn open_route(
        &mut self,
        deck: ViewId,
        index: usize,
        pages: Vec<LinkedPage>,
        restore: bool,
    ) {
        if !self.routes.accepts(deck) {
            return;
        }
        let Some(d) = self.pages().decks.get(&deck) else {
            return;
        };
        let Some(root_path) = d
            .links
            .as_ref()
            .and_then(|links| links.roots.get(index))
            .cloned()
            .flatten()
        else {
            return;
        };
        let old = d.visible();
        let history = &d.tabs[index].history;
        // The root is retained independently of every detail and every other tab.
        let common = history
            .iter()
            .skip(1)
            .zip(pages.iter())
            .take_while(|(id, page)| self.pages().roots[id].path.as_ref() == Some(&page.path))
            .count();
        if d.active == index && common == pages.len() && history.len() == common + 1 {
            return;
        }
        let keep = history.len().min(common + 1);
        let mut previous = history.get(..keep).and_then(|ids| ids.last()).copied();
        let mut added = Vec::new();
        let mut appeared = Vec::new();
        let root = self.pages_mut().decks.get_mut(&deck).unwrap().tabs[index]
            .first
            .take();
        let kind = if restore {
            VisitKind::Restore
        } else if pages.is_empty() {
            VisitKind::Replace
        } else {
            VisitKind::Push
        };
        let build = catch_unwind(AssertUnwindSafe(|| {
            if let Some(node) = root {
                let location = Location {
                    deck,
                    index,
                    previous: None,
                    title: "".into(),
                    dismissible: true,
                    covers: false,
                    motion: None,
                    path: Some(root_path),
                };
                let id = self.attach_page(location, node, &mut appeared);
                added.push(id);
                previous = Some(id);
            }
            for page in pages.into_iter().skip(common) {
                let location = Location {
                    deck,
                    index,
                    previous,
                    title: page.title.into(),
                    dismissible: true,
                    covers: self
                        .pages()
                        .covers(previous, self.pages().decks[&deck].covers),
                    motion: None,
                    path: Some(page.path),
                };
                let id = self.attach_page(location, page.node, &mut appeared);
                added.push(id);
                previous = Some(id);
            }
        }));
        if let Err(payload) = build {
            // Leave the old visible branch in place if a builder panics. A lazy
            // root is a one-shot screen, so retain it for the next selection.
            for &id in added.iter().rev() {
                let gate = &self.pages().members[&id];
                if self.pages().roots[&id].previous.is_none() {
                    gate.set_visible(false);
                    self.pages_mut().decks.get_mut(&deck).unwrap().tabs[index]
                        .history
                        .push(id);
                    self.visibility(id);
                } else {
                    self.detach(gate.owner());
                }
            }
            resume_unwind(payload);
        }
        let Some(next) = previous else { return };
        let d = self.pages_mut().decks.get_mut(&deck).unwrap();
        d.active = index;
        let history = &mut d.tabs[index].history;
        let removed = history.split_off(keep);
        history.extend_from_slice(&added);
        for id in added {
            if id != next {
                self.pages().members[&id].set_visible(false);
                self.visibility(id);
            }
        }
        self.swap_page(old, next, kind);
        for retired in removed.into_iter().rev() {
            let scope = self.pages().members[&retired].owner();
            self.detach(scope);
        }
        for id in appeared {
            self.scopes[&id].lifecycle.appear()
        }
    }

    pub(super) fn change_page(
        &mut self,
        from: ViewId,
        operation: Operation,
        options: Options,
        build: Box<dyn FnOnce() -> Node>,
    ) {
        if !self.routes.accepts(from) {
            return;
        }
        let Some(original) = self.routes.pages.as_ref().and_then(|p| p.roots.get(&from)) else {
            return;
        };
        let mut location = original.clone();
        location.title = options.title.into();
        location.dismissible = options.dismissible;
        if self.pages().decks[&location.deck].visible() != Some(from) {
            return;
        }
        location.previous = match operation {
            Operation::Push => Some(from),
            Operation::Replace => location.previous,
            Operation::Reset => None,
        };
        let p = self.pages();
        let requested = options
            .shell
            .map_or(p.decks[&location.deck].covers, |shell| !shell);
        location.covers = p.covers(location.previous, requested);
        location.motion = options.transition;
        if let Some(links) = &self.pages().decks[&location.deck].links {
            location.path = if location.previous.is_none() {
                links.roots[location.index].clone()
            } else {
                options.path
            };
        }
        self.mount_page(location, build(), operation);
    }

    fn attach_page(
        &mut self,
        location: Location,
        node: Node,
        appeared: &mut Vec<ScopeId>,
    ) -> ViewId {
        assert!(
            matches!(
                &node,
                Node::Scope {
                    kind: Boundary::Screen,
                    ..
                }
            ),
            "a page must be a screen"
        );
        let deck = location.deck;
        let d = &self.pages().decks[&deck];
        let owner = d.owner;
        // The bars of a frame keep clear of the clock and the home indicator.
        let alone = d.inset && d.frame.is_none();
        let node = super::viewport(node);
        let id = self.ids.view();
        self.pages_mut().opening = Some((id, location));
        let mounted = catch_unwind(AssertUnwindSafe(|| {
            let mut attach = |node| {
                self.attach(
                    node,
                    super::Owner::Scope(owner),
                    Some(deck),
                    None,
                    false,
                    appeared,
                )
            };
            if alone {
                rnkit_view::open_screen(Default::default(), || {
                    attach(rnkit_view::inside_safe_area(node))
                })
            } else {
                attach(node)
            }
        }));
        if let Err(payload) = mounted {
            self.pages_mut().opening = None;
            if let Some(gate) = self.pages().members.get(&id) {
                self.detach(gate.owner());
            }
            resume_unwind(payload)
        }
        id
    }

    fn mount_page(&mut self, location: Location, node: Node, operation: Operation) {
        let Location { deck, index, .. } = location;
        let old = self.pages().decks[&deck].visible();
        let kind = match operation {
            Operation::Push if location.previous.is_none() => VisitKind::Tab,
            Operation::Push => VisitKind::Push,
            Operation::Replace | Operation::Reset => VisitKind::Replace,
        };
        let mut appeared = Vec::new();
        let id = self.attach_page(location, node, &mut appeared);
        let d = self.pages_mut().decks.get_mut(&deck).unwrap();
        d.active = index;
        let history = &mut d.tabs[index].history;
        let removed = match operation {
            Operation::Push => Vec::new(),
            Operation::Replace => history.pop().into_iter().collect(),
            Operation::Reset => std::mem::take(history),
        };
        history.push(id);
        #[cfg(rnkit_vm_guest)]
        let kind = if rnkit_navigation::guest::restoring() {
            VisitKind::Restore
        } else {
            kind
        };
        self.swap_page(old, id, kind);
        for retired in removed.into_iter().rev() {
            let scope = self.pages().members[&retired].owner();
            self.detach(scope);
        }
        for id in appeared {
            self.scopes[&id].lifecycle.appear()
        }
    }

    /// Insert a stable native root for this page before building the screen.
    pub(super) fn page_root(
        &mut self,
        scope: ScopeId,
        appeared: &mut Vec<ScopeId>,
    ) -> Option<ViewId> {
        let pages = self.routes.pages.as_mut()?;
        let (id, location) = pages.opening.take()?;
        let parent = pages.parent(Some(location.deck));
        let page = Page::new(id, scope, parent, location.previous.is_some());
        let deck = location.deck;
        let frame = pages.decks[&deck].frame.as_ref();
        let (container, frame) = match frame {
            Some(frame) if !location.covers => (frame.slot, None),
            Some(frame) => (deck, Some(frame.detail.clone())),
            None => (deck, None),
        };
        let detail = PageDetail {
            title: location.title.clone(),
            back: location.dismissible.then_some(id),
        };
        pages.roots.insert(id, location);
        pages.scopes.insert(scope, id);
        pages.members.insert(id, page);
        self.routes.inherit_layer(id, Some(deck));
        self.renderer
            .create(id, Some(container), Kind::Overlay, full_size());
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::view(
            id,
            Some(container),
            scope,
            "page",
            None,
            self.renderer.native_class(id),
        );
        self.instance(scope).items.push(Item::View(id));
        self.stats.created += 1;
        let Some(frame) = frame else {
            return Some(id);
        };
        let slot = PageSlot::default();
        self.attach(
            frame(detail, slot.clone()),
            super::Owner::Scope(scope),
            Some(id),
            Some((Alignment::Center, Default::default(), None)),
            false,
            appeared,
        );
        Some(slot.get().expect("a place for the page"))
    }

    fn swap_page(&mut self, old: Option<ViewId>, next: ViewId, kind: VisitKind) {
        if let Some(hidden) = old {
            self.pages().members[&hidden].set_visible(false);
            // Invalidate holds, captures and IME sessions of the outgoing page,
            // leaving the sidebar and unrelated controls alone.
            for (&id, (owner, input)) in &mut self.pointers {
                if !self.routes.accepts(id) {
                    owner.enter(|| input.cancel());
                }
            }
            for (&id, target) in &mut self.buttons {
                if !self.routes.accepts(id)
                    && let Some(i) = &mut target.interaction
                {
                    target.owner.enter(|| i.set(Default::default()));
                }
            }
            for (&id, (_, binding)) in &self.fields {
                if !self.routes.accepts(id)
                    && let Some(b) = self.bindings.get_mut(binding)
                    && let super::Property::Field(field) = &mut b.property
                    && field.cancel_composition()
                {
                    (self.notify)(*binding)
                }
            }
        }
        self.pages().members[&next].set_visible(true);
        self.animate_page_change(old, next, kind);
        // The shell can change its own page while a detail covers it.
        let p = self.pages();
        let d = &p.decks[&p.roots[&next].deck];
        if let Some(frame) = &d.frame {
            let shown = frame.inner.as_ref().map(|(id, _)| *id);
            let wanted = p.inner(d);
            let changed = [shown, wanted]
                .into_iter()
                .flatten()
                .filter(|&id| shown != wanted && Some(id) != old && id != next)
                .filter(|id| p.roots.contains_key(id))
                .collect::<Vec<_>>();
            for id in changed {
                self.inner_visibility(id);
            }
        }
        self.assign_back(self.routes.layer(next), old, Some(next));
        let p = self.pages();
        let d = &p.decks[&p.roots[&next].deck];
        if let Some(binding) = &d.selection {
            #[cfg(rnkit_vm_guest)]
            {
                let history = d.tabs[d.active].history.iter().skip(1).map(|id| {
                    let page = &p.roots[id];
                    (
                        *id,
                        page.title.as_ref(),
                        page.dismissible,
                        page.path.as_deref(),
                        page.covers,
                        page.motion.map(Transition::to_parts),
                    )
                });
                binding.history[d.active].set_if_changed(rnkit_navigation::guest::encode(history));
            }
            binding.active.set_if_changed(d.active);
            binding.detail.set_if_changed(p.detail(next));
            binding
                .inner
                .set_if_changed(p.inner(d).and_then(|id| p.detail(id)));
        }
        if let Some(links) = &d.links {
            links.visit.set_if_changed(
                p.roots[&next]
                    .path
                    .clone()
                    .map(|path| PageVisit { path, kind }),
            );
        }
    }

    // This is the sole transition decision for tab selection, push, replace
    // and back. Do not replay a transition on mount, restoration, focus or resize.
    fn animate_page_change(&mut self, old: Option<ViewId>, next: ViewId, kind: VisitKind) {
        let Some(old) = old.filter(|&id| id != next) else {
            return;
        };
        let p = self.pages();
        let deck = p.roots[&next].deck;
        let d = &p.decks[&deck];
        let Some(env) = d.transition else {
            return;
        };
        if kind == VisitKind::Restore || env.reduce_motion() {
            return;
        }
        // A page closes the way it opened. A tab change opens no page.
        let transition = match kind {
            VisitKind::Tab => Transition::platform(),
            VisitKind::Back => p.roots[&old].motion.unwrap_or(d.motion),
            _ => p.roots[&next].motion.unwrap_or(d.motion),
        };
        if transition.is_none() {
            return;
        }
        // A change inside the shell leaves its bars alone.
        let inside = !p.roots[&old].covers && !p.roots[&next].covers;
        let (container, from) = match &d.frame {
            Some(frame) if inside => (frame.slot, old),
            Some(frame) if !p.roots[&old].covers => (deck, frame.shell),
            _ => (deck, old),
        };
        // Ephemeral commands don't enter the reconnect snapshot.
        let switch = PageSwitch {
            kind,
            from,
            transition,
        };
        self.renderer.perform(container, &Hook::new(switch));
        self.stats.writes += 1;
    }

    // Nested stacks compete for one native back action per window/dialog.
    // The newest visible detail gets it. A hidden descendant cannot steal it.
    fn assign_back(&mut self, layer: Option<ViewId>, old: Option<ViewId>, next: Option<ViewId>) {
        let p = self.pages();
        let previous = p.back.get(&layer).copied();
        let current = p
            .decks
            .values()
            .filter_map(Deck::visible)
            .filter(|id| {
                p.roots.get(id).is_some_and(|r| r.previous.is_some())
                    && self.routes.layer(*id) == layer
                    && p.accepts(*id)
            })
            .max_by_key(|v| v.generation());
        if previous != current {
            if let Some(id) = current {
                self.pages_mut().back.insert(layer, id);
            } else {
                self.pages_mut().back.remove(&layer);
            }
            if let Some(id) = previous
                && Some(id) != old
                && Some(id) != next
                && self.pages().roots.contains_key(&id)
            {
                self.visibility(id);
            }
        }
        if let Some(id) = old {
            self.visibility(id);
        }
        if let Some(id) = next {
            self.visibility(id);
        }
        if previous != current
            && let Some(id) = current
            && Some(id) != next
            && Some(id) != old
        {
            self.visibility(id);
        }
    }

    pub(super) fn refresh_back(&mut self) {
        let Some(p) = self.routes.pages.as_ref() else {
            return;
        };
        let lost = p
            .back
            .iter()
            .filter_map(|(&layer, id)| (!p.roots.contains_key(id)).then_some(layer))
            .collect::<Vec<_>>();
        for layer in lost {
            self.assign_back(layer, None, None);
        }
    }

    /// Handle one system back request. Returns false at a tab or stack root,
    /// allowing the OS to apply its normal window-level back behavior.
    pub fn system_back(&mut self) -> bool {
        #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
        if let Some(vm) = self.preview.as_ref().filter(|vm| vm.active) {
            let done = vm.session.borrow_mut().back(&mut self.renderer);
            return self.finish_preview_input(done);
        }
        if let Some(id) = self
            .buttons
            .iter()
            .filter(|(id, target)| {
                target.drawer_close && target.enabled && self.routes.accepts(**id)
            })
            .map(|(&id, _)| id)
            .max_by_key(|id| id.generation())
        {
            return self.press(id);
        }
        let layer = self.active_presentation();
        if let Some(&id) = self.routes.pages.as_ref().and_then(|p| p.back.get(&layer)) {
            if self.pages().roots[&id].dismissible {
                return self.press(id);
            }
            return true;
        }
        if let Some(id) = layer {
            self.dismiss(id);
            return true;
        }
        false
    }

    fn page_state(&self, id: ViewId) -> PageState {
        let p = self.pages();
        let here = &p.roots[&id];
        let d = &p.decks[&here.deck];
        let presentation = self.routes.layer(id);
        let (container, visible) = match &d.frame {
            Some(frame) if !here.covers => (frame.slot, p.inner(d) == Some(id)),
            _ => (here.deck, d.visible() == Some(id)),
        };
        // Below the first covering detail lies the whole shell.
        let previous = here.previous.map(|before| match &d.frame {
            Some(frame) if here.covers && p.roots.get(&before).is_some_and(|page| !page.covers) => {
                frame.shell
            }
            _ => before,
        });
        PageState {
            tab_index: here.index,
            container,
            system_back: p.back.get(&presentation) == Some(&id),
            presentation,
            previous,
            title: here.title.clone(),
            dismissible: here.dismissible,
            visible,
            covers: here.covers,
        }
    }

    /// Keep the current page in the shell, even below a covering detail.
    fn inner_visibility(&mut self, id: ViewId) {
        let state = self.page_state(id);
        let p = self.pages_mut();
        let frame = p.decks.get_mut(&p.roots[&id].deck).unwrap().frame.as_mut();
        let frame = frame.expect("framed pages");
        if state.visible {
            let shown = (id, state.clone());
            if frame.inner.as_ref() == Some(&shown) {
                return;
            }
            frame.inner = Some(shown);
        }
        self.renderer.configure(id, 0, &Hook::new(state));
        self.stats.writes += 1;
    }

    fn shell_visibility(&mut self, deck: ViewId) {
        let presentation = self.routes.layer(deck);
        let p = self.pages_mut();
        let d = p.decks.get_mut(&deck).unwrap();
        let covered = d.visible().is_some_and(|id| p.roots[&id].covers);
        let tab_index = d.active;
        let frame = d.frame.as_mut().expect("framed pages");
        if frame.covered.replace(covered) == Some(covered) {
            return;
        }
        let shell = frame.shell;
        let state = PageState {
            tab_index,
            container: deck,
            system_back: false,
            presentation,
            previous: None,
            title: "".into(),
            dismissible: false,
            visible: !covered,
            covers: false,
        };
        self.renderer.configure(shell, 0, &Hook::new(state));
        self.stats.writes += 1;
    }

    fn visibility(&mut self, id: ViewId) {
        let p = self.pages();
        let here = &p.roots[&id];
        if p.decks[&here.deck].frame.is_some() && !here.covers {
            let deck = here.deck;
            self.inner_visibility(id);
            self.shell_visibility(deck);
            return;
        }
        let state = self.page_state(id);
        self.renderer.configure(id, 0, &Hook::new(state));
        self.stats.writes += 1;
    }

    /// A back callback names the exact visible page. Root tabs have no previous page.
    pub(super) fn pop_page(&mut self, id: ViewId) -> bool {
        let Some(pages) = self.routes.pages.as_ref() else {
            return false;
        };
        let Some(here) = pages.roots.get(&id) else {
            return false;
        };
        if here.previous.is_none()
            || !self.routes.accepts(id)
            || pages.decks[&here.deck].visible() != Some(id)
        {
            return false;
        }
        let owner = pages.members[&id].owner();
        self.detach(owner)
    }
    // Covers both explicit back and typed finish. A reset removes retired
    // entries from history first and therefore cannot reveal old screens.
    pub(super) fn leaving_page(&mut self, scope: ScopeId) {
        let Some(pages) = self.routes.pages.as_mut() else {
            return;
        };
        let Some(&id) = pages.scopes.get(&scope) else {
            return;
        };
        let loc = &pages.roots[&id];
        let deck = pages.decks.get_mut(&loc.deck).expect("retained page owner");
        let history = &mut deck.tabs[loc.index].history;
        if history.last() == Some(&id) {
            history.pop();
            if deck.active == loc.index
                && let Some(&previous) = history.last()
            {
                self.swap_page(Some(id), previous, VisitKind::Back);
            }
        }
    }
}

fn full_size() -> Layout {
    Layout {
        placement: Some(Alignment::Center),
        fill_width: true,
        fill_height: true,
        ..Layout::default()
    }
}
