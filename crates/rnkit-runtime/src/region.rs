use super::{Binding, Boundary, Item, Node, Property, Runtime, Tracker};
use rnkit_core::{BindingId, ScopeId, ViewId};
use rnkit_renderer::Renderer;
use rnkit_view::{Selection, Selector};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

pub(super) struct Region {
    owner: ScopeId,
    in_action: bool,
    viewport: bool,
    selector: Selector,
    child: Option<ScopeId>,
}

impl<R: Renderer> Runtime<R> {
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
        self.instance(owner).items.push(Item::Region(id));
        self.bindings.insert(
            id,
            Binding {
                view,
                tracker: Tracker::new(id, notify),
                property: Property::Region(Box::new(Region {
                    owner,
                    selector,
                    viewport,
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
        if let Some(old) = slot.child.take()
            && self.scopes.contains_key(&old)
        {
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
                let child = build();
                if viewport {
                    super::viewport(child)
                } else {
                    child
                }
            }),
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            self.attach(
                node,
                super::Owner::Region(owner, id),
                Some(parent),
                viewport.then(|| (rnkit_view::Alignment::Center, Default::default(), None)),
                in_action,
                appeared,
            )
        }));
        if let Err(payload) = result {
            if let Some(child) = self.region_child(id).take() {
                self.remove_tree(child);
                self.refresh_back();
            }
            resume_unwind(payload)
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
