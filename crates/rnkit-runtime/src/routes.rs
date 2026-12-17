//! Destination lifetime follows the presenting scope. Existing controls stay
//! mounted, preserving native scroll offsets, selection and child state.
use super::{Item, Runtime};
use rnkit_core::{PresentationSpec, ScopeId, ViewId};
use rnkit_navigation::host::{Router, Transition};
use rnkit_renderer::{Kind, Renderer};
use rnkit_view::{Boundary, Node};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

struct Shown {
    id: ViewId,
    owner: ScopeId,
    dismissible: bool,
}

#[derive(Default)]
pub(super) struct Routes {
    pub pages: Option<Box<super::pages::Pages>>,
    pub router: Router,
    opening: Option<(PresentationSpec, String)>,
    stack: Vec<Shown>,
    layers: std::collections::HashMap<ViewId, ViewId>,
}
impl Routes {
    fn current(&self) -> Option<ViewId> {
        self.stack.last().map(|s| s.id)
    }
    pub fn layer(&self, id: ViewId) -> Option<ViewId> {
        self.layers.get(&id).copied()
    }
    pub fn containing_layer(&self, parent: Option<ViewId>) -> Option<ViewId> {
        if self.stack.is_empty() {
            return None;
        }
        let parent = parent?;
        self.layer(parent)
            .or_else(|| self.stack.iter().any(|s| s.id == parent).then_some(parent))
    }
    pub fn accepts(&self, id: ViewId) -> bool {
        if let Some(pages) = &self.pages
            && !pages.accepts(id)
        {
            return false;
        }
        self.current()
            .is_none_or(|top| self.layers.get(&id) == Some(&top))
    }
    // A change in a background tree can allocate newer ids than a dialog.
    // Only descendants of the active presentation can receive its input.
    pub fn inherit_layer(&mut self, id: ViewId, parent: Option<ViewId>) {
        if let Some(layer) = self.containing_layer(parent) {
            self.layers.insert(id, layer);
        }
    }
    pub fn removed(&mut self, id: ViewId) {
        self.layers.remove(&id);
        if let Some(pages) = &mut self.pages {
            pages.removed(id)
        }
        if self.current() == Some(id) {
            self.stack.pop();
            self.router.activate(self.current());
        }
    }
}

impl<R: Renderer> Runtime<R> {
    /// Deliver a native URL after mounting, in this window's navigation scope.
    pub fn open_url(&mut self, url: &str) -> bool {
        let handled = self.routes.router.open_url(url);
        self.flush();
        handled
    }

    pub(super) fn presentation_root(&mut self, id: ScopeId) -> Option<ViewId> {
        let (spec, title) = self.routes.opening.take()?;
        let view = self.ids.view();
        self.renderer
            .create(view, None, Kind::Presentation(spec), Default::default());
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::view(
            view,
            None,
            id,
            "presentation",
            None,
            self.renderer.native_class(view),
        );
        self.instance(id).items.push(Item::View(view));
        self.stats.created += 1;
        self.routes.stack.push(Shown {
            id: view,
            owner: id,
            dismissible: spec.dismissible,
        });
        self.routes.router.activate(Some(view));
        if !title.is_empty() {
            self.renderer.set_text(view, &title);
            self.stats.writes += 1;
        }
        Some(view)
    }

    pub fn active_presentation(&self) -> Option<ViewId> {
        self.routes.current()
    }

    /// Native dismissal of the exact topmost dialog. An old callback cannot
    /// close a different screen, even if the original origin still exists.
    pub fn dismiss(&mut self, id: ViewId) -> bool {
        let Some(top) = self.routes.stack.last() else {
            return false;
        };
        if top.id != id || !top.dismissible {
            return false;
        }
        self.unmount_scope(top.owner)
    }

    pub(super) fn transition(&mut self, action: Transition) {
        match action {
            Transition::Select { owner, deck, index } => {
                if self.scopes.contains_key(&owner) {
                    self.select_tab(deck, index)
                }
            }
            Transition::Route {
                owner,
                deck,
                index,
                pages,
                restore,
            } => {
                if self.scopes.contains_key(&owner) {
                    self.open_route(deck, index, pages, restore)
                }
            }
            Transition::Page {
                owner,
                path,
                from,
                operation,
                title,
                dismissible,
                shell,
                transition,
                build,
            } => {
                if self.scopes.contains_key(&owner) {
                    let options = super::pages::Options {
                        title,
                        dismissible,
                        shell,
                        transition,
                        path,
                    };
                    self.change_page(from, operation, options, build)
                }
            }
            Transition::Present {
                owner,
                from,
                spec,
                title,
                build,
            } => {
                if !self.scopes.contains_key(&owner) || self.routes.current() != from {
                    return;
                }
                let node = build();
                assert!(
                    matches!(
                        node,
                        Node::Scope {
                            kind: Boundary::Screen,
                            ..
                        }
                    ),
                    "a destination must be a screen"
                );
                self.cancel_contacts();
                let depth = self.routes.stack.len();
                self.routes.opening = Some((spec, title));
                let run = catch_unwind(AssertUnwindSafe(|| {
                    let mut appeared = Vec::new();
                    self.attach(
                        node,
                        super::Owner::Scope(owner),
                        None,
                        None,
                        false,
                        &mut appeared,
                    );
                    let entry = &self.routes.stack[depth];
                    self.renderer.show_presentation(entry.id);
                    for id in appeared {
                        self.scopes[&id].lifecycle.appear();
                    }
                }));
                if let Err(payload) = run {
                    self.routes.opening = None;
                    if let Some(entry) = self.routes.stack.get(depth) {
                        self.detach(entry.owner);
                    }
                    resume_unwind(payload);
                }
            }
            Transition::Back { owner, from } => {
                if !self.scopes.contains_key(&owner) {
                    return;
                }
                if let Some(entry) = self.routes.stack.last().filter(|entry| entry.id == from) {
                    self.detach(entry.owner);
                } else {
                    self.pop_page(from);
                }
            }
        }
    }
}
