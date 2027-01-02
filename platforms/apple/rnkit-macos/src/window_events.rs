//! Optional local event routing for a window containing native surfaces.
//! No system-wide monitor or accessibility permission is involved.
use block2::RcBlock;
use objc2::{
    rc::{Retained, Weak},
    runtime::AnyObject,
};
use objc2_app_kit::{
    NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSText, NSView, NSWindow,
};
use std::{
    marker::PhantomData,
    ptr::{self, NonNull},
    rc::Rc,
};

/// Event delivered to the key window containing the observed view. A true
/// result consumes it. Returning false leaves standard AppKit dispatch intact.
pub struct WindowEvent<'a> {
    pub view: &'a NSView,
    pub window: &'a NSWindow,
    pub event: &'a NSEvent,
}
impl WindowEvent<'_> {
    /// Includes the shared field editor used by NSTextField and its subclasses.
    pub fn editing_text(&self) -> bool {
        self.window
            .firstResponder()
            .is_some_and(|v| v.downcast_ref::<NSText>().is_some())
    }

    /// Dispatch the standard text commands in a window without an Edit menu.
    /// Call on KeyDown only. Other keys, including marked text, stay in AppKit.
    pub fn text_shortcut(&self) -> bool {
        let Some(responder) = self.window.firstResponder() else {
            return false;
        };
        let Some(field) = responder.downcast_ref::<NSText>() else {
            return false;
        };
        if self.event.r#type() != NSEventType::KeyDown {
            return false;
        }
        let flags = self.event.modifierFlags();
        if !flags.contains(NSEventModifierFlags::Command)
            || flags.intersects(NSEventModifierFlags::Control | NSEventModifierFlags::Option)
        {
            return false;
        }
        let shift = flags.contains(NSEventModifierFlags::Shift);
        match (self.event.keyCode(), shift) {
            // SAFETY: The receiver is an NSText in this window on the main
            // thread. AppKit accepts a nil sender for these editing actions.
            (0, false) => unsafe { field.selectAll(None) },
            // SAFETY: Nil sender, as for selectAll above.
            (8, false) => unsafe { field.copy(None) },
            // SAFETY: Nil sender and a currently editable text receiver.
            (7, false) if field.isEditable() => unsafe { field.cut(None) },
            // SAFETY: Nil sender and a currently editable text receiver.
            (9, false) if field.isEditable() => unsafe { field.paste(None) },
            (6, redo) if field.isEditable() => {
                if let Some(manager) = responder.undoManager() {
                    if redo && manager.canRedo() {
                        manager.redo();
                    }
                    if !redo && manager.canUndo() {
                        manager.undo();
                    }
                }
            }
            _ => return false,
        }
        true
    }
}

/// A single main-thread event subscription. Dropping it removes the exact
/// monitor returned by AppKit, including on replacement of a mounted view.
#[must_use = "keep the subscription alive for as long as it should receive input"]
pub struct WindowEvents {
    token: Retained<AnyObject>,
    thread: PhantomData<Rc<()>>,
}
impl Drop for WindowEvents {
    fn drop(&mut self) {
        // SAFETY: token is retained by this sole owner and is removed once,
        // on the same main thread that installed this local monitor.
        unsafe { NSEvent::removeMonitor(&self.token) }
    }
}
/// Observe only this view's own key window. The monitor holds a weak view so
/// that a surface or subscription cannot keep its window alive by itself.
pub fn watch_window_events(
    view: &NSView,
    mask: NSEventMask,
    receive: impl Fn(WindowEvent<'_>) -> bool + 'static,
) -> Option<WindowEvents> {
    let weak = Weak::new(view);
    let monitor = RcBlock::new(move |raw: NonNull<NSEvent>| {
        let Some(view) = weak.load() else {
            return raw.as_ptr();
        };
        let Some(window) = view.window() else {
            return raw.as_ptr();
        };
        // SAFETY: A local event handler gets a non-null NSEvent from AppKit.
        // The borrowed event never escapes this synchronous callback.
        let event = unsafe { raw.as_ref() };
        if window.isKeyWindow()
            && event.windowNumber() == window.windowNumber()
            && receive(WindowEvent {
                view: &view,
                window: &window,
                event,
            })
        {
            ptr::null_mut()
        } else {
            raw.as_ptr()
        }
    });
    // SAFETY: Local events are delivered on the main thread. The block
    // returns the original pointer or null and AppKit copies the block.
    let token = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &monitor) }?;
    Some(WindowEvents {
        token,
        thread: PhantomData,
    })
}
