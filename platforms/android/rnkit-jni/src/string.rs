//! Conversion between Rust strings and `java.lang.String`.
use crate::{
    class::ClassSlot,
    env::Env,
    error,
    member::Method,
    object::{Any, Reference},
    sys,
};

pub use crate::arg::Temp;

/// A Java string holds UTF-16. Short text is converted on the stack.
const STACK: usize = 128;

fn utf16<R>(text: &str, with: impl FnOnce(&[u16]) -> R) -> R {
    // A UTF-16 unit count never exceeds the UTF-8 byte count.
    if text.len() <= STACK {
        let mut buffer = [0u16; STACK];
        let mut length = 0;
        for unit in text.encode_utf16() {
            buffer[length] = unit;
            length += 1;
        }
        with(&buffer[..length])
    } else {
        with(&text.encode_utf16().collect::<Vec<_>>())
    }
}

/// Creates a `java.lang.String`.
pub fn new<'env>(env: Env<'env>, text: &str) -> &'env Any {
    let raw = utf16(text, |units| {
        let length = sys::jsize::try_from(units.len()).expect("string too long for Java");
        // SAFETY: The pointer and the length describe `units`.
        unsafe { jni!(env.as_raw(), NewString, units.as_ptr(), length) }
    });
    // SAFETY: The new string is a local handle of the current frame.
    unsafe { Any::from_raw(raw) }.expect("the Java VM is out of memory")
}

/// A `java.lang.String` that is released when the value drops.
pub fn temp<'env>(env: Env<'env>, text: &str) -> Temp<'env> {
    // SAFETY: The string was created here and nothing else holds it.
    unsafe { Temp::new(env, new(env, text).as_raw()) }
}

/// Copies the text of a `java.lang.String`. Unpaired surrogates become U+FFFD.
///
/// # Safety
/// `string` is an instance of `java.lang.String`.
pub unsafe fn read(env: Env<'_>, string: &Any) -> String {
    let raw = env.as_raw();
    // SAFETY: The caller passed a string.
    let length = unsafe { jni!(raw, GetStringLength, string.as_raw()) };
    let count = usize::try_from(length).unwrap_or(0);
    let mut stack = [0u16; STACK];
    let mut heap = Vec::new();
    let units = if count <= STACK {
        &mut stack[..count]
    } else {
        heap.resize(count, 0);
        &mut heap[..]
    };
    // SAFETY: `units` has room for `length` units and the range is the whole string.
    unsafe {
        jni!(
            raw,
            GetStringRegion,
            string.as_raw(),
            0,
            length,
            units.as_mut_ptr()
        )
    };
    String::from_utf16_lossy(units)
}

fn class_class() -> &'static ClassSlot {
    static CLASS: ClassSlot = ClassSlot::new(c"java/lang/Class");
    &CLASS
}

fn text_of(env: Env<'_>, result: Result<Option<&Any>, error::Exception>) -> Option<String> {
    // SAFETY: Both callers invoke methods that return `java.lang.String`.
    result
        .ok()
        .flatten()
        .map(|string| unsafe { read(env, string) })
}

/// `toString()` of any object.
pub(crate) fn describe(env: Env<'_>, object: &Any) -> String {
    static TO_STRING: Method = Method::new(Any::class, c"toString", c"()Ljava/lang/String;");
    // SAFETY: Every object has `toString()`, which takes no argument and returns a string.
    let result = unsafe { TO_STRING.try_object::<Any>(env, object, &[]) };
    text_of(env, result).unwrap_or_else(|| "null".to_owned())
}

/// The binary name of the object's class.
pub(crate) fn class_name(env: Env<'_>, object: &Any) -> String {
    static GET_NAME: Method = Method::new(class_class, c"getName", c"()Ljava/lang/String;");
    // SAFETY: `GetObjectClass` accepts every object and returns its class.
    let class = unsafe { Any::from_raw(jni!(env.as_raw(), GetObjectClass, object.as_raw())) };
    let class = class.expect("an object has a class");
    // SAFETY: `getName()` of `java.lang.Class` takes no argument and returns a string.
    let result = unsafe { GET_NAME.try_object::<Any>(env, class, &[]) };
    text_of(env, result).unwrap_or_default()
}
