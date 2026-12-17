//! The JNI environment of the current thread and the frames that bound handles.
use crate::{
    error::{self, Exception},
    object::{Any, Reference},
    sys,
};
use std::{
    any::Any as Payload,
    cell::Cell,
    ffi::c_void,
    marker::PhantomData,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{self, NonNull},
    sync::atomic::{AtomicPtr, Ordering},
};

static VM: AtomicPtr<sys::JavaVM> = AtomicPtr::new(ptr::null_mut());

struct Thread {
    env: Cell<*mut sys::JNIEnv>,
    /// Scopes entered on this thread. Handles exist only while it is not zero.
    depth: Cell<u32>,
}

thread_local! {
    static THREAD: Thread = const {
        Thread { env: Cell::new(ptr::null_mut()), depth: Cell::new(0) }
    };
    static DETACH: Cell<Option<Detach>> = const { Cell::new(None) };
}

/// Detaches a thread that this crate attached, when the thread exits.
struct Detach;

impl Drop for Detach {
    fn drop(&mut self) {
        let vm = VM.load(Ordering::Acquire);
        if !vm.is_null() {
            // SAFETY: `vm` came from the running VM, which outlives its attached threads.
            unsafe { ((**vm).DetachCurrentThread.unwrap_unchecked())(vm) };
        }
    }
}

/// Proof that the current thread is attached and inside a native frame.
///
/// Handles created through an `Env<'env>` live for `'env`.
#[derive(Clone, Copy)]
pub struct Env<'env> {
    raw: NonNull<sys::JNIEnv>,
    frame: PhantomData<&'env Any>,
}

use rnkit_thread_bound::collect;

struct Scope;

impl Scope {
    fn enter() -> Self {
        THREAD.with(|thread| thread.depth.set(thread.depth.get() + 1));
        Self
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        THREAD.with(|thread| thread.depth.set(thread.depth.get() - 1));
    }
}

struct LocalFrame(*mut sys::JNIEnv);

impl LocalFrame {
    fn push(env: *mut sys::JNIEnv) -> Self {
        // SAFETY: `env` belongs to the current attached thread.
        let result = unsafe { jni!(env, PushLocalFrame, 16) };
        assert!(result == sys::JNI_OK, "the Java VM is out of memory");
        Self(env)
    }
}

impl Drop for LocalFrame {
    fn drop(&mut self) {
        // SAFETY: Pairs with the push above on the same thread. No handle of
        // the frame outlives it, because their lifetime ends with the scope.
        unsafe { jni!(self.0, PopLocalFrame, ptr::null_mut()) };
    }
}

impl<'env> Env<'env> {
    /// # Safety
    /// `raw` is the environment of the current thread, and `'env` ends before
    /// the native frame that is current now returns.
    pub unsafe fn from_raw(raw: *mut sys::JNIEnv) -> Self {
        Self {
            raw: NonNull::new(raw).expect("null JNIEnv"),
            frame: PhantomData,
        }
    }

    pub fn as_raw(self) -> *mut sys::JNIEnv {
        self.raw.as_ptr()
    }

    /// The environment that produced a live handle on this thread.
    pub(crate) fn current() -> Self {
        let raw = THREAD.with(|thread| thread.env.get());
        Self {
            raw: NonNull::new(raw).expect("Java handle used outside of a JNI scope"),
            frame: PhantomData,
        }
    }

    /// Runs `body` in a nested local frame and releases every handle it creates.
    ///
    /// `body` cannot capture handles of the outer frame. A call on an outer
    /// handle would produce a result with the outer lifetime inside the inner
    /// frame. Pass one with [`Env::frame_with`] or capture a [`crate::Global`].
    pub fn frame<R>(self, body: impl for<'frame> FnOnce(Env<'frame>) -> R + 'static) -> R {
        let _frame = LocalFrame::push(self.as_raw());
        body(Env {
            raw: self.raw,
            frame: PhantomData,
        })
    }

    /// Like [`Env::frame`], with one outer handle shortened to the inner frame.
    pub fn frame_with<T: Reference, R>(
        self,
        handle: &T,
        body: impl for<'frame> FnOnce(Env<'frame>, &'frame T) -> R + 'static,
    ) -> R {
        let _frame = LocalFrame::push(self.as_raw());
        body(
            Env {
                raw: self.raw,
                frame: PhantomData,
            },
            handle,
        )
    }

    /// Like [`Env::frame`], with state that holds no handle of the outer frame.
    pub fn frame_mut<S: 'static, R>(
        self,
        state: &mut S,
        body: impl for<'frame> FnOnce(Env<'frame>, &mut S) -> R + 'static,
    ) -> R {
        let _frame = LocalFrame::push(self.as_raw());
        body(
            Env {
                raw: self.raw,
                frame: PhantomData,
            },
            state,
        )
    }

    /// Takes the pending Java exception, if any, and clears it.
    pub fn take_exception(self) -> Option<Exception> {
        error::pending(self)
    }
}

/// Remembers the VM. Call from `JNI_OnLoad` when no native method goes through [`enter`].
///
/// # Safety
/// `vm` is the Java VM of this process.
pub unsafe fn init(vm: *mut sys::JavaVM) {
    VM.store(vm, Ordering::Release);
}

fn remember_vm(env: *mut sys::JNIEnv) {
    if VM.load(Ordering::Relaxed).is_null() {
        let mut vm = ptr::null_mut();
        // SAFETY: `env` belongs to the current attached thread.
        if unsafe { jni!(env, GetJavaVM, &mut vm) } == sys::JNI_OK {
            VM.store(vm, Ordering::Release);
        }
    }
}

/// The value a native method returns while a Java exception is pending.
/// Java ignores it.
pub trait Fallback {
    fn fallback() -> Self;
}

macro_rules! fallback {
    ($($kind:ty => $value:expr),* $(,)?) => {$(
        impl Fallback for $kind {
            fn fallback() -> Self { $value }
        }
    )*};
}
fallback!(() => (), bool => false, u8 => 0, i8 => 0, u16 => 0, i16 => 0, i32 => 0, i64 => 0, f32 => 0.0, f64 => 0.0);

impl<T> Fallback for *mut T {
    fn fallback() -> Self {
        ptr::null_mut()
    }
}

fn throw(env: *mut sys::JNIEnv, payload: Box<dyn Payload + Send>) {
    // SAFETY: `env` belongs to the current attached thread.
    if unsafe { jni!(env, ExceptionCheck) } != 0 {
        return;
    }
    let payload = match payload.downcast::<Exception>() {
        Ok(exception) => {
            // SAFETY: The exception owns a global reference to a Throwable.
            unsafe { jni!(env, Throw, exception.as_raw()) };
            return;
        }
        Err(payload) => payload,
    };
    let text = payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".to_owned());
    let message: Vec<u8> = format!("Rust panic: {text}")
        .into_bytes()
        .into_iter()
        .map(|byte| {
            if byte == 0 || byte >= 0x80 {
                b'?'
            } else {
                byte
            }
        })
        .chain([0])
        .collect();
    // SAFETY: The class name and the message are NUL terminated ASCII. A missing
    // class leaves its own pending error, which Java reports instead.
    unsafe {
        let class = jni!(env, FindClass, c"java/lang/RuntimeException".as_ptr());
        if !class.is_null() {
            jni!(env, ThrowNew, class, message.as_ptr().cast());
        }
    }
}

/// Runs the body of a native method.
///
/// A Java exception that unwinds out of `body` is thrown back to Java unchanged.
/// A Rust panic becomes a `java.lang.RuntimeException`.
///
/// # Safety
/// `raw` is the environment that Java passed to the native method running now.
pub unsafe fn enter<R: Fallback>(
    raw: *mut sys::JNIEnv,
    body: impl for<'env> FnOnce(Env<'env>) -> R,
) -> R {
    remember_vm(raw);
    THREAD.with(|thread| thread.env.set(raw));
    let scope = Scope::enter();
    // SAFETY: The caller passed the environment of this native frame, and the
    // closure cannot return a handle because its lifetime is universal.
    let env = unsafe { Env::from_raw(raw) };
    let result = catch_unwind(AssertUnwindSafe(|| {
        collect();
        body(env)
    }));
    drop(scope);
    result.unwrap_or_else(|payload| {
        throw(raw, payload);
        R::fallback()
    })
}

/// Runs `body` with the environment of this thread and attaches the thread first
/// when Java does not know it yet. An attached thread stays attached until it exits.
///
/// # Panics
/// When no VM is known. A native method entered through [`enter`], or [`init`], records it.
pub fn attach<R>(body: impl for<'env> FnOnce(Env<'env>) -> R) -> R {
    let (raw, depth) = THREAD.with(|thread| (thread.env.get(), thread.depth.get()));
    if depth > 0 {
        let _scope = Scope::enter();
        // SAFETY: An outer scope on this thread set the pointer and is still active.
        return body(unsafe { Env::from_raw(raw) });
    }
    let vm = VM.load(Ordering::Acquire);
    assert!(!vm.is_null(), "no Java VM is known to rnkit-jni");
    let mut env: *mut c_void = ptr::null_mut();
    // SAFETY: `vm` is the running VM and `env` is a valid out pointer.
    let mut status =
        unsafe { ((**vm).GetEnv.unwrap_unchecked())(vm, &mut env, sys::JNI_VERSION_1_6) };
    if status == sys::JNI_EDETACHED {
        // SAFETY: As above. A null argument attaches with the default name and group.
        status = unsafe {
            ((**vm).AttachCurrentThread.unwrap_unchecked())(vm, &mut env, ptr::null_mut())
        };
        if status == sys::JNI_OK {
            DETACH.with(|detach| detach.set(Some(Detach)));
        }
    }
    assert!(
        status == sys::JNI_OK,
        "cannot attach this thread to the Java VM ({status})"
    );
    let raw: *mut sys::JNIEnv = env.cast();
    THREAD.with(|thread| thread.env.set(raw));
    // No scope is active on this thread, so no handle exists that the frame could cut short.
    let _frame = LocalFrame::push(raw);
    let _scope = Scope::enter();
    collect();
    // SAFETY: The thread is attached and the frame above outlives the closure.
    body(unsafe { Env::from_raw(raw) })
}
