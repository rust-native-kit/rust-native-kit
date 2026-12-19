//! Whether a picture has arrived. A view that wants to know gives its source
//! a number. The pool, which every platform loads through, says the number
//! when that load ends. Nothing here knows a platform.
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

type Reply = Box<dyn FnOnce(bool)>;
thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static WAITING: RefCell<HashMap<u64, Reply>> = RefCell::default();
}

/// A number for one load. Zero means that nobody waits.
pub fn token() -> u64 {
    NEXT.replace(NEXT.get() + 1)
}

/// `reply` hears once: true when the picture is there, false when it could
/// not be loaded. Ask before the source goes to the platform.
pub fn wait(token: u64, reply: impl FnOnce(bool) + 'static) {
    if token != 0 {
        WAITING.with_borrow_mut(|all| all.insert(token, Box::new(reply)));
    }
}

/// The view went away or shows another picture now.
pub fn forget(token: u64) {
    if token != 0 {
        // A reply can own a view. Drop it after the table is free again.
        let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
        drop(reply);
    }
}

pub(crate) fn settle(token: u64, loaded: bool) {
    if token == 0 {
        return;
    }
    let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
    if let Some(reply) = reply {
        reply(loaded)
    }
}
