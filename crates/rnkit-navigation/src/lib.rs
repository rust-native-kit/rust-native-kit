//! Window-local navigation and typed completion.
#[cfg(rnkit_vm_guest)]
#[doc(hidden)]
pub mod guest;
mod links;
mod url;
pub use url::{decode_path, link_path};
mod present;
pub use links::{PageVisit, Route, VisitKind, route};
mod tabs;
#[doc(hidden)]
pub use present::host;
pub use present::windows::{
    OpenWindow, WindowError, WindowHandle, WindowLease, WindowRequest, open_window,
};
pub use present::{
    Back, IntoDestination, NavigationError, Navigator, Open, Placement, Response, modal,
    navigation, on_open_url, sheet,
};
pub use rnkit_core::{PresentationSpec, PresentationStyle, SheetHeight};
use rnkit_lifecycle::{Dismiss, on_dispose};
use rnkit_view::{Action, Boundary, Node, Screen, View};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
pub use tabs::{Tabs, TabsHandle, navigation_stack, tabs};

struct Completion<T> {
    dismiss: Dismiss,
    value: Option<T>,
}

/// A weak handle to the exact screen instance that created it.
pub struct Navigation<T>(Weak<RefCell<Completion<T>>>, Navigator);

impl<T> std::ops::Deref for Navigation<T> {
    type Target = Navigator;
    fn deref(&self) -> &Navigator {
        &self.1
    }
}
impl<T> Clone for Navigation<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1.clone())
    }
}

impl<T> Navigation<T> {
    pub fn finish(&self, value: T) -> Finish<T> {
        Finish {
            target: self.clone(),
            value,
        }
    }
}

/// Only the first request for a mounted screen can succeed.
#[must_use = "return the request from on_press or call .send()"]
pub struct Finish<T> {
    target: Navigation<T>,
    value: T,
}

impl<T> Finish<T> {
    pub fn send(self) -> bool {
        if !self.target.1.may_finish() {
            return false;
        }
        let Some(owner) = self.target.0.upgrade() else {
            return false;
        };
        let mut slot = owner.borrow_mut();
        if slot.value.is_some() {
            return false;
        }
        slot.value = Some(self.value);
        slot.dismiss.request();
        drop(slot);
        drop(owner);
        self.target.1.wake();
        true
    }
}
impl<T> Action for Finish<T> {
    fn execute(self) {
        self.send();
    }
}

type Receiver<T> = Box<dyn FnOnce(Option<T>)>;

struct Destination<T, F> {
    name: &'static str,
    build: F,
    receive: Option<Receiver<T>>,
}

impl<T: 'static, V: View, F: FnOnce(&dyn Fn() -> Navigation<T>) -> V + 'static> View
    for Destination<T, F>
{
    fn into_node(self) -> Node {
        Node::Scope {
            kind: Boundary::Screen,
            name: self.name,
            build: Box::new(move |dismiss| {
                let slot = Rc::new(RefCell::new(Completion {
                    dismiss,
                    value: None,
                }));
                let nav = Navigation(Rc::downgrade(&slot), navigation());
                on_dispose(move || {
                    let value = slot.borrow_mut().value.take();
                    // Invalidate all late finish requests before entering app code.
                    drop(slot);
                    if let Some(receive) = self.receive {
                        receive(value);
                    }
                });
                (self.build)(&|| nav.clone()).into_node()
            }),
        }
    }
}

impl<T: 'static, V: View, F: FnOnce(&dyn Fn() -> Navigation<T>) -> V + 'static> Screen
    for Destination<T, F>
{
    type Output = T;
    fn on_result(mut self, receive: impl FnOnce(Option<T>) + 'static) -> impl View {
        self.receive = Some(Box::new(receive));
        self
    }
}

#[doc(hidden)]
pub fn screen<T: 'static, V: View>(
    name: &'static str,
    build: impl FnOnce(&dyn Fn() -> Navigation<T>) -> V + 'static,
) -> impl Screen<Output = T> {
    Destination {
        name,
        build,
        receive: None,
    }
}
