//! Validate a complete batch before mutating the UI. Guest IDs are local to
//! one module. Native IDs stay monotonic for the lifetime of the window.
use crate::{Input, Op, decode};
use rnkit_core::{Hook, Ids, ViewId};
use rnkit_platform::Event;
use rnkit_renderer::{Kind, Layout, PageState, PageSwitch, Renderer, commands::Command};
use std::collections::{BTreeMap, HashMap, HashSet};
mod native;

/// A validated first render. Holds the new guest's bindings until install.
pub struct Prepared {
    ops: Vec<Op>,
    views: native::Plan,
}

#[cfg(debug_assertions)]
type ScrollSlot = (Option<(usize, bool)>, bool);

#[derive(Default)]
pub struct Controls {
    ids: std::rc::Rc<Ids>,
    #[cfg(all(feature = "inspect", debug_assertions))]
    scope: Option<rnkit_core::ScopeId>,
    native: BTreeMap<u64, ViewId>,
    guest: HashMap<ViewId, u64>,
    nodes: HashMap<u64, (u64, Kind)>,
    registered: HashMap<u64, native::Instance>,
    animated: HashSet<u64>,
    bar: Option<(u64, u64)>,
    history: Option<(u64, u64)>,
    #[cfg(debug_assertions)]
    offsets: HashMap<u64, u32>,
    #[cfg(debug_assertions)]
    pages: HashMap<u64, (usize, bool)>,
}

impl Controls {
    pub fn with_ids(ids: std::rc::Rc<Ids>) -> Self {
        Self {
            ids,
            ..Self::default()
        }
    }
    /// Only currently mounted instances can delay a development reload.
    pub fn reload_held(&self) -> bool {
        self.registered.values().any(|v| v.view.session.held())
    }
    /// The native view behind a view of the guest.
    pub fn native(&self, key: u64) -> Option<ViewId> {
        self.native.get(&key).copied()
    }
    pub fn accepts(&self, batch: &[u8]) -> bool {
        self.prepare(batch).is_ok()
    }
    pub fn clear(&mut self, r: &mut dyn Renderer) {
        self.clear_for(r, &mut native::Plan::default());
        r.finish_updates();
    }

    fn clear_for(&mut self, r: &mut dyn Renderer, next: &mut native::Plan) {
        let matches = next.matches(&self.registered);
        for (&key, &id) in self.native.iter().rev() {
            let moved = matches.get(&key).is_some_and(|&new| {
                next.transfer(self.registered.remove(&key).unwrap(), new, id, r)
            });
            if !moved {
                r.remove(id);
            }
            #[cfg(all(feature = "inspect", debug_assertions))]
            if self.scope.is_some() {
                rnkit_inspect::removed(id);
            }
        }
        #[cfg(all(feature = "inspect", debug_assertions))]
        if let Some(scope) = self.scope.take() {
            rnkit_inspect::disposed(scope);
        }
        self.native.clear();
        self.guest.clear();
        self.nodes.clear();
        self.registered.clear();
        self.animated.clear();
        self.bar = None;
        self.history = None;
        #[cfg(debug_assertions)]
        self.offsets.clear();
        #[cfg(debug_assertions)]
        self.pages.clear();
    }
    pub fn input(&mut self, event: Event) -> Option<Input> {
        if let Event::Scroll(id, _offset, _max) = &event {
            let key = *self.guest.get(id)?;
            // A pull to load again is no position.
            #[cfg(debug_assertions)]
            if *_offset != rnkit_layout::PULLED {
                self.offsets.insert(key, (*_offset).min(*_max));
            }
            // Keep ordinary scroll events inside the native host.
            if matches!(self.nodes.get(&key), Some((_,Kind::Scroll(spec))) if !spec.observe) {
                return None;
            }
        }
        let key = |id| self.guest.get(&id).copied();
        Some(match event {
            Event::Bar(id, index, action) => {
                let (deck, token) = self.bar?;
                if key(id)? != deck {
                    return None;
                }
                Input::Bar(token, index, action)
            }
            Event::BrowserPath(id, path) => {
                let (deck, owner) = self.history?;
                if key(id)? != deck || !rnkit_core::valid_page_path(&path) {
                    return None;
                }
                Input::BrowserPath(owner, path)
            }
            Event::Press(id) => Input::Press(key(id)?),
            Event::Edit(id, edit) => Input::Edit(key(id)?, edit),
            Event::Interaction(id, change) => Input::Interaction(key(id)?, change),
            Event::Adjust(id, value) => Input::Adjust(key(id)?, value),
            Event::Scroll(id, offset, max) => Input::Scroll(key(id)?, offset, max),
            Event::Pointer(id, batch) => Input::Pointer(key(id)?, batch),
            Event::Close => return None,
        })
    }

    fn validate(&self, ops: &[Op], full: bool) -> bool {
        use Command as C;
        // Only shadow structure for batches with structural changes.
        let mut added = HashMap::new();
        let mut removed = HashSet::new();
        let mut root = false;
        let mut history = if full { None } else { self.history };
        let mut last = if full {
            0
        } else {
            self.native.last_key_value().map_or(0, |(&k, _)| k)
        };
        for op in ops {
            let key = op.id();
            let find = |k: &u64| {
                if removed.contains(k) {
                    None
                } else {
                    added
                        .get(k)
                        .or_else(|| if full { None } else { self.nodes.get(k) })
                }
            };
            let new = match op {
                Op::Standard(C::Create(_, parent, kind, _)) => Some((*parent, kind.clone())),
                Op::Image(_, parent, frame, _) => {
                    Some((*parent, Kind::Native(Hook::new(frame.clone()))))
                }
                Op::Native(_, parent, _, _) => Some((*parent, Kind::Native(Hook::new(())))),
                _ => None,
            };
            if let Some((parent, kind)) = new {
                if key <= last
                    || (parent != 0
                        && !matches!(
                            find(&parent),
                            Some((
                                _,
                                Kind::Stack(_)
                                    | Kind::Overlay
                                    | Kind::Scroll(_)
                                    | Kind::Presentation(_)
                                    | Kind::Pressable { .. }
                            ))
                        ))
                {
                    return false;
                }
                if parent == 0 {
                    root = true;
                }
                last = key;
                added.insert(key, (parent, kind));
                continue;
            }
            if matches!(op, Op::Device(_)) {
                continue;
            }
            let Some((_, kind)) = find(&key) else {
                return false;
            };
            let valid = match op {
                Op::Standard(c) => match c {
                    C::Configure(..) | C::Create(..) => false,
                    C::Text(..) => matches!(
                        kind,
                        Kind::Text
                            | Kind::Button
                            | Kind::StyledButton { .. }
                            | Kind::Pressable { .. }
                            | Kind::TextField(_)
                            | Kind::TextArea(_)
                            | Kind::SecretField(_)
                            | Kind::Presentation(_)
                            | Kind::Level(_)
                    ),
                    C::Enabled(..) => matches!(
                        kind,
                        Kind::Button
                            | Kind::StyledButton { .. }
                            | Kind::Pressable { .. }
                            | Kind::Level(_)
                    ),
                    C::Level(..) => matches!(kind, Kind::Level(_)),
                    C::Content(..) => matches!(
                        kind,
                        Kind::Overlay | Kind::Stack(_) | Kind::Button | Kind::StyledButton { .. }
                    ),
                    C::Scroll(..) => matches!(kind, Kind::Scroll(_)),
                    C::Field(..) => matches!(
                        kind,
                        Kind::TextField(_) | Kind::TextArea(_) | Kind::SecretField(_)
                    ),
                    C::Show(..) => matches!(kind, Kind::Presentation(_)),
                    C::Remove(..) => {
                        if history.is_some_and(|(deck, _)| deck == key) {
                            history = None;
                        }
                        removed.insert(key)
                    }
                    _ => true,
                },
                Op::PageSwitch(_, kind_of_visit, from, _) => {
                    matches!(kind, Kind::Overlay)
                        && find(from).is_some()
                        && *kind_of_visit != rnkit_core::VisitKind::Restore
                }
                Op::History(_, msg) => {
                    let owner = (key, msg.owner);
                    let unique = history.is_none_or(|active| active == owner);
                    history = Some(owner);
                    unique && matches!(kind, Kind::Overlay) && msg.valid()
                }
                Op::KeyboardOverlay(..) => matches!(find(&key), Some((0, Kind::Overlay))),
                Op::Bars(_, msg) => matches!(find(&key), Some((0, Kind::Overlay))) && msg.valid(),
                Op::Drawer(
                    _,
                    rnkit_platform::DrawerInput::Surface { .. }
                    | rnkit_platform::DrawerInput::Sidebar { .. },
                ) => {
                    matches!(kind, Kind::Overlay)
                }
                Op::Drawer(_, rnkit_platform::DrawerInput::Dismiss) => {
                    matches!(kind, Kind::Pressable { .. })
                }
                Op::Motion(..) => {
                    added.contains_key(&key) || (!full && self.animated.contains(&key))
                }
                Op::Source(..) => {
                    matches!(kind, Kind::Native(h) if h.get::<rnkit_image::Frame>().is_some())
                }
                Op::NativeValue(..) => matches!(kind, Kind::Native(_)),
                Op::Page {
                    container,
                    presentation,
                    previous,
                    ..
                } => {
                    matches!(find(container), Some((_, Kind::Overlay)))
                        && presentation
                            .iter()
                            .chain(previous)
                            .all(|id| find(id).is_some())
                }
                _ => true,
            };
            if !valid {
                return false;
            }
        }
        (!full || root)
            && (removed.is_empty()
                || added
                    .iter()
                    .chain(self.nodes.iter().filter(|_| !full))
                    .all(|(id, (parent, _))| removed.contains(id) || !removed.contains(parent)))
    }

    fn create(&mut self, r: &mut dyn Renderer, key: u64, parent: u64, kind: Kind, layout: Layout) {
        let id = self.ids.view();
        self.nodes.insert(key, (parent, kind.clone()));
        #[cfg(debug_assertions)]
        let mut kind = kind;
        #[cfg(debug_assertions)]
        if let Kind::Scroll(spec) = &mut kind {
            spec.observe = true;
        }
        let parent = self.native.get(&parent).copied();
        #[cfg(all(feature = "inspect", debug_assertions))]
        if let Some(scope) = self.scope {
            rnkit_inspect::view(
                id,
                parent,
                scope,
                rnkit_runtime::preview::control(&kind),
                None,
                None,
            );
        }
        self.native.insert(key, id);
        self.guest.insert(id, key);
        if self.animated.contains(&key) {
            r.create_motion(id, parent, kind, layout);
        } else {
            r.create(id, parent, kind, layout);
        }
        // Only now does the view exist. Android and Windows tell its class later.
        #[cfg(all(feature = "inspect", debug_assertions))]
        if self.scope.is_some()
            && let Some(name) = r.native_class(id)
        {
            rnkit_inspect::native_class(id.window(), id.generation(), name);
        }
    }

    // Restore only an unambiguous scroller on the same tab and axis. Guest
    // IDs may change when another view is inserted earlier in the tree.
    #[cfg(debug_assertions)]
    fn scrollers(&self) -> HashMap<ScrollSlot, Option<u64>> {
        let mut slots = HashMap::new();
        for (&key, (parent, kind)) in &self.nodes {
            let Kind::Scroll(spec) = kind else { continue };
            let mut page = None;
            let mut next = *parent;
            while next != 0 {
                if let Some(tab) = self.pages.get(&next) {
                    page = Some(*tab);
                    break;
                }
                let Some((p, _)) = self.nodes.get(&next) else {
                    break;
                };
                next = *p;
            }
            slots
                .entry((page, spec.axis == rnkit_layout::Axis::Vertical))
                .and_modify(|v| *v = None)
                .or_insert(Some(key));
        }
        slots
    }
    pub fn prepare(&self, bytes: &[u8]) -> Result<Prepared, String> {
        self.prepare_decoded(decode(bytes)?)
    }
    /// Check a replacement after the caller has established that this host
    /// understands the commands. An invalid tree is an error in the screen.
    pub fn prepare_decoded(&self, ops: Vec<Op>) -> Result<Prepared, String> {
        self.checked(ops, true)
    }
    fn checked(&self, ops: Vec<Op>, full: bool) -> Result<Prepared, String> {
        if !self.validate(&ops, full) {
            return Err("invalid view tree or command target".into());
        }
        let views = native::Plan::prepare(&ops, &self.registered, full)?;
        Ok(Prepared { ops, views })
    }
    pub fn apply(&mut self, r: &mut dyn Renderer, bytes: &[u8], full: bool) -> Result<(), String> {
        let prepared = self.checked(decode(bytes)?, full)?;
        self.commit(r, prepared, full);
        Ok(())
    }
    pub fn install(&mut self, r: &mut dyn Renderer, prepared: Prepared) {
        self.commit(r, prepared, true);
    }
    fn commit(&mut self, r: &mut dyn Renderer, prepared: Prepared, full: bool) {
        let Prepared { ops, mut views } = prepared;
        #[cfg(debug_assertions)]
        let offsets = if full && !self.offsets.is_empty() {
            self.scrollers()
                .into_iter()
                .filter_map(|(slot, key)| Some((slot, *self.offsets.get(&key?)?)))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        if full {
            self.clear_for(r, &mut views);
            #[cfg(all(feature = "inspect", debug_assertions))]
            {
                let scope = self.ids.scope();
                drop(rnkit_inspect::scope(scope, None, None, "component"));
                self.scope = Some(scope);
            }
        }
        for op in &ops {
            if let Op::Motion(key, _) = op {
                self.animated.insert(*key);
            }
        }
        use Command as C;
        for op in ops {
            let key = op.id();
            if !full
                && !self.registered.is_empty()
                && !matches!(op, Op::NativeValue(..))
                && let Some(view) = self.registered.get_mut(&key)
            {
                view.modified();
            }
            let id = || self.native[&key];
            match op {
                Op::Device(call) => rnkit_platform::device::host::perform(call),
                Op::Web(_, property) => {
                    // The same guest runs on every host. Others skip it.
                    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
                    r.perform(id(), &Hook::new(property));
                    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
                    let _ = property;
                }
                Op::Image(_, parent, frame, layout) => {
                    self.create(r, key, parent, Kind::Native(Hook::new(frame)), layout)
                }
                Op::Native(_, parent, _, layout) => {
                    let instance = views.new.remove(&key).expect("prepared native view");
                    self.create(
                        r,
                        key,
                        parent,
                        Kind::Native(
                            views
                                .mounts
                                .get(&key)
                                .unwrap_or(&instance.view.create)
                                .clone(),
                        ),
                        layout,
                    );
                    self.registered.insert(key, instance);
                }
                Op::NativeValue(_, value) => {
                    if let Some(change) = views.values.pop_front().expect("prepared native value") {
                        self.registered.get_mut(&key).unwrap().updated(value);
                        for (slot, hook) in change() {
                            r.configure(id(), slot, &hook);
                        }
                    } else if !views.mounts.contains_key(&key) {
                        for (slot, hook) in self.registered[&key].view.initial.iter().enumerate() {
                            r.configure(id(), slot, hook);
                        }
                    }
                }
                Op::PageSwitch(_, kind, from, transition) => {
                    if !full {
                        let from = self.native[&from];
                        r.perform(
                            id(),
                            &Hook::new(PageSwitch {
                                kind,
                                from,
                                transition,
                            }),
                        );
                    }
                }
                Op::History(_, update) => {
                    self.history = Some((key, update.owner));
                    r.configure(id(), 0, &Hook::new(update));
                }
                Op::KeyboardOverlay(_, enabled) => {
                    if cfg!(any(target_os = "ios", target_os = "android")) {
                        r.configure(id(), 0, &Hook::new(rnkit_layout::KeyboardOverlay(enabled)));
                    }
                }
                Op::Bars(_, bar) => {
                    if let rnkit_platform::bars::Bars::Install { token, .. } = &bar {
                        self.bar = Some((key, *token));
                    }
                    r.configure(id(), 0, &Hook::new(bar));
                }
                Op::Source(_, source, asked) => {
                    // The pool of this host tells its own number. Pass the
                    // answer on under the number of the guest.
                    let watch = if asked == 0 {
                        0
                    } else {
                        use rnkit_platform::device::{Response, host::promise};
                        let watch = rnkit_image::status::token();
                        let answer = promise(asked);
                        rnkit_image::status::wait(watch, move |loaded| {
                            answer(if loaded {
                                Response::Done
                            } else {
                                Response::Nothing
                            })
                        });
                        watch
                    };
                    r.configure(id(), 0, &Hook::new(crate::ImageSource(source, watch)))
                }
                Op::Motion(_, value) => r.configure(id(), 0, &Hook::new(value)),
                Op::Drawer(_, input) => {
                    use rnkit_platform::DrawerInput;
                    let supported = match input {
                        DrawerInput::Sidebar { .. } => cfg!(any(target_os = "macos", windows)),
                        DrawerInput::Surface { .. } => {
                            cfg!(any(target_os = "ios", target_os = "android"))
                        }
                        DrawerInput::Dismiss => cfg!(target_os = "android"),
                    };
                    if supported {
                        r.configure(id(), 0, &Hook::new(input));
                    }
                }
                Op::Pointer(_, value) => r.configure(id(), 0, &Hook::new(value)),
                Op::Timer(_, value) => r.configure(id(), 0, &Hook::new(value)),
                Op::Page {
                    tab_index,
                    container,
                    presentation,
                    previous,
                    system_back,
                    title,
                    dismissible,
                    visible,
                    covers,
                    ..
                } => {
                    #[cfg(debug_assertions)]
                    self.pages.insert(key, (tab_index, previous.is_some()));
                    let map = |k| self.native[&k];
                    r.configure(
                        id(),
                        0,
                        &Hook::new(PageState {
                            tab_index,
                            container: map(container),
                            presentation: presentation.map(map),
                            previous: previous.map(map),
                            system_back,
                            title,
                            dismissible,
                            visible,
                            covers,
                        }),
                    );
                }
                Op::Standard(cmd) => match cmd {
                    C::Create(_, parent, kind, layout) => self.create(r, key, parent, kind, layout),
                    C::Text(_, s) => r.set_text(id(), &s),
                    C::Enabled(_, v) => r.set_enabled(id(), v),
                    C::Level(_, v) => r.set_level(id(), v),
                    C::Paint(_, v) => r.set_paint(id(), v),
                    C::Translate(_, v) => r.set_translation(id(), v),
                    C::Scroll(_, v) => {
                        #[cfg(debug_assertions)]
                        self.offsets.insert(key, 0);
                        r.scroll_to(id(), v)
                    }
                    C::Show(_) => r.show_presentation(id()),
                    C::Typography(_, v) => r.configure(id(), 0, &Hook::new(v)),
                    C::Font(_, v) => r.configure(id(), 0, &Hook::new(v)),
                    C::Refreshing(_, on) => {
                        r.configure(id(), 0, &Hook::new(rnkit_layout::Refreshing(on)))
                    }
                    C::Around(_, ask) => r.configure(id(), 0, &Hook::new(ask)),
                    C::Decoration(_, v) => r.configure(id(), 0, &Hook::new(v)),
                    C::Content(_, v) => r.configure(id(), 0, &Hook::new(v)),
                    C::Accessibility(_, v) => r.configure(id(), 0, &Hook::from_shared(v)),
                    C::Field(_, v) => r.perform(id(), &Hook::new(v)),
                    C::Remove(_) => {
                        if self.history.is_some_and(|(deck, _)| deck == key) {
                            self.history = None;
                        }
                        let id = self.native.remove(&key).unwrap();
                        self.guest.remove(&id);
                        self.nodes.remove(&key);
                        self.registered.remove(&key);
                        #[cfg(debug_assertions)]
                        self.pages.remove(&key);
                        #[cfg(debug_assertions)]
                        self.offsets.remove(&key);
                        self.animated.remove(&key);
                        r.remove(id);
                        #[cfg(all(feature = "inspect", debug_assertions))]
                        rnkit_inspect::removed(id);
                    }
                    C::Configure(..) => unreachable!("native-only hook"),
                },
            }
        }
        #[cfg(debug_assertions)]
        if !offsets.is_empty() {
            let slots = self.scrollers();
            for (slot, offset) in offsets {
                if offset > 0
                    && let Some(&Some(key)) = slots.get(&slot)
                    && !self.offsets.contains_key(&key)
                {
                    self.offsets.insert(key, offset);
                    r.scroll_to(
                        self.native[&key],
                        rnkit_layout::ScrollTarget::Offset(offset),
                    );
                }
            }
        }
        // Restoring an offset is part of the replacement. Finish once,
        // after all siblings and their restored state have reached the host.
        r.finish_updates();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_core::{PageVisit, VisitKind};
    use rnkit_platform::browser::{Address, History, Update};
    use rnkit_renderer::commands::Commands;

    fn deck(id: u64) -> Command {
        Command::Create(id, 0, Kind::Overlay, Layout::default())
    }

    fn bind(id: u64, owner: u64, path: &str) -> Command {
        Command::Configure(
            id,
            Hook::new(Update {
                owner,
                mode: History::Details,
                address: Address::Path,
                visit: Some(PageVisit {
                    path: path.into(),
                    kind: VisitKind::Push,
                }),
            }),
        )
    }

    #[cfg(debug_assertions)]
    #[test]
    fn reload_finishes_after_scroll_restoration_and_only_for_accepted_batches() {
        use rnkit_renderer::{Axis, Paint, Point, ScrollSpec, ScrollTarget};
        #[derive(Default)]
        struct Trace(Vec<&'static str>);
        impl Renderer for Trace {
            fn create(&mut self, _: ViewId, _: Option<ViewId>, _: Kind, _: Layout) {
                self.0.push("create");
            }
            fn remove(&mut self, _: ViewId) {
                self.0.push("remove");
            }
            fn configure(&mut self, _: ViewId, _: usize, _: &Hook) {}
            fn set_translation(&mut self, _: ViewId, _: Point) {}
            fn set_paint(&mut self, _: ViewId, _: Paint) {}
            fn set_text(&mut self, _: ViewId, _: &str) {}
            fn set_level(&mut self, _: ViewId, _: u16) {}
            fn set_enabled(&mut self, _: ViewId, _: bool) {}
            fn scroll_to(&mut self, _: ViewId, target: ScrollTarget) {
                assert_eq!(target, ScrollTarget::Offset(42));
                self.0.push("scroll");
            }
            fn finish_updates(&mut self) {
                self.0.push("finish");
            }
        }
        let screen = |id| {
            crate::encode(vec![Command::Create(
                id,
                0,
                Kind::Scroll(ScrollSpec {
                    axis: Axis::Vertical,
                    indicators: true,
                    observe: true,
                    android: Default::default(),
                    ios: Default::default(),
                    macos: Default::default(),
                    windows: Default::default(),
                }),
                Layout::default(),
            )])
        };
        let mut ui = Trace::default();
        let mut controls = Controls::default();
        controls.apply(&mut ui, &screen(1), true).unwrap();
        assert_eq!(ui.0, ["create", "finish"]);
        ui.0.clear();
        controls.input(Event::Scroll(controls.native[&1], 42, 120));
        let prepared = controls.prepare(&screen(2)).unwrap();
        controls.install(&mut ui, prepared);
        assert_eq!(ui.0, ["remove", "create", "scroll", "finish"]);
        ui.0.clear();
        let bad = crate::encode(vec![Command::Remove(9)]);
        assert!(controls.apply(&mut ui, &bad, false).is_err());
        assert!(ui.0.is_empty());
        let change = crate::encode(vec![Command::Scroll(2, ScrollTarget::Offset(42))]);
        controls.apply(&mut ui, &change, false).unwrap();
        assert_eq!(ui.0, ["scroll", "finish"]);
        ui.0.clear();
        controls.clear(&mut ui);
        assert_eq!(ui.0, ["remove", "finish"]);
    }

    #[test]
    fn navigation_motion_runs_once_and_is_not_replayed_on_reconnect() {
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let transition = |kind| {
            let transition = rnkit_renderer::Transition::slide_up();
            Command::Configure(
                1,
                Hook::new(PageSwitch {
                    kind,
                    from: Ids::default().view(),
                    transition,
                }),
            )
        };
        let has_motion = |commands: &[Command]| {
            commands.iter().any(|c| {
                matches!(
                    c, Command::Configure(_, hook) if hook.get::<PageSwitch>().is_some()
                )
            })
        };
        let full = crate::encode(vec![deck(1), transition(VisitKind::Push)]);
        controls.apply(&mut ui, &full, true).unwrap();
        assert!(!has_motion(&ui.take()));
        let change = crate::encode(vec![transition(VisitKind::Back)]);
        controls.apply(&mut ui, &change, false).unwrap();
        assert!(has_motion(&ui.take()));
        assert!(!has_motion(&ui.snapshot()));
        assert!(!controls.accepts(&crate::encode(vec![
            deck(1),
            transition(VisitKind::Restore)
        ])));
        let button = Command::Create(1, 0, Kind::Button, Layout::default());
        assert!(!controls.accepts(&crate::encode(vec![button, transition(VisitKind::Tab)])));
    }

    #[test]
    fn only_the_current_document_owner_receives_valid_paths() {
        let mut controls = Controls::default();
        let mut ui = Commands::default();
        let render = crate::encode(vec![deck(1), deck(2), bind(2, 7, "/library")]);
        controls.apply(&mut ui, &render, true).unwrap();
        let event = |id| Event::BrowserPath(id, "/library/river".into());
        let old = controls.native[&2];
        assert!(controls.input(event(controls.native[&1])).is_none());
        assert!(
            controls
                .input(Event::BrowserPath(old, "//host".into()))
                .is_none()
        );
        assert!(
            matches!(controls.input(event(old)), Some(Input::BrowserPath(7, path)) if path == "/library/river")
        );
        let conflict = crate::encode(vec![bind(1, 3, "/saved")]);
        assert!(controls.apply(&mut ui, &conflict, false).is_err());
        let replace = crate::encode(vec![Command::Remove(2), bind(1, 3, "/saved")]);
        controls.apply(&mut ui, &replace, false).unwrap();
        assert!(controls.input(event(old)).is_none());
        let next = controls.native[&1];
        assert!(matches!(
            controls.input(event(next)),
            Some(Input::BrowserPath(3, _))
        ));
        controls.apply(&mut ui, &render, true).unwrap();
        assert!(controls.input(event(next)).is_none());
        assert!(controls.input(event(old)).is_none());
    }

    #[test]
    fn invalid_history_updates_fail_before_mount() {
        let controls = Controls::default();
        for (token, path) in [
            (0, "/library"),
            (1, "/../notes"),
            (1, "/x?y"),
            (1, "//host"),
        ] {
            assert!(!controls.accepts(&crate::encode(vec![deck(1), bind(1, token, path)])));
        }
        let button = Command::Create(1, 0, Kind::Button, Layout::default());
        assert!(!controls.accepts(&crate::encode(vec![button, bind(1, 1, "/notes")])));
    }
}
