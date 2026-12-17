//! Optional host capability for opening independent top-level windows.
use super::{Navigator, Queue, host::Page};
use rnkit_core::ViewId;
use rnkit_layout::WindowOptions;
use rnkit_lifecycle::{Updater, try_updater};
use rnkit_view::{Action, Node, View};
use std::{
    cell::{OnceCell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WindowError {
    /// This host has no independent window service.
    Unsupported,
    /// The originating scope was closed, hidden or already navigating.
    Inactive,
    /// The window manager or application refused the request.
    Denied,
    /// A dimension was zero, a size limit was inconsistent or the title contained a null character.
    InvalidOptions,
}

impl std::fmt::Display for WindowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unsupported => "this host cannot open another window",
            Self::Inactive => "window source is inactive or transitioning",
            Self::Denied => "the host declined to open a window",
            Self::InvalidOptions => "invalid window title or size",
        })
    }
}
impl std::error::Error for WindowError {}

struct Commands {
    focus: Box<dyn Fn() -> bool>,
    close: Box<dyn Fn() -> bool>,
}

/// A weak reference to exactly one open window. Clones do not keep the
/// native window alive. A stale handle can never address a new window.
#[derive(Clone)]
pub struct WindowHandle(Weak<Commands>);

impl std::fmt::Debug for WindowHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowHandle")
            .field("open", &self.is_open())
            .finish()
    }
}

impl WindowHandle {
    pub fn is_open(&self) -> bool {
        self.0.strong_count() != 0
    }
    /// Ask the host to activate the window. Focus policy belongs to the OS.
    pub fn focus(&self) -> bool {
        self.0.upgrade().is_some_and(|commands| (commands.focus)())
    }
    /// Ask the host to close the window. The native close may be asynchronous.
    pub fn close(&self) -> bool {
        self.0.upgrade().is_some_and(|commands| (commands.close)())
    }
}

/// Keep this in the host until the native window closes. Dropping it
/// invalidates all its handles and releases the command callbacks.
pub struct WindowLease(Rc<Commands>);

impl WindowLease {
    pub fn new(focus: impl Fn() -> bool + 'static, close: impl Fn() -> bool + 'static) -> Self {
        Self(Rc::new(Commands {
            focus: Box::new(focus),
            close: Box::new(close),
        }))
    }

    pub fn handle(&self) -> WindowHandle {
        WindowHandle(Rc::downgrade(&self.0))
    }
}

/// The new host mounts the content as a separate root, with its own models,
/// environment, navigation stack, input callbacks and teardown.
pub struct WindowRequest {
    pub title: Option<String>,
    pub size: Option<(u16, u16)>,
    pub min_size: Option<(u16, u16)>,
    pub max_size: Option<(u16, u16)>,
    pub resizable: bool,
    pub content: Node,
}

impl WindowRequest {
    pub fn options(&self) -> WindowOptions {
        WindowOptions {
            size: self.size,
            min_size: self.min_size,
            max_size: self.max_size,
            resizable: self.resizable,
        }
    }
}

pub(super) type Opener = Box<dyn Fn(WindowRequest) -> Result<WindowHandle, WindowError>>;

// Keep one callback context for all adjacent components on a page. The
// updater identifies the exact component, without storing a Navigator and
// allocating a resource vector on every scope.
struct Source {
    queue: Weak<Queue>,
    page: Option<Page>,
    layer: Option<ViewId>,
}

#[derive(Default)]
pub(super) struct Services {
    open: OnceCell<Opener>,
    parent: RefCell<Option<Updater>>,
    recent: RefCell<Weak<Source>>,
}

impl Services {
    pub(super) fn install(&self, open: Opener) {
        assert!(
            self.open.set(open).is_ok(),
            "window opener already installed"
        );
    }

    pub(super) fn parent(&self, parent: Option<Updater>) {
        self.parent
            .replace(parent.filter(|owner| owner.context::<Source>().is_some()));
    }

    pub(super) fn context(
        &self,
        queue: &Rc<Queue>,
        page: Option<&Page>,
        layer: Option<ViewId>,
    ) -> Option<Rc<dyn std::any::Any>> {
        if self.open.get().is_none() && self.parent.borrow().is_none() {
            return None;
        }
        let mut recent = self.recent.borrow_mut();
        if let Some(previous) = recent.upgrade()
            && previous.layer == layer
            && previous.page.as_ref().map(Page::id) == page.map(Page::id)
        {
            return Some(previous);
        }
        let source = Rc::new(Source {
            queue: Rc::downgrade(queue),
            page: page.cloned(),
            layer,
        });
        *recent = Rc::downgrade(&source);
        Some(source)
    }
}

fn owner_queue(mut owner: Updater) -> Result<Rc<Queue>, WindowError> {
    loop {
        if !owner.is_alive() {
            return Err(WindowError::Inactive);
        }
        let origin = owner.context::<Source>().ok_or(WindowError::Unsupported)?;
        let queue = origin.queue.upgrade().ok_or(WindowError::Inactive)?;
        if queue.active.get() != origin.layer
            || queue.action.borrow().is_some()
            || origin.page.as_ref().is_some_and(|page| !page.visible())
        {
            return Err(WindowError::Inactive);
        }
        // A recycled row is a separate runtime. Check its live owning page
        // before forwarding the request to the outermost window.
        let parent = queue.windows.parent.borrow().clone();
        match parent {
            None => return Ok(queue),
            Some(parent) => owner = parent,
        }
    }
}

/// Build an independent window request in a screen, component or input
/// callback. Return it as an action or call `.send()` to handle rejection.
pub fn open_window<V: View>(content: V) -> OpenWindow<V> {
    OpenWindow::new(try_updater(), content)
}

impl Navigator {
    /// Use the captured window and page even from a later external callback.
    pub fn open_window<V: View>(&self, content: V) -> OpenWindow<V> {
        OpenWindow::new(Some(self.updater.clone()), content)
    }
}

#[must_use = "return the request from an action or call .send()"]
pub struct OpenWindow<V> {
    source: Option<Updater>,
    content: V,
    title: Option<String>,
    options: WindowOptions,
}

impl<V: View> OpenWindow<V> {
    fn new(source: Option<Updater>, content: V) -> Self {
        Self {
            source,
            content,
            title: None,
            options: WindowOptions::default(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Preferred initial content size in logical units. The platform may
    /// constrain the result to the display and the native minimum size.
    pub fn size(mut self, width: u16, height: u16) -> Self {
        self.options.size = Some((width, height));
        self
    }

    /// Minimum content size in logical units. Supported on desktop hosts.
    pub fn min_size(mut self, width: u16, height: u16) -> Self {
        self.options.min_size = Some((width, height));
        self
    }

    /// Maximum content size in logical units. Supported on desktop hosts.
    pub fn max_size(mut self, width: u16, height: u16) -> Self {
        self.options.max_size = Some((width, height));
        self
    }

    /// Allow interactive resizing of a desktop window. Defaults to true.
    pub fn resizable(mut self, enabled: bool) -> Self {
        self.options.resizable = enabled;
        self
    }

    pub fn send(self) -> Result<WindowHandle, WindowError> {
        let queue = owner_queue(self.source.ok_or(WindowError::Inactive)?)?;
        if self.options.validate().is_err() || self.title.as_ref().is_some_and(|s| s.contains('\0'))
        {
            return Err(WindowError::InvalidOptions);
        }
        let open = queue.windows.open.get().ok_or(WindowError::Unsupported)?;
        open(WindowRequest {
            title: self.title,
            size: self.options.size,
            min_size: self.options.min_size,
            max_size: self.options.max_size,
            resizable: self.options.resizable,
            content: self.content.into_node(),
        })
    }
}

impl<V: View> Action for OpenWindow<V> {
    fn execute(self) {
        let _ = self.send();
    }
}
