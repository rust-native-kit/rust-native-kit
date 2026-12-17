//! Java interfaces implemented by Rust values.
//!
//! The Java object is a `java.lang.reflect.Proxy`. Its handler is a small class
//! that this crate carries compiled, so an application adds no Java of its own.
//! Java owns the Rust value and drops it when the object is collected.
mod listeners;
use crate::{
    class::ClassSlot,
    env::{Env, enter},
    error::{self, Exception},
    extend::{self, shape::Shape},
    object::{Any, Global, Reference},
    string, sys,
};
pub use listeners::ListenerScope;
use std::{
    ffi::{CStr, c_void},
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicPtr, Ordering},
    },
};

#[cfg(target_os = "android")]
static CODE: &[u8] = include_bytes!("proxy/classes.dex");
#[cfg(not(target_os = "android"))]
static CODE: &[u8] = include_bytes!("proxy/Callback.class");
#[cfg(not(target_os = "android"))]
static PEER: &[u8] = include_bytes!("proxy/Peer.class");

/// A closure that implements an interface with one method.
pub struct Lambda<F>(pub F);

/// Reads one call and answers it with the boxed result.
pub type Dispatch<T> =
    for<'a, 'env> fn(&'a T, &'a Call<'env>) -> Result<Option<&'env Any>, Exception>;

trait Target {
    fn dispatch<'env>(&self, call: &Call<'env>) -> Result<Option<&'env Any>, Exception>;
}

struct Bound<T: 'static> {
    value: T,
    dispatch: Dispatch<T>,
}

impl<T: 'static> Target for Bound<T> {
    fn dispatch<'env>(&self, call: &Call<'env>) -> Result<Option<&'env Any>, Exception> {
        (self.dispatch)(&self.value, call)
    }
}

enum Entry {
    Shared(Box<dyn Target + Send + Sync>),
    Local(rnkit_thread_bound::ThreadBound<Box<dyn Target>>),
}

struct Runtime {
    class: Global<Any>,
    create: sys::jmethodID,
    describe: sys::jmethodID,
    detached: sys::jmethodID,
    peer: sys::jmethodID,
    results: sys::jmethodID,
    missing: sys::jmethodID,
}

// SAFETY: Method IDs are valid on every thread while their class is loaded,
// and the global reference keeps the class loaded.
unsafe impl Send for Runtime {}
// SAFETY: As above.
unsafe impl Sync for Runtime {}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// Takes the pending exception as a panic payload. Loading the helper cannot go on without it.
pub(crate) fn check(env: Env<'_>) {
    if let Some(exception) = env.take_exception() {
        exception.throw()
    }
}

/// # Safety
/// The class has a static method with this name and signature.
unsafe fn static_method(
    env: Env<'_>,
    class: sys::jclass,
    name: &CStr,
    signature: &CStr,
) -> sys::jmethodID {
    // SAFETY: `class` is a live class and both strings are NUL terminated.
    let id = unsafe {
        jni!(
            env.as_raw(),
            GetStaticMethodID,
            class,
            name.as_ptr(),
            signature.as_ptr()
        )
    };
    check(env);
    id
}

/// The loader that `ClassLoader.getSystemClassLoader()` returns.
fn system_loader(env: Env<'_>) -> sys::jobject {
    let raw = env.as_raw();
    // SAFETY: The class and the method are part of the Java platform, and
    // each result is checked before it is used.
    unsafe {
        let loaders = jni!(raw, FindClass, c"java/lang/ClassLoader".as_ptr());
        check(env);
        let system = static_method(
            env,
            loaders,
            c"getSystemClassLoader",
            c"()Ljava/lang/ClassLoader;",
        );
        let loader = jni!(raw, CallStaticObjectMethodA, loaders, system, ptr::null());
        check(env);
        loader
    }
}

/// Has Android load the class `name` from a dex file in memory, below `parent`.
///
/// # Safety
/// `parent` is a live class loader.
#[cfg(target_os = "android")]
unsafe fn load_dex(
    env: Env<'_>,
    code: &'static [u8],
    parent: sys::jobject,
    name: &str,
) -> sys::jclass {
    let raw = env.as_raw();
    // SAFETY: Every class and method named here is part of Android since API
    // level 26, each result is checked before it is used, and `code` lives forever.
    unsafe {
        // Android does not define classes from JVM bytecode. It reads dex from memory.
        let buffer = jni!(
            raw,
            NewDirectByteBuffer,
            code.as_ptr().cast_mut().cast::<c_void>(),
            code.len() as sys::jlong
        );
        check(env);
        let kind = jni!(
            raw,
            FindClass,
            c"dalvik/system/InMemoryDexClassLoader".as_ptr()
        );
        check(env);
        let new = jni!(
            raw,
            GetMethodID,
            kind,
            c"<init>".as_ptr(),
            c"(Ljava/nio/ByteBuffer;Ljava/lang/ClassLoader;)V".as_ptr()
        );
        check(env);
        let arguments = [sys::jvalue { l: buffer }, sys::jvalue { l: parent }];
        let loader = jni!(raw, NewObjectA, kind, new, arguments.as_ptr());
        check(env);
        let loaders = jni!(raw, FindClass, c"java/lang/ClassLoader".as_ptr());
        check(env);
        let load = jni!(
            raw,
            GetMethodID,
            loaders,
            c"loadClass".as_ptr(),
            c"(Ljava/lang/String;)Ljava/lang/Class;".as_ptr()
        );
        check(env);
        let name = string::new(env, name);
        let arguments = [sys::jvalue { l: name.as_raw() }];
        let class = jni!(raw, CallObjectMethodA, loader, load, arguments.as_ptr());
        check(env);
        class
    }
}

/// Loads `dev.rnkit.jni.Callback` from the bytes in this crate.
fn load(env: Env<'_>) -> sys::jclass {
    let parent = system_loader(env);
    #[cfg(not(target_os = "android"))]
    // SAFETY: `parent` is a live class loader, the names are the ones in the
    // class files, and the bytes live forever.
    unsafe {
        let raw = env.as_raw();
        jni!(
            raw,
            DefineClass,
            c"dev/rnkit/jni/Peer".as_ptr(),
            parent,
            PEER.as_ptr().cast(),
            PEER.len() as sys::jsize
        );
        check(env);
        let class = jni!(
            raw,
            DefineClass,
            c"dev/rnkit/jni/Callback".as_ptr(),
            parent,
            CODE.as_ptr().cast(),
            CODE.len() as sys::jsize
        );
        check(env);
        class
    }
    #[cfg(target_os = "android")]
    // SAFETY: `parent` is a live class loader.
    unsafe {
        load_dex(env, CODE, parent, "dev.rnkit.jni.Callback")
    }
}

/// Has Java load a class that extends the class `above`, from the loader of
/// that class, so that the new class sees what the class above sees.
///
/// # Panics
/// With the Java error, when Java refuses the class.
pub(crate) fn define(
    env: Env<'_>,
    above: sys::jclass,
    name: &str,
    shape: &Shape<'_>,
) -> sys::jclass {
    let raw = env.as_raw();
    // SAFETY: `above` is a live class. `getClassLoader` is a method of
    // `java.lang.Class`, and each result is checked before it is used.
    let parent = unsafe {
        let classes = jni!(raw, FindClass, c"java/lang/Class".as_ptr());
        check(env);
        let get = jni!(
            raw,
            GetMethodID,
            classes,
            c"getClassLoader".as_ptr(),
            c"()Ljava/lang/ClassLoader;".as_ptr()
        );
        check(env);
        let loader = jni!(raw, CallObjectMethodA, above, get, ptr::null());
        check(env);
        // A desktop VM has no object for the loader of its own classes.
        if loader.is_null() {
            system_loader(env)
        } else {
            loader
        }
    };
    #[cfg(not(target_os = "android"))]
    // SAFETY: `parent` is a live class loader and the bytes are a class file
    // of the class with this name.
    unsafe {
        let bytes = extend::shape::class_file(shape);
        let name = std::ffi::CString::new(name).expect("a class name has no NUL");
        let class = jni!(
            raw,
            DefineClass,
            name.as_ptr(),
            parent,
            bytes.as_ptr().cast(),
            bytes.len() as sys::jsize
        );
        check(env);
        class
    }
    #[cfg(target_os = "android")]
    // SAFETY: `parent` is a live class loader. The bytes are leaked, because
    // the loader may read them for as long as the class lives.
    unsafe {
        let bytes: &'static [u8] = Box::leak(extend::shape::dex(shape).into_boxed_slice());
        load_dex(env, bytes, parent, &name.replace('/', "."))
    }
}

/// A class, an array of classes and an array of strings, as the arguments of
/// a static method of the helper class. The caller deletes the two arrays.
///
/// # Safety
/// `above` and `interfaces` are live references to classes.
unsafe fn described(
    env: Env<'_>,
    above: sys::jclass,
    interfaces: &[sys::jclass],
    methods: &[std::ffi::CString],
) -> [sys::jvalue; 3] {
    let raw = env.as_raw();
    let count = |length: usize| sys::jsize::try_from(length).expect("fewer than 2^31 elements");
    // SAFETY: The two classes are part of the Java platform. Each result is
    // checked before it is used, and each local reference that a loop creates
    // is deleted in the loop.
    unsafe {
        let classes = jni!(raw, FindClass, c"java/lang/Class".as_ptr());
        check(env);
        let strings = jni!(raw, FindClass, c"java/lang/String".as_ptr());
        check(env);
        let types = jni!(
            raw,
            NewObjectArray,
            count(interfaces.len()),
            classes,
            ptr::null_mut()
        );
        check(env);
        for (index, interface) in interfaces.iter().enumerate() {
            jni!(raw, SetObjectArrayElement, types, count(index), *interface);
        }
        let names = jni!(
            raw,
            NewObjectArray,
            count(methods.len()),
            strings,
            ptr::null_mut()
        );
        check(env);
        for (index, method) in methods.iter().enumerate() {
            let text = jni!(raw, NewStringUTF, method.as_ptr());
            check(env);
            jni!(raw, SetObjectArrayElement, names, count(index), text);
            jni!(raw, DeleteLocalRef, text);
        }
        jni!(raw, DeleteLocalRef, classes);
        jni!(raw, DeleteLocalRef, strings);
        [
            sys::jvalue { l: above },
            sys::jvalue { l: types },
            sys::jvalue { l: names },
        ]
    }
}

/// The result types that the types above a class to be written declare for
/// its methods: the class `above`, the `interfaces`, and everything above
/// those. A method is its name and its parameters, as in
/// `onClick(Landroid/view/View;)`. The answer has, for each method, the
/// descriptors of the result types. All text is modified UTF-8.
pub(crate) fn results(
    env: Env<'_>,
    above: sys::jclass,
    interfaces: &[sys::jclass],
    methods: &[std::ffi::CString],
) -> Vec<Vec<Vec<u8>>> {
    let runtime = runtime(env);
    let raw = env.as_raw();
    let count = |length: usize| sys::jsize::try_from(length).expect("fewer than 2^31 elements");
    // SAFETY: The classes are live. `results` is a static method of the
    // helper class that takes a class, an array of classes and an array of
    // strings, and returns an array of as many strings. Each result is
    // checked before it is used, and each local reference that a loop creates
    // is deleted in the loop.
    unsafe {
        let arguments = described(env, above, interfaces, methods);
        let answer = jni!(
            raw,
            CallStaticObjectMethodA,
            runtime.class.as_raw(),
            runtime.results,
            arguments.as_ptr()
        );
        check(env);
        let mut out = Vec::with_capacity(methods.len());
        for index in 0..methods.len() {
            let lines = jni!(raw, GetObjectArrayElement, answer, count(index));
            let bytes = jni!(raw, GetStringUTFChars, lines, ptr::null_mut());
            assert!(!bytes.is_null(), "the Java VM is out of memory");
            let all: Vec<Vec<u8>> = CStr::from_ptr(bytes)
                .to_bytes()
                .split(|byte| *byte == b'\n')
                .filter(|line| !line.is_empty())
                .map(<[u8]>::to_vec)
                .collect();
            jni!(raw, ReleaseStringUTFChars, lines, bytes);
            jni!(raw, DeleteLocalRef, lines);
            out.push(all);
        }
        for local in [arguments[1].l, arguments[2].l, answer] {
            jni!(raw, DeleteLocalRef, local);
        }
        out
    }
}

/// The first of `methods` that an object of a class below `above` with
/// `interfaces` has no body for, as Java prints it. A method is written as
/// its name and its descriptor, such as `run()V`.
pub(crate) fn missing(
    env: Env<'_>,
    above: sys::jclass,
    interfaces: &[sys::jclass],
    methods: &[std::ffi::CString],
) -> Option<String> {
    let runtime = runtime(env);
    let raw = env.as_raw();
    // SAFETY: The classes are live. `missing` is a static method of the
    // helper class that takes a class, an array of classes and an array of
    // strings, and returns a string or null.
    unsafe {
        let arguments = described(env, above, interfaces, methods);
        let text = jni!(
            raw,
            CallStaticObjectMethodA,
            runtime.class.as_raw(),
            runtime.missing,
            arguments.as_ptr()
        );
        check(env);
        let found = Any::from_raw(text).map(|text| string::read(env, text));
        for local in [arguments[1].l, arguments[2].l, text] {
            if !local.is_null() {
                jni!(raw, DeleteLocalRef, local);
            }
        }
        found
    }
}

/// A Java object that holds the address of a Rust value and has Java call
/// [`extend::dropped`] with it once nothing reaches the object.
pub(crate) fn peer(env: Env<'_>, handle: sys::jlong) -> Result<sys::jobject, Exception> {
    let runtime = runtime(env);
    let arguments = [sys::jvalue { j: handle }];
    // SAFETY: `peer(long)` is a static method of the helper class.
    let holder = unsafe {
        jni!(
            env.as_raw(),
            CallStaticObjectMethodA,
            runtime.class.as_raw(),
            runtime.peer,
            arguments.as_ptr()
        )
    };
    match error::pending(env) {
        Some(exception) => Err(exception),
        None => Ok(holder),
    }
}

fn runtime(env: Env<'_>) -> &'static Runtime {
    // One thread loads the class. A second definition of it would be a LinkageError.
    RUNTIME.get_or_init(|| {
        let class = load(env);
        let natives = [
            sys::JNINativeMethod {
                name: c"call".as_ptr().cast_mut(),
                signature:
                    c"(JLjava/lang/Object;Ljava/lang/reflect/Method;[Ljava/lang/Object;)Ljava/lang/Object;"
                        .as_ptr()
                        .cast_mut(),
                fnPtr: call as *mut c_void,
            },
            sys::JNINativeMethod {
                name: c"release".as_ptr().cast_mut(),
                signature: c"(J)V".as_ptr().cast_mut(),
                fnPtr: release as *mut c_void,
            },
            sys::JNINativeMethod {
                name: c"drop".as_ptr().cast_mut(),
                signature: c"(J)V".as_ptr().cast_mut(),
                fnPtr: extend::dropped as *mut c_void,
            },
        ];
        // SAFETY: The helper declares the native methods with these signatures,
        // and the functions have the matching C signatures.
        let (create, describe, detached, peer, results, missing) = unsafe {
            jni!(env.as_raw(), RegisterNatives, class, natives.as_ptr(), 3);
            check(env);
            (
                static_method(
                    env,
                    class,
                    c"create",
                    c"(Ljava/lang/Class;J)Ljava/lang/Object;",
                ),
                static_method(
                    env,
                    class,
                    c"describe",
                    c"(Ljava/lang/reflect/Method;)Ljava/lang/String;",
                ),
                static_method(env, class, c"detached", c"(Ljava/lang/reflect/Method;)Ljava/lang/Object;"),
                static_method(
                    env,
                    class,
                    c"peer",
                    c"(J)Ljava/util/concurrent/atomic/AtomicLong;",
                ),
                static_method(
                    env,
                    class,
                    c"results",
                    c"(Ljava/lang/Class;[Ljava/lang/Class;[Ljava/lang/String;)[Ljava/lang/String;",
                ),
                static_method(
                    env,
                    class,
                    c"missing",
                    c"(Ljava/lang/Class;[Ljava/lang/Class;[Ljava/lang/String;)Ljava/lang/String;",
                ),
            )
        };
        // SAFETY: `class` is a live local reference to the helper class.
        let class = unsafe { Any::from_raw(class) }.expect("the helper class is loaded");
        Runtime {
            class: Global::new(class),
            create,
            describe,
            detached,
            peer,
            results,
            missing,
        }
    })
}

fn create<'env, I: Reference>(env: Env<'env>, entry: Entry) -> &'env I {
    let runtime = runtime(env);
    let interface = I::class().get(env);
    let handle = Box::into_raw(Box::new(entry));
    let arguments = [
        sys::jvalue { l: interface },
        sys::jvalue {
            j: handle as sys::jlong,
        },
    ];
    // SAFETY: `create(Class, long)` is a static method of the helper class.
    let proxy = unsafe {
        jni!(
            env.as_raw(),
            CallStaticObjectMethodA,
            runtime.class.as_raw(),
            runtime.create,
            arguments.as_ptr()
        )
    };
    if let Some(exception) = env.take_exception() {
        // SAFETY: Java did not keep the handle, because no handler was created.
        drop(unsafe { Box::from_raw(handle) });
        exception.throw()
    }
    // SAFETY: The proxy implements `I` and is a live local reference of this frame.
    unsafe { Any::from_raw(proxy).expect("a proxy").cast_unchecked() }
}

/// A Java object that implements `I` with `value`. Any thread may call it.
///
/// # Safety
/// `I` is an interface, and `dispatch` reads the arguments of each call the
/// way the called method of `I` declares them.
pub unsafe fn shared<'env, I: Reference, T: Send + Sync + 'static>(
    env: Env<'env>,
    value: T,
    dispatch: Dispatch<T>,
) -> &'env I {
    create(env, Entry::Shared(Box::new(Bound { value, dispatch })))
}

/// A Java object that implements `I` with a `value` that stays on this thread.
///
/// A call from another thread throws `IllegalStateException`. The value is
/// dropped on this thread at its next entry after Java releases the object,
/// or when the thread exits, whichever happens first.
///
/// # Safety
/// As for [`shared`].
pub unsafe fn local<'env, I: Reference, T: 'static>(
    env: Env<'env>,
    value: T,
    dispatch: Dispatch<T>,
) -> &'env I {
    create(
        env,
        Entry::Local(rnkit_thread_bound::ThreadBound::new(listeners::bind(
            Bound { value, dispatch },
        ))),
    )
}

unsafe extern "system" fn call(
    raw: *mut sys::JNIEnv,
    _class: sys::jclass,
    handle: sys::jlong,
    proxy: sys::jobject,
    method: sys::jobject,
    args: sys::jobjectArray,
) -> sys::jobject {
    // SAFETY: Java passes the environment of this call. The handle is the
    // entry that `create` leaked, and the handler that owns it is reachable
    // from `proxy` until this function returns.
    unsafe {
        enter(raw, |env| {
            let entry = &*(handle as *const Entry);
            let held;
            let target: &dyn Target = match entry {
                Entry::Shared(value) => value.as_ref(),
                Entry::Local(value) => {
                    let Some(value) = value.try_get() else {
                        Exception::new(env,c"java/lang/IllegalStateException",
                            "this object is implemented by a Rust value that belongs to another thread").raise(env);
                        return ptr::null_mut();
                    };
                    held = value;
                    held.as_ref().as_ref()
                }
            };
            let call = Call {
                env,
                proxy: Any::from_raw(proxy).expect("a proxy"),
                reflected: method,
                method: jni!(raw, FromReflectedMethod, method),
                args,
            };
            match target.dispatch(&call) {
                Ok(result) => result.map_or(ptr::null_mut(), Any::as_raw),
                Err(exception) => {
                    exception.raise(env);
                    ptr::null_mut()
                }
            }
        })
    }
}

unsafe extern "system" fn release(raw: *mut sys::JNIEnv, _class: sys::jclass, handle: sys::jlong) {
    // SAFETY: Java passes the environment of this call. The finalizer of the
    // only handler that knew the handle runs once, so the entry is ours.
    unsafe {
        enter(raw, |_| {
            drop(Box::from_raw(handle as *mut Entry));
        });
    }
}

/// An interface method that a dispatcher recognizes.
pub struct Selector {
    class: fn() -> &'static ClassSlot,
    name: &'static CStr,
    descriptor: &'static CStr,
    id: AtomicPtr<sys::_jmethodID>,
}

/// Stands for a method that the running device does not have.
const MISSING: sys::jmethodID = ptr::without_provenance_mut(1);

impl Selector {
    pub const fn new(
        class: fn() -> &'static ClassSlot,
        name: &'static CStr,
        descriptor: &'static CStr,
    ) -> Self {
        Self {
            class,
            name,
            descriptor,
            id: AtomicPtr::new(ptr::null_mut()),
        }
    }

    #[cold]
    fn resolve(&'static self, env: Env<'_>) -> sys::jmethodID {
        let id = (self.class)().find(env).map_or(ptr::null_mut(), |class| {
            // SAFETY: `class` is a live class and both strings are NUL terminated.
            unsafe {
                jni!(
                    env.as_raw(),
                    GetMethodID,
                    class,
                    self.name.as_ptr(),
                    self.descriptor.as_ptr()
                )
            }
        });
        let id = if id.is_null() {
            // SAFETY: `env` belongs to the current attached thread.
            unsafe { jni!(env.as_raw(), ExceptionClear) };
            MISSING
        } else {
            id
        };
        self.id.store(id, Ordering::Relaxed);
        id
    }
}

/// One call that Java made on an object implemented in Rust.
pub struct Call<'env> {
    env: Env<'env>,
    proxy: &'env Any,
    reflected: sys::jobject,
    method: sys::jmethodID,
    args: sys::jobjectArray,
}

impl<'env> Call<'env> {
    pub fn env(&self) -> Env<'env> {
        self.env
    }

    /// The Java object that received the call.
    ///
    /// # Safety
    /// The object implements `T`.
    pub unsafe fn this<T: Reference>(&self) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.proxy.cast_unchecked() }
    }

    /// Whether Java called this method. Method IDs are compared, without a string.
    #[inline]
    pub fn is(&self, selector: &'static Selector) -> bool {
        let mut id = selector.id.load(Ordering::Relaxed);
        if id.is_null() {
            id = selector.resolve(self.env);
        }
        id == self.method
    }

    /// The position of the called method in `signatures`, each written as
    /// the name and the parameter descriptor, such as `onClick(Landroid/view/View;)`.
    ///
    /// The slow way. It also finds a method that reached Java through another
    /// declaration of the same signature, whose ID differs.
    #[cold]
    pub fn find(&self, signatures: &[&str]) -> Option<usize> {
        let called = self.signature();
        signatures.iter().position(|signature| *signature == called)
    }

    fn signature(&self) -> String {
        let runtime = runtime(self.env);
        let arguments = [sys::jvalue { l: self.reflected }];
        // SAFETY: `describe(Method)` is a static method of the helper class
        // and returns a string.
        unsafe {
            let text = jni!(
                self.env.as_raw(),
                CallStaticObjectMethodA,
                runtime.class.as_raw(),
                runtime.describe,
                arguments.as_ptr()
            );
            check(self.env);
            string::read(self.env, Any::from_raw(text).expect("a method has a name"))
        }
    }

    /// The error for a method that the Rust value has no answer for.
    #[cold]
    pub fn unknown(&self) -> Exception {
        let message = format!("{} is not implemented in Rust", self.signature());
        Exception::new(
            self.env,
            c"java/lang/UnsupportedOperationException",
            &message,
        )
    }

    fn raw(&self, index: i32) -> sys::jobject {
        // SAFETY: Java passes an array with one element per parameter, and
        // the callers ask only for parameters that the method declares.
        unsafe { jni!(self.env.as_raw(), GetObjectArrayElement, self.args, index) }
    }

    /// # Safety
    /// The called method declares a parameter of type `T` at `index`.
    pub unsafe fn object<T: Reference>(&self, index: i32) -> Option<&'env T> {
        // SAFETY: The element is null or a local reference of this frame, and
        // the caller vouches for its type.
        unsafe { Any::from_raw(self.raw(index)).map(|any| any.cast_unchecked()) }
    }

    /// # Safety
    /// The called method declares a parameter of type `T` at `index`.
    ///
    /// # Panics
    /// When Java passed null against the declaration.
    pub unsafe fn nonnull<T: Reference>(&self, index: i32) -> &'env T {
        // SAFETY: Forwarded to the caller.
        match unsafe { self.object(index) } {
            Some(object) => object,
            None => panic!(
                "{} received null for parameter {index}, against its declaration",
                self.signature()
            ),
        }
    }
}

macro_rules! boxes {
    ($($kind:ty: $class:literal $read:ident $unbox:literal $unbox_signature:literal $call:ident
        $write:ident $box_signature:literal $field:ident;)*) => {
        impl Call<'_> {$(
            /// # Safety
            /// The called method declares a parameter of this primitive type at `index`.
            pub unsafe fn $read(&self, index: i32) -> $kind {
                static CLASS: ClassSlot = ClassSlot::new($class);
                static UNBOX: crate::Method = crate::Method::new(|| &CLASS, $unbox, $unbox_signature);
                // SAFETY: Java boxed the argument in the wrapper class of its type.
                unsafe {
                    let boxed = Any::from_raw(self.raw(index)).expect("a boxed primitive");
                    UNBOX.$call(self.env, boxed, &[])
                }
            }
        )*}

        impl<'env> Call<'env> {$(
            /// Boxes the result of a method that returns this primitive type.
            pub fn $write(&self, value: $kind) -> Option<&'env Any> {
                static CLASS: ClassSlot = ClassSlot::new($class);
                static BOX: crate::Method = crate::Method::new(|| &CLASS, c"valueOf", $box_signature);
                // SAFETY: `valueOf` of the wrapper class is static, takes the
                // primitive and returns the wrapper.
                unsafe { BOX.static_object(self.env, &[sys::jvalue { $field: value.into() }]) }
            }
        )*}
    };
}

boxes! {
    bool: c"java/lang/Boolean" boolean c"booleanValue" c"()Z" call_boolean ret_boolean c"(Z)Ljava/lang/Boolean;" z;
    i8: c"java/lang/Byte" byte c"byteValue" c"()B" call_byte ret_byte c"(B)Ljava/lang/Byte;" b;
    u16: c"java/lang/Character" char c"charValue" c"()C" call_char ret_char c"(C)Ljava/lang/Character;" c;
    i16: c"java/lang/Short" short c"shortValue" c"()S" call_short ret_short c"(S)Ljava/lang/Short;" s;
    i32: c"java/lang/Integer" int c"intValue" c"()I" call_int ret_int c"(I)Ljava/lang/Integer;" i;
    i64: c"java/lang/Long" long c"longValue" c"()J" call_long ret_long c"(J)Ljava/lang/Long;" j;
    f32: c"java/lang/Float" float c"floatValue" c"()F" call_float ret_float c"(F)Ljava/lang/Float;" f;
    f64: c"java/lang/Double" double c"doubleValue" c"()D" call_double ret_double c"(D)Ljava/lang/Double;" d;
}

/// A handle as a call argument, for a method that Rust forwards to Java.
#[inline]
pub fn handle<T: Reference>(object: Option<&T>) -> sys::jvalue {
    sys::jvalue {
        l: object.map_or(ptr::null_mut(), |object| object.as_any().as_raw()),
    }
}
