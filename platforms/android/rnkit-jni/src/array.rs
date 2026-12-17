//! Java arrays.
use crate::{
    arg::{Arg, Held, Temp, sealed},
    class::ClassSlot,
    env::Env,
    error,
    object::{Any, Extends, Reference},
    sys,
};
use std::{
    collections::HashMap, ffi::CString, fmt, marker::PhantomData, ops::Deref, ptr, sync::Mutex,
};

/// A Java primitive type.
///
/// # Safety
/// The functions call the JNI array functions for exactly this type.
pub unsafe trait Primitive: Copy + Default + 'static {
    #[doc(hidden)]
    fn value(self) -> sys::jvalue;
    #[doc(hidden)]
    fn array_class() -> &'static ClassSlot;
    /// # Safety
    /// `env` belongs to the current attached thread.
    #[doc(hidden)]
    unsafe fn new_array(env: *mut sys::JNIEnv, length: sys::jsize) -> sys::jarray;
    /// # Safety
    /// `array` is an array of this type and the range lies inside it.
    #[doc(hidden)]
    unsafe fn get_region(
        env: *mut sys::JNIEnv,
        array: sys::jarray,
        start: sys::jsize,
        out: &mut [Self],
    );
    /// # Safety
    /// `array` is an array of this type and the range lies inside it.
    #[doc(hidden)]
    unsafe fn set_region(
        env: *mut sys::JNIEnv,
        array: sys::jarray,
        start: sys::jsize,
        values: &[Self],
    );
}

macro_rules! primitives {
    ($($kind:ty, $field:ident, $name:literal, $new:ident, $get:ident, $set:ident;)*) => {$(
        // SAFETY: The three functions are the JNI functions of this primitive type.
        unsafe impl Primitive for $kind {
            fn value(self) -> sys::jvalue {
                sys::jvalue { $field: self }
            }
            fn array_class() -> &'static ClassSlot {
                static CLASS: ClassSlot = ClassSlot::new($name);
                &CLASS
            }
            unsafe fn new_array(env: *mut sys::JNIEnv, length: sys::jsize) -> sys::jarray {
                // SAFETY: Forwarded to the caller.
                unsafe { jni!(env, $new, length) }
            }
            unsafe fn get_region(env: *mut sys::JNIEnv, array: sys::jarray, start: sys::jsize, out: &mut [Self]) {
                // SAFETY: Forwarded to the caller. The slice bounds the write.
                unsafe { jni!(env, $get, array, start, out.len() as sys::jsize, out.as_mut_ptr()) }
            }
            unsafe fn set_region(env: *mut sys::JNIEnv, array: sys::jarray, start: sys::jsize, values: &[Self]) {
                // SAFETY: Forwarded to the caller. The slice bounds the read.
                unsafe { jni!(env, $set, array, start, values.len() as sys::jsize, values.as_ptr()) }
            }
        }
    )*};
}

primitives! {
    i8, b, c"[B", NewByteArray, GetByteArrayRegion, SetByteArrayRegion;
    u16, c, c"[C", NewCharArray, GetCharArrayRegion, SetCharArrayRegion;
    i16, s, c"[S", NewShortArray, GetShortArrayRegion, SetShortArrayRegion;
    i32, i, c"[I", NewIntArray, GetIntArrayRegion, SetIntArrayRegion;
    i64, j, c"[J", NewLongArray, GetLongArrayRegion, SetLongArrayRegion;
    f32, f, c"[F", NewFloatArray, GetFloatArrayRegion, SetFloatArrayRegion;
    f64, d, c"[D", NewDoubleArray, GetDoubleArrayRegion, SetDoubleArrayRegion;
}

// SAFETY: The three functions are the JNI functions for `boolean`.
unsafe impl Primitive for bool {
    fn value(self) -> sys::jvalue {
        sys::jvalue { z: self.into() }
    }
    fn array_class() -> &'static ClassSlot {
        static CLASS: ClassSlot = ClassSlot::new(c"[Z");
        &CLASS
    }
    unsafe fn new_array(env: *mut sys::JNIEnv, length: sys::jsize) -> sys::jarray {
        // SAFETY: Forwarded to the caller.
        unsafe { jni!(env, NewBooleanArray, length) }
    }
    unsafe fn get_region(
        env: *mut sys::JNIEnv,
        array: sys::jarray,
        start: sys::jsize,
        out: &mut [Self],
    ) {
        // Native code may have stored bytes other than 0 and 1, which are not valid `bool`s.
        let mut bytes = vec![0u8; out.len()];
        // SAFETY: Forwarded to the caller. The buffer bounds the write.
        unsafe {
            jni!(
                env,
                GetBooleanArrayRegion,
                array,
                start,
                bytes.len() as sys::jsize,
                bytes.as_mut_ptr()
            )
        };
        for (slot, byte) in out.iter_mut().zip(bytes) {
            *slot = byte != 0;
        }
    }
    unsafe fn set_region(
        env: *mut sys::JNIEnv,
        array: sys::jarray,
        start: sys::jsize,
        values: &[Self],
    ) {
        // SAFETY: Forwarded to the caller. A `bool` is one byte holding 0 or 1.
        unsafe {
            jni!(
                env,
                SetBooleanArrayRegion,
                array,
                start,
                values.len() as sys::jsize,
                values.as_ptr().cast()
            )
        }
    }
}

fn length_of(array: &Any) -> usize {
    // SAFETY: Both array types below wrap Java arrays only.
    let length = unsafe { jni!(array.env().as_raw(), GetArrayLength, array.as_raw()) };
    usize::try_from(length).unwrap_or(0)
}

fn java_length(length: usize) -> sys::jsize {
    sys::jsize::try_from(length).expect("array too long for Java")
}

/// A Java array of a primitive type, such as `int[]` for `PrimitiveArray<i32>`.
#[repr(transparent)]
pub struct PrimitiveArray<P: Primitive>(Any, PhantomData<P>);

// SAFETY: The type wraps `Any` and `P::array_class` names the array type.
unsafe impl<P: Primitive> Reference for PrimitiveArray<P> {
    fn class() -> &'static ClassSlot {
        P::array_class()
    }
}

impl<P: Primitive> Deref for PrimitiveArray<P> {
    type Target = Any;
    fn deref(&self) -> &Any {
        &self.0
    }
}

// SAFETY: A type is assignable to itself.
unsafe impl<P: Primitive> Extends<PrimitiveArray<P>> for PrimitiveArray<P> {}

impl<P: Primitive> fmt::Debug for PrimitiveArray<P> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, out)
    }
}

impl<T: Reference> fmt::Debug for ObjectArray<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, out)
    }
}

impl<P: Primitive> PrimitiveArray<P> {
    /// A new array filled with zeros.
    pub fn new<'env>(env: Env<'env>, length: usize) -> &'env Self {
        // SAFETY: `env` belongs to the current thread, and a new array of `P`
        // is an instance of this type.
        unsafe {
            let raw = P::new_array(env.as_raw(), java_length(length));
            Any::from_raw(raw)
                .expect("the Java VM is out of memory")
                .cast_unchecked()
        }
    }

    pub fn from_slice<'env>(env: Env<'env>, values: &[P]) -> &'env Self {
        let array = Self::new(env, values.len());
        array.write(0, values);
        array
    }

    pub fn len(&self) -> usize {
        length_of(self)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Copies `out.len()` elements, beginning at `start`.
    ///
    /// # Panics
    /// When the range does not lie inside the array.
    pub fn read(&self, start: usize, out: &mut [P]) {
        assert!(
            start
                .checked_add(out.len())
                .is_some_and(|end| end <= self.len()),
            "range outside of the array"
        );
        // SAFETY: The array holds `P` and the range was checked.
        unsafe { P::get_region(self.env().as_raw(), self.as_raw(), java_length(start), out) };
    }

    /// Stores `values`, beginning at `start`.
    ///
    /// # Panics
    /// When the range does not lie inside the array.
    pub fn write(&self, start: usize, values: &[P]) {
        assert!(
            start
                .checked_add(values.len())
                .is_some_and(|end| end <= self.len()),
            "range outside of the array"
        );
        // SAFETY: The array holds `P` and the range was checked.
        unsafe {
            P::set_region(
                self.env().as_raw(),
                self.as_raw(),
                java_length(start),
                values,
            )
        };
    }

    pub fn to_vec(&self) -> Vec<P> {
        let mut values = vec![P::default(); self.len()];
        self.read(0, &mut values);
        values
    }
}

// SAFETY: The array constructor uses the declared element type and current frame.
unsafe impl<P: Primitive> Arg<PrimitiveArray<P>> for &[P] {
    type Held<'env> = Temp<'env>;
    fn hold<'env>(self, env: Env<'env>) -> Temp<'env> {
        // SAFETY: The array was created here and nothing else holds it.
        unsafe { Temp::new(env, PrimitiveArray::from_slice(env, self).as_raw()) }
    }
}
impl<T> sealed::NonNull for &[T] {}

/// A temporary array whose content is copied back into a slice after the call.
pub struct CopyBack<'a, 'env, P: Primitive> {
    temp: Temp<'env>,
    env: *mut sys::JNIEnv,
    out: &'a mut [P],
}

impl<P: Primitive> sealed::Handle for CopyBack<'_, '_, P> {}
impl<P: Primitive> Held for CopyBack<'_, '_, P> {
    fn as_raw(&self) -> sys::jobject {
        self.temp.as_raw()
    }
}

impl<P: Primitive> Drop for CopyBack<'_, '_, P> {
    fn drop(&mut self) {
        // SAFETY: The temporary array has the length of `out` and holds `P`.
        // The pending exception, if there was one, has been taken already.
        unsafe { P::get_region(self.env, self.temp.as_raw(), 0, self.out) };
    }
}

/// Java sees a copy of the slice and its changes are written back after the call.
// SAFETY: The array constructor uses the declared element type and current frame.
unsafe impl<'a, P: Primitive> Arg<PrimitiveArray<P>> for &'a mut [P] {
    type Held<'env> = CopyBack<'a, 'env, P>;
    fn hold<'env>(self, env: Env<'env>) -> CopyBack<'a, 'env, P> {
        CopyBack {
            temp: (&*self).hold(env),
            env: env.as_raw(),
            out: self,
        }
    }
}
impl<P: Primitive> sealed::NonNull for &mut [P] {}

static ARRAYS: Mutex<Option<HashMap<usize, &'static ClassSlot>>> = Mutex::new(None);

/// The class of arrays whose elements have the class `element`.
fn array_of(element: &'static ClassSlot) -> &'static ClassSlot {
    let mut arrays = ARRAYS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let arrays = arrays.get_or_insert_with(HashMap::new);
    arrays
        .entry(ptr::from_ref(element) as usize)
        .or_insert_with(|| {
            let name = element.name().to_string_lossy();
            let name = if name.starts_with('[') {
                format!("[{name}")
            } else {
                format!("[L{name};")
            };
            let name = CString::new(name).expect("a class name has no NUL");
            // One entry per element type for the life of the process.
            Box::leak(Box::new(ClassSlot::new(Box::leak(name.into_boxed_c_str()))))
        })
}

/// A Java array of objects, such as `String[]`.
#[repr(transparent)]
pub struct ObjectArray<T: Reference>(Any, PhantomData<fn() -> T>);

// SAFETY: The type wraps `Any` and `array_of` names the array type of `T`.
unsafe impl<T: Reference> Reference for ObjectArray<T> {
    fn class() -> &'static ClassSlot {
        array_of(T::class())
    }
}

impl<T: Reference> Deref for ObjectArray<T> {
    type Target = Any;
    fn deref(&self) -> &Any {
        &self.0
    }
}

// SAFETY: Java arrays are covariant.
unsafe impl<T: Reference, U: Reference + Extends<T>> Extends<ObjectArray<T>> for ObjectArray<U> {}

impl<T: Reference> ObjectArray<T> {
    /// A new array filled with null.
    pub fn new<'env>(env: Env<'env>, length: usize) -> &'env Self {
        let class = T::class().get(env);
        // SAFETY: `class` is a live class, and a new array of it is an instance of this type.
        unsafe {
            let raw = jni!(
                env.as_raw(),
                NewObjectArray,
                java_length(length),
                class,
                ptr::null_mut()
            );
            Any::from_raw(raw)
                .expect("the Java VM is out of memory")
                .cast_unchecked()
        }
    }

    pub fn from_slice<'env, U: Reference + Extends<T>>(
        env: Env<'env>,
        values: &[&U],
    ) -> &'env Self {
        let array = Self::new(env, values.len());
        for (index, value) in values.iter().enumerate() {
            array.set(index, *value);
        }
        array
    }

    pub fn len(&self) -> usize {
        length_of(self)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// # Panics
    /// When `index` is outside of the array.
    pub fn get(&self, index: usize) -> Option<&T> {
        let env = self.env();
        // SAFETY: The array holds instances of `T`. An index outside of the
        // array leaves an exception, which is rethrown below.
        let element = unsafe {
            Any::from_raw(jni!(
                env.as_raw(),
                GetObjectArrayElement,
                self.as_raw(),
                java_length(index)
            ))
        };
        if let Some(exception) = error::pending(env) {
            exception.throw();
        }
        // SAFETY: Elements of a `T[]` are instances of `T`.
        element.map(|element| unsafe { element.cast_unchecked() })
    }

    /// # Panics
    /// When `index` is outside of the array, or when the array was created for
    /// a subtype of `T` that `value` is not an instance of.
    pub fn set(&self, index: usize, value: impl Arg<T>) {
        let env = self.env();
        let value = value.hold(env);
        // SAFETY: `Arg<T>` produces null or an instance of `T`. Java checks the
        // index and the element type and leaves an exception on failure.
        unsafe {
            jni!(
                env.as_raw(),
                SetObjectArrayElement,
                self.as_raw(),
                java_length(index),
                value.as_raw()
            )
        };
        if let Some(exception) = error::pending(env) {
            exception.throw();
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Option<&T>> {
        (0..self.len()).map(|index| self.get(index))
    }
}

// SAFETY: The array constructor uses the declared element type and current frame.
unsafe impl<T: Reference, U: Reference + Extends<T>> Arg<ObjectArray<T>> for &[&U] {
    type Held<'env> = Temp<'env>;
    fn hold<'env>(self, env: Env<'env>) -> Temp<'env> {
        // SAFETY: The array was created here and nothing else holds it.
        unsafe { Temp::new(env, ObjectArray::<T>::from_slice(env, self).as_raw()) }
    }
}
