use rnkit_core::{PresentationSpec, PresentationStyle, ScopeId, ViewId, with_context};
use rnkit_lifecycle::{Updater, updater};
use rnkit_view::{Action, Node, Screen, View};
use std::{
    cell::{Cell, RefCell},
    future::{Future, IntoFuture},
    pin::Pin,
    rc::{Rc, Weak},
    task::{Context, Poll, Waker},
};

pub(crate) mod windows;

struct Origin {
    layer: Option<ViewId>,
    page: Option<host::Page>,
    queue: Weak<Queue>,
    scope: ScopeId,
}
thread_local! {
    static CURRENT:RefCell<Option<Origin>>=const {RefCell::new(None)};
}

#[cfg(rnkit_vm_guest)]
pub(crate) fn building_page() -> Option<ViewId> {
    CURRENT.with_borrow(|origin| {
        let origin = origin.as_ref()?;
        let page = origin.page.as_ref()?;
        (origin.scope == page.owner()).then(|| page.id())
    })
}

#[derive(Default)]
struct Queue {
    windows: windows::Services,
    active: Cell<Option<ViewId>>,
    links: RefCell<Vec<Weak<LinkHandler>>>,
    // Only one transition is accepted from a given event or batch.
    action: RefCell<Option<host::Transition>>,
}

/// Navigator captured during the owning screen or component's build.
/// Handles keep neither the window nor the source component alive.
#[derive(Clone)]
pub struct Navigator {
    page: Option<host::Page>,
    queue: Weak<Queue>,
    scope: ScopeId,
    active: Option<ViewId>,
    updater: Updater,
}

#[track_caller]
pub fn navigation() -> Navigator {
    CURRENT.with_borrow(|slot| {
        let origin = slot
            .as_ref()
            .expect("navigation() requires a screen or component builder");
        Navigator {
            page: origin.page.clone(),
            queue: origin.queue.clone(),
            scope: origin.scope,
            active: origin.layer,
            updater: updater(),
        }
    })
}

struct LinkHandler {
    owner: Navigator,
    receive: Box<dyn Fn(&str) -> bool>,
}

/// Receive complete, untrusted URLs from this window's native host. The
/// newest active handler gets the first chance. Return true to consume the
/// URL. Closed scopes, hidden pages and owners below a modal are skipped.
#[track_caller]
pub fn on_open_url(receive: impl Fn(&str) -> bool + 'static) {
    let owner = navigation();
    let queue = owner
        .queue
        .upgrade()
        .expect("register URLs in a mounted window");
    let handler = Rc::new(LinkHandler {
        owner,
        receive: Box::new(receive),
    });
    let mut links = queue.links.borrow_mut();
    links.retain(|old| old.strong_count() > 0);
    links.push(Rc::downgrade(&handler));
    rnkit_lifecycle::on_dispose(move || drop(handler));
}

#[doc(hidden)]
pub mod host {
    use super::*;
    pub use crate::links::LinkedPage;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Operation {
        Push,
        Replace,
        Reset,
    }
    /// Only flag and parent references. Navigation handles never own a view.
    #[derive(Clone)]
    pub struct Page(Rc<Gate>);
    struct Gate {
        id: ViewId,
        owner: ScopeId,
        parent: Option<Page>,
        visible: Cell<bool>,
        back: bool,
    }
    impl Page {
        pub fn new(id: ViewId, owner: ScopeId, parent: Option<Self>, back: bool) -> Self {
            Self(Rc::new(Gate {
                id,
                owner,
                parent,
                visible: Cell::new(true),
                back,
            }))
        }
        pub fn id(&self) -> ViewId {
            self.0.id
        }
        pub fn owner(&self) -> ScopeId {
            self.0.owner
        }
        pub fn back(&self) -> Option<ViewId> {
            if self.0.back {
                Some(self.0.id)
            } else {
                self.0.parent.as_ref().and_then(Page::back)
            }
        }
        pub fn set_visible(&self, value: bool) {
            self.0.visible.set(value)
        }
        pub fn visible(&self) -> bool {
            self.0.visible.get() && self.0.parent.as_ref().is_none_or(Page::visible)
        }
    }
    pub enum Transition {
        Select {
            owner: ScopeId,
            deck: ViewId,
            index: usize,
        },
        Route {
            owner: ScopeId,
            deck: ViewId,
            index: usize,
            pages: Vec<LinkedPage>,
            restore: bool,
        },
        Page {
            owner: ScopeId,
            path: Option<Rc<str>>,
            from: ViewId,
            operation: Operation,
            title: String,
            dismissible: bool,
            shell: Option<bool>,
            transition: Option<rnkit_animation::Transition>,
            build: Box<dyn FnOnce() -> Node>,
        },
        Present {
            owner: ScopeId,
            from: Option<ViewId>,
            spec: PresentationSpec,
            title: String,
            build: Box<dyn FnOnce() -> Node>,
        },
        Back {
            owner: ScopeId,
            from: ViewId,
        },
    }
    #[derive(Default)]
    pub struct Router(Rc<Queue>);
    impl Router {
        pub fn set_window_opener(&self, open: windows::Opener) {
            self.0.windows.install(open);
        }

        pub fn set_window_parent(&self, parent: Option<Updater>) {
            self.0.windows.parent(parent);
        }

        pub fn window_context(
            &self,
            page: Option<&Page>,
            layer: Option<ViewId>,
        ) -> Option<Rc<dyn std::any::Any>> {
            self.0.windows.context(&self.0, page, layer)
        }

        pub fn build<T>(&self, scope: ScopeId, build: impl FnOnce() -> T) -> T {
            self.build_on(scope, None, build)
        }
        pub fn build_on<T>(
            &self,
            scope: ScopeId,
            page: Option<Page>,
            build: impl FnOnce() -> T,
        ) -> T {
            self.build_in(scope, page, self.0.active.get(), build)
        }
        /// A lazy subtree can belong to a different layer from the active modal.
        pub fn build_in<T>(
            &self,
            scope: ScopeId,
            page: Option<Page>,
            layer: Option<ViewId>,
            build: impl FnOnce() -> T,
        ) -> T {
            with_context(
                &CURRENT,
                Origin {
                    layer,
                    page,
                    queue: Rc::downgrade(&self.0),
                    scope,
                },
                build,
            )
        }
        pub fn activate(&self, view: Option<ViewId>) {
            self.0.active.set(view);
        }
        pub fn open_url(&self, url: &str) -> bool {
            // A callback may enqueue a transition. Never hold a borrow
            // over app code or deliver to an owner that has since closed.
            let listeners: Vec<_> = self
                .0
                .links
                .borrow()
                .iter()
                .rev()
                .filter_map(Weak::upgrade)
                .collect();
            listeners.into_iter().any(|link| {
                link.owner.current()
                    && link.owner.updater.enter(|| (link.receive)(url)) == Some(true)
            })
        }
        pub fn take(&self) -> Option<Transition> {
            self.0.action.take()
        }
    }
}

impl Navigator {
    /// The owning runtime, even if another window currently has focus.
    pub fn window_id(&self) -> rnkit_core::WindowId {
        self.scope.window()
    }

    pub(crate) fn current(&self) -> bool {
        self.queue.upgrade().is_some_and(|queue| {
            self.updater.is_alive()
                && self.active == queue.active.get()
                && queue.action.borrow().is_none()
                && self.page.as_ref().is_none_or(host::Page::visible)
        })
    }
    pub(crate) fn may_finish(&self) -> bool {
        self.current()
            && self
                .page
                .as_ref()
                .is_none_or(|p| p.owner() != self.scope || p.back() == Some(p.id()))
    }
    pub(crate) fn back_from(&self, from: ViewId) -> bool {
        self.enqueue(host::Transition::Back {
            owner: self.scope,
            from,
        })
    }
    pub(crate) fn select(&self, deck: ViewId, index: usize) -> bool {
        self.enqueue(host::Transition::Select {
            owner: self.scope,
            deck,
            index,
        })
    }
    pub(crate) fn open_route(
        &self,
        deck: ViewId,
        index: usize,
        pages: Vec<host::LinkedPage>,
        restore: bool,
    ) -> bool {
        self.enqueue(host::Transition::Route {
            owner: self.scope,
            deck,
            index,
            pages,
            restore,
        })
    }
    pub(crate) fn wake(&self) {
        let _ = self.updater.run(|| ());
    }
    fn enqueue(&self, action: host::Transition) -> bool {
        let Some(queue) = self.queue.upgrade() else {
            return false;
        };
        if !self.current() {
            return false;
        }
        self.updater
            .run(move || {
                queue.action.replace(Some(action));
            })
            .is_some()
    }
    /// Prepare a destination. Return the request from an action, send it explicitly,
    /// or await a typed Option. Dropping a request before sending has no effects.
    pub fn present<D: IntoDestination>(&self, destination: D) -> Open<D::Screen> {
        Open {
            operation: None,
            shell: None,
            transition: None,
            path: None,
            nav: self.clone(),
            destination: destination.into_destination(),
            receive: None,
        }
    }
    /// Push within the closest navigation_stack or selected tab.
    pub fn push<S: Screen>(&self, screen: S) -> Open<S> {
        self.page_request(screen, host::Operation::Push)
    }
    pub fn replace<S: Screen>(&self, screen: S) -> Open<S> {
        self.page_request(screen, host::Operation::Replace)
    }
    pub fn reset<S: Screen>(&self, screen: S) -> Open<S> {
        self.page_request(screen, host::Operation::Reset)
    }
    fn page_request<S: Screen>(&self, screen: S, operation: host::Operation) -> Open<S> {
        let mut request = self.present(screen);
        request.operation = Some(operation);
        request
    }
    pub fn can_go_back(&self) -> bool {
        self.current()
            && (self.active.is_some() || self.page.as_ref().and_then(host::Page::back).is_some())
    }
    /// Dismiss this destination without a result. At a root this is a no-op.
    pub fn back(&self) -> Back {
        Back(self.clone())
    }
}

#[must_use = "return the request from on_press or call .send()"]
pub struct Back(Navigator);
impl Back {
    pub fn send(self) -> bool {
        let Some(from) = self
            .0
            .page
            .as_ref()
            .and_then(host::Page::back)
            .or(self.0.active)
        else {
            return false;
        };
        self.0.back_from(from)
    }
}
impl Action for Back {
    fn execute(self) {
        self.send();
    }
}

pub trait IntoDestination {
    type Screen: Screen;
    fn into_destination(self) -> Placement<Self::Screen>;
}
impl<S: Screen> IntoDestination for S {
    type Screen = S;
    fn into_destination(self) -> Placement<S> {
        Placement {
            screen: self,
            spec: Default::default(),
            title: String::new(),
        }
    }
}

#[must_use]
pub struct Placement<S: Screen> {
    screen: S,
    spec: PresentationSpec,
    title: String,
}
impl<S: Screen> IntoDestination for Placement<S> {
    type Screen = S;
    fn into_destination(self) -> Self {
        self
    }
}
impl<S: Screen> Placement<S> {
    fn configure_sheet(mut self, configure: impl FnOnce(&mut rnkit_core::SheetOptions)) -> Self {
        if self.spec.style != PresentationStyle::Modal {
            let mut options = self.spec.sheet_options().unwrap_or_default();
            configure(&mut options);
            self.spec.style = PresentationStyle::ConfiguredSheet(options);
        }
        self
    }

    /// Choose a native sheet height in logical units, by percentage, or from content.
    pub fn height(self, height: impl Into<crate::SheetHeight>) -> Self {
        self.configure_sheet(|o| o.height = Some(height.into()))
    }

    /// Limit the visible height. Taller content can scroll inside the sheet.
    pub fn max_height(self, height: impl Into<crate::SheetHeight>) -> Self {
        self.configure_sheet(|o| o.max_height = Some(height.into()))
    }

    /// Keep a mobile sheet as narrow as this in a wide window, such as a phone
    /// on its side or a tablet. It stands at the bottom, in the middle.
    pub fn max_width(self, width: u16) -> Self {
        self.configure_sheet(|o| o.max_width = Some(width.max(1)))
    }

    /// Set the entire sheet surface, including the grabber area.
    pub fn background(self, color: rnkit_style::Color) -> Self {
        self.configure_sheet(|o| o.background = Some(color.argb()))
    }

    /// Request rounded upper corners in logical units.
    pub fn radius(self, radius: u16) -> Self {
        self.configure_sheet(|o| o.radius = Some(radius))
    }

    /// Change grabber visibility independently of interactive dismissal.
    pub fn grabber(self, visible: bool) -> Self {
        use rnkit_core::SheetGrabber::{Hidden, System};
        self.configure_sheet(|o| o.grabber = Some(if visible { System } else { Hidden }))
    }

    /// Pin a tinted handle above the scrolling content of a sized mobile sheet.
    /// On iOS the top edge fades into the sheet background. Android keeps the
    /// opaque handle row of Material. Dismissal stays native.
    pub fn floating_grabber(self, tint: rnkit_style::Color) -> Self {
        self.configure_sheet(|o| {
            o.grabber = Some(rnkit_core::SheetGrabber::Floating { tint: tint.argb() });
        })
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
    pub fn dismissible(mut self, enabled: bool) -> Self {
        self.spec.dismissible = enabled;
        self
    }
}
pub fn modal<S: Screen>(screen: S) -> Placement<S> {
    let mut placement = screen.into_destination();
    placement.spec.style = PresentationStyle::Modal;
    placement
}
pub fn sheet<S: Screen>(screen: S) -> Placement<S> {
    let mut placement = screen.into_destination();
    placement.spec.style = PresentationStyle::Sheet;
    placement
}

#[must_use = "return the request from on_press, call .send(), or await it"]
pub struct Open<S: Screen, const OBSERVED: bool = false> {
    nav: Navigator,
    operation: Option<host::Operation>,
    shell: Option<bool>,
    transition: Option<rnkit_animation::Transition>,
    path: Option<Rc<str>>,
    destination: Placement<S>,
    receive: Option<super::Receiver<S::Output>>,
}

impl<S: Screen> Open<S> {
    /// A result has one consumer. Attach a callback or await the request.
    /// Attaching a callback removes the await operation at compile time.
    ///
    /// ```compile_fail
    /// use rnkit_navigation::Navigator;
    /// use rnkit_view::Screen;
    /// async fn two_consumers<S: Screen>(nav: Navigator, screen: S) {
    ///     let _ = nav.present(screen).on_result(|_| {}).await;
    /// }
    /// ```
    pub fn on_result(self, receive: impl FnOnce(Option<S::Output>) + 'static) -> Open<S, true> {
        Open {
            operation: self.operation,
            shell: self.shell,
            transition: self.transition,
            path: self.path,
            nav: self.nav,
            destination: self.destination,
            receive: Some(Box::new(receive)),
        }
    }
}

impl<S: Screen, const OBSERVED: bool> Open<S, OBSERVED> {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.destination.title = title.into();
        self
    }
    pub fn dismissible(mut self, enabled: bool) -> Self {
        self.destination.spec.dismissible = enabled;
        self
    }
    /// Shell routing for this detail: keep the tab bar on screen, or cover it.
    /// Without a call the detail follows its `tab_scaffold`, which covers the
    /// tab bar by default. A detail above a covering one always covers.
    pub fn shell(mut self, enabled: bool) -> Self {
        self.shell = Some(enabled);
        self
    }
    /// How this detail opens, and in reverse how it closes. The same on every
    /// platform. Without a call the platform plays its own transition.
    ///
    /// ```
    /// use rnkit_animation::{Animation, Transition};
    /// # use rnkit_navigation::Navigator;
    /// # use rnkit_view::Screen;
    /// # fn open<S: Screen>(nav: Navigator, detail: S, note: S) {
    /// nav.push(detail).transition(Transition::slide_up()).send();
    /// nav.push(note)
    ///     .transition(
    ///         Transition::custom()
    ///             .enter(|page| page.offset(0.0, 0.2).opacity(0.0))
    ///             .exit(|page| page.scale(0.96))
    ///             .animation(Animation::spring().duration_ms(420)),
    ///     )
    ///     .send();
    /// # }
    /// ```
    pub fn transition(mut self, transition: rnkit_animation::Transition) -> Self {
        self.transition = Some(transition);
        self
    }
    /// Associate a pushed or replaced detail with an application path.
    /// Use the same path in the enclosing tab group's link resolver.
    #[track_caller]
    pub fn path(mut self, path: impl Into<Rc<str>>) -> Self {
        let path = path.into();
        assert!(
            matches!(
                self.operation,
                Some(host::Operation::Push | host::Operation::Replace)
            ),
            "only a detail can have a path"
        );
        assert!(crate::links::valid(&path), "invalid page path");
        self.path = Some(path);
        self
    }
    /// Returns true if the window accepted this request. The destination
    /// builder runs when the current event or batch completes.
    pub fn send(self) -> bool {
        let Placement {
            screen,
            spec,
            title,
        } = self.destination;
        let receive = self.receive;
        let origin = self.nav.updater.clone();
        let build = Box::new(move || match receive {
            None => screen.into_node(),
            Some(callback) => screen
                .on_result(move |result| {
                    if origin.is_alive() {
                        callback(result);
                    }
                })
                .into_node(),
        });
        if let Some(operation) = self.operation {
            let Some(page) = self.nav.page.as_ref() else {
                return false;
            };
            return self.nav.enqueue(host::Transition::Page {
                owner: self.nav.scope,
                from: page.id(),
                path: self.path,
                operation,
                title,
                shell: self.shell,
                transition: self.transition,
                dismissible: spec.dismissible,
                build,
            });
        }
        self.nav.enqueue(host::Transition::Present {
            owner: self.nav.scope,
            from: self.nav.active,
            spec,
            title,
            build,
        })
    }
}

impl<S: Screen, const OBSERVED: bool> Action for Open<S, OBSERVED> {
    fn execute(self) {
        self.send();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NavigationError {
    Unavailable,
}
impl std::fmt::Display for NavigationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("navigation source is inactive or already transitioning")
    }
}
impl std::error::Error for NavigationError {}

struct Waiting<T> {
    outcome: Option<Result<Option<T>, NavigationError>>,
    waker: Option<Waker>,
}

struct Sender<T>(Option<Rc<RefCell<Waiting<T>>>>);
impl<T> Sender<T> {
    fn resolve(&mut self, value: Result<Option<T>, NavigationError>) {
        let Some(receiver) = self.0.take() else {
            return;
        };
        let waker = {
            let mut slot = receiver.borrow_mut();
            slot.outcome = Some(value);
            slot.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}
impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.resolve(Err(NavigationError::Unavailable));
    }
}

/// Local future resolved exactly once by completion or cancellation.
pub struct Response<T>(Rc<RefCell<Waiting<T>>>);
impl<T> Future for Response<T> {
    type Output = Result<Option<T>, NavigationError>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut slot = self.0.borrow_mut();
        if let Some(value) = slot.outcome.take() {
            return Poll::Ready(value);
        }
        if let Some(waker) = &mut slot.waker {
            waker.clone_from(cx.waker());
        } else {
            slot.waker = Some(cx.waker().clone());
        }
        Poll::Pending
    }
}
impl<T> Drop for Response<T> {
    fn drop(&mut self) {
        let waker = self.0.borrow_mut().waker.take();
        drop(waker);
    }
}

impl<S: Screen> IntoFuture for Open<S> {
    type Output = Result<Option<S::Output>, NavigationError>;
    type IntoFuture = Response<S::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let slot = Rc::new(RefCell::new(Waiting {
            outcome: None,
            waker: None,
        }));
        let mut sender = Sender(Some(slot.clone()));
        self.on_result(move |value| sender.resolve(Ok(value)))
            .send();
        Response(slot)
    }
}
