//! The root of every Java reference and the traits generated classes implement.
use crate::{class::ClassSlot, env::Env, env::attach, string, sys};
use std::{
    fmt,
    marker::{PhantomData, PhantomPinned},
    ptr::{self, NonNull},
};

/// Any Java object. Every generated class dereferences to it.
///
/// The type has no size. A `&Any` holds a `jobject` in place of an address.
#[repr(C)]
pub struct Any {
    data: [u8; 0],
    marker: PhantomData<(*mut u8, PhantomPinned)>,
}

/// A Java class, interface or array type.
///
/// # Safety
/// The type is a `repr(transparent)` wrapper that reaches [`Any`] through its
/// fields, and `class` names the Java type that every value is an instance of.
pub unsafe trait Reference: Sized + 'static {
    fn class() -> &'static ClassSlot;

    fn as_any(&self) -> &Any {
        // SAFETY: A reference type is a transparent wrapper around `Any`.
        unsafe { &*ptr::from_ref(self).cast() }
    }

    /// Keeps the object alive beyond the current frame.
    fn global(&self) -> Global<Self> {
        Global::new(self)
    }

    /// Views the object as one of its superclasses or interfaces.
    fn upcast<T: Reference>(&self) -> &T
    where
        Self: Extends<T>,
    {
        // SAFETY: `Extends` promises that the Java type is assignable to `T`,
        // and both types are transparent wrappers around `Any`.
        unsafe { &*ptr::from_ref(self).cast() }
    }
}

/// `Self` is assignable to `T` in Java.
///
/// # Safety
/// Every instance of `Self` is an instance of `T`.
pub unsafe trait Extends<T: ?Sized> {}

// SAFETY: Every reference type is an object.
unsafe impl<T: Reference> Extends<Any> for T {}

// SAFETY: `Any` is the transparent root and stands for `java.lang.Object`.
unsafe impl Reference for Any {
    fn class() -> &'static ClassSlot {
        static CLASS: ClassSlot = ClassSlot::new(c"java/lang/Object");
        &CLASS
    }
}

impl Any {
    pub fn as_raw(&self) -> sys::jobject {
        ptr::from_ref(self).cast_mut().cast()
    }

    /// # Safety
    /// `raw` is null or a reference that stays valid for `'a` on this thread.
    pub unsafe fn from_raw<'a>(raw: sys::jobject) -> Option<&'a Self> {
        // SAFETY: The type has no size, so any non-null address is a valid
        // reference. The caller vouches for the handle behind it.
        NonNull::new(raw).map(|raw| unsafe { &*raw.as_ptr().cast() })
    }

    /// The environment of the frame this handle belongs to.
    pub fn env(&self) -> Env<'_> {
        Env::current()
    }

    pub fn is_instance_of<T: Reference>(&self) -> bool {
        let env = self.env();
        let Some(class) = T::class().find(env) else {
            return false;
        };
        // SAFETY: Both handles are valid in the current frame.
        unsafe { jni!(env.as_raw(), IsInstanceOf, self.as_raw(), class) != 0 }
    }

    /// Checks the Java type at run time. `None` when the object is not a `T`.
    pub fn cast<T: Reference>(&self) -> Option<&T> {
        // SAFETY: The object is an instance of `T`, a transparent wrapper around `Any`.
        self.is_instance_of::<T>()
            .then(|| unsafe { self.cast_unchecked() })
    }

    /// # Safety
    /// The object is an instance of `T`.
    pub unsafe fn cast_unchecked<T: Reference>(&self) -> &T {
        // SAFETY: `T` is a transparent wrapper around `Any`.
        unsafe { &*ptr::from_ref(self).cast() }
    }

    /// Java `==`. Two handles can differ and still name the same object.
    pub fn is_same(&self, other: &Any) -> bool {
        // SAFETY: Both handles are valid in the current frame.
        unsafe {
            jni!(
                self.env().as_raw(),
                IsSameObject,
                self.as_raw(),
                other.as_raw()
            ) != 0
        }
    }

    /// The binary name of the object's class, such as `android.widget.TextView`.
    pub fn class_name(&self) -> String {
        string::class_name(self.env(), self)
    }
}

/// The result of `toString()`.
impl fmt::Display for Any {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&string::describe(self.env(), self))
    }
}

impl fmt::Debug for Any {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, out)
    }
}

/// An object kept alive until this value drops. Usable from every thread.
pub struct Global<T: ?Sized = Any> {
    raw: NonNull<sys::_jobject>,
    kind: PhantomData<fn() -> T>,
}

// SAFETY: A global reference is valid on every thread of the VM.
unsafe impl<T: ?Sized> Send for Global<T> {}
// SAFETY: As above. Sharing only reads the handle.
unsafe impl<T: ?Sized> Sync for Global<T> {}

impl<T: Reference> Global<T> {
    pub fn new(object: &T) -> Self {
        let any = object.as_any();
        // SAFETY: The handle is valid in the current frame.
        let raw = unsafe { jni!(any.env().as_raw(), NewGlobalRef, any.as_raw()) };
        Self {
            raw: NonNull::new(raw).expect("the Java VM is out of memory"),
            kind: PhantomData,
        }
    }

    /// The object as a handle of the current frame.
    pub fn get<'a>(&'a self, _env: Env<'a>) -> &'a T {
        // SAFETY: The global reference outlives the borrow, and a global
        // handle is accepted wherever a local one is.
        unsafe { &*self.raw.as_ptr().cast() }
    }

    pub fn cast<U: Reference>(self, env: Env<'_>) -> Result<Global<U>, Self> {
        if self.get(env).as_any().is_instance_of::<U>() {
            let raw = self.raw;
            std::mem::forget(self);
            Ok(Global {
                raw,
                kind: PhantomData,
            })
        } else {
            Err(self)
        }
    }

    pub fn upcast<U: Reference>(self) -> Global<U>
    where
        T: Extends<U>,
    {
        let raw = self.raw;
        std::mem::forget(self);
        Global {
            raw,
            kind: PhantomData,
        }
    }
}

impl<T: ?Sized> Global<T> {
    pub fn as_raw(&self) -> sys::jobject {
        self.raw.as_ptr()
    }

    /// # Safety
    /// `raw` is a global reference to an instance of `T`. The value takes ownership.
    pub unsafe fn from_raw(raw: sys::jobject) -> Option<Self> {
        NonNull::new(raw).map(|raw| Self {
            raw,
            kind: PhantomData,
        })
    }
}

impl<T: ?Sized> Clone for Global<T> {
    fn clone(&self) -> Self {
        // SAFETY: The global reference is valid on every thread.
        let raw = attach(|env| unsafe { jni!(env.as_raw(), NewGlobalRef, self.raw.as_ptr()) });
        Self {
            raw: NonNull::new(raw).expect("the Java VM is out of memory"),
            kind: PhantomData,
        }
    }
}

impl<T: ?Sized> Drop for Global<T> {
    fn drop(&mut self) {
        // SAFETY: This value owns the reference and never uses it again.
        attach(|env| unsafe { jni!(env.as_raw(), DeleteGlobalRef, self.raw.as_ptr()) });
    }
}

impl<T: ?Sized> fmt::Debug for Global<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Global({:p})", self.raw)
    }
}
