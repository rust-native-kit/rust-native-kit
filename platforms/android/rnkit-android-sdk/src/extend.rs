//! Written by hand. The generator leaves this file alone.
//!
//! Classes in Rust below a class of the platform.
//!
//! Java has to load a class before it can make an object of it, so
//! [`extend`] writes one when the application asks: a class below the Java
//! class `S`, whose objects each hold one Rust value `T`. The methods that
//! Rust overrides reach a Rust function. Every other method stays the one of
//! the class above.
//!
//! ```ignore
//! struct Squares;
//!
//! // A `java.util.AbstractList` that Rust answers.
//! let class = extend::<AbstractList, Squares>(env, |class| {
//!     class.size(|_, _| 10);
//!     class.get(|_, this, index| {
//!         Integer::value_of_int(this.env(), index * index).map(|square| square.upcast())
//!     });
//! });
//! let list = class.new(env, Squares);
//! ```
//!
//! The class can have interfaces that the class above does not have:
//!
//! ```ignore
//! // A view that a list checks, as `android.widget.Checkable` says.
//! let class = extend_local::<View, Row>(env, |class| {
//!     let checkable = class.implement::<Checkable>();
//!     checkable.is_checked(|row, _| row.checked.get());
//!     checkable.set_checked(|row, this, checked| {
//!         row.checked.set(checked);
//!         this.refresh_drawable_state();
//!     });
//!     checkable.toggle(|row, this| {
//!         row.checked.set(!row.checked.get());
//!         this.refresh_drawable_state();
//!     });
//! });
//! ```
//!
//! The system makes some objects by itself from a name. For an activity, a
//! service, a receiver or a provider of the manifest, [`components`] has
//! Android ask Rust for the object. A view that a layout file names is still
//! a class of the application: make such a view in code and add it.
//!
//! [`components`]: crate::components
use rnkit_jni::{
    Env, Exception, Reference,
    extend::{Builder, Defined, Inside, Results, Wraps},
    sys,
};
use std::{
    any::{Any as Value, TypeId},
    collections::HashMap,
    ffi::CStr,
    marker::PhantomData,
    ops::Deref,
    sync::{OnceLock, PoisonError, RwLock},
};

/// A class of the platform that a class in Rust extends: one that is not
/// final and has a constructor for the classes below it.
///
/// # Safety
/// The generator implements the trait. `Overrides` takes bodies only for
/// methods that a class below `Self` overrides, with the descriptors of the
/// platform. `Above` and `Protected` call only members that an object of
/// `Self` has. `CONSTRUCTORS` are the descriptors of constructors of `Self`,
/// and `RESULTS` is true of `Self`. `ABSTRACT` has methods of the platform.
pub unsafe trait Extendable: Reference {
    /// The methods that a class below overrides. `S` is the class that Rust
    /// extends, `Self` or a class below it, and `T` the Rust value.
    type Overrides<S: Reference, T: 'static>: Wraps<Builder<T>>;
    /// The methods of the class itself, as `super` calls them in Java.
    type Above<'a>: Wraps<Inside<'a>>;
    /// The protected members.
    type Protected<'a>: Wraps<Inside<'a>>;
    /// The constructors, in the order in which [`Subclass`] numbers them.
    #[doc(hidden)]
    const CONSTRUCTORS: &'static [&'static CStr];
    /// Where the class or one above it changed the result type of a method.
    #[doc(hidden)]
    const RESULTS: &'static Results;
    /// The methods that a class below has to give a body: the ones that the
    /// class and the types above it leave without one. Each is its name and
    /// its descriptor, such as `run()V`.
    #[doc(hidden)]
    const ABSTRACT: &'static [&'static CStr];
}

/// An interface of the platform, as one that a class in Rust has besides the
/// interfaces of the class above it.
///
/// # Safety
/// The generator implements the trait, for interfaces only. `Overrides`
/// takes bodies only for methods of `Self` and of the interfaces above it,
/// with the descriptors of the platform.
pub unsafe trait Implementable: Reference {
    /// The methods that a class in Rust gives a body. `S` is the class that
    /// Rust extends and `T` the Rust value.
    type Overrides<S: Reference, T: 'static>: Wraps<Builder<T>>;
    /// The methods that the interface and the ones above it leave without a
    /// body, as `Extendable::ABSTRACT` has them.
    #[doc(hidden)]
    const ABSTRACT: &'static [&'static CStr];
}

impl<S: Reference, T: 'static> crate::java::lang::Object_Overrides<S, T> {
    /// Has the class implement the interface `I` too, and gives the type
    /// that takes the bodies of its methods.
    ///
    /// A method that `I` declares without a body needs one, unless a class
    /// above has the method already. Defining the class panics otherwise. A
    /// method with a default body can be left out.
    ///
    /// The methods of an interface that the class above implements are
    /// already among the ones of the class: `class.get_count(..)` for an
    /// adapter, not `class.implement::<Adapter>().get_count(..)`.
    pub fn implement<I: Implementable>(&self) -> &I::Overrides<S, T> {
        self.0.interface(I::class, I::ABSTRACT);
        Wraps::wrap(&self.0)
    }
}

/// A class that Rust wrote below the class `S` of the platform. Every object
/// of it holds a `T`.
///
/// The functions that make an object are the constructors of `S` under the
/// names they have on `S`, such as `new`, with the Rust value as one more
/// argument. They are behind the feature of the package of `S`.
pub struct Subclass<S, T: 'static> {
    defined: Defined<T>,
    above: PhantomData<fn() -> S>,
}

impl<S, T: 'static> Clone for Subclass<S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S, T: 'static> Copy for Subclass<S, T> {}

impl<S: Extendable, T: 'static> Subclass<S, T> {
    /// The name that Java has for the class, such as `dev.rnkit.extend.View_Gauge_1`.
    pub fn name(&self) -> &'static str {
        self.defined.name()
    }

    /// The Rust value that `object` holds. `None` when the object is not of
    /// this class, and when the value belongs to another thread.
    pub fn state<'a>(&self, object: &'a impl Reference) -> Option<rnkit_jni::extend::State<'a, T>> {
        self.defined.state(object.as_any())
    }

    /// A new object through the constructor at `index` of the list of `S`.
    ///
    /// # Safety
    /// `args` are the arguments of that constructor and one more element.
    #[doc(hidden)]
    pub unsafe fn construct<'env>(
        &self,
        env: Env<'env>,
        state: T,
        index: usize,
        args: &mut [sys::jvalue],
    ) -> Result<&'env S, Exception> {
        // SAFETY: The caller vouches for the arguments. `extend` took a value
        // that every thread may use, and `extend_local` made the class local.
        // The new object is of a class below `S`.
        unsafe {
            self.defined
                .construct(env, state, index, args)
                .map(|object| object.cast_unchecked())
        }
    }
}

/// The object inside a method that Rust overrides: the object as an `S`,
/// and with it what only a class below `S` reaches.
pub struct This<'a, S> {
    inside: Inside<'a>,
    class: PhantomData<&'a S>,
}

impl<'a, S: Reference> This<'a, S> {
    /// # Safety
    /// The object of `inside` is an `S`.
    #[doc(hidden)]
    pub unsafe fn new(inside: Inside<'a>) -> Self {
        Self {
            inside,
            class: PhantomData,
        }
    }

    /// The object, for as long as the call from Java lasts.
    pub fn object(&self) -> &'a S {
        // SAFETY: `new` was told that the object is an `S`.
        unsafe { self.inside.object().cast_unchecked() }
    }
}

impl<'a, S: Extendable> This<'a, S> {
    /// What `super` is in Java: the methods of the class above the class
    /// that Rust wrote. `this.above().on_draw(canvas)` is `super.onDraw(canvas)`.
    pub fn above(&self) -> &S::Above<'a> {
        Wraps::wrap(&self.inside)
    }

    /// The protected members, which Java lets only a class below reach.
    pub fn protected(&self) -> &S::Protected<'a> {
        Wraps::wrap(&self.inside)
    }
}

impl<S: Reference> Deref for This<'_, S> {
    type Target = S;

    fn deref(&self) -> &S {
        self.object()
    }
}

/// The class that was defined for a class above, a Rust value and a thread rule.
type Key = (TypeId, TypeId, bool);

static CLASSES: OnceLock<RwLock<HashMap<Key, Box<dyn Value + Send + Sync>>>> = OnceLock::new();

fn class<S: Extendable, T: 'static>(
    env: Env<'_>,
    local: bool,
    define: impl FnOnce(&S::Overrides<S, T>),
) -> Subclass<S, T> {
    let key = (TypeId::of::<S>(), TypeId::of::<T>(), local);
    let classes = CLASSES.get_or_init(RwLock::default);
    let known = |value: &Box<dyn Value + Send + Sync>| -> Defined<T> {
        *value
            .downcast_ref::<Defined<T>>()
            .expect("the class that was defined for this key")
    };
    let found = classes
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
        .map(known);
    let defined = match found {
        Some(defined) => defined,
        None => {
            // Java loads the class here, so no lock is held. When two threads
            // come first at once, each defines a class and one of them stays.
            // SAFETY: `Extendable` vouches for the class above, its
            // constructors and its result types.
            let builder =
                unsafe { Builder::<T>::new(S::class, S::CONSTRUCTORS, S::RESULTS, S::ABSTRACT) };
            define(Wraps::wrap(&builder));
            let defined = builder.define(env, local);
            let mut classes = classes.write().unwrap_or_else(PoisonError::into_inner);
            known(classes.entry(key).or_insert_with(|| Box::new(defined)))
        }
    };
    Subclass {
        defined,
        above: PhantomData,
    }
}

/// The class of the Rust value `T` below the Java class `S`.
///
/// The first call writes the class: `define` says which methods Rust
/// overrides, each with a function or a closure that captures nothing. What
/// a method needs is in the Rust value, which it gets first. Later calls for
/// the same `S` and `T` give the same class and do not run `define`.
///
/// Java calls the methods on any thread, and drops the Rust value on the
/// thread that collects the object. [`extend_local`] takes a value that must
/// stay on one thread.
///
/// # Panics
/// When Java refuses the class. A device can have a method as final that
/// the platform this crate was generated from has as open. And when a method
/// is left without a body: an abstract one of a class above, or one of an
/// interface that the class implements.
pub fn extend<S: Extendable, T: Send + Sync + 'static>(
    env: Env<'_>,
    define: impl FnOnce(&S::Overrides<S, T>),
) -> Subclass<S, T> {
    class(env, false, define)
}

/// As [`extend`], for a Rust value that stays on the thread that makes the
/// object, such as the main thread of an application.
///
/// A call of an overridden method on another thread throws
/// `IllegalStateException` in Java. When Java collects the object on another
/// thread, the value is dropped later, on its own thread.
pub fn extend_local<S: Extendable, T: 'static>(
    env: Env<'_>,
    define: impl FnOnce(&S::Overrides<S, T>),
) -> Subclass<S, T> {
    class(env, true, define)
}
