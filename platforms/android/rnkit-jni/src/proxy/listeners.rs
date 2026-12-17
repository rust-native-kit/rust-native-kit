//! Local JNI listeners installed while creating or configuring one Android view.
use super::{Call, Target, runtime};
use crate::{Any, Exception, error, sys};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Default)]
struct Targets {
    next: Cell<u64>,
    values: RefCell<HashMap<u64, Rc<dyn Target>>>,
}

thread_local! {
    static ACTIVE: RefCell<Option<Weak<Targets>>> = const { RefCell::new(None) };
}

/// Dropping this owner revokes its listeners, including calls already queued
/// in Java. An in-flight listener keeps its value only until it returns.
#[derive(Default)]
pub struct ListenerScope(Rc<Targets>);

struct Restore(Option<Weak<Targets>>);
impl Drop for Restore {
    fn drop(&mut self) {
        ACTIVE.set(self.0.take());
    }
}

impl ListenerScope {
    /// Bind local interface proxies created by this closure to this owner.
    /// Shared proxies and work started outside this closure keep their own lifetimes.
    pub fn install<R>(&self, build: impl FnOnce() -> R) -> R {
        let _restore = Restore(ACTIVE.replace(Some(Rc::downgrade(&self.0))));
        build()
    }
}

struct Listener {
    owner: Weak<Targets>,
    id: u64,
}

pub(super) fn bind(target: impl Target + 'static) -> Box<dyn Target> {
    let Some(owner) = ACTIVE.with_borrow(|active| active.as_ref().and_then(Weak::upgrade)) else {
        return Box::new(target);
    };
    let id = owner.next.get();
    owner
        .next
        .set(id.checked_add(1).expect("too many listeners"));
    owner.values.borrow_mut().insert(id, Rc::new(target));
    Box::new(Listener {
        owner: Rc::downgrade(&owner),
        id,
    })
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Some(owner) = self.owner.upgrade() {
            let released = owner.values.borrow_mut().remove(&self.id);
            drop(released);
        }
    }
}

impl Target for Listener {
    fn dispatch<'env>(&self, call: &Call<'env>) -> Result<Option<&'env Any>, Exception> {
        let target = self
            .owner
            .upgrade()
            .and_then(|owner| owner.values.borrow().get(&self.id).cloned());
        if let Some(target) = target {
            return target.dispatch(call);
        }
        // A primitive Java return type requires a boxed zero, never null.
        let rt = runtime(call.env);
        let args = [sys::jvalue { l: call.reflected }];
        // SAFETY: The helper accepts the reflected Method for this live call.
        // Its result is either a local reference or Java null.
        unsafe {
            let raw = jni!(
                call.env.as_raw(),
                CallStaticObjectMethodA,
                rt.class.as_raw(),
                rt.detached,
                args.as_ptr()
            );
            match error::pending(call.env) {
                Some(e) => Err(e),
                None => Ok(Any::from_raw(raw)),
            }
        }
    }
}
