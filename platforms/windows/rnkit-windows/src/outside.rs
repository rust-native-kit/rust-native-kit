//! A tap on empty WinUI content should release an editor just like a tap
//! on a focusable control. Let WinUI handle pointer cancellation and pans.
use crate::Local;
use rnkit_windows_sdk::Microsoft::UI::Xaml::{
    Controls::{Control, Panel, PasswordBox, TextBox},
    DependencyObject, FocusState,
    Input::FocusManager,
    Media::VisualTreeHelper,
};
use std::{cell::Cell, rc::Rc};
use windows_core::{EventRevoker, Interface, Result, Weak};

pub(super) fn blur(panel: &Panel) -> Result<()> {
    let stop = panel.IsTabStop()?;
    panel.SetIsTabStop(true)?;
    let result = panel.Focus(FocusState::Programmatic);
    panel.SetIsTabStop(stop)?;
    result?;
    Ok(())
}

fn editor(node: &impl Interface) -> Option<Control> {
    let known = node.cast::<TextBox>().is_ok() || node.cast::<PasswordBox>().is_ok();
    known.then(|| node.cast().ok()).flatten()
}

fn editor_hit(mut node: DependencyObject) -> bool {
    loop {
        if editor(&node).is_some() {
            return true;
        }
        let Ok(parent) = VisualTreeHelper::GetParent(&node) else {
            return false;
        };
        node = parent;
    }
}

pub(super) struct OutsideTap {
    _down: EventRevoker,
    _tap: EventRevoker,
}

impl OutsideTap {
    pub(super) fn watch(root: &Panel) -> Result<Self> {
        let pending = Rc::new(Cell::new(None::<Weak<Control>>));
        let contact = Local::new(pending.clone());
        let down = root.PointerPressed(move |sender, args| {
            let Some(contact) = contact.try_get() else {
                return;
            };
            contact.set(None);
            let Some(panel) = sender.as_ref().and_then(|v| v.cast::<Panel>().ok()) else {
                return;
            };
            if let Some(args) = args.as_ref()
                && let Ok(node) = args
                    .OriginalSource()
                    .and_then(|v| v.cast::<DependencyObject>())
                && !editor_hit(node)
                && let Ok(window) = panel.XamlRoot()
                && let Ok(focus) = FocusManager::GetFocusedElementWithRoot(&window)
                && let Some(field) = editor(&focus)
            {
                contact.set(field.downgrade().ok());
            }
        })?;
        let pending = Local::new(pending);
        let tap = root.Tapped(move |sender, _| {
            if let Some(field) = pending.try_get().and_then(|p| p.take()?.upgrade())
                && field
                    .FocusState()
                    .is_ok_and(|state| state != FocusState::Unfocused)
                && let Some(panel) = sender.as_ref().and_then(|v| v.cast::<Panel>().ok())
            {
                let _ = blur(&panel);
            }
        })?;
        Ok(Self {
            _down: down,
            _tap: tap,
        })
    }
}
