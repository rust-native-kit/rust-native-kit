//! Classes are looked up once and kept as global references.
use crate::{env::Env, error, object::Any, object::Global, sys};
use std::{
    ffi::CStr,
    ptr,
    sync::{
        OnceLock,
        atomic::{AtomicPtr, Ordering},
    },
};

/// A Java class by name, with its `jclass` cached after the first lookup.
pub struct ClassSlot {
    name: &'static CStr,
    class: AtomicPtr<sys::_jobject>,
}

struct Loader {
    loader: Global<Any>,
    for_name: sys::jmethodID,
}

// SAFETY: Method IDs are valid on every thread while their class is loaded.
unsafe impl Send for Loader {}
// SAFETY: As above.
unsafe impl Sync for Loader {}

static LOADER: OnceLock<Loader> = OnceLock::new();
static JAVA_CLASS: ClassSlot = ClassSlot::new(c"java/lang/Class");
static CLASS_LOADER: ClassSlot = ClassSlot::new(c"java/lang/ClassLoader");

/// Sets the loader for classes of the application.
///
/// `FindClass` sees only platform classes on a thread that the application did
/// not start from Java. The first call wins.
pub fn set_class_loader(loader: &Any) {
    if LOADER.get().is_some() {
        return;
    }
    let env = loader.env();
    let raw = env.as_raw();
    let class = CLASS_LOADER.get(env);
    // SAFETY: Both handles are live. The public safe entry point also
    // accepts Any, so verify it before using it as a ClassLoader.
    let valid = unsafe { jni!(raw, IsInstanceOf, loader.as_raw(), class) } != 0;
    assert!(valid, "expected a java.lang.ClassLoader");
    LOADER.get_or_init(|| {
        let class = JAVA_CLASS.get(env);
        // SAFETY: This static Class.forName overload exists on every supported VM.
        let for_name = unsafe {
            jni!(
                raw,
                GetStaticMethodID,
                class,
                c"forName".as_ptr(),
                c"(Ljava/lang/String;ZLjava/lang/ClassLoader;)Ljava/lang/Class;".as_ptr()
            )
        };
        assert!(!for_name.is_null(), "missing Class.forName");
        Loader {
            loader: Global::new(loader),
            for_name,
        }
    });
}

impl ClassSlot {
    pub const fn new(name: &'static CStr) -> Self {
        Self {
            name,
            class: AtomicPtr::new(ptr::null_mut()),
        }
    }

    /// The internal name, such as `android/view/View`.
    pub fn name(&self) -> &'static CStr {
        self.name
    }

    /// `None` when the running VM does not have the class.
    pub fn find(&'static self, env: Env<'_>) -> Option<sys::jclass> {
        let class = self.class.load(Ordering::Acquire);
        if !class.is_null() {
            return Some(class);
        }
        self.load(env)
    }

    /// # Panics
    /// When the running VM does not have the class.
    pub fn get(&'static self, env: Env<'_>) -> sys::jclass {
        self.find(env).unwrap_or_else(|| {
            panic!(
                "class {} does not exist on this device",
                self.name.to_string_lossy()
            )
        })
    }

    #[cold]
    fn load(&'static self, env: Env<'_>) -> Option<sys::jclass> {
        let raw = env.as_raw();
        // SAFETY: The name is a NUL terminated internal class name.
        let mut local = unsafe { jni!(raw, FindClass, self.name.as_ptr()) };
        if local.is_null() {
            error::clear(env);
            local = self.load_with_loader(env)?;
        }
        // SAFETY: `local` is a live local reference to the class.
        let global = unsafe {
            let global = jni!(raw, NewGlobalRef, local);
            jni!(raw, DeleteLocalRef, local);
            global
        };
        assert!(!global.is_null(), "the Java VM is out of memory");
        match self.class.compare_exchange(
            ptr::null_mut(),
            global,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => Some(global),
            Err(winner) => {
                // SAFETY: Another thread stored its reference first. Ours is unused.
                unsafe { jni!(raw, DeleteGlobalRef, global) };
                Some(winner)
            }
        }
    }

    fn load_with_loader(&self, env: Env<'_>) -> Option<sys::jclass> {
        let loader = LOADER.get()?;
        let raw = env.as_raw();
        let name = self.name.to_string_lossy().replace('/', ".");
        let name = crate::string::new(env, &name);
        // Class.forName also handles object array descriptors. Do not initialize
        // a class just because a binding probes its availability.
        let java_class = JAVA_CLASS.get(env);
        // SAFETY: The method belongs to Class and all three arguments have
        // the types of the cached method descriptor.
        let class = unsafe {
            jni!(
                raw,
                CallStaticObjectMethodA,
                java_class,
                loader.for_name,
                [
                    sys::jvalue { l: name.as_raw() },
                    sys::jvalue { z: 0 },
                    sys::jvalue {
                        l: loader.loader.as_raw()
                    },
                ]
                .as_ptr()
            )
        };
        // SAFETY: The temporary string is not used after the call.
        unsafe { jni!(raw, DeleteLocalRef, name.as_raw()) };
        if class.is_null() {
            error::clear(env);
            return None;
        }
        Some(class)
    }
}
