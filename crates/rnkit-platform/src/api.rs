//! Functions of the app that stay machine code while its screens run in the
//! interpreter: the ones that an app marks with `#[api]`.
//!
//! The interpreter cannot reach a socket, a file or a class of the platform.
//! A screen that runs there calls such a function by its key, and the host,
//! which is the app as it was built, runs it. This module is the door between
//! the two. It knows no function itself: the task crate brings the list.
use std::cell::Cell;

/// One function, ready to be called. It gets the arguments in the encoding of
/// the app and a number for a later answer.
///
/// A function that answers at once returns its bytes. One that takes time
/// returns none and sends the answer to the guest under the number, as
/// [`crate::device::Response::Bytes`].
pub type Entry = Box<dyn FnMut(&[u8], u64) -> Option<Vec<u8>>>;
type Resolve = fn(&str) -> Option<Entry>;

thread_local! {
    static RESOLVE: Cell<Option<Resolve>> = const { Cell::new(None) };
}

/// The host of an app says where its functions are found, before the first
/// guest starts.
pub fn install(resolve: Resolve) {
    RESOLVE.set(Some(resolve));
}

/// The function that the key names. None when this build of the app has no
/// such function: the guest is newer than the app that runs it.
pub fn resolve(key: &str) -> Option<Entry> {
    RESOLVE.get()?(key)
}

type Hush = fn(u64, u64);
thread_local! {
    static HUSH: Cell<Option<Hush>> = const { Cell::new(None) };
    static RETIRE: Cell<Option<fn(u64)>> = const { Cell::new(None) };
}
/// Release both streams and pending calls, including for a screen that
/// failed to start and therefore cannot send individual Hush requests.
pub fn on_retire(retire: fn(u64)) {
    RETIRE.set(Some(retire));
}
pub(crate) fn retire(guest: u64) {
    if let Some(retire) = RETIRE.get() {
        retire(guest);
    }
}
/// Where the host hears that a guest stopped listening to a number.
pub fn on_hush(hush: Hush) {
    HUSH.set(Some(hush));
}
#[cfg(not(rnkit_vm_guest))]
pub(crate) fn hush(guest: u64, listener: u64) {
    if let Some(hush) = HUSH.get() {
        hush(guest, listener)
    }
}

/// How the reason starts when a guest was not taken because it asks for a
/// function that this build of the app does not have. The places of those
/// functions follow.
pub const CHANGED: &str = "api functions changed: ";

/// The module of every such import of a guest.
pub const MODULE: &str = "rnkit_api";
/// The import that copies the answer of the last call into the guest.
pub const TAKE: &str = "$take";

/// A native factory is linked before a screen runs, including factories
/// reached only when a user navigates to a different page.
pub const VIEW_MODULE: &str = "rnkit_view";

/// Only a factory name, instance name and serializable arguments cross the
/// bridge. The actual platform hooks never leave the host.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewRequest {
    pub factory: String,
    pub key: String,
    pub args: Vec<u8>,
}
pub struct ViewValue(pub Vec<u8>);

/// Decode a new value before touching any controls in this batch.
pub type ApplyValue = Box<dyn FnOnce() -> Vec<(usize, rnkit_core::Hook)>>;
pub type DecodeValue = Box<dyn Fn(&[u8]) -> Result<ApplyValue, String>>;

type Resource = (String, rnkit_core::Hook);

#[derive(Default)]
struct Slot {
    resource: std::cell::RefCell<Option<Resource>>,
    holds: Cell<usize>,
    reusable: Cell<bool>,
}

/// Keeps a development screen in place for the duration of a native gesture.
/// Release on both completion and cancellation. A guard never owns the view.
#[must_use = "keep the guard until the interaction ends"]
pub struct ReloadGuard(std::rc::Weak<Slot>);

impl Drop for ReloadGuard {
    fn drop(&mut self) {
        if let Some(slot) = self.0.upgrade() {
            slot.holds.set(slot.holds.get() - 1);
        }
    }
}

/// A single host-owned resource. Its identity never enters the byte stream.
/// The factory and instance key are matched by the window's control table.
#[derive(Clone, Default)]
pub struct ViewSession(std::rc::Rc<Slot>);

impl ViewSession {
    /// Only the factory decoder can tell whether the mount captured a
    /// callback owned by the current guest. Unknown factories stay isolated.
    #[doc(hidden)]
    pub fn allow_reuse(&self) {
        self.0.reusable.set(true);
    }
    #[doc(hidden)]
    pub fn reusable(&self) -> bool {
        self.0.reusable.get() && !self.held()
    }
    pub fn hold_reload(&self) -> ReloadGuard {
        self.0.holds.set(self.0.holds.get() + 1);
        ReloadGuard(std::rc::Rc::downgrade(&self.0))
    }
    pub fn held(&self) -> bool {
        self.0.holds.get() != 0
    }
    pub fn get<T: 'static>(&self, owner: &str, make: impl FnOnce() -> T) -> std::rc::Rc<T> {
        assert!(
            !owner.is_empty(),
            "a native session needs a screen or document identifier"
        );
        if let Some((id, saved)) = &*self.0.resource.borrow()
            && id == owner
            && let Some(value) = saved.shared::<T>()
        {
            return value;
        }
        let value = std::rc::Rc::new(make());
        self.0.resource.replace(Some((
            owner.to_owned(),
            rnkit_core::Hook::from_shared(value.clone()),
        )));
        value
    }
    pub fn is_empty(&self) -> bool {
        self.0.resource.borrow().is_none()
    }
    /// Transfer only after the entire replacement has passed validation.
    pub fn take_from(&self, previous: &Self) {
        self.0.resource.replace(previous.0.resource.take());
    }
}

pub struct NativeView {
    pub create: rnkit_core::Hook,
    pub initial: Vec<rnkit_core::Hook>,
    pub change: DecodeValue,
    pub session: ViewSession,
}
pub type Factory = fn(&ViewRequest, &[u8]) -> Result<NativeView, String>;
type FindView = fn(&str) -> Option<Factory>;

thread_local! {
    static VIEWS: Cell<Option<FindView>> = const { Cell::new(None) };
}
pub fn install_views(find: FindView) {
    VIEWS.set(Some(find));
}
pub fn view(key: &str) -> Option<Factory> {
    VIEWS.get()?(key)
}
