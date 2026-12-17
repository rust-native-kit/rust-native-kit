//! Optional JNI bindings for public AndroidX Core 1.18.0 and Material
//! 1.13.0 APIs. Include the matching artifact in the host. The Android
//! platform SDK itself does not depend on either library.
#![allow(
    clippy::all,
    deprecated,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    rustdoc::all
)]

pub use rnkit_android_sdk::{android, dalvik, java, javax, org};

#[rustfmt::skip]
pub mod androidx;
#[rustfmt::skip]
pub mod com;

// Reference types used by library method signatures, without third-party methods.
#[rustfmt::skip]
pub mod kotlinx;

#[cfg(feature = "extend")]
pub use rnkit_android_sdk::{Extendable, Implementable, This};

/// A subclass of a public library class with constructors generated here.
/// Underlying state and method registration use the SDK's shared class cache.
#[cfg(feature = "extend")]
pub struct Subclass<S, T: 'static>(rnkit_android_sdk::Subclass<S, T>);

#[cfg(feature = "extend")]
impl<S, T: 'static> Copy for Subclass<S, T> {}

#[cfg(feature = "extend")]
impl<S, T: 'static> Clone for Subclass<S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

#[cfg(feature = "extend")]
impl<S, T: 'static> core::ops::Deref for Subclass<S, T> {
    type Target = rnkit_android_sdk::Subclass<S, T>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Define once per (class, state type). The state may be called and dropped
/// from any JVM thread. See also [rnkit_android_sdk::extend].
#[cfg(feature = "extend")]
pub fn extend<S: Extendable, T: Send + Sync + 'static>(
    env: rnkit_jni::Env<'_>,
    define: impl FnOnce(&S::Overrides<S, T>),
) -> Subclass<S, T> {
    Subclass(rnkit_android_sdk::extend(env, define))
}

/// Define a class whose state may only be accessed from the creating thread.
#[cfg(feature = "extend")]
pub fn extend_local<S: Extendable, T: 'static>(
    env: rnkit_jni::Env<'_>,
    define: impl FnOnce(&S::Overrides<S, T>),
) -> Subclass<S, T> {
    Subclass(rnkit_android_sdk::extend_local(env, define))
}
