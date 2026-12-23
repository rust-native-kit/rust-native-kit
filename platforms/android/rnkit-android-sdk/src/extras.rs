//! Written by hand. The generator leaves this file alone.
use crate::java::lang::{CharSequence, Object, String as JavaString};
pub use rnkit_jni::proxy::ListenerScope;
use rnkit_jni::{
    Any, Arg, Env, Extends, Field, ObjectArray, Primitive, PrimitiveArray, Reference, string,
};
use std::sync::atomic::{AtomicI32, Ordering};

// SAFETY: Every Java array is an object.
unsafe impl<P: Primitive> Extends<Object> for PrimitiveArray<P> {}
// SAFETY: As above.
unsafe impl<T: Reference> Extends<Object> for ObjectArray<T> {}

#[cfg(all(feature = "android-content", feature = "java-lang"))]
impl crate::android::content::Context {
    /// Register the application loader for JNI callbacks and native threads.
    /// Holds the ClassLoader, never the Activity. Repeated calls are harmless.
    pub fn register_class_loader(&self) {
        if let Some(loader) = self.get_class_loader() {
            rnkit_jni::set_class_loader(loader.as_any());
        }
    }
}

#[cfg(all(feature = "android-os", target_os = "android"))]
impl crate::android::os::ParcelFileDescriptor {
    /// Take the open file out of it, to read or write it with Rust.
    pub fn into_file(&self) -> Option<std::fs::File> {
        use std::os::fd::FromRawFd;
        let descriptor = self.detach_fd();
        // SAFETY: `detachFd` gives the descriptor away and closes the object.
        // A second call throws and never comes this far.
        (descriptor >= 0).then(|| unsafe { std::fs::File::from_raw_fd(descriptor) })
    }
}

impl JavaString {
    /// Creates a Java string from Rust text.
    pub fn from_rust<'env>(env: Env<'env>, text: &str) -> &'env Self {
        // SAFETY: `string::new` returns a `java.lang.String`.
        unsafe { string::new(env, text).cast_unchecked() }
    }

    /// Copies the text. An unpaired surrogate becomes U+FFFD.
    pub fn to_rust(&self) -> String {
        let any: &Any = self.as_any();
        // SAFETY: The handle is a `java.lang.String`.
        unsafe { string::read(any.env(), any) }
    }
}

/// Rust text is accepted wherever Java takes a string. The string lives for the call.
macro_rules! text_argument {
    ($($java:ty),*) => {$(
        // SAFETY: java.lang.String implements each listed supertype and is non-null.
        unsafe impl Arg<$java> for &str {
            type Held<'env> = string::Temp<'env>;
            fn hold<'env>(self, env: Env<'env>) -> string::Temp<'env> {
                string::temp(env, self)
            }
        }
        // SAFETY: java.lang.String implements each listed supertype and is non-null.
        unsafe impl Arg<$java> for &String {
            type Held<'env> = string::Temp<'env>;
            fn hold<'env>(self, env: Env<'env>) -> string::Temp<'env> {
                string::temp(env, self)
            }
        }
    )*};
}
text_argument!(JavaString, CharSequence, Object);

/// `Build.VERSION.SDK_INT` of the running device. Compare it before calling a
/// member that a later level added.
pub fn api_level(env: Env<'_>) -> i32 {
    static LEVEL: AtomicI32 = AtomicI32::new(0);
    static SDK_INT: Field = Field::new(version, c"SDK_INT", c"I");
    fn version() -> &'static rnkit_jni::ClassSlot {
        static CLASS: rnkit_jni::ClassSlot = rnkit_jni::ClassSlot::new(c"android/os/Build$VERSION");
        &CLASS
    }
    let known = LEVEL.load(Ordering::Relaxed);
    if known != 0 {
        return known;
    }
    // SAFETY: `SDK_INT` is a static `int` field of `android.os.Build.VERSION`.
    let level = unsafe { SDK_INT.static_get_int(env) };
    LEVEL.store(level, Ordering::Relaxed);
    level
}

/// The running major and minor SDK level. Devices before 36 have no
/// SDK_INT_FULL field. Never resolve that field or Build.getMinorSdkVersion
/// on them. After the first read no further JNI operations are needed.
#[cfg(feature = "android-os")]
pub fn api_version(env: Env<'_>) -> (i32, i32) {
    use crate::android::os::{Build, Build_VERSION};
    static MINOR: AtomicI32 = AtomicI32::new(-1);
    let major = api_level(env);
    if major < 36 {
        return (major, 0);
    }
    let mut minor = MINOR.load(Ordering::Relaxed);
    if minor < 0 {
        minor = Build::get_minor_sdk_version(env, Build_VERSION::sdk_int_full(env));
        MINOR.store(minor, Ordering::Relaxed);
    }
    (major, minor)
}

/// Only resolve the class and its members inside the closure. Compare both
/// components of the SDK version. A removal is an exclusive upper bound,
/// e.g. `with_api_range(env, (23, 0)..(37, 0), || ...)`.
#[cfg(feature = "android-os")]
pub fn with_api_range<T>(
    env: Env<'_>,
    supported: impl std::ops::RangeBounds<(i32, i32)>,
    call: impl FnOnce() -> T,
) -> Option<T> {
    supported.contains(&api_version(env)).then(call)
}

/// The requested API level is above the device's SDK_INT.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct UnsupportedApi {
    pub required: i32,
    pub actual: i32,
}

impl std::fmt::Display for UnsupportedApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Android API {} required, device is API {}",
            self.required, self.actual
        )
    }
}
impl std::error::Error for UnsupportedApi {}

/// Do not resolve a class or member until its API level is available.
/// Put the entire operation inside the closure, including class lookups.
/// Exceptions and permission failures from supported calls propagate as usual.
/// SDK extensions and vendor features require their own capability checks.
pub fn with_api<T>(
    env: Env<'_>,
    required: i32,
    call: impl FnOnce() -> T,
) -> Result<T, UnsupportedApi> {
    at_level(api_level(env), required, call)
}

fn at_level<T>(actual: i32, required: i32, call: impl FnOnce() -> T) -> Result<T, UnsupportedApi> {
    if actual < required {
        Err(UnsupportedApi { required, actual })
    } else {
        Ok(call())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsupported_members_are_never_resolved() {
        for level in 26..30 {
            assert_eq!(
                at_level(level, 30, || panic!("resolved too early")),
                Err::<(), _>(UnsupportedApi {
                    required: 30,
                    actual: level
                })
            );
        }
        assert_eq!(at_level(30, 30, || 7), Ok(7));
        assert_eq!(
            at_level(36, 34, || Err::<(), _>("permission denied")),
            Ok(Err("permission denied"))
        );
    }
}
