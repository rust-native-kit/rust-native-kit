use super::Runtime;
use rnkit_platform::{Event, EventSink};
use rnkit_renderer::Renderer;
use rnkit_view::View;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::{Rc, Weak},
};

/// Owns a window runtime. Native callbacks keep only a weak reference back.
pub struct Host<R: Renderer>(Rc<Window<R>>);

enum Pending {
    Input(Event),
    Wake,
}

struct Window<R: Renderer> {
    ui: RefCell<Runtime<R>>,
    pending: RefCell<VecDeque<Pending>>,
    closed: Cell<bool>,
}

impl<R: Renderer> Window<R> {
    /// Native layout can publish new metrics during the final renderer writes.
    /// Defer a nested wake until the borrow ends, preserving input order.
    fn wake(&self) {
        if self.closed.get() {
            return;
        }
        if let Ok(mut ui) = self.ui.try_borrow_mut() {
            ui.flush();
            self.drain(&mut ui);
        } else {
            let mut pending = self.pending.borrow_mut();
            if !matches!(pending.back(), Some(Pending::Wake)) {
                pending.push_back(Pending::Wake);
            }
        }
    }
    fn receive(&self, event: Event) {
        if self.closed.get() {
            return;
        }
        // A setter can synchronously trigger another SDK callback. Never call
        // into the runtime recursively. The outermost call drains the queue.
        if let Ok(mut ui) = self.ui.try_borrow_mut() {
            self.dispatch(&mut ui, event);
            self.drain(&mut ui);
        } else {
            self.pending.borrow_mut().push_back(Pending::Input(event));
        }
    }
    fn drain(&self, ui: &mut Runtime<R>) {
        loop {
            let Some(event) = self.pending.borrow_mut().pop_front() else {
                break;
            };
            match event {
                Pending::Wake => ui.flush(),
                Pending::Input(input) => self.dispatch(ui, input),
            }
        }
    }
    fn dispatch(&self, ui: &mut Runtime<R>, event: Event) {
        match event {
            Event::Bar(..) | Event::BrowserPath(..) => {
                #[cfg(any(feature = "embedded", all(feature = "live", debug_assertions)))]
                if let Some(vm) = ui.preview.as_ref().filter(|vm| vm.active) {
                    vm.event(&mut ui.renderer, event);
                    ui.flush();
                }
            }
            Event::Adjust(id, n) => {
                ui.adjust(id, n);
            }
            Event::Edit(id, edit) => {
                ui.edit(id, edit);
            }
            Event::Pointer(id, samples) => {
                ui.pointer(id, samples);
            }
            Event::Scroll(id, offset, max) => {
                ui.scrolled(id, offset, max);
            }
            Event::Interaction(id, change) => {
                ui.interaction(id, change);
            }
            Event::Press(id) => {
                ui.press(id);
            }
            Event::Close => {
                self.closed.set(true);
                self.pending.borrow_mut().clear();
                ui.unmount();
                ui.renderer_mut().host_closed();
            }
        }
    }
}

impl<R: Renderer + 'static> Host<R> {
    /// The adapter installs callbacks during construction, before mounting.
    pub fn new(build: impl FnOnce(EventSink) -> R) -> Self {
        Self(Rc::new_cyclic(|weak: &Weak<Window<R>>| {
            let window = weak.clone();
            let sink = EventSink::new(move |event| {
                if let Some(window) = window.upgrade() {
                    window.receive(event);
                }
            });
            let mut ui = Runtime::new(build(sink));
            let window = weak.clone();
            ui.set_wake(move || {
                if let Some(window) = window.upgrade() {
                    window.wake();
                }
            });
            Window {
                ui: RefCell::new(ui),
                pending: RefCell::default(),
                closed: Cell::new(false),
            }
        }))
    }

    pub fn mount(&self, view: impl View) {
        assert!(!self.is_closed(), "cannot mount into a closed host");
        self.with_runtime(|ui| {
            ui.mount(view);
        });
    }

    /// Route a native link on this window's UI thread after it has mounted.
    /// A closed or busy window cannot accept a new URL synchronously.
    pub fn open_url(&self, url: &str) -> bool {
        if self.is_closed() {
            return false;
        }
        let Ok(mut ui) = self.0.ui.try_borrow_mut() else {
            return false;
        };
        let handled = ui.open_url(url);
        self.0.drain(&mut ui);
        handled
    }

    pub fn is_closed(&self) -> bool {
        self.0.closed.get()
    }
    pub fn close(&self) {
        self.0.receive(Event::Close);
    }

    /// Inspect a host on its UI thread, outside an input callback.
    pub fn with_runtime<T>(&self, run: impl FnOnce(&mut Runtime<R>) -> T) -> T {
        let mut ui = self.0.ui.borrow_mut();
        let result = run(&mut ui);
        self.0.drain(&mut ui);
        result
    }
}
