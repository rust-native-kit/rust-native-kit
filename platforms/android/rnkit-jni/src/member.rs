//! Methods and fields with their IDs cached after the first use.
use crate::{
    array::Primitive,
    class::ClassSlot,
    env::Env,
    error::{self, Exception},
    object::{Any, Reference},
    sys,
};
use std::{
    ffi::CStr,
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

/// A primitive argument for a call.
#[inline]
pub fn value<P: Primitive>(primitive: P) -> sys::jvalue {
    primitive.value()
}

#[inline]
fn finish<T>(env: Env<'_>, value: T) -> Result<T, Exception> {
    match error::pending(env) {
        None => Ok(value),
        Some(exception) => Err(exception),
    }
}

/// # Safety
/// `raw` is null or a live handle of the frame of `'env` that is an instance of `T`.
#[inline]
unsafe fn wrap<'env, T: Reference>(raw: sys::jobject) -> Option<&'env T> {
    // SAFETY: Forwarded to the caller.
    unsafe { Any::from_raw(raw).map(|any| any.cast_unchecked()) }
}

/// A Java method or constructor.
///
/// Every call is unsafe for the same reason. JNI does not check a call against
/// the method, so `args` has to match the signature, the called function has to
/// match the return type and the kind of method, and `this` has to be an
/// instance of the class.
pub struct Method {
    class: fn() -> &'static ClassSlot,
    name: &'static CStr,
    signature: &'static CStr,
    id: AtomicPtr<sys::_jmethodID>,
}

impl Method {
    pub const fn new(
        class: fn() -> &'static ClassSlot,
        name: &'static CStr,
        signature: &'static CStr,
    ) -> Self {
        Self {
            class,
            name,
            signature,
            id: AtomicPtr::new(ptr::null_mut()),
        }
    }

    #[inline]
    fn id(&'static self, env: Env<'_>, is_static: bool) -> sys::jmethodID {
        let id = self.id.load(Ordering::Relaxed);
        if id.is_null() {
            self.resolve(env, is_static)
        } else {
            id
        }
    }

    #[cold]
    fn resolve(&'static self, env: Env<'_>, is_static: bool) -> sys::jmethodID {
        let class = (self.class)();
        let raw = env.as_raw();
        let (name, signature) = (self.name.as_ptr(), self.signature.as_ptr());
        let found = class.get(env);
        // SAFETY: `found` is a live class and both strings are NUL terminated.
        let id = unsafe {
            if is_static {
                jni!(raw, GetStaticMethodID, found, name, signature)
            } else {
                jni!(raw, GetMethodID, found, name, signature)
            }
        };
        if id.is_null() {
            error::clear(env);
            panic!(
                "{}.{}{} does not exist on this device",
                class.name().to_string_lossy(),
                self.name.to_string_lossy(),
                self.signature.to_string_lossy()
            );
        }
        self.id.store(id, Ordering::Relaxed);
        id
    }

    #[cold]
    fn null_result(&self) -> ! {
        panic!(
            "{}.{}{} returned null, against its declaration",
            (self.class)().name().to_string_lossy(),
            self.name.to_string_lossy(),
            self.signature.to_string_lossy()
        )
    }

    /// # Safety
    /// See [`Method`]. The method returns an object.
    unsafe fn raw_object(
        &'static self,
        env: Env<'_>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Result<sys::jobject, Exception> {
        let id = self.id(env, false);
        // SAFETY: Forwarded to the caller.
        let value = unsafe {
            jni!(
                env.as_raw(),
                CallObjectMethodA,
                this.as_raw(),
                id,
                args.as_ptr()
            )
        };
        finish(env, value)
    }

    /// # Safety
    /// See [`Method`]. The method is static and returns an object.
    unsafe fn raw_static_object(
        &'static self,
        env: Env<'_>,
        args: &[sys::jvalue],
    ) -> Result<sys::jobject, Exception> {
        let id = self.id(env, true);
        let class = (self.class)().get(env);
        // SAFETY: Forwarded to the caller.
        let value = unsafe {
            jni!(
                env.as_raw(),
                CallStaticObjectMethodA,
                class,
                id,
                args.as_ptr()
            )
        };
        finish(env, value)
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn try_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Result<Option<&'env T>, Exception> {
        // SAFETY: Forwarded to the caller. The result is a local handle of this frame.
        unsafe { self.raw_object(env, this, args).map(|raw| wrap(raw)) }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn call_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Option<&'env T> {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_object(env, this, args) }.unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn try_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Result<&'env T, Exception> {
        // SAFETY: Forwarded to the caller.
        match unsafe { self.try_object(env, this, args) }? {
            Some(object) => Ok(object),
            None => self.null_result(),
        }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn call_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_nonnull(env, this, args) }.unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method is static and returns a `T` or null.
    pub unsafe fn try_static_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> Result<Option<&'env T>, Exception> {
        // SAFETY: Forwarded to the caller. The result is a local handle of this frame.
        unsafe { self.raw_static_object(env, args).map(|raw| wrap(raw)) }
    }

    /// # Safety
    /// See [`Method`]. The method is static and returns a `T` or null.
    pub unsafe fn static_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> Option<&'env T> {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_static_object(env, args) }.unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method is static and returns a `T`.
    pub unsafe fn try_static_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> Result<&'env T, Exception> {
        // SAFETY: Forwarded to the caller.
        match unsafe { self.try_static_object(env, args) }? {
            Some(object) => Ok(object),
            None => self.null_result(),
        }
    }

    /// # Safety
    /// See [`Method`]. The method is static and returns a `T`.
    pub unsafe fn static_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_static_nonnull(env, args) }.unwrap_or_else(|exception| exception.throw())
    }

    /// Calls the method of the class itself, not an override. This is how
    /// a Rust implementation reaches the default method of its interface.
    ///
    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn try_nonvirtual_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Result<Option<&'env T>, Exception> {
        let id = self.id(env, false);
        let class = (self.class)().get(env);
        // SAFETY: Forwarded to the caller.
        let value = unsafe {
            jni!(
                env.as_raw(),
                CallNonvirtualObjectMethodA,
                this.as_raw(),
                class,
                id,
                args.as_ptr()
            )
        };
        // SAFETY: The result is null or a local handle of this frame.
        finish(env, value).map(|raw| unsafe { wrap(raw) })
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn nonvirtual_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Option<&'env T> {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_nonvirtual_object(env, this, args) }
            .unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn try_nonvirtual_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> Result<&'env T, Exception> {
        // SAFETY: Forwarded to the caller.
        match unsafe { self.try_nonvirtual_object(env, this, args) }? {
            Some(object) => Ok(object),
            None => self.null_result(),
        }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn nonvirtual_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
        args: &[sys::jvalue],
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_nonvirtual_nonnull(env, this, args) }
            .unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method is a constructor of `T`.
    pub unsafe fn try_new_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> Result<&'env T, Exception> {
        let id = self.id(env, false);
        let class = (self.class)().get(env);
        // SAFETY: Forwarded to the caller.
        let raw = unsafe { jni!(env.as_raw(), NewObjectA, class, id, args.as_ptr()) };
        // SAFETY: A constructor returns a new instance of its class, or null
        // together with the exception that `finish` takes.
        match unsafe { wrap(finish(env, raw)?) } {
            Some(object) => Ok(object),
            None => self.null_result(),
        }
    }

    /// # Safety
    /// See [`Method`]. The method is a constructor of `T`.
    pub unsafe fn new_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        args: &[sys::jvalue],
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_new_object(env, args) }.unwrap_or_else(|exception| exception.throw())
    }
}

macro_rules! calls {
    ($($kind:ty: $try_call:ident $call:ident $try_static:ident $static_call:ident
        $try_direct:ident $direct:ident $instance:ident $class:ident $nonvirtual:ident $convert:expr;)*) => {
        impl Method {$(
            /// # Safety
            /// See [`Method`].
            pub unsafe fn $try_call(
                &'static self,
                env: Env<'_>,
                this: &Any,
                args: &[sys::jvalue],
            ) -> Result<$kind, Exception> {
                let id = self.id(env, false);
                // SAFETY: Forwarded to the caller.
                let value = unsafe { jni!(env.as_raw(), $instance, this.as_raw(), id, args.as_ptr()) };
                finish(env, ($convert)(value))
            }

            /// # Safety
            /// See [`Method`].
            pub unsafe fn $call(&'static self, env: Env<'_>, this: &Any, args: &[sys::jvalue]) -> $kind {
                // SAFETY: Forwarded to the caller.
                unsafe { self.$try_call(env, this, args) }.unwrap_or_else(|exception| exception.throw())
            }

            /// # Safety
            /// See [`Method`]. Calls the method of the class itself, not an override.
            pub unsafe fn $try_direct(
                &'static self,
                env: Env<'_>,
                this: &Any,
                args: &[sys::jvalue],
            ) -> Result<$kind, Exception> {
                let id = self.id(env, false);
                let class = (self.class)().get(env);
                // SAFETY: Forwarded to the caller.
                let value = unsafe {
                    jni!(env.as_raw(), $nonvirtual, this.as_raw(), class, id, args.as_ptr())
                };
                finish(env, ($convert)(value))
            }

            /// # Safety
            /// See [`Method`]. Calls the method of the class itself, not an override.
            pub unsafe fn $direct(&'static self, env: Env<'_>, this: &Any, args: &[sys::jvalue]) -> $kind {
                // SAFETY: Forwarded to the caller.
                unsafe { self.$try_direct(env, this, args) }.unwrap_or_else(|exception| exception.throw())
            }

            /// # Safety
            /// See [`Method`]. The method is static.
            pub unsafe fn $try_static(
                &'static self,
                env: Env<'_>,
                args: &[sys::jvalue],
            ) -> Result<$kind, Exception> {
                let id = self.id(env, true);
                let class = (self.class)().get(env);
                // SAFETY: Forwarded to the caller.
                let value = unsafe { jni!(env.as_raw(), $class, class, id, args.as_ptr()) };
                finish(env, ($convert)(value))
            }

            /// # Safety
            /// See [`Method`]. The method is static.
            pub unsafe fn $static_call(&'static self, env: Env<'_>, args: &[sys::jvalue]) -> $kind {
                // SAFETY: Forwarded to the caller.
                unsafe { self.$try_static(env, args) }.unwrap_or_else(|exception| exception.throw())
            }
        )*}
    };
}

calls! {
    (): try_void call_void try_static_void static_void try_nonvirtual_void nonvirtual_void
        CallVoidMethodA CallStaticVoidMethodA CallNonvirtualVoidMethodA |()| ();
    bool: try_boolean call_boolean try_static_boolean static_boolean try_nonvirtual_boolean nonvirtual_boolean
        CallBooleanMethodA CallStaticBooleanMethodA CallNonvirtualBooleanMethodA |value: sys::jboolean| value != 0;
    i8: try_byte call_byte try_static_byte static_byte try_nonvirtual_byte nonvirtual_byte
        CallByteMethodA CallStaticByteMethodA CallNonvirtualByteMethodA |value| value;
    u16: try_char call_char try_static_char static_char try_nonvirtual_char nonvirtual_char
        CallCharMethodA CallStaticCharMethodA CallNonvirtualCharMethodA |value| value;
    i16: try_short call_short try_static_short static_short try_nonvirtual_short nonvirtual_short
        CallShortMethodA CallStaticShortMethodA CallNonvirtualShortMethodA |value| value;
    i32: try_int call_int try_static_int static_int try_nonvirtual_int nonvirtual_int
        CallIntMethodA CallStaticIntMethodA CallNonvirtualIntMethodA |value| value;
    i64: try_long call_long try_static_long static_long try_nonvirtual_long nonvirtual_long
        CallLongMethodA CallStaticLongMethodA CallNonvirtualLongMethodA |value| value;
    f32: try_float call_float try_static_float static_float try_nonvirtual_float nonvirtual_float
        CallFloatMethodA CallStaticFloatMethodA CallNonvirtualFloatMethodA |value| value;
    f64: try_double call_double try_static_double static_double try_nonvirtual_double nonvirtual_double
        CallDoubleMethodA CallStaticDoubleMethodA CallNonvirtualDoubleMethodA |value| value;
}

/// A Java field.
///
/// Every access is unsafe for the same reason as a call on [`Method`]. The
/// accessor has to match the type and the kind of the field.
pub struct Field {
    class: fn() -> &'static ClassSlot,
    name: &'static CStr,
    signature: &'static CStr,
    id: AtomicPtr<sys::_jfieldID>,
}

impl Field {
    pub const fn new(
        class: fn() -> &'static ClassSlot,
        name: &'static CStr,
        signature: &'static CStr,
    ) -> Self {
        Self {
            class,
            name,
            signature,
            id: AtomicPtr::new(ptr::null_mut()),
        }
    }

    #[inline]
    fn id(&'static self, env: Env<'_>, is_static: bool) -> sys::jfieldID {
        let id = self.id.load(Ordering::Relaxed);
        if id.is_null() {
            self.resolve(env, is_static)
        } else {
            id
        }
    }

    #[cold]
    fn resolve(&'static self, env: Env<'_>, is_static: bool) -> sys::jfieldID {
        let class = (self.class)();
        let raw = env.as_raw();
        let (name, signature) = (self.name.as_ptr(), self.signature.as_ptr());
        let found = class.get(env);
        // SAFETY: `found` is a live class and both strings are NUL terminated.
        let id = unsafe {
            if is_static {
                jni!(raw, GetStaticFieldID, found, name, signature)
            } else {
                jni!(raw, GetFieldID, found, name, signature)
            }
        };
        if id.is_null() {
            error::clear(env);
            panic!(
                "field {}.{} does not exist on this device",
                class.name().to_string_lossy(),
                self.name.to_string_lossy()
            );
        }
        self.id.store(id, Ordering::Relaxed);
        id
    }

    /// # Safety
    /// See [`Field`]. The field holds a `T` or null.
    pub unsafe fn get_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
    ) -> Option<&'env T> {
        let id = self.id(env, false);
        // SAFETY: Forwarded to the caller. The result is a local handle of this frame.
        unsafe { wrap(jni!(env.as_raw(), GetObjectField, this.as_raw(), id)) }
    }

    #[cold]
    fn null_value(&self) -> ! {
        panic!(
            "field {}.{} is null, against its declaration",
            (self.class)().name().to_string_lossy(),
            self.name.to_string_lossy()
        )
    }

    /// # Safety
    /// See [`Field`]. The field holds a `T`.
    pub unsafe fn get_nonnull<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
        this: &Any,
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.get_object(env, this) }.unwrap_or_else(|| self.null_value())
    }

    /// # Safety
    /// See [`Field`]. The field is static and holds a `T`.
    pub unsafe fn static_get_nonnull<'env, T: Reference>(&'static self, env: Env<'env>) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.static_get_object(env) }.unwrap_or_else(|| self.null_value())
    }

    /// # Safety
    /// See [`Field`]. `value` is null or assignable to the field.
    pub unsafe fn set_object(&'static self, env: Env<'_>, this: &Any, value: sys::jobject) {
        let id = self.id(env, false);
        // SAFETY: Forwarded to the caller.
        unsafe { jni!(env.as_raw(), SetObjectField, this.as_raw(), id, value) }
    }

    /// # Safety
    /// See [`Field`]. The field is static and holds a `T` or null.
    pub unsafe fn static_get_object<'env, T: Reference>(
        &'static self,
        env: Env<'env>,
    ) -> Option<&'env T> {
        let id = self.id(env, true);
        let class = (self.class)().get(env);
        // SAFETY: Forwarded to the caller. The result is a local handle of this frame.
        unsafe { wrap(jni!(env.as_raw(), GetStaticObjectField, class, id)) }
    }

    /// # Safety
    /// See [`Field`]. The field is static and `value` is null or assignable to it.
    pub unsafe fn static_set_object(&'static self, env: Env<'_>, value: sys::jobject) {
        let id = self.id(env, true);
        let class = (self.class)().get(env);
        // SAFETY: Forwarded to the caller.
        unsafe { jni!(env.as_raw(), SetStaticObjectField, class, id, value) }
    }
}

macro_rules! fields {
    ($($kind:ty: $get:ident $set:ident $static_get:ident $static_set:ident
        $get_field:ident $set_field:ident $get_static:ident $set_static:ident
        $to_rust:expr, $to_java:expr;)*) => {
        impl Field {$(
            /// # Safety
            /// See [`Field`].
            pub unsafe fn $get(&'static self, env: Env<'_>, this: &Any) -> $kind {
                let id = self.id(env, false);
                // SAFETY: Forwarded to the caller.
                ($to_rust)(unsafe { jni!(env.as_raw(), $get_field, this.as_raw(), id) })
            }

            /// # Safety
            /// See [`Field`].
            pub unsafe fn $set(&'static self, env: Env<'_>, this: &Any, value: $kind) {
                let id = self.id(env, false);
                // SAFETY: Forwarded to the caller.
                unsafe { jni!(env.as_raw(), $set_field, this.as_raw(), id, ($to_java)(value)) }
            }

            /// # Safety
            /// See [`Field`]. The field is static.
            pub unsafe fn $static_get(&'static self, env: Env<'_>) -> $kind {
                let id = self.id(env, true);
                let class = (self.class)().get(env);
                // SAFETY: Forwarded to the caller.
                ($to_rust)(unsafe { jni!(env.as_raw(), $get_static, class, id) })
            }

            /// # Safety
            /// See [`Field`]. The field is static.
            pub unsafe fn $static_set(&'static self, env: Env<'_>, value: $kind) {
                let id = self.id(env, true);
                let class = (self.class)().get(env);
                // SAFETY: Forwarded to the caller.
                unsafe { jni!(env.as_raw(), $set_static, class, id, ($to_java)(value)) }
            }
        )*}
    };
}

fields! {
    bool: get_boolean set_boolean static_get_boolean static_set_boolean
        GetBooleanField SetBooleanField GetStaticBooleanField SetStaticBooleanField
        |value: sys::jboolean| value != 0, |value: bool| sys::jboolean::from(value);
    i8: get_byte set_byte static_get_byte static_set_byte
        GetByteField SetByteField GetStaticByteField SetStaticByteField |value| value, |value| value;
    u16: get_char set_char static_get_char static_set_char
        GetCharField SetCharField GetStaticCharField SetStaticCharField |value| value, |value| value;
    i16: get_short set_short static_get_short static_set_short
        GetShortField SetShortField GetStaticShortField SetStaticShortField |value| value, |value| value;
    i32: get_int set_int static_get_int static_set_int
        GetIntField SetIntField GetStaticIntField SetStaticIntField |value| value, |value| value;
    i64: get_long set_long static_get_long static_set_long
        GetLongField SetLongField GetStaticLongField SetStaticLongField |value| value, |value| value;
    f32: get_float set_float static_get_float static_set_float
        GetFloatField SetFloatField GetStaticFloatField SetStaticFloatField |value| value, |value| value;
    f64: get_double set_double static_get_double static_set_double
        GetDoubleField SetDoubleField GetStaticDoubleField SetStaticDoubleField |value| value, |value| value;
}
