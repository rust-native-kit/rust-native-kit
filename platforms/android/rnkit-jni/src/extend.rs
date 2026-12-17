//! Java classes extended by Rust values.
//!
//! Java has no class to load for a Rust value, so this crate writes one when
//! the application asks for it: a class below the Java class, with the same
//! constructors and with the methods that Rust overrides. [`shape`] has the
//! bytes. Each overridden method is a native method, so a call from Java
//! reaches the Rust function with its arguments as they are, without an array
//! and without boxes.
//!
//! Every object of the class holds one Rust value. Java drops the value after
//! it has collected the object.
//!
//! The class can have interfaces that the class above does not have. Their
//! methods get bodies the same way.
pub mod shape;

use crate::{
    class::ClassSlot,
    env::{Env, Fallback, enter},
    error::{self, Exception},
    member::Method,
    object::Any,
    proxy, sys,
};
use std::{
    any::{TypeId, type_name},
    cell::RefCell,
    ffi::{CStr, CString, c_void},
    marker::PhantomData,
    ptr::{self, NonNull},
    sync::atomic::{AtomicPtr, AtomicU32, Ordering},
};

mod sealed {
    pub trait Sealed {}
}

/// A parameter as the JNI calling convention passes it to a native method.
pub trait Passed: sealed::Sealed + Copy + 'static {}

/// A result as a native method returns it.
pub trait Returned: sealed::Sealed + Fallback + 'static {}

macro_rules! passed {
    ($($kind:ty),*) => {$(
        impl sealed::Sealed for $kind {}
        impl Passed for $kind {}
        impl Returned for $kind {}
    )*};
}
passed!(sys::jobject, u8, i8, u16, i16, i32, i64, f32, f64);
impl sealed::Sealed for () {}
impl Returned for () {}

/// A type that is another type and nothing more, as `#[repr(transparent)]` makes it.
///
/// # Safety
/// `Self` has the layout of `Inner` and is valid whenever `Inner` is.
pub unsafe trait Wraps<Inner>: Sized {
    fn wrap(inner: &Inner) -> &Self {
        // SAFETY: The implementation promises that both types are laid out alike.
        unsafe { &*ptr::from_ref(inner).cast() }
    }
}

/// The methods that a class declares with another result type than a class
/// or an interface above it. The class that Rust writes answers each of the
/// result types, as a class that a Java compiler writes does.
pub struct Results {
    /// The name, the parameters as in a descriptor such as `(I)`, and the
    /// result types: the one of this class first, then the others above.
    pub own: &'static [(&'static CStr, &'static CStr, &'static [&'static CStr])],
    /// The same for the class above.
    pub above: Option<&'static Results>,
}

/// For a class whose methods all have the result types of the classes above.
pub const NO_RESULTS: &Results = &Results {
    own: &[],
    above: None,
};

/// Stands where a function would take the body of a method that a class made
/// final. The type has no value, so nobody can call the function.
pub enum Final {}

/// The element of the arguments of a constructor where the holder of the Rust value goes.
pub const HOLDER: sys::jvalue = sys::jvalue { l: ptr::null_mut() };

impl Results {
    /// The result types of a method as the nearest class declares them.
    fn find(&self, name: &CStr, parameters: &[u8]) -> Option<&'static [&'static CStr]> {
        let mut at = Some(self);
        while let Some(results) = at {
            let found = results
                .own
                .iter()
                .find(|(other, others, _)| *other == name && others.to_bytes() == parameters);
            if let Some((_, _, all)) = found {
                return Some(all);
            }
            at = results.above;
        }
        None
    }
}

/// What the address in the Java object points to: this, and the Rust value after it.
#[repr(C)]
struct Header {
    class: &'static Info,
    /// Drops the value and frees the memory.
    drop: unsafe fn(*mut Header),
}

#[repr(C)]
struct Instance<T: 'static> {
    header: Header,
    value: Storage<T>,
}

enum Storage<T: 'static> {
    Shared(T),
    Local(rnkit_thread_bound::ThreadBound<T>),
}

/// Keeps a local value alive across a nested native call. A shared value is
/// borrowed directly from the object and requires no reference count.
pub enum State<'a, T> {
    Shared(&'a T),
    Local(std::rc::Rc<T>),
}
impl<T> std::ops::Deref for State<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Self::Shared(value) => value,
            Self::Local(value) => value,
        }
    }
}
impl<T> Storage<T> {
    fn state(&self) -> Option<State<'_, T>> {
        match self {
            Self::Shared(value) => Some(State::Shared(value)),
            Self::Local(value) => value.try_get().map(State::Local),
        }
    }
}

/// # Safety
/// `header` came from `Box::into_raw` of an `Instance<T>` and is not used again.
unsafe fn drop_instance<T: 'static>(header: *mut Header) {
    // SAFETY: Forwarded to the caller. The header is the first field of the instance.
    drop(unsafe { Box::from_raw(header.cast::<Instance<T>>()) });
}

/// Java calls this when it has collected every object that held the value.
pub(crate) unsafe extern "system" fn dropped(
    raw: *mut sys::JNIEnv,
    _class: sys::jclass,
    handle: sys::jlong,
) {
    // SAFETY: Java passes the environment of this call. The holder gives its
    // address up once, so the value is ours.
    unsafe {
        enter(raw, |_| {
            let header = handle as *mut Header;
            // Only the thread-safe ticket travels here for a local object.
            ((*header).drop)(header);
        });
    }
}

struct Constructor {
    /// As the class above declares it.
    descriptor: &'static CStr,
    id: AtomicPtr<sys::_jmethodID>,
}

/// One method of the class above, found for a class that Rust wrote.
struct Found {
    key: *const Above,
    id: sys::jmethodID,
    next: *mut Found,
}

/// A class that Rust wrote and Java loaded.
pub struct Info {
    /// A global reference that is never released. Classes are not unloaded.
    class: sys::jclass,
    above: fn() -> &'static ClassSlot,
    /// The field that holds the Rust value.
    field: sys::jfieldID,
    constructors: Box<[Constructor]>,
    /// The methods of the class above that were called so far. Only grows.
    found: AtomicPtr<Found>,
    local: bool,
    state: TypeId,
    name: String,
}

// SAFETY: The class, the field ID and the method IDs are valid on every thread
// while the class is loaded, which is for the life of the process. The list
// of found methods only grows and is read through atomic pointers.
unsafe impl Send for Info {}
// SAFETY: As above.
unsafe impl Sync for Info {}

impl Info {
    fn constructor(&'static self, env: Env<'_>, index: usize) -> sys::jmethodID {
        let slot = &self.constructors[index];
        let id = slot.id.load(Ordering::Relaxed);
        if !id.is_null() {
            return id;
        }
        let descriptor = shape::constructor_descriptor(slot.descriptor.to_bytes());
        let descriptor = CString::new(descriptor).expect("a descriptor has no NUL");
        // SAFETY: The class is loaded and both strings are NUL terminated.
        let id = unsafe {
            jni!(
                env.as_raw(),
                GetMethodID,
                self.class,
                c"<init>".as_ptr(),
                descriptor.as_ptr()
            )
        };
        if id.is_null() {
            error::clear(env);
            panic!(
                "{}{} does not exist on this device",
                (self.above)().name().to_string_lossy(),
                slot.descriptor.to_string_lossy()
            );
        }
        slot.id.store(id, Ordering::Relaxed);
        id
    }
}

/// An object of a class that Rust wrote, as the class itself sees it: with
/// the methods of the class above, whatever the class overrides.
#[derive(Clone, Copy)]
pub struct Inside<'a> {
    object: &'a Any,
    class: &'static Info,
}

impl<'a> Inside<'a> {
    pub fn object(self) -> &'a Any {
        self.object
    }

    pub fn env(self) -> Env<'a> {
        self.object.env()
    }
}

/// A method of the class above, which `super.method()` calls in Java.
///
/// Every call is unsafe for the same reason as a call on [`Method`].
pub struct Above {
    name: &'static CStr,
    descriptor: &'static CStr,
}

impl Above {
    pub const fn new(name: &'static CStr, descriptor: &'static CStr) -> Self {
        Self { name, descriptor }
    }

    /// The class above the class of the object, and this method as that class has it.
    fn id(&'static self, env: Env<'_>, inside: Inside<'_>) -> (sys::jclass, sys::jmethodID) {
        let info = inside.class;
        let above = (info.above)().get(env);
        let key: *const Above = self;
        let mut at = info.found.load(Ordering::Acquire);
        while !at.is_null() {
            // SAFETY: A node of the list is never freed or changed.
            let found = unsafe { &*at };
            if found.key == key {
                return (above, found.id);
            }
            at = found.next;
        }
        (above, self.resolve(env, info, above))
    }

    #[cold]
    fn resolve(
        &'static self,
        env: Env<'_>,
        info: &'static Info,
        above: sys::jclass,
    ) -> sys::jmethodID {
        // SAFETY: `above` is a live class and both strings are NUL terminated.
        let id = unsafe {
            jni!(
                env.as_raw(),
                GetMethodID,
                above,
                self.name.as_ptr(),
                self.descriptor.as_ptr()
            )
        };
        if id.is_null() {
            error::clear(env);
            panic!(
                "{}.{}{} does not exist on this device",
                (info.above)().name().to_string_lossy(),
                self.name.to_string_lossy(),
                self.descriptor.to_string_lossy()
            );
        }
        let mut next = info.found.load(Ordering::Acquire);
        let node = Box::into_raw(Box::new(Found {
            key: self,
            id,
            next,
        }));
        // A node that loses the race goes in front of the winner. Two nodes
        // for one method are harmless.
        while let Err(head) =
            info.found
                .compare_exchange_weak(next, node, Ordering::AcqRel, Ordering::Acquire)
        {
            next = head;
            // SAFETY: `node` is ours until the exchange succeeds.
            unsafe { (*node).next = head };
        }
        id
    }

    /// # Safety
    /// See [`Method`]. The method returns an object.
    unsafe fn raw_object(
        &'static self,
        inside: Inside<'_>,
        args: &[sys::jvalue],
    ) -> Result<sys::jobject, Exception> {
        let env = inside.env();
        let (class, id) = self.id(env, inside);
        // SAFETY: Forwarded to the caller.
        let value = unsafe {
            jni!(
                env.as_raw(),
                CallNonvirtualObjectMethodA,
                inside.object.as_raw(),
                class,
                id,
                args.as_ptr()
            )
        };
        match error::pending(env) {
            None => Ok(value),
            Some(exception) => Err(exception),
        }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn try_object<'env, T: crate::Reference>(
        &'static self,
        inside: Inside<'env>,
        args: &[sys::jvalue],
    ) -> Result<Option<&'env T>, Exception> {
        // SAFETY: Forwarded to the caller. The result is a local handle of this frame.
        unsafe {
            self.raw_object(inside, args)
                .map(|raw| Any::from_raw(raw).map(|any| any.cast_unchecked()))
        }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T` or null.
    pub unsafe fn call_object<'env, T: crate::Reference>(
        &'static self,
        inside: Inside<'env>,
        args: &[sys::jvalue],
    ) -> Option<&'env T> {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_object(inside, args) }.unwrap_or_else(|exception| exception.throw())
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn try_nonnull<'env, T: crate::Reference>(
        &'static self,
        inside: Inside<'env>,
        args: &[sys::jvalue],
    ) -> Result<&'env T, Exception> {
        // SAFETY: Forwarded to the caller.
        match unsafe { self.try_object(inside, args) }? {
            Some(object) => Ok(object),
            None => panic!(
                "{}{} returned null, against its declaration",
                self.name.to_string_lossy(),
                self.descriptor.to_string_lossy()
            ),
        }
    }

    /// # Safety
    /// See [`Method`]. The method returns a `T`.
    pub unsafe fn call_nonnull<'env, T: crate::Reference>(
        &'static self,
        inside: Inside<'env>,
        args: &[sys::jvalue],
    ) -> &'env T {
        // SAFETY: Forwarded to the caller.
        unsafe { self.try_nonnull(inside, args) }.unwrap_or_else(|exception| exception.throw())
    }
}

macro_rules! above {
    ($($kind:ty: $try_call:ident $call:ident $nonvirtual:ident $convert:expr;)*) => {
        impl Above {$(
            /// # Safety
            /// See [`Method`].
            pub unsafe fn $try_call(
                &'static self,
                inside: Inside<'_>,
                args: &[sys::jvalue],
            ) -> Result<$kind, Exception> {
                let env = inside.env();
                let (class, id) = self.id(env, inside);
                // SAFETY: Forwarded to the caller.
                let value = unsafe {
                    jni!(env.as_raw(), $nonvirtual, inside.object.as_raw(), class, id, args.as_ptr())
                };
                match error::pending(env) {
                    None => Ok(($convert)(value)),
                    Some(exception) => Err(exception),
                }
            }

            /// # Safety
            /// See [`Method`].
            pub unsafe fn $call(&'static self, inside: Inside<'_>, args: &[sys::jvalue]) -> $kind {
                // SAFETY: Forwarded to the caller.
                unsafe { self.$try_call(inside, args) }.unwrap_or_else(|exception| exception.throw())
            }
        )*}
    };
}

above! {
    (): try_void call_void CallNonvirtualVoidMethodA |()| ();
    bool: try_boolean call_boolean CallNonvirtualBooleanMethodA |value: sys::jboolean| value != 0;
    i8: try_byte call_byte CallNonvirtualByteMethodA |value| value;
    u16: try_char call_char CallNonvirtualCharMethodA |value| value;
    i16: try_short call_short CallNonvirtualShortMethodA |value| value;
    i32: try_int call_int CallNonvirtualIntMethodA |value| value;
    i64: try_long call_long CallNonvirtualLongMethodA |value| value;
    f32: try_float call_float CallNonvirtualFloatMethodA |value| value;
    f64: try_double call_double CallNonvirtualDoubleMethodA |value| value;
}

struct Entry {
    name: &'static CStr,
    descriptor: &'static CStr,
    call: *mut c_void,
}

/// A class in the making: the class above it, the interfaces that it adds,
/// and the methods that have a body in Rust so far.
///
/// `T` is the Rust value that every object of the class holds.
pub struct Builder<T: 'static> {
    above: fn() -> &'static ClassSlot,
    constructors: &'static [&'static CStr],
    results: &'static Results,
    methods: RefCell<Vec<Entry>>,
    interfaces: RefCell<Vec<fn() -> &'static ClassSlot>>,
    /// The methods that need a body: the abstract ones of the class above
    /// and of the interfaces, each as its name and its descriptor.
    open: RefCell<Vec<&'static CStr>>,
    state: PhantomData<fn() -> T>,
}

/// The body of an override, which is a value without bytes.
fn kept<G: 'static>() -> &'static G {
    // SAFETY: `G` has no bytes, as `Builder::add` checked when it took a value
    // of the type and forgot it. A reference to such a value needs no memory.
    unsafe { NonNull::<G>::dangling().as_ref() }
}

/// Runs the body of an override with the Rust value of the object.
///
/// # Safety
/// `raw` is the environment of the native method running now. `handle` came
/// from the holder of `this`, whose class was defined for the value `T`.
unsafe fn run<T: 'static, R: Returned>(
    raw: *mut sys::JNIEnv,
    handle: sys::jlong,
    this: sys::jobject,
    body: impl FnOnce(&T, Inside<'_>) -> Result<R, Exception>,
) -> R {
    // SAFETY: Forwarded to the caller.
    unsafe {
        enter(raw, |env| {
            let refuse = |message: &str| {
                Exception::new(env, c"java/lang/IllegalStateException", message).raise(env);
                R::fallback()
            };
            // The holder has zero once the value is dropped. Java still reaches
            // the object then, from a finalizer of a class above.
            let Some(header) = (handle as *const Header).as_ref() else {
                return refuse("the Rust value of this object is dropped");
            };
            let instance = &*(handle as *const Instance<T>);
            let Some(state) = instance.value.state() else {
                return refuse("the Rust value of this object belongs to another thread");
            };
            let inside = Inside {
                object: Any::from_raw(this).expect("Java passes the object"),
                class: header.class,
            };
            match body(&state, inside) {
                Ok(value) => value,
                Err(exception) => {
                    exception.raise(env);
                    R::fallback()
                }
            }
        })
    }
}

macro_rules! methods {
    ($($method:ident $call:ident ($($kind:ident $value:ident),*);)*) => {
        impl<T: 'static> Builder<T> {$(
            /// Gives a body to a method with as many parameters as the name says.
            ///
            /// `body` gets the Rust value, the object and the arguments as JNI
            /// passes them. It cannot capture anything, because Java calls a
            /// plain function. What it needs is in the Rust value.
            ///
            /// # Safety
            /// The parameters and the result of `body` are the JNI types of
            /// `descriptor`. The class above, or an interface that the class
            /// has, declares a method with this name and descriptor that a
            /// class below may override.
            pub unsafe fn $method<$($kind: Passed,)* R: Returned, G>(
                &self,
                name: &'static CStr,
                descriptor: &'static CStr,
                body: G,
            ) where
                G: for<'a> Fn(&'a T, Inside<'a> $(, $kind)*) -> Result<R, Exception>
                    + Send
                    + Sync
                    + 'static,
            {
                unsafe extern "system" fn $call<T: 'static, $($kind: Passed,)* R: Returned, G>(
                    raw: *mut sys::JNIEnv,
                    _class: sys::jclass,
                    handle: sys::jlong,
                    this: sys::jobject
                    $(, $value: $kind)*
                ) -> R
                where
                    G: for<'a> Fn(&'a T, Inside<'a> $(, $kind)*) -> Result<R, Exception>
                        + Send
                        + Sync
                        + 'static,
                {
                    // SAFETY: Java calls this as the native method that `add`
                    // registered, for an object of the class that holds a `T`.
                    unsafe {
                        run::<T, R>(raw, handle, this, |state, inside| {
                            (kept::<G>())(state, inside $(, $value)*)
                        })
                    }
                }
                self.add(body, name, descriptor, $call::<T, $($kind,)* R, G> as *mut c_void);
            }
        )*}
    };
}

methods! {
    method0 call0 ();
    method1 call1 (A1 a1);
    method2 call2 (A1 a1, A2 a2);
    method3 call3 (A1 a1, A2 a2, A3 a3);
    method4 call4 (A1 a1, A2 a2, A3 a3, A4 a4);
    method5 call5 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5);
    method6 call6 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6);
    method7 call7 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7);
    method8 call8 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8);
    method9 call9 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9);
    method10 call10 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10);
    method11 call11 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11);
    method12 call12 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11, A12 a12);
    method13 call13 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11, A12 a12, A13 a13);
    method14 call14 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11, A12 a12, A13 a13, A14 a14);
    method15 call15 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11, A12 a12, A13 a13, A14 a14, A15 a15);
    method16 call16 (A1 a1, A2 a2, A3 a3, A4 a4, A5 a5, A6 a6, A7 a7, A8 a8, A9 a9, A10 a10, A11 a11, A12 a12, A13 a13, A14 a14, A15 a15, A16 a16);
}

/// The most parameters that an override can take through [`Builder`].
pub const MOST_PARAMETERS: usize = 16;

static NEXT: AtomicU32 = AtomicU32::new(1);

/// The last word of a Rust type name, with only what a Java name may have.
fn word(name: &str) -> String {
    let plain = name.split('<').next().unwrap_or(name);
    let last = plain.rsplit("::").next().unwrap_or(plain);
    last.chars()
        .filter(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
        .collect()
}

impl<T: 'static> Builder<T> {
    /// A class below `above` that passes on the constructors with these
    /// descriptors. `results` says where a class above changed a result type.
    /// `open` has the methods that a class below `above` has to give a body,
    /// each as its name and its descriptor, such as `run()V`.
    ///
    /// # Safety
    /// `above` is a class with constructors of these descriptors that a class
    /// below it may call, and `results` is true of it.
    pub unsafe fn new(
        above: fn() -> &'static ClassSlot,
        constructors: &'static [&'static CStr],
        results: &'static Results,
        open: &'static [&'static CStr],
    ) -> Self {
        Self {
            above,
            constructors,
            results,
            methods: RefCell::new(Vec::new()),
            interfaces: RefCell::new(Vec::new()),
            open: RefCell::new(open.to_vec()),
            state: PhantomData,
        }
    }

    /// Has the class implement `interface` too. The class above need not
    /// have it. `open` has the methods that the interface and the ones above
    /// it declare without a body, as [`Builder::new`] takes them.
    ///
    /// Java refuses the class in [`Builder::define`] when `interface` is a
    /// class, or one that the class above cannot see.
    pub fn interface(&self, interface: fn() -> &'static ClassSlot, open: &'static [&'static CStr]) {
        let mut interfaces = self.interfaces.borrow_mut();
        let name = interface().name();
        if !interfaces.iter().any(|other| other().name() == name) {
            interfaces.push(interface);
            self.open.borrow_mut().extend(open);
        }
    }

    fn add<G: 'static>(
        &self,
        body: G,
        name: &'static CStr,
        descriptor: &'static CStr,
        call: *mut c_void,
    ) {
        const {
            assert!(
                size_of::<G>() == 0,
                "an override cannot capture a value. It gets the Rust value of the object as its first argument"
            )
        };
        // The value has no bytes and stays alive forever, as `kept` needs it.
        std::mem::forget(body);
        let mut methods = self.methods.borrow_mut();
        let parameters = |descriptor: &CStr| {
            let bytes = descriptor.to_bytes();
            bytes[..=bytes
                .iter()
                .position(|byte| *byte == b')')
                .expect("a method descriptor")]
                .to_vec()
        };
        let same = |entry: &Entry| {
            entry.name == name && parameters(entry.descriptor) == parameters(descriptor)
        };
        assert!(
            !methods.iter().any(same),
            "{}{} is overridden twice",
            name.to_string_lossy(),
            descriptor.to_string_lossy()
        );
        methods.push(Entry {
            name,
            descriptor,
            call,
        });
    }

    /// Writes the class and has Java load it.
    ///
    /// With `local`, the Rust value of an object stays on the thread that
    /// created the object. A call from another thread throws
    /// `IllegalStateException`.
    ///
    /// # Panics
    /// When Java refuses the class, for example because the device has the
    /// class above as a final one, or a method as a final one. And when a
    /// method is left without a body: an abstract one of a class above, or
    /// one of an interface that has no default body.
    pub fn define(self, env: Env<'_>, local: bool) -> Defined<T> {
        let above = (self.above)();
        let above_class = above.get(env);
        let above_name = above.name().to_bytes();
        let simple = above_name
            .rsplit(|byte| *byte == b'/')
            .next()
            .unwrap_or(above_name);
        let name = format!(
            "dev/rnkit/extend/{}_{}_{}",
            String::from_utf8_lossy(simple).replace('$', "_"),
            word(type_name::<T>()),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );

        let methods = self.methods.into_inner();
        let interfaces = self.interfaces.into_inner();
        // An interface can declare a method that a class above also has, with
        // another result type. The generated tables in `results` know the
        // classes above only, so Java is asked what all of them declare.
        let declared: Vec<Vec<Vec<u8>>> = if interfaces.is_empty() {
            Vec::new()
        } else {
            let classes: Vec<sys::jclass> = interfaces
                .iter()
                .map(|interface| interface().get(env))
                .collect();
            let described: Vec<CString> = methods
                .iter()
                .map(|entry| {
                    let descriptor = entry.descriptor.to_bytes();
                    let end = descriptor
                        .iter()
                        .position(|byte| *byte == b')')
                        .expect("a method descriptor");
                    CString::new([entry.name.to_bytes(), &descriptor[..=end]].concat())
                        .expect("a name has no NUL")
                })
                .collect();
            proxy::results(env, above_class, &classes, &described)
        };
        let mut descriptors: Vec<Vec<Vec<u8>>> = Vec::new();
        for (index, entry) in methods.iter().enumerate() {
            let descriptor = entry.descriptor.to_bytes();
            let end = descriptor
                .iter()
                .position(|byte| *byte == b')')
                .expect("a method descriptor")
                + 1;
            let (parameters, result) = descriptor.split_at(end);
            let mut all = vec![descriptor.to_vec()];
            if let Some(results) = self.results.find(entry.name, parameters) {
                // A Java compiler refuses a method whose result type is wider
                // than the one of the class above. So does this.
                assert!(
                    results
                        .first()
                        .is_some_and(|nearest| nearest.to_bytes() == result),
                    "{} declares {}{} with the result {}, and the override has {}",
                    above.name().to_string_lossy(),
                    entry.name.to_string_lossy(),
                    String::from_utf8_lossy(parameters),
                    results
                        .first()
                        .map_or_else(Default::default, |nearest| nearest.to_string_lossy()),
                    String::from_utf8_lossy(result)
                );
                for other in &results[1..] {
                    all.push([parameters, other.to_bytes()].concat());
                }
            }
            for other in declared.get(index).into_iter().flatten() {
                let other = [parameters, other.as_slice()].concat();
                if !all.contains(&other) {
                    all.push(other);
                }
            }
            descriptors.push(all);
        }
        let slices: Vec<Vec<&[u8]>> = descriptors
            .iter()
            .map(|all| all.iter().map(Vec::as_slice).collect())
            .collect();
        let overrides: Vec<shape::Override<'_>> = methods
            .iter()
            .zip(&slices)
            .map(|(entry, descriptors)| shape::Override {
                name: entry.name.to_bytes(),
                descriptors,
            })
            .collect();
        let constructors: Vec<&[u8]> = self.constructors.iter().map(|one| one.to_bytes()).collect();
        let added: Vec<&[u8]> = interfaces
            .iter()
            .map(|interface| interface().name().to_bytes())
            .collect();
        let shape = shape::Shape {
            name: name.as_bytes(),
            above: above_name,
            interfaces: &added,
            constructors: &constructors,
            methods: &overrides,
        };

        // A method that Rust gives a body is answered. For the others the
        // device says whether a class above or a default body answers.
        let open: Vec<CString> = self
            .open
            .into_inner()
            .into_iter()
            .filter(|open| {
                let open = open.to_bytes();
                !methods.iter().zip(&descriptors).any(|(entry, all)| {
                    open.strip_prefix(entry.name.to_bytes())
                        .is_some_and(|rest| all.iter().any(|descriptor| descriptor == rest))
                })
            })
            .map(CString::from)
            .collect();
        if !open.is_empty() {
            let classes: Vec<sys::jclass> = interfaces
                .iter()
                .map(|interface| interface().get(env))
                .collect();
            if let Some(method) = proxy::missing(env, above_class, &classes, &open) {
                panic!(
                    "a class in Rust below {} needs a body for `{method}`",
                    above.name().to_string_lossy()
                );
            }
        }
        let class = proxy::define(env, above_class, &name, &shape);
        let names: Vec<(CString, CString)> = methods
            .iter()
            .map(|entry| {
                (
                    CString::new(shape::native_name(entry.name.to_bytes()))
                        .expect("a name has no NUL"),
                    CString::new(shape::native_descriptor(entry.descriptor.to_bytes()))
                        .expect("a descriptor has no NUL"),
                )
            })
            .collect();
        let natives: Vec<sys::JNINativeMethod> = methods
            .iter()
            .zip(&names)
            .map(|(entry, (name, signature))| sys::JNINativeMethod {
                name: name.as_ptr().cast_mut(),
                signature: signature.as_ptr().cast_mut(),
                fnPtr: entry.call,
            })
            .collect();
        let field_kind = CString::new(shape::PEER).expect("a descriptor has no NUL");
        // SAFETY: `class` is the class that was just loaded. It declares a
        // native method for every entry, with the name and the descriptor
        // that `shape` gives it, and the field that holds the Rust value.
        let (class, field) = unsafe {
            let raw = env.as_raw();
            if !natives.is_empty() {
                jni!(
                    raw,
                    RegisterNatives,
                    class,
                    natives.as_ptr(),
                    natives.len() as sys::jint
                );
                proxy::check(env);
            }
            let field = jni!(
                raw,
                GetFieldID,
                class,
                c"rnkit".as_ptr(),
                field_kind.as_ptr()
            );
            proxy::check(env);
            let global = jni!(raw, NewGlobalRef, class);
            jni!(raw, DeleteLocalRef, class);
            assert!(!global.is_null(), "the Java VM is out of memory");
            (global, field)
        };
        let info: &'static Info = Box::leak(Box::new(Info {
            class,
            above: self.above,
            field,
            constructors: self
                .constructors
                .iter()
                .map(|descriptor| Constructor {
                    descriptor,
                    id: AtomicPtr::new(ptr::null_mut()),
                })
                .collect(),
            found: AtomicPtr::new(ptr::null_mut()),
            local,
            state: TypeId::of::<T>(),
            name: name.replace('/', "."),
        }));
        Defined {
            info,
            state: PhantomData,
        }
    }
}

/// A class that Rust wrote and Java loaded. Every object of it holds a `T`.
pub struct Defined<T: 'static> {
    info: &'static Info,
    state: PhantomData<fn() -> T>,
}

impl<T: 'static> Clone for Defined<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Defined<T> {}

impl<T: 'static> Defined<T> {
    /// The binary name of the class, such as `dev.rnkit.extend.View_Gauge_1`.
    pub fn name(&self) -> &'static str {
        &self.info.name
    }

    /// Whether the Rust value of an object stays on the thread that created the object.
    pub fn is_local(&self) -> bool {
        self.info.local
    }

    /// A new object that holds `state`, through the constructor at `index`
    /// of the list that the builder got.
    ///
    /// The last element of `args` is free. The holder of the Rust value goes there.
    ///
    /// # Safety
    /// `args` are the arguments of that constructor and one more element.
    /// `T` is `Send` and `Sync` unless the class is local.
    ///
    /// # Panics
    /// When the device does not have the constructor.
    pub unsafe fn construct<'env>(
        &self,
        env: Env<'env>,
        state: T,
        index: usize,
        args: &mut [sys::jvalue],
    ) -> Result<&'env Any, Exception> {
        let info = self.info;
        debug_assert_eq!(info.state, TypeId::of::<T>());
        let id = info.constructor(env, index);
        let value = if info.local {
            Storage::Local(rnkit_thread_bound::ThreadBound::new(state))
        } else {
            Storage::Shared(state)
        };
        let instance = Box::into_raw(Box::new(Instance {
            header: Header {
                class: info,
                drop: drop_instance::<T>,
            },
            value,
        }));
        let holder = match proxy::peer(env, instance as sys::jlong) {
            Ok(holder) => holder,
            Err(exception) => {
                // SAFETY: Java did not take the address, because there is no holder.
                drop(unsafe { Box::from_raw(instance) });
                return Err(exception);
            }
        };
        *args.last_mut().expect("an element for the holder") = sys::jvalue { l: holder };
        // SAFETY: The caller vouches for the arguments. From here on the
        // holder owns the Rust value, also when the constructor throws.
        let object = unsafe {
            let raw = env.as_raw();
            let object = jni!(raw, NewObjectA, info.class, id, args.as_ptr());
            jni!(raw, DeleteLocalRef, holder);
            object
        };
        match error::pending(env) {
            Some(exception) => Err(exception),
            // SAFETY: A constructor returns a new object when it does not throw.
            None => Ok(unsafe { Any::from_raw(object) }.expect("a new object")),
        }
    }

    /// The Rust value that `object` holds. `None` when the object is not of
    /// this class, or when the value belongs to another thread.
    pub fn state<'a>(&self, object: &'a Any) -> Option<State<'a, T>> {
        static HOLDER: ClassSlot = ClassSlot::new(c"java/util/concurrent/atomic/AtomicLong");
        static GET: Method = Method::new(|| &HOLDER, c"get", c"()J");
        let info = self.info;
        let env = object.env();
        let raw = env.as_raw();
        // SAFETY: The class is loaded and `object` is a live handle. The field
        // is read only from an object of the class that declares it, and it
        // holds an `AtomicLong` that is never null.
        let handle = unsafe {
            if jni!(raw, IsInstanceOf, object.as_raw(), info.class) == 0 {
                return None;
            }
            let holder = jni!(raw, GetObjectField, object.as_raw(), info.field);
            let handle = GET.call_long(env, Any::from_raw(holder)?, &[]);
            jni!(raw, DeleteLocalRef, holder);
            handle
        };
        // SAFETY: The address is zero or the instance that `construct` made
        // for this class. The object holds the holder, and the holder keeps
        // the value alive while Java reaches the object.
        unsafe { (handle as *const Instance<T>).as_ref()?.value.state() }
    }
}

/// An argument of an override that Java may pass as null.
///
/// # Safety
/// `raw` is null or a live handle to a `T`, for the frame of `'a`.
pub unsafe fn object<'a, T: crate::Reference>(raw: sys::jobject) -> Option<&'a T> {
    // SAFETY: Forwarded to the caller.
    unsafe { Any::from_raw(raw).map(|any| any.cast_unchecked()) }
}

/// An argument of an override that Java declares as never null.
///
/// # Safety
/// As for [`object`].
///
/// # Panics
/// When Java passed null against the declaration.
pub unsafe fn nonnull<'a, T: crate::Reference>(
    raw: sys::jobject,
    method: &CStr,
    index: usize,
) -> &'a T {
    // SAFETY: Forwarded to the caller.
    match unsafe { object(raw) } {
        Some(object) => object,
        None => panic!(
            "{} received null for parameter {index}, against its declaration",
            method.to_string_lossy()
        ),
    }
}

/// The result of an override, as JNI returns an object.
pub fn returned<T: crate::Reference>(object: Option<&T>) -> sys::jobject {
    object.map_or(ptr::null_mut(), |object| object.as_any().as_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_class_is_named_after_the_rust_type() {
        assert_eq!(word("counter::views::Gauge"), "Gauge");
        assert_eq!(word("alloc::vec::Vec<core::cell::Cell<i32>>"), "Vec");
        assert_eq!(word("(i32, i32)"), "i32i32");
    }

    #[test]
    fn the_nearest_class_says_which_results_a_method_has() {
        static ROOT: Results = Results {
            own: &[(c"clone", c"()", &[c"Ljava/lang/Object;"])],
            above: None,
        };
        static MIDDLE: Results = Results {
            own: &[(c"clone", c"()", &[c"Lpkg/Middle;", c"Ljava/lang/Object;"])],
            above: Some(&ROOT),
        };
        static LEAF: Results = Results {
            own: &[(c"get", c"(I)", &[c"Lpkg/Leaf;", c"Ljava/lang/Object;"])],
            above: Some(&MIDDLE),
        };
        let clone = LEAF.find(c"clone", b"()").unwrap();
        assert_eq!(clone, [c"Lpkg/Middle;", c"Ljava/lang/Object;"]);
        assert_eq!(LEAF.find(c"get", b"(I)").unwrap()[0], c"Lpkg/Leaf;");
        assert!(LEAF.find(c"get", b"()").is_none());
        assert!(ROOT.find(c"get", b"(I)").is_none());
    }
}
