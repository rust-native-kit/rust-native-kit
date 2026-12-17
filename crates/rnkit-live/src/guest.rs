//! The containing application owns the transport. A guest only has a local
//! registry and receives checked property batches through its input function.
use super::{AnimationClock, CURRENT, Client, Patch, Rc, Weak};
use rnkit_live_protocol::restore::Snapshot;

pub(super) struct Channel;
impl Channel {
    pub(super) fn start(_: &Rc<Client>, _: AnimationClock) -> Option<Self> {
        None
    }
}
pub(super) fn take(_: &str) -> Option<Snapshot> {
    None
}
#[cfg(not(debug_assertions))]
pub fn declared(
    _: &'static str,
    _: &'static str,
    _: u32,
    _: u32,
    _: &'static std::panic::Location<'static>,
) {
}
pub fn apply_guest(bytes: &[u8]) -> bool {
    let Some(mut patch) = Patch::decode(bytes) else {
        return false;
    };
    patch.build = "vm-guest".into();
    CURRENT
        .with_borrow(Weak::upgrade)
        .is_some_and(|client| client.accept(patch))
}
