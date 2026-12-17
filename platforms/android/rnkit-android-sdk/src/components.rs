//! Written by hand. The generator leaves this file alone.
//!
//! The components of the manifest, made by Rust.
//!
//! Android makes an activity, a service, a receiver or a provider itself,
//! from the name in the manifest. A class that Rust writes while the
//! application runs has no name that Android could load. So Android is told
//! to ask first: the manifest names `dev.rnkit.Components` as the factory of
//! the components, and that class asks the Rust library of the application.
//!
//! ```xml
//! <application android:appComponentFactory="dev.rnkit.Components">
//!     <meta-data android:name="dev.rnkit.library" android:value="app" />
//!     <activity android:name="app.Main" android:exported="true"> ... </activity>
//! </application>
//! ```
//!
//! ```ignore
//! struct Main;
//!
//! fn main(env: Env<'_>) -> Subclass<Activity, Main> {
//!     extend_local::<Activity, Main>(env, |class| {
//!         class.on_create_bundle(|_, this, saved| {
//!             this.above().on_create_bundle(saved);
//!             let text = TextView::new_context(this.env(), this.object());
//!             text.set_text_char_sequence("Rust made this activity");
//!             this.set_content_view_view(text);
//!         });
//!     })
//! }
//!
//! rnkit_android_sdk::components! {
//!     "app.Main" => |env| main(env).new(env, Main),
//! }
//! ```
//!
//! No class `app.Main` exists. `libapp.so` answers the name. The file
//! `java/dev/rnkit/Components.java` of this crate goes into the application as
//! it is, and is the only Java of such an application. A name that Rust does
//! not list is a class of the application, as without the factory.
//!
//! Android has the factory from API level 28 on, and calls it on the main
//! thread. Android makes the `Application` object before it can read the
//! name of the library, so that object stays a class of the application.
use rnkit_jni::{Any, Env, Reference, enter, string};
use std::ptr;

#[doc(hidden)]
pub use rnkit_jni::sys;

/// Answers `dev.rnkit.Components.create(String)`: the object that `make` gives
/// for the name, or null when it gives none.
///
/// # Safety
/// `env` is the environment that Java passed to the native method running
/// now, and `name` a `java.lang.String` of that call or null.
#[doc(hidden)]
pub unsafe fn create(
    env: *mut sys::JNIEnv,
    name: sys::jstring,
    make: impl for<'env> FnOnce(Env<'env>, &str) -> Option<&'env Any>,
) -> sys::jobject {
    // SAFETY: Forwarded to the caller. The object stays a local reference of
    // the native call, which Java takes as the result.
    unsafe {
        enter(env, |env| {
            let name = Any::from_raw(name)
                .map(|name| string::read(env, name))
                .unwrap_or_default();
            make(env, &name).map_or(ptr::null_mut(), Any::as_raw)
        })
    }
}

/// The object that one line of [`components!`](crate::components) makes, as
/// Java takes it.
#[doc(hidden)]
pub fn made<'env, R: Reference + 'env>(
    env: Env<'env>,
    make: impl FnOnce(Env<'env>) -> &'env R,
) -> &'env Any {
    make(env).as_any()
}

/// Names the function of Rust that makes each component of the manifest.
///
/// A line is the name as the manifest has it and a function from the
/// environment to the new object. A line can have attributes, such as `cfg`.
/// The macro defines the native method of `dev.rnkit.Components`, so an
/// application uses it once, in the crate that becomes its library. A name
/// that is not listed stays a class of the application.
///
/// Android calls the function on the main thread, once for every object it
/// needs: for an Activity again after a rotation.
#[macro_export]
macro_rules! components {
    ($($(#[$rule:meta])* $name:literal => $make:expr),* $(,)?) => {
        /// Android asks here, through `dev.rnkit.Components`, for every component it creates.
        ///
        /// # Safety
        /// Java calls this as the native method `Components.create(String)`.
        #[unsafe(no_mangle)]
        pub unsafe extern "system" fn Java_dev_rnkit_Components_create(
            env: *mut $crate::components::sys::JNIEnv,
            _class: $crate::components::sys::jclass,
            name: $crate::components::sys::jstring,
        ) -> $crate::components::sys::jobject {
            // SAFETY: Java passed the environment of this call and a string.
            unsafe {
                $crate::components::create(env, name, |env, name| match name {
                    $($(#[$rule])* $name => Some($crate::components::made(env, $make)),)*
                    _ => None,
                })
            }
        }
    };
}
