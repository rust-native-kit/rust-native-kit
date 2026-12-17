//! Java objects through JNI.
//!
//! A reference `&T` is the JNI handle itself. `T` is a zero-sized marker and the
//! address held by the reference is the `jobject`. A handle stays valid until the
//! native frame that produced it returns, so every handle borrows from an [`Env`].
//! Keep an object across frames or threads with [`Global`].
//!
//! Generated bindings cache every class and member ID after the first use. A call
//! costs one thread-local read, one atomic load and the JNI call itself.
pub use jni_sys as sys;

/// Calls a function of the JNI function table.
macro_rules! jni {
    ($env:expr, $name:ident $(, $argument:expr)* $(,)?) => {{
        let env: *mut $crate::sys::JNIEnv = $env;
        ((**env).$name.unwrap_unchecked())(env $(, $argument)*)
    }};
}

mod arg;
mod array;
mod class;
mod env;
mod error;
pub mod extend;
#[cfg(all(unix, feature = "invocation"))]
pub mod jvm;
mod member;
mod object;
#[cfg(target_os = "android")]
pub mod output;
pub mod proxy;
pub mod string;

pub use arg::{Arg, Held, NotNull, Null, Raw, Temp};
pub use array::{ObjectArray, Primitive, PrimitiveArray};
pub use class::{ClassSlot, set_class_loader};
pub use env::{Env, Fallback, attach, enter, init};
pub use error::{Exception, catch};
pub use member::{Field, Method, value};
pub use object::{Any, Extends, Global, Reference};
pub use proxy::Lambda;

/// What generated bindings import. The names cannot collide with a Java class in the same module.
#[doc(hidden)]
pub mod bind {
    pub use crate::{
        Any, Arg, ClassSlot, Env, Extends, Field, Held, Lambda, Method, NotNull, ObjectArray,
        PrimitiveArray, Reference, extend,
        proxy::{self, Call, Selector, handle},
        sys, value,
    };
    pub use core::ffi::CStr;
    pub use core::fmt;
    pub use core::marker::PhantomData;
    pub use core::ops::Deref;
    pub type Opt<T> = Option<T>;
    pub type Res<T> = Result<T, crate::Exception>;
}
