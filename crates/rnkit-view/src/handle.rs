//! Typed one-shot requests. A handle owns no native object and the receiver
//! lives for exactly one runtime binding, even when a row is reused.
use crate::{Attributes, Hook, NativeHook};
use rnkit_reactive::{State, Tracker, state};
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
};

thread_local! {
    // A batch may alternate between controls. Preserve the caller's order
    // independently of the order in which each binding becomes dirty.
    static NEXT: Cell<u64> = const { Cell::new(0) };
}

#[derive(Default)]
struct Mailbox {
    attached: Cell<bool>,
    pending: RefCell<Vec<(u64, Hook)>>,
    motion: Cell<Option<rnkit_animation::ViewHandle>>,
}

/// The sending half of a custom control. A component typically wraps this
/// value in its own handle exposing only meaningful actions.
pub struct CommandHandle<C>(State<Mailbox>, PhantomData<fn(C) -> C>);
impl<C> Copy for CommandHandle<C> {}
impl<C> Clone for CommandHandle<C> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Install once on the target's attributes when converting the view to a node.
#[must_use]
pub struct CommandReceiver(State<Mailbox>);

/// Allocate inside a screen or component. Only controls asked for handles
/// need a channel. Attach the receiver using [`CommandReceiver::attach`].
pub fn command_handle<C: 'static>() -> (CommandHandle<C>, CommandReceiver) {
    let channel = state(Mailbox::default);
    (
        CommandHandle(channel, PhantomData),
        CommandReceiver(channel),
    )
}

impl<C: 'static> CommandHandle<C> {
    /// Mounted, including a retained control on a temporarily hidden screen.
    /// Visibility and generation are checked again at dispatch time.
    pub fn is_attached(self) -> bool {
        self.0.try_with(|m| m.attached.get()).unwrap_or(false)
    }
    /// Discard requests made before attachment or after disposal. The host
    /// executes accepted requests after the current batch of property changes.
    pub fn send(self, command: C) {
        self.pass(Hook::new(command));
    }
    /// A request that the runtime answers before it reaches the control.
    #[doc(hidden)]
    pub fn pass(self, command: Hook) {
        if !self.is_attached() {
            return;
        }
        let order = NEXT.with(|n| {
            let next = n.get().checked_add(1).expect("command sequence exhausted");
            n.set(next);
            next
        });
        self.0
            .update(|m| m.pending.get_mut().push((order, command)));
    }
    /// Preserve the standard timeline API on controls with typed handles.
    pub fn motion(self) -> rnkit_animation::MotionTarget {
        self.0.with(|m| {
            let target = m.motion.get().unwrap_or_else(|| {
                assert!(
                    !m.attached.get(),
                    "declare timeline fields before mounting the view"
                );
                let handle = rnkit_animation::ViewHandle::for_view();
                m.motion.set(Some(handle));
                handle
            });
            target.motion()
        })
    }
}

impl CommandReceiver {
    pub fn attach(self, attributes: &mut Attributes) {
        if let Some(handle) = self.0.with(|m| m.motion.get()) {
            attributes.motion().use_handle(handle);
        }
        attributes.native.push(NativeHook::Commands(self));
    }
    #[doc(hidden)]
    pub fn drain(&self, tracker: &mut Tracker) -> Vec<(u64, Hook)> {
        tracker.evaluate(|| {
            self.0.with(|m| {
                m.attached.set(true);
                m.pending.take()
            })
        })
    }
}
impl Drop for CommandReceiver {
    fn drop(&mut self) {
        // Drop command payloads outside the state borrow. A custom payload
        // can own resources that invoke application code on destruction.
        drop(self.0.try_with(|m| {
            m.attached.set(false);
            m.pending.take()
        }));
    }
}
