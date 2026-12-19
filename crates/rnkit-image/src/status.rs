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
    // How many loads carry a number. A view that takes another size drops
    // its load and starts one more for the same number.
    static LOADS: RefCell<HashMap<u64, u32>> = RefCell::default();
    // Numbers that no load carries any more and that nobody answered.
    static LEFT: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// A number for one load. Zero means that nobody waits.
pub fn token() -> u64 {
    // A view that only changed its size has started its next load by now.
    // What is still left belongs to a view that went away.
    for left in LEFT.take() {
        forget(left);
    }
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

/// The load with this number ended. A platform says so itself only for a
/// picture that it shows without the pool, such as the shape of an icon.
pub fn settle(token: u64, loaded: bool) {
    if token == 0 {
        return;
    }
    let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
    if let Some(reply) = reply {
        reply(loaded)
    }
}

/// A load carries this number.
pub(crate) fn hold(token: u64) {
    if token != 0 {
        LOADS.with_borrow_mut(|all| *all.entry(token).or_default() += 1);
        LEFT.with_borrow_mut(|left| left.retain(|other| *other != token));
    }
}

/// A load with this number was dropped, at its end or before.
pub(crate) fn release(token: u64) {
    if token == 0 {
        return;
    }
    let last = LOADS.with_borrow_mut(|all| {
        let Some(count) = all.get_mut(&token) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            all.remove(&token);
        }
        !all.contains_key(&token)
    });
    if last && WAITING.with_borrow(|all| all.contains_key(&token)) {
        LEFT.with_borrow_mut(|left| left.push(token));
    }
}
