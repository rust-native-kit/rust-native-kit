//! WinUI can hide a loaded panel without producing another rendering callback.
//! Observe visibility on the UI thread even while OnDemand is parked.
use super::{Mount, live, local};
use bevy::prelude::Vec2;
use rnkit_gpu::FrameControl;
use rnkit_windows_sdk::Microsoft::UI::Input::{InputActivationListener, InputActivationState};
use rust_native::windows::sdk::Microsoft::UI::Xaml::{
    DependencyPropertyChangedCallback, UIElement, Visibility,
};
use std::{cell::Cell, rc::Rc};
use windows_core::{EventRevoker, Result};

/// The listener must remain alive until its revoker is dropped. The
/// callback retains only this mount's frame clock, never the XAML window.
pub(super) struct Focus {
    _subscription: EventRevoker,
    _listener: InputActivationListener,
}
fn focus(root: &super::XamlRoot, clock: FrameControl) -> Result<Focus> {
    let id = root.ContentIslandEnvironment()?.AppWindowId()?;
    let listener = InputActivationListener::GetForWindowId(id)?;
    let subscription = listener.InputActivationChanged(move |source, _| {
        if let Some(source) = source.as_ref()
            && source.State().ok() == Some(InputActivationState::Deactivated)
        {
            clock.cancel_input();
        }
    })?;
    Ok(Focus {
        _subscription: subscription,
        _listener: listener,
    })
}

pub(super) fn drawable(size: Vec2, scale: Vec2) -> bool {
    size.is_finite() && scale.is_finite() && size.min_element() >= 1. && scale.min_element() > 0.
}

/// Publish the pause signal before the last display callback is removed.
/// Only the first hide of a visible interval invalidates the input epoch.
fn change(active: &Cell<bool>, clock: &FrameControl, visible: bool) -> bool {
    let changed = active.replace(visible) != visible;
    if changed && !visible {
        clock.reset();
    }
    clock.set_view_hidden(!visible);
    changed
}

impl Mount {
    pub(super) fn suspend(&self) {
        let was_active = change(&self.active, &self.clock, false);
        self.rendering.take();
        if was_active {
            if let Ok(game) = self.game.try_borrow() {
                self.pointers
                    .borrow_mut()
                    .suspend(self.clock.input_epoch(), game.app.world());
            } else {
                // A notification may arrive during app.update or a DXGI call.
                self.pending_cancel.set(true);
            }
        }
    }

    pub(super) fn unload(&self) {
        self.attached.set(false);
        self.pointer_events.take();
        self.suspend();
        self.focus.take();
        self.root.take();
    }

    pub(super) fn sync_visibility(self: &Rc<Self>) {
        if self.closed.get() || !self.attached.get() {
            return;
        }
        let root = self.panel.XamlRoot().ok();
        if let Some(xaml) = root.as_ref()
            && self
                .root
                .borrow()
                .as_ref()
                .is_none_or(|(old, _)| old != xaml)
        {
            let weak = local(self);
            match xaml.Changed(move |_, _| {
                if let Some(m) = live(&weak) {
                    m.sync_visibility();
                }
            }) {
                Ok(token) => {
                    self.focus.replace(focus(xaml, self.clock.clone()).ok());
                    self.root.replace(Some((xaml.clone(), token)));
                }
                Err(e) => eprintln!("RNKit XAML visibility subscription failed ({e})"),
            }
        }
        let host_visible = root.and_then(|x| x.IsHostVisible().ok()).unwrap_or(true);
        let panel_visible = self.panel.Visibility().ok() == Some(Visibility::Visible);
        if !host_visible
            || !panel_visible
            || !self
                .extent()
                .is_ok_and(|(size, scale)| drawable(size, scale))
        {
            self.suspend();
            return;
        }
        change(&self.active, &self.clock, true);
        self.refresh();
    }

    pub(super) fn watch_visibility(self: &Rc<Self>) -> Result<impl FnOnce() + use<>> {
        let prop = UIElement::VisibilityProperty()?;
        let weak = local(self);
        let listener = DependencyPropertyChangedCallback::new(move |_, _| {
            if let Some(m) = live(&weak) {
                m.sync_visibility();
            }
            Ok(())
        });
        let panel = self.panel.clone();
        let id = panel.RegisterPropertyChangedCallback(&prop, &listener)?;
        Ok(move || {
            let _ = panel.UnregisterPropertyChangedCallback(&prop, id);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_gpu::RenderMode;
    use std::{
        sync::atomic::Ordering,
        time::{Duration, Instant},
    };

    #[test]
    fn transient_extents_cannot_present() {
        let size = Vec2::new(320., 180.);
        assert!(drawable(size, Vec2::splat(1.25)));
        for invalid in [0., -1., f32::NAN, f32::INFINITY] {
            assert!(!drawable(Vec2::new(invalid, 180.), Vec2::ONE));
            assert!(!drawable(size, Vec2::new(1., invalid)));
        }
        assert!(!drawable(Vec2::new(0.5, 200.), Vec2::ONE));
    }

    #[test]
    fn hide_cancels_once_and_resumes_only_on_a_real_frame() {
        let active = Cell::new(false);
        let clock = FrameControl::new(RenderMode::OnDemand);
        let signal = clock.pause_signal();
        let paused = || signal.load(Ordering::Acquire);
        let start = Instant::now();
        change(&active, &clock, false);
        assert!(paused());
        assert!(change(&active, &clock, true));
        assert_eq!(clock.poll(start), Some(Duration::ZERO));
        assert_eq!(clock.poll(start), None);
        assert!(!paused());
        let epoch = clock.input_epoch();
        assert!(change(&active, &clock, false));
        assert!(paused());
        assert!(!change(&active, &clock, false));
        assert_eq!(clock.input_epoch(), epoch + 1);
        clock.request();
        assert!(change(&active, &clock, true));
        assert!(paused());
        assert_eq!(
            clock.poll(start + Duration::from_millis(100)),
            Some(Duration::ZERO)
        );
        assert!(!paused());
        clock.set_mode(RenderMode::Paused);
        change(&active, &clock, false);
        change(&active, &clock, true);
        assert!(paused());
        assert!(clock.poll(start + Duration::from_millis(120)).is_none());
        clock.set_mode(RenderMode::OnDemand);
        assert!(paused());
        assert_eq!(
            clock.poll(start + Duration::from_millis(130)),
            Some(Duration::ZERO)
        );
        assert!(!paused());
    }
}
