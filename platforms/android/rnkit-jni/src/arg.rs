//! Rust values that can be passed where Java expects an object.
use crate::{
    env::Env,
    object::{Any, Extends, Global, Reference},
    sys,
};
use std::{marker::PhantomData, ptr};

/// A value accepted for a Java parameter of type `T`.
///
/// # Safety
/// The held value must be null or an instance of `T`, valid for the entire
/// call. For a [`NotNull`] argument the value must never be null.
///
/// ```compile_fail
/// use rnkit_jni::{Arg, Any, Env, Raw};
/// struct Unchecked;
/// impl Arg<Any> for Unchecked {
///     type Held<'a> = Raw<'a>;
///     fn hold<'a>(self, _: Env<'a>) -> Raw<'a> { unreachable!() }
/// }
/// ```
pub unsafe trait Arg<T: ?Sized> {
    type Held<'env>: Held;
    /// Dropping the value after the call releases any temporary reference.
    fn hold<'env>(self, env: Env<'env>) -> Self::Held<'env>;
}

pub(crate) mod sealed {
    pub trait NonNull {}
    pub trait Handle {}
}

/// An argument that is never null. Required by parameters that Java declares non-null.
pub trait NotNull: sealed::NonNull {}
impl<T: sealed::NonNull> NotNull for T {}

pub trait Held: sealed::Handle {
    fn as_raw(&self) -> sys::jobject;
    fn value(&self) -> sys::jvalue {
        sys::jvalue { l: self.as_raw() }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Null;

/// A borrowed reference. The source must stay alive and on this thread.
#[derive(Clone, Copy)]
pub struct Raw<'source>(sys::jobject, PhantomData<&'source Any>);

impl sealed::Handle for Raw<'_> {}
impl Held for Raw<'_> {
    fn as_raw(&self) -> sys::jobject {
        self.0
    }
}

/// A temporary reference cannot escape the frame that will release it.
///
/// ```compile_fail
/// let escaped = rnkit_jni::attach(|env| rnkit_jni::string::temp(env, "test"));
/// ```
/// ```compile_fail
/// use rnkit_jni::{Arg, PrimitiveArray, attach};
/// let mut out = [0i32];
/// let escaped = attach(|env| Arg::<PrimitiveArray<i32>>::hold(&mut out[..], env));
/// ```
pub struct Temp<'env> {
    env: Env<'env>,
    raw: sys::jobject,
}

impl<'env> Temp<'env> {
    /// # Safety
    /// `raw` is a local reference of the current frame that nothing else uses.
    pub unsafe fn new(env: Env<'env>, raw: sys::jobject) -> Self {
        Self { env, raw }
    }
}
impl sealed::Handle for Temp<'_> {}
impl Held for Temp<'_> {
    fn as_raw(&self) -> sys::jobject {
        self.raw
    }
}
impl Drop for Temp<'_> {
    fn drop(&mut self) {
        // SAFETY: The reference belongs to this thread and this live frame.
        unsafe { jni!(self.env.as_raw(), DeleteLocalRef, self.raw) };
    }
}

// SAFETY: Extends proves assignment compatibility. Raw borrows the source.
unsafe impl<'a, T: ?Sized, U: Reference + Extends<T>> Arg<T> for &'a U {
    type Held<'env> = Raw<'a>;
    fn hold(self, _env: Env<'_>) -> Raw<'a> {
        Raw(self.as_any().as_raw(), PhantomData)
    }
}
impl<U: Reference> sealed::NonNull for &U {}
impl sealed::NonNull for &str {}
impl sealed::NonNull for &String {}

// SAFETY: Same as a borrowed reference, or null.
unsafe impl<'a, T: ?Sized, U: Reference + Extends<T>> Arg<T> for Option<&'a U> {
    type Held<'env> = Raw<'a>;
    fn hold(self, _env: Env<'_>) -> Raw<'a> {
        Raw(
            self.map_or(ptr::null_mut(), |object| object.as_any().as_raw()),
            PhantomData,
        )
    }
}

// SAFETY: The borrowed global handle keeps the compatible object alive.
unsafe impl<'a, T: ?Sized, U: Reference + Extends<T>> Arg<T> for &'a Global<U> {
    type Held<'env> = Raw<'a>;
    fn hold(self, _env: Env<'_>) -> Raw<'a> {
        Raw(self.as_raw(), PhantomData)
    }
}
impl<U: Reference> sealed::NonNull for &Global<U> {}

// SAFETY: Same as a borrowed global, or null.
unsafe impl<'a, T: ?Sized, U: Reference + Extends<T>> Arg<T> for Option<&'a Global<U>> {
    type Held<'env> = Raw<'a>;
    fn hold(self, _env: Env<'_>) -> Raw<'a> {
        Raw(self.map_or(ptr::null_mut(), Global::as_raw), PhantomData)
    }
}

// SAFETY: Null is only accepted for nullable parameters.
unsafe impl<T: ?Sized> Arg<T> for Null {
    type Held<'env> = Raw<'static>;
    fn hold(self, _env: Env<'_>) -> Raw<'static> {
        Raw(ptr::null_mut(), PhantomData)
    }
}
