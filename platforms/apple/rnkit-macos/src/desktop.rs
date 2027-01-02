//! Standalone windows. The application owns hosts, and native delegates
//! retain only weak callbacks into the application.
use super::{AppKit, Application};
use objc2::{MainThreadOnly, Message, rc::Retained};
use objc2_app_kit::{NSScreen, NSWindow};
use objc2_foundation::NSPoint;
use rnkit_core::WindowId;
use rnkit_layout::WindowOptions;
use rnkit_runtime::{Host, WindowError, WindowHandle, WindowLease, WindowRequest};
use rnkit_view::View;
use std::{cell::RefCell, rc::Rc};

struct Entry {
    id: WindowId,
    host: Rc<Host<AppKit>>,
    native: Retained<NSWindow>,
    _lease: WindowLease,
}

struct Desktop {
    title: String,
    windows: RefCell<Vec<Entry>>,
}

/// Resolve the initial content once, before presenting the window. This uses
/// the native root's constraints. No observer resizes a window after launch.
fn fit_initial(window: &NSWindow) {
    let Some(content) = window.contentView() else {
        return;
    };
    let current = content.bounds().size;
    let mut size = current;
    let roots = content.subviews();
    for i in 0..roots.count() {
        let needed = roots.objectAtIndex(i).fittingSize();
        size.width = size.width.max(needed.width.ceil());
        size.height = size.height.max(needed.height.ceil());
    }
    if let Some(screen) = window
        .screen()
        .or_else(|| NSScreen::mainScreen(window.mtm()))
    {
        let available = window.contentRectForFrameRect(screen.visibleFrame()).size;
        size.width = size.width.min(available.width);
        size.height = size.height.min(available.height);
    }
    let min = window.contentMinSize();
    let max = window.contentMaxSize();
    size.width = size.width.min(max.width).max(min.width);
    size.height = size.height.min(max.height).max(min.height);
    if size != current && size.width.is_finite() && size.height.is_finite() {
        window.setContentSize(size);
        window.center();
    }
}

impl Desktop {
    fn open(
        self: &Rc<Self>,
        title: &str,
        options: WindowOptions,
        content: impl View,
    ) -> WindowHandle {
        let host = Rc::new(Host::new(|events| {
            AppKit::new_with_window(title, events, options)
        }));
        let (id, native) = host.with_runtime(|ui| {
            let id = ui.window();
            let desktop = Rc::downgrade(self);
            ui.set_window_opener(move |request: WindowRequest| {
                let desk = desktop.upgrade().ok_or(WindowError::Inactive)?;
                let title = request.title.as_deref().unwrap_or(&desk.title);
                Ok(desk.open(title, request.options(), request.content))
            });
            let desktop = Rc::downgrade(self);
            let app = ui.renderer();
            app._delegate.as_ref().unwrap().on_close(move || {
                if let Some(desktop) = desktop.upgrade() {
                    desktop.remove(id);
                }
            });
            (id, app.window().retain())
        });

        let cascade = self.windows.borrow().last().map(|previous| {
            let frame = previous.native.frame();
            NSPoint::new(
                frame.origin.x + 22.,
                frame.origin.y + frame.size.height - 22.,
            )
        });
        let focus = native.clone();
        let close = native.clone();
        let lease = WindowLease::new(
            move || {
                if focus.isMiniaturized() {
                    focus.deminiaturize(None);
                }
                focus.makeKeyAndOrderFront(None);
                true
            },
            move || {
                close.performClose(None);
                true
            },
        );
        let handle = lease.handle();
        self.windows.borrow_mut().push(Entry {
            id,
            host: host.clone(),
            native,
            _lease: lease,
        });
        host.mount(content);
        if !host.is_closed() {
            host.with_runtime(|ui| {
                let renderer = ui.renderer();
                if options.size.is_none() {
                    fit_initial(renderer.window());
                }
                if let Some(point) = cascade {
                    renderer.window().cascadeTopLeftFromPoint(point);
                }
                renderer.show();
            });
        }
        handle
    }

    fn remove(&self, id: WindowId) {
        let mut windows = self.windows.borrow_mut();
        let Some(index) = windows.iter().position(|entry| entry.id == id) else {
            return;
        };
        let entry = windows.remove(index);
        drop(windows);
        drop(entry);
    }

    fn open_url(&self, url: &str) -> bool {
        let target = {
            let windows = self.windows.borrow();
            windows
                .iter()
                .find(|entry| entry.native.isKeyWindow())
                .or_else(|| windows.first())
                .map(|entry| entry.host.clone())
        };
        target.is_some_and(|host| host.open_url(url))
    }
}

/// Run a standalone AppKit application. Additional windows opened by actions
/// have independent hosts and may outlive the initial window.
pub fn run<V: View>(title: &str, home: impl FnOnce() -> V) {
    run_with_window(title, WindowOptions::default(), home).expect("default AppKit window options");
}

/// Run the application with an explicit size policy for the first window.
/// Child windows use their own requests. Invalid options fail before launch.
pub fn run_with_window<V: View>(
    title: &str,
    options: WindowOptions,
    home: impl FnOnce() -> V,
) -> Result<(), WindowError> {
    options
        .validate()
        .map_err(|_| WindowError::InvalidOptions)?;
    let app = Application::new();
    let desktop = Rc::new(Desktop {
        title: title.to_owned(),
        windows: RefCell::default(),
    });
    let target = desktop.clone();
    app.on_open_url(move |url| target.open_url(url));
    // The first mount runs before NSApplication starts draining its per-event
    // autorelease pools. Retain the window in the desktop, then drain temporary
    // references to the initial controls before entering the run loop.
    objc2::rc::autoreleasepool(|_| {
        desktop.open(title, options, home());
    });
    app.run();
    // NSApplication.stop can return without the usual termination notification.
    for entry in desktop.windows.take() {
        entry.host.close();
    }
    Ok(())
}
