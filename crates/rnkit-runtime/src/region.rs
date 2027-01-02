use super::{Binding, Boundary, Item, Node, Property, Runtime, Tracker};
use rnkit_core::{BindingId, ScopeId, ViewId};
use rnkit_renderer::Renderer;
use rnkit_view::{Selection, Selector};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

pub(super) struct Region {
    owner: ScopeId,
    in_action: bool,
    viewport: bool,
    around: rnkit_view::Around,
    selector: Selector,
    motion: Option<rnkit_view::Environment>,
    child: Option<ScopeId>,
}

impl<R: Renderer> Runtime<R> {
    fn region_root(&self, id: ScopeId) -> Option<ViewId> {
        self.scopes
            .get(&id)?
            .items
            .iter()
            .find_map(|item| match item {
                Item::View(view) => Some(*view),
                Item::Child(child) => self.region_root(*child),
                _ => None,
            })
    }

    fn animate_region(
        &mut self,
        parent: ViewId,
        from: ViewId,
        to: ViewId,
        transition: rnkit_renderer::Transition,
    ) {
        use rnkit_core::{Hook, PageState, VisitKind};
        use rnkit_renderer::PageSwitch;
        // Both children must still exist for native capture. These commands
        // are transient, so reconnect never replays a swap.
        self.renderer.perform(
            parent,
            &Hook::new(PageSwitch {
                kind: VisitKind::Replace,
                from,
                transition,
            }),
        );
        for (view, visible) in [(from, false), (to, true)] {
            self.renderer.perform(
                view,
                &Hook::new(PageState {
                    tab_index: 0,
                    container: parent,
                    system_back: false,
                    presentation: None,
                    previous: None,
                    title: "".into(),
                    dismissible: false,
                    visible,
                    covers: false,
                }),
            );
        }
        self.stats.writes += 3;
    }

    pub(super) fn mount_region(
        &mut self,
        owner: ScopeId,
        view: ViewId,
        selector: Selector,
        in_action: bool,
        viewport: bool,
        appeared: &mut Vec<ScopeId>,
    ) {
        let id = self.ids.binding();
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::binding(id, view, "region");

        let notify = self
            .queue
            .selector_notifier_with(self.models.on_pending(self.window(), &self.wake));
        let motion = selector
            .1
            .as_ref()
            .map(|_| self.models.build(rnkit_view::environment));
        self.instance(owner).items.push(Item::Region(id));
        self.bindings.insert(
            id,
            Binding {
                view,
                tracker: Tracker::new(id, notify),
                property: Property::Region(Box::new(Region {
                    owner,
                    selector,
                    motion,
                    viewport,
                    around: rnkit_view::Around::current(),
                    in_action,
                    child: None,
                })),
            },
        );
        self.refresh_region(id, appeared);
    }

    pub(super) fn refresh_region(&mut self, id: BindingId, appeared: &mut Vec<ScopeId>) {
        let Some(binding) = self.bindings.get_mut(&id) else {
            return;
        };
        let Property::Region(slot) = &mut binding.property else {
            unreachable!()
        };
        self.stats.calculations += 1;
        let change = binding.tracker.evaluate(|| slot.selector.select());
        if matches!(change, Selection::Keep) {
            return;
        }
        let parent = binding.view;
        let Region {
            owner,
            in_action,
            viewport,
            ..
        } = **slot;
        let screen = slot.selector.is_screen();
        let around = slot.around.clone();
        let old = slot.child.take().filter(|id| self.scopes.contains_key(id));
        let transition = slot
            .motion
            .filter(|env| old.is_some() && !env.reduce_motion())
            .and(slot.selector.1.as_ref())
            .map(|read| read());
        let swap = old
            .zip(transition)
            .filter(|(_, t)| !t.is_none() && matches!(change, Selection::Replace(_)));
        if let Some(old) = old.filter(|_| swap.is_none()) {
            // Old queue entries are tombstones. The flush loop skips them
            // without rescanning all surviving siblings for each replacement.
            self.remove_tree(old);
            self.refresh_back();
        }
        let Selection::Replace(build) = change else {
            return;
        };
        // The branch owns all state, work and lifecycle callbacks created by
        // the builder, including those outside a nested #[component].
        let node = Node::Scope {
            name: "<region>",
            kind: Boundary::Component,
            build: Box::new(move |_| {
                let mut child = build();
                if viewport {
                    child = super::viewport(child);
                }
                if screen {
                    child = rnkit_view::inside_safe_area(child);
                }
                child
            }),
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            let attach = || {
                self.attach(
                    node,
                    super::Owner::Region(owner, id),
                    Some(parent),
                    viewport.then(|| (rnkit_view::Alignment::Center, Default::default(), None)),
                    in_action,
                    appeared,
                )
            };
            if screen {
                rnkit_view::open_screen(around, attach)
            } else {
                attach()
            }
        }));
        if let Err(payload) = result {
            if let Some(child) = self.region_child(id).take() {
                self.remove_tree(child);
                self.refresh_back();
            }
            *self.region_child(id) = swap.map(|(old, _)| old);
            resume_unwind(payload)
        }
        if let Some((old, transition)) = swap {
            let new = *self.region_child(id);
            if let (Some(from), Some(to)) = (
                self.region_root(old),
                new.and_then(|id| self.region_root(id)),
            ) {
                self.animate_region(parent, from, to, transition);
            }
            self.remove_tree(old);
            self.refresh_back();
        }
    }

    pub(super) fn region_child(&mut self, id: BindingId) -> &mut Option<ScopeId> {
        let Property::Region(slot) =
            &mut self.bindings.get_mut(&id).expect("missing region").property
        else {
            unreachable!()
        };
        &mut slot.child
    }

    pub(super) fn remove_region(&mut self, id: BindingId) {
        let child = self.region_child(id).take();
        self.bindings.remove(&id);
        if let Some(id) = child
            && self.scopes.contains_key(&id)
        {
            self.remove_tree(id)
        }
    }

    pub(super) fn update_region(&mut self, id: BindingId) {
        let mut appeared = Vec::new();
        self.refresh_region(id, &mut appeared);
        for id in appeared {
            self.scopes[&id].lifecycle.appear();
        }
    }
}
