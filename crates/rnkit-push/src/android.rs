//! Calls into `android/RnkitPush.kt`, which holds the Firebase classes.
use crate::{PushError, hub};
use rnkit_android_sdk::java::util::function::Consumer;
use rnkit_jni::{
    Any, ClassSlot, Env, Method, attach,
    bind::{CStr, handle},
    sys, value,
};
use std::sync::Once;

static CLASS: ClassSlot = ClassSlot::new(c"dev/rnkit/push/RnkitPush");
fn class() -> &'static ClassSlot {
    &CLASS
}
const fn method(name: &'static CStr, signature: &'static CStr) -> Method {
    Method::new(class, name, signature)
}
static START: Method = method(c"start", c"(Ljava/util/function/Consumer;)V");
static QUIET: Method = method(c"quiet", c"(Z)V");
static REGISTER: Method = method(c"register", c"()V");
static UNREGISTER: Method = method(c"unregister", c"()V");

/// # Safety
/// `args` match the signature of the static method.
unsafe fn call(
    env: Env<'_>,
    method: &'static Method,
    args: &[sys::jvalue],
) -> Result<(), PushError> {
    // An app that another tool built has no such class.
    if CLASS.find(env).is_none() {
        return Err(PushError::Unsupported);
    }
    // SAFETY: Forwarded to the caller. Every method returns nothing.
    unsafe { method.try_static_void(env, args) }
        .map_err(|error| PushError::Failed(error.to_string()))
}

pub(crate) fn start() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        attach(|env| {
            let sink = Consumer::from_fn(env, |_, text| {
                if let Some(text) = text {
                    hub::report(&text.to_string());
                }
            });
            let sink: &Any = sink;
            // SAFETY: The one argument is a Consumer.
            let _ = unsafe { call(env, &START, &[handle(Some(sink))]) };
        });
    });
}
pub(crate) fn quiet(on: bool) {
    // SAFETY: The one argument is a boolean.
    let _ = attach(|env| unsafe { call(env, &QUIET, &[value(on)]) });
}
pub(crate) fn register() -> Result<(), PushError> {
    start();
    // SAFETY: The method takes nothing.
    attach(|env| unsafe { call(env, &REGISTER, &[]) })
}
pub(crate) fn unregister() {
    // SAFETY: The method takes nothing.
    let _ = attach(|env| unsafe { call(env, &UNREGISTER, &[]) });
}
