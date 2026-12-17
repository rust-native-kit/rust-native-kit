//! Retained, independently navigable tab roots. Tab chrome is a separate view.
use crate::{Navigator, navigation};
use rnkit_core::ViewId;
use rnkit_reactive::{State, state};
use rnkit_view::{
    Alignment, Attributes, Boundary, NativeHook, Node, PageContent, PageDetail, PageFrame,
    PageSlot, Screen, SizeExt, SurfaceExt, View,
};
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

pub(crate) struct Menu<K> {
    pub(crate) links: Option<crate::links::Links<K>>,
    pub(crate) keys: Vec<K>,
    pub(crate) slot: Rc<Cell<Option<ViewId>>>,
    pub(crate) nav: Navigator,
    active: State<usize>,
    #[cfg(rnkit_vm_guest)]
    history: Vec<State<String>>,
    detail: State<Option<rnkit_view::PageDetail>>,
    inner: State<Option<rnkit_view::PageDetail>>,
}

/// A scope-owned key. Copying it into several buttons keeps no screen alive.
pub struct TabsHandle<K: 'static>(pub(crate) State<Menu<K>>);
impl<K> Copy for TabsHandle<K> {}
impl<K> Clone for TabsHandle<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: Eq + Clone + 'static> TabsHandle<K> {
    /// Reactive. Changes only when the requested page is ready to display.
    pub fn selected(self) -> K {
        self.0.with(|menu| menu.keys[menu.active.get()].clone())
    }
    /// The current route's title. A tab root has no detail.
    pub fn detail_title(self) -> Option<Rc<str>> {
        self.0
            .with(|m| m.detail.with(|d| d.as_ref().map(|page| page.title.clone())))
    }
    /// Key for navigation chrome, including successive pages with the same title.
    #[doc(hidden)]
    pub fn detail(self) -> Option<rnkit_view::PageDetail> {
        self.0.with(|m| m.detail.get())
    }
    /// The detail shown inside the shell, next to the tab bar.
    #[doc(hidden)]
    pub fn shell_detail(self) -> Option<rnkit_view::PageDetail> {
        self.0.with(|m| m.inner.get())
    }
    pub fn can_go_back(self) -> bool {
        self.0.with(|m| {
            m.detail
                .with(|d| d.as_ref().is_some_and(|page| page.back.is_some()))
        })
    }
    /// Capture the exact destination at render time. A delayed press cannot
    /// pop another tab or a page that replaced the one displaying the button.
    pub fn back_action(self) -> Option<impl Fn() + 'static> {
        self.0.with(|m| {
            let id = m.detail.with(|d| d.as_ref()?.back)?;
            let nav = m.nav.clone();
            Some(move || {
                nav.back_from(id);
            })
        })
    }
    /// Back from one exact page, for a bar that is built before its page shows.
    #[doc(hidden)]
    pub fn back_from(self, page: ViewId) -> impl Fn() + 'static {
        let nav = self.0.with(|m| m.nav.clone());
        move || {
            nav.back_from(page);
        }
    }
    pub fn selected_index(self) -> usize {
        self.0.with(|m| m.active.get())
    }
    pub fn select_index(self, index: usize) {
        if let Some(Some(key)) = self.0.try_with(|m| m.keys.get(index).cloned()) {
            self.select(key);
        }
    }
    pub fn is_selected(self, key: K) -> bool {
        self.0
            .try_with(|menu| menu.keys[menu.active.get()] == key)
            .unwrap_or(false)
    }
    /// Unknown keys, duplicate requests and callbacks after disposal are ignored.
    pub fn try_select(self, key: K) -> bool {
        let request = self
            .0
            .try_with(|menu| {
                let index = menu.keys.iter().position(|k| *k == key)?;
                if menu.active.get() == index {
                    return None;
                }
                Some((menu.nav.clone(), menu.slot.get()?, index))
            })
            .flatten();
        request.is_some_and(|(nav, id, index)| nav.select(id, index))
    }
    pub fn select(self, key: K) {
        self.try_select(key);
    }
}

#[must_use]
pub struct Tabs<K: 'static> {
    paths: Vec<Option<Rc<str>>>,
    resolve: Option<crate::links::Resolve<K>>,
    entries: Vec<(K, Node)>,
    initial: usize,
    transition: bool,
    frame: Option<PageFrame>,
    covers: bool,
    handle: OnceCell<TabsHandle<K>>,
    attributes: Attributes,
}

#[cfg_attr(debug_assertions, track_caller)]
pub fn tabs<K: Eq + Clone + 'static>() -> Tabs<K> {
    Tabs {
        paths: Vec::new(),
        resolve: None,
        entries: Vec::new(),
        initial: 0,
        transition: true,
        frame: None,
        covers: true,
        handle: OnceCell::new(),
        attributes: Attributes::at_caller(),
    }
}
/// Provide a stack for one root with no tab switcher.
pub fn navigation_stack(screen: impl Screen) -> Tabs<()> {
    tabs().tab((), screen)
}

impl<K: Eq + Clone + 'static> Tabs<K> {
    #[track_caller]
    pub fn tab(mut self, key: K, screen: impl Screen) -> Self {
        assert!(
            self.handle.get().is_none(),
            "declare pages before taking the tab handle"
        );
        assert!(
            !self.entries.iter().any(|(k, _)| *k == key),
            "duplicate tab key"
        );
        self.entries.push((key, screen.into_node()));
        self
    }
    /// Give a tab root an explicit external path. Ordinary tabs stay private.
    #[track_caller]
    pub fn tab_at(self, key: K, path: impl Into<Rc<str>>, screen: impl Screen) -> Self {
        let path = path.into();
        assert!(crate::links::valid(&path), "invalid tab path");
        assert!(
            !self.paths.iter().flatten().any(|p| *p == path),
            "duplicate tab path"
        );
        let mut tabs = self.tab(key, screen);
        tabs.paths.resize(tabs.entries.len(), None);
        *tabs.paths.last_mut().unwrap() = Some(path);
        tabs
    }

    /// Resolve detail links after exact root paths have been checked.
    /// Return None when the user cannot view the requested destination.
    #[track_caller]
    pub fn on_link(mut self, resolve: impl Fn(&str) -> Option<crate::Route<K>> + 'static) -> Self {
        assert!(
            self.handle.get().is_none(),
            "register links before taking the tab handle"
        );
        self.resolve = Some(Rc::new(resolve));
        self
    }
    #[track_caller]
    pub fn initial(mut self, key: K) -> Self {
        assert!(
            self.handle.get().is_none(),
            "set the initial selection before taking the tab handle"
        );
        self.initial = self
            .entries
            .iter()
            .position(|(k, _)| *k == key)
            .expect("unknown initial tab");
        self
    }
    /// Animate committed changes to this deck, respecting the window's
    /// reduced-motion setting. Enabled by default. Native mobile hosts own
    /// the transition. Other hosts use the deck’s opacity and horizontal offset.
    pub fn animated(mut self, enabled: bool) -> Self {
        self.transition = enabled;
        self
    }
    /// Whether a detail covers the tab bar when its request does not say.
    #[doc(hidden)]
    pub fn covers(mut self, enabled: bool) -> Self {
        self.covers = enabled;
        self
    }
    /// Put the tab roots inside `shell` and give each covering detail a frame
    /// of its own. Both receive the place for the page content.
    #[doc(hidden)]
    pub fn framed(
        mut self,
        shell: impl FnOnce(Node) -> Node + 'static,
        detail: impl Fn(PageDetail, Node) -> Node + 'static,
    ) -> Self {
        let detail = Rc::new(detail);
        let scope = |name, build: Box<dyn FnOnce() -> Node>| Node::Scope {
            kind: Boundary::Component,
            name,
            build: Box::new(move |_| build()),
        };
        self.frame = Some(PageFrame {
            shell: Box::new(move |slot| scope("tabs", Box::new(move || shell(body(slot))))),
            detail: Rc::new(move |page, slot| {
                let detail = detail.clone();
                scope("page", Box::new(move || detail(page, body(slot))))
            }),
        });
        self
    }
    /// The declared order is also the native tab order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.entries.iter().map(|(key, _)| key)
    }
    /// Build the menu and the tabs inside the same screen or component.
    pub fn handle(&self) -> TabsHandle<K> {
        assert!(!self.entries.is_empty(), "tabs require at least one screen");
        *self.handle.get_or_init(|| {
            #[cfg(not(rnkit_vm_guest))]
            let active = state(|| self.initial);
            // A generic state site here would be shared by every tab deck.
            // Include the ordered root identities so removing/reordering tabs
            // never applies a stale index to a different screen.
            #[cfg(rnkit_vm_guest)]
            let (active, history) = {
                use std::hash::{DefaultHasher, Hash, Hasher};
                let mut id = DefaultHasher::new();
                std::any::type_name::<K>().hash(&mut id);
                self.paths.hash(&mut id);
                for (_, node) in &self.entries {
                    match node {
                        Node::Scope { name, .. } => name.hash(&mut id),
                        _ => "".hash(&mut id),
                    }
                }
                let slot = format!("rnkit/tabs/{:016x}", id.finish());
                let selected = rnkit_reactive::vm_state::keyed(&slot, 1, || self.initial);
                if rnkit_reactive::untracked(|| selected.get()) >= self.entries.len() {
                    selected.set(self.initial);
                }
                let history = (0..self.entries.len())
                    .map(|i| {
                        rnkit_reactive::vm_state::keyed(
                            &format!("{slot}/history/{i}"),
                            1,
                            String::new,
                        )
                    })
                    .collect();
                (selected, history)
            };
            let nav = navigation();
            let links = (!self.paths.is_empty()).then(|| {
                let mut roots = self.paths.clone();
                roots.resize(self.entries.len(), None);
                crate::links::Links {
                    state: rnkit_view::PageLinks {
                        roots: roots.into(),
                        visit: state(|| None),
                    },
                    resolve: self.resolve.clone(),
                }
            });
            TabsHandle(state(|| Menu {
                links,
                keys: self.entries.iter().map(|(key, _)| key.clone()).collect(),
                active,
                #[cfg(rnkit_vm_guest)]
                history,
                detail: state(|| None),
                inner: state(|| None),
                nav,
                slot: Rc::default(),
            }))
        })
    }
}
/// The place of a page inside its frame. Tab changes move only this part.
struct Body(Attributes);
impl SizeExt for Body {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.0
    }
}
impl SurfaceExt for Body {}
impl View for Body {
    fn into_node(self) -> Node {
        Node::Overlay {
            alignment: Alignment::Center,
            attributes: self.0,
            children: Vec::new(),
        }
    }
}
fn body(slot: PageSlot) -> Node {
    let mut body = Body(Attributes::default()).fill();
    if !rnkit_core::PageTransition::native() {
        body = body.offset_x(0.0).opacity(1.0);
    }
    body.0.layout.grow = 1;
    body.0.native.push(NativeHook::Slot(slot));
    body.into_node()
}

impl<K: Eq + Clone + 'static> SizeExt for Tabs<K> {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl<K: Eq + Clone + 'static> SurfaceExt for Tabs<K> {}
impl<K: Eq + Clone + 'static> View for Tabs<K> {
    fn into_node(mut self) -> Node {
        assert!(!self.entries.is_empty(), "tabs require at least one screen");
        let links = self.handle.get().and_then(|h| {
            h.0.with(|menu| menu.links.as_ref().map(|l| l.state.clone()))
        });
        if self.transition && !rnkit_core::PageTransition::native() {
            // Reserve the native motion surface at creation. This also tells
            // a VM host the deck supports motion before the first push.
            self = self.offset_x(0.0).opacity(1.0);
        }
        let selection = self.handle.into_inner().map(|h| {
            h.0.with(|menu| rnkit_view::PageSelection {
                slot: menu.slot.clone(),
                active: menu.active,
                #[cfg(rnkit_vm_guest)]
                history: menu.history.clone(),
                detail: menu.detail,
                inner: menu.inner,
            })
        });
        // The controls and the mounted deck must agree before the first
        // page is built. Activating the declared default would overwrite a
        // restored selection and run the wrong screen's lifecycle callbacks.
        #[cfg(rnkit_vm_guest)]
        if let Some(ref selection) = selection {
            self.initial = rnkit_reactive::untracked(|| selection.active.get());
        }
        let content = PageContent {
            frame: self.frame,
            covers: self.covers,
            transition: self.transition,
            roots: self.entries.into_iter().map(|(_, node)| node).collect(),
            initial: self.initial,
            selection,
            links,
        };
        self.attributes
            .native
            .push(NativeHook::Pages(Box::new(content)));
        // Only one page participates in layout. A stack would impose an
        // extra main axis and make a filling screen shrink to its content.
        Node::Overlay {
            alignment: Alignment::Center,
            attributes: self.attributes,
            children: Vec::new(),
        }
    }
}
