//! Java exceptions as Rust values.
use crate::{
    env::{Env, attach},
    object::{Any, Global, Reference},
    string, sys,
};
use std::{
    ffi::CStr,
    fmt,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    ptr,
};

/// A thrown `java.lang.Throwable`.
///
/// A method that declares exceptions returns it as an error. Any other Java
/// exception unwinds through Rust and reaches Java again at the native method
/// boundary. [`catch`] stops it earlier.
pub struct Exception {
    throwable: Global<Any>,
}

impl Exception {
    /// A new exception of a class with a constructor that takes the message.
    ///
    /// # Panics
    /// When the class does not exist or has no such constructor.
    pub fn new(env: Env<'_>, class: &CStr, message: &str) -> Self {
        let raw = env.as_raw();
        let text = string::new(env, message);
        // SAFETY: The name is NUL terminated. The class, the constructor and
        // the new object are checked before they are used.
        let global = unsafe {
            let found = jni!(raw, FindClass, class.as_ptr());
            let new = if found.is_null() {
                ptr::null_mut()
            } else {
                jni!(
                    raw,
                    GetMethodID,
                    found,
                    c"<init>".as_ptr(),
                    c"(Ljava/lang/String;)V".as_ptr()
                )
            };
            let object = if new.is_null() {
                ptr::null_mut()
            } else {
                jni!(
                    raw,
                    NewObjectA,
                    found,
                    new,
                    [sys::jvalue { l: text.as_raw() }].as_ptr()
                )
            };
            if object.is_null() {
                clear(env);
                panic!("cannot create a {}", class.to_string_lossy());
            }
            let global = jni!(raw, NewGlobalRef, object);
            jni!(raw, DeleteLocalRef, object);
            jni!(raw, DeleteLocalRef, found);
            jni!(raw, DeleteLocalRef, text.as_raw());
            Global::from_raw(global)
        };
        Self {
            throwable: global.expect("the Java VM is out of memory"),
        }
    }

    /// Makes the exception pending, for the native method that returns next.
    pub(crate) fn raise(&self, env: Env<'_>) {
        // SAFETY: The exception owns a global reference to a Throwable.
        unsafe { jni!(env.as_raw(), Throw, self.as_raw()) };
    }

    pub fn throwable(&self) -> &Global<Any> {
        &self.throwable
    }

    pub(crate) fn as_raw(&self) -> sys::jobject {
        self.throwable.as_raw()
    }

    pub fn is<T: Reference>(&self) -> bool {
        attach(|env| self.throwable.get(env).is_instance_of::<T>())
    }

    /// The binary class name, such as `java.lang.IllegalStateException`.
    pub fn class_name(&self) -> String {
        attach(|env| self.throwable.get(env).class_name())
    }

    /// Unwinds with this exception. The panic hook does not run.
    pub fn throw(self) -> ! {
        resume_unwind(Box::new(self))
    }
}

impl fmt::Display for Exception {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&attach(|env| {
            string::describe(env, self.throwable.get(env))
        }))
    }
}

impl fmt::Debug for Exception {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, out)
    }
}

impl std::error::Error for Exception {}

/// Runs `body` and returns the Java exception that unwound out of it.
/// Rust panics continue to unwind.
pub fn catch<R>(body: impl FnOnce() -> R) -> Result<R, Exception> {
    catch_unwind(AssertUnwindSafe(body)).map_err(|payload| match payload.downcast::<Exception>() {
        Ok(exception) => *exception,
        Err(payload) => resume_unwind(payload),
    })
}

/// Clears a pending exception that the caller turns into `None`.
pub(crate) fn clear(env: Env<'_>) {
    // SAFETY: `env` belongs to the current attached thread.
    unsafe { jni!(env.as_raw(), ExceptionClear) };
}

/// Takes the pending exception out of the VM, so that further JNI calls are allowed.
pub(crate) fn pending(env: Env<'_>) -> Option<Exception> {
    let raw = env.as_raw();
    // SAFETY: `env` belongs to the current attached thread.
    if unsafe { jni!(raw, ExceptionCheck) } == 0 {
        return None;
    }
    Some(take(env))
}

#[cold]
fn take(env: Env<'_>) -> Exception {
    let raw = env.as_raw();
    // SAFETY: An exception is pending, so `ExceptionOccurred` returns a live
    // local reference. It is replaced with a global one before it is deleted.
    let global = unsafe {
        let local = jni!(raw, ExceptionOccurred);
        // Without unwinding the process ends here. Leave the stack trace in the log.
        #[cfg(panic = "abort")]
        jni!(raw, ExceptionDescribe);
        jni!(raw, ExceptionClear);
        let global = jni!(raw, NewGlobalRef, local);
        jni!(raw, DeleteLocalRef, local);
        Global::from_raw(global)
    };
    Exception {
        throwable: global.expect("the Java VM is out of memory"),
    }
}
