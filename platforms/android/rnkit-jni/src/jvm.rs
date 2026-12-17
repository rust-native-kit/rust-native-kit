//! Starts a Java VM inside this process. Android starts its own VM, so this
//! serves desktop tools and tests that run generated bindings on the host.
use crate::{env, sys};
use std::{
    ffi::{CString, c_char, c_int, c_void},
    path::{Path, PathBuf},
    process::Command,
    ptr,
    sync::OnceLock,
};

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

const RTLD_NOW: c_int = 2;
const RTLD_GLOBAL: c_int = if cfg!(target_vendor = "apple") {
    8
} else {
    0x100
};

type Create =
    unsafe extern "system" fn(*mut *mut sys::JavaVM, *mut *mut c_void, *mut c_void) -> sys::jint;

fn library_in(home: &Path) -> Option<PathBuf> {
    [
        "lib/server/libjvm.dylib",
        "lib/server/libjvm.so",
        "jre/lib/server/libjvm.dylib",
        "jre/lib/amd64/server/libjvm.so",
    ]
    .iter()
    .map(|relative| home.join(relative))
    .find(|path| path.exists())
}

/// `RNKIT_LIBJVM`, then `JAVA_HOME`, then the JDK that macOS or Homebrew reports.
pub fn find_library() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("RNKIT_LIBJVM") {
        return Some(path.into());
    }
    let mut homes: Vec<PathBuf> = std::env::var_os("JAVA_HOME")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    if let Ok(output) = Command::new("/usr/libexec/java_home").output()
        && output.status.success()
    {
        homes.push(String::from_utf8_lossy(&output.stdout).trim().into());
    }
    for prefix in ["/opt/homebrew/opt", "/usr/local/opt"] {
        for formula in ["openjdk", "openjdk@21", "openjdk@17", "openjdk@11"] {
            homes.push(format!("{prefix}/{formula}/libexec/openjdk.jdk/Contents/Home").into());
        }
    }
    homes.push("/usr/lib/jvm/default-java".into());
    homes.iter().find_map(|home| library_in(home))
}

static STARTED: OnceLock<Result<(), String>> = OnceLock::new();

/// Starts the VM once. Later calls return the first result and ignore `options`.
///
/// `options` are VM options such as `-Djava.class.path=classes` or `-Xcheck:jni`.
pub fn start(options: &[&str]) -> Result<(), String> {
    STARTED.get_or_init(|| create(options)).clone()
}

fn create(options: &[&str]) -> Result<(), String> {
    let library =
        find_library().ok_or("no Java VM library was found. Set JAVA_HOME or RNKIT_LIBJVM")?;
    let path =
        CString::new(library.to_string_lossy().as_bytes()).map_err(|error| error.to_string())?;
    // SAFETY: Both strings are NUL terminated. The library stays loaded for the life of the process.
    let create = unsafe {
        let handle = dlopen(path.as_ptr(), RTLD_NOW | RTLD_GLOBAL);
        if handle.is_null() {
            return Err(format!("cannot load {}", library.display()));
        }
        dlsym(handle, c"JNI_CreateJavaVM".as_ptr())
    };
    if create.is_null() {
        return Err(format!("{} has no JNI_CreateJavaVM", library.display()));
    }
    // SAFETY: The symbol is the documented entry point with this signature.
    let create: Create = unsafe { std::mem::transmute(create) };
    let strings = options
        .iter()
        .map(|option| CString::new(*option).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut options: Vec<sys::JavaVMOption> = strings
        .iter()
        .map(|option| sys::JavaVMOption {
            optionString: option.as_ptr().cast_mut(),
            extraInfo: ptr::null_mut(),
        })
        .collect();
    let mut arguments = sys::JavaVMInitArgs {
        version: sys::JNI_VERSION_1_8,
        nOptions: options.len() as sys::jint,
        options: options.as_mut_ptr(),
        ignoreUnrecognized: sys::JNI_FALSE,
    };
    let mut vm = ptr::null_mut();
    let mut environment = ptr::null_mut();
    // SAFETY: The out pointers are valid, and the arguments outlive the call.
    let status = unsafe {
        create(
            &mut vm,
            &mut environment,
            ptr::from_mut(&mut arguments).cast(),
        )
    };
    if status != sys::JNI_OK {
        return Err(format!("JNI_CreateJavaVM failed with {status}"));
    }
    // SAFETY: `vm` is the VM that was just created in this process.
    unsafe { env::init(vm) };
    Ok(())
}
