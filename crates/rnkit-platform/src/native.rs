//! Functions of the app that stay machine code while its screens run in the
//! interpreter: the ones that an app marks with `#[native]`.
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

/// How the reason starts when a guest was not taken because it asks for a
/// function that this build of the app does not have. The places of those
/// functions follow.
pub const CHANGED: &str = "native code changed: ";

/// The module of every such import of a guest.
pub const MODULE: &str = "rnkit_native";
/// The import that copies the answer of the last call into the guest.
pub const TAKE: &str = "$take";
