//! Windows whose controls live behind an ABI, or outlive nothing: the state
//! of a window stays here while its host replaces every control.
use crate::Runtime;
use rnkit_platform::Registry;
use rnkit_renderer::commands::{Command, Commands};
use rnkit_view::View;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

struct Session {
    ui: RefCell<Runtime<Commands>>,
    /// Read by the wake of the runtime, which was installed before a key existed.
    key: Rc<Cell<u64>>,
}

/// Synchronous host calls return `None` (or `false`) for a busy window.
/// Queue input on the host until the current command batch has returned.
#[derive(Default)]
pub struct Connections(Registry<Session>);

impl Connections {
    pub fn open(&self, view: impl View) -> (u64, Vec<Command>) {
        self.open_waking(view, |_| {})
    }
    /// Like [`Connections::open`], for a host that can change its controls at
    /// any time. `changed` receives the key of the window when an `Updater`
    /// ran a change from outside an event; answer it with [`Connections::flush`].
    pub fn open_waking(
        &self,
        view: impl View,
        changed: impl Fn(u64) + 'static,
    ) -> (u64, Vec<Command>) {
        self.open_in(view, None, changed)
    }
    pub fn open_in(
        &self,
        view: impl View,
        source: Option<rnkit_renderer::WindowSource>,
        changed: impl Fn(u64) + 'static,
    ) -> (u64, Vec<Command>) {
        self.open_with_clock(view, source, None, changed)
    }
    pub fn open_with_clock(
        &self,
        view: impl View,
        source: Option<rnkit_renderer::WindowSource>,
        clock: Option<rnkit_renderer::AnimationClock>,
        changed: impl Fn(u64) + 'static,
    ) -> (u64, Vec<Command>) {
        self.open_configured(view, source, clock, changed, |_| {})
    }

    /// Install host capabilities before the first screen builds.
    pub fn open_configured(
        &self,
        view: impl View,
        source: Option<rnkit_renderer::WindowSource>,
        clock: Option<rnkit_renderer::AnimationClock>,
        changed: impl Fn(u64) + 'static,
        configure: impl FnOnce(&mut Runtime<Commands>),
    ) -> (u64, Vec<Command>) {
        let key = Rc::new(Cell::new(0));
        let mut ui = Runtime::new(Commands::with_clock(clock));
        let current = key.clone();
        ui.set_wake(move || changed(current.get()));
        configure(&mut ui);
        ui.mount_in(view, source);
        let commands = ui.renderer_mut().take();
        let session = Session {
            ui: RefCell::new(ui),
            key: key.clone(),
        };
        key.set(self.0.insert(session));
        (key.get(), commands)
    }
    /// Invalidate the old token before the replacement receives its first control.
    pub fn reconnect(&self, key: u64) -> Option<(u64, Vec<Command>)> {
        self.reconnect_in(key, None)
    }
    /// The number of the window behind a key.
    pub fn window(&self, key: u64) -> Option<rnkit_core::WindowId> {
        Some(self.0.get(key)?.ui.try_borrow().ok()?.window())
    }
    #[cfg(all(feature = "live", debug_assertions))]
    pub fn native_class(&self, key: u64, view: u64, name: String) {
        if let Some(session) = self.0.get(key)
            && let Ok(ui) = session.ui.try_borrow()
        {
            rnkit_inspect::native_class(ui.window(), view, name);
        }
    }

    /// Release platform listeners without discarding the current logical metrics.
    pub fn disconnect_window(&self, key: u64) {
        if let Some(session) = self.0.get(key)
            && let Ok(mut ui) = session.ui.try_borrow_mut()
        {
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::detached(ui.window());
            ui.replace_window_source(None);
        }
    }
    pub fn reconnect_in(
        &self,
        key: u64,
        source: Option<rnkit_renderer::WindowSource>,
    ) -> Option<(u64, Vec<Command>)> {
        let session = self.0.take_idle(key)?;
        // Marked text belongs to the old OS editor. Reconcile pending
        // state before taking a snapshot and discard its incremental writes.
        let commands = {
            let mut ui = session.ui.borrow_mut();
            ui.replace_window_source(source);
            ui.reset_interactions();
            ui.end_compositions();
            ui.renderer_mut().take();
            ui.renderer().snapshot()
        };
        let current = session.key.clone();
        current.set(self.0.insert(session));
        Some((current.get(), commands))
    }
    /// Mutations cross the ABI only after the runtime borrow has ended.
    pub fn edit(&self, key: u64, id: u64, edit: crate::Edit) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let target = ui.renderer().field(id)?;
        ui.edit(target, edit).then(|| ui.renderer_mut().take())
    }
    pub fn pointer(
        &self,
        key: u64,
        id: u64,
        samples: impl Into<rnkit_platform::PointerBatch>,
    ) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let target = ui.renderer().view(id)?;
        ui.pointer(target, samples)
            .then(|| ui.renderer_mut().take())
    }
    pub fn scrolled(&self, key: u64, id: u64, offset: u32, maximum: u32) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let target = ui.renderer().scroll_view(id)?;
        ui.scrolled(target, offset, maximum)
            .then(|| ui.renderer_mut().take())
    }
    /// Capture the final native offset before replacing a host. No event is emitted.
    pub fn save_scroll(&self, key: u64, id: u64, offset: u32) -> bool {
        self.0.get(key).is_some_and(|session| {
            session
                .ui
                .try_borrow_mut()
                .is_ok_and(|mut ui| ui.renderer_mut().save_scroll(id, offset))
        })
    }
    pub fn interaction(
        &self,
        key: u64,
        id: u64,
        change: crate::PressChange,
    ) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let target = ui.renderer().button(id)?;
        ui.interaction(target, change)
            .then(|| ui.renderer_mut().take())
    }
    pub fn adjust(&self, key: u64, id: u64, value: u16) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let target = ui.renderer().adjustable(id)?;
        ui.adjust(target, value).then(|| ui.renderer_mut().take())
    }
    /// Dispatch on this window's thread. A callback can change state even
    /// when another handler will receive the same URL.
    pub fn open_url(&self, key: u64, url: &str) -> Option<(bool, Vec<Command>)> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        let handled = ui.open_url(url);
        Some((handled, ui.renderer_mut().take()))
    }

    /// None for an inactive session or a root with nothing to close.
    pub fn system_back(&self, key: u64) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        ui.system_back().then(|| ui.renderer_mut().take())
    }
    pub fn press(&self, key: u64, id: u64) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        // Native back events name a page root. Runtime::press validates the
        // frontmost page, presentation, field action or enabled button.
        let target = ui.renderer().view(id)?;
        ui.press(target).then(|| ui.renderer_mut().take())
    }
    /// What changed since the last commands were taken. `None` for an unknown
    /// window, and during an event of that window, whose own result will
    /// carry the change.
    pub fn flush(&self, key: u64) -> Option<Vec<Command>> {
        let session = self.0.get(key)?;
        let mut ui = session.ui.try_borrow_mut().ok()?;
        ui.flush();
        Some(ui.renderer_mut().take())
    }
    pub fn close(&self, key: u64) -> bool {
        self.0.remove(key).is_some()
    }
}
