//! JNI is confined here. The RecyclerView only keeps an opaque token.
use rnkit_android_sdk::android::widget::FrameLayout;
use rnkit_android_sdk::{
    Any, Env, Global, Reference,
    android::{content::Context, view::View},
};
use rnkit_jni::sys::{JNIEnv, jint, jlong, jobject, jstring};
use rnkit_jni::{ClassSlot, Method, value};
use rnkit_list::{Mount, RowView, Source, lookup};

type Open = fn(&FrameLayout, RowView) -> u64;
type Close = fn(Env<'_>, u64);
// The SDK crate owns the safe renderer. The bridge depends only on its
// function pointers, avoiding a dependency from the bridge to the host.
thread_local! {static HOST:std::cell::OnceCell<(Open,Close)>=const{std::cell::OnceCell::new()};}

// A generated Activity may have a boot-only loader. ClassSlot falls back
// to the application loader registered by the host, including on the
// first screen, and caches the resolved class and method IDs.
fn class() -> &'static ClassSlot {
    static CLASS: ClassSlot = ClassSlot::new(c"dev/rnkit/RnkitList");
    &CLASS
}

/// AndroidX supplies its own delegate for collection info and scrolling.
/// Keep the receiver typed so only the RnkitList constructed here can be used.
pub struct Viewport(Global<View>);

impl Viewport {
    pub fn view<'a>(&'a self, env: Env<'a>) -> &'a View {
        self.0.get(env)
    }

    pub fn accessibility(&self, env: Env<'_>, identifier: Option<&str>, hint: Option<&str>) {
        use rnkit_jni::{Held, string};
        static SET: Method = Method::new(
            class,
            c"metadata",
            c"(Ljava/lang/String;Ljava/lang/String;)V",
        );
        let id = string::temp(env, identifier.unwrap_or_default());
        let help = string::temp(env, hint.unwrap_or_default());
        // SAFETY: The Java receiver is a global RnkitList. Both strings live
        // through this call to metadata(String, String) on the UI thread.
        unsafe {
            SET.call_void(env, self.view(env).as_any(), &[id.value(), help.value()]);
        }
    }
}

pub fn create(
    env: Env<'_>,
    context: &Context,
    source: &Source,
    open: Open,
    close: Close,
) -> (Viewport, Mount) {
    HOST.with(|host| {
        host.get_or_init(|| (open, close));
    });
    let mut mount = source.mount();
    static NEW: Method = Method::new(class, c"<init>", c"(Landroid/content/Context;JIIZ)V");
    static CHANGE: Method = Method::new(class, c"change", c"(IIJIZ)V");
    let args = [
        rnkit_jni::sys::jvalue {
            l: context.as_any().as_raw(),
        },
        value(mount.token() as i64),
        value(i32::from(source.width)),
        value(i32::from(source.viewport_height)),
        value(source.is_view()),
    ];
    // SAFETY: RnkitList.kt takes a borrowed Context, token, two dimensions and
    // a Boolean in this order. We check the result before using it as a View.
    let object = unsafe { NEW.new_object::<Any>(env, &args) };
    let view = object.cast::<View>().expect("RnkitList is a View").global();
    let callback = view.clone();
    mount.listen(move |c| {
        let (kind, index, offset, delta, flag) = super::encode(c);
        rnkit_android_sdk::attach(|env| {
            // SAFETY: The global holds the RnkitList constructed above.
            // change takes two ints, a long, an int and a boolean and returns void.
            unsafe {
                CHANGE.call_void(
                    env,
                    callback.get(env).as_any(),
                    &[
                        value(kind),
                        value(index),
                        value(offset),
                        value(delta),
                        value(flag),
                    ],
                );
            }
        });
    });
    (Viewport(view), mount)
}

// Return the adapter position in the high word and its signed pixel offset
// in the low word. The two values travel together without a JNI array.
#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_absolute(
    _: *mut JNIEnv,
    _: jobject,
    token: jlong,
    kind: jint,
    index: jint,
    offset: jlong,
    delta: jint,
    first: jint,
    y: jint,
    density: f32,
) -> jlong {
    let Some(source) = lookup(token as u64) else {
        return 0;
    };
    let Some(c) = super::decode(kind, index, offset, delta, false) else {
        return 0;
    };
    let (next, top) =
        super::recycler::absolute(&source, c, first.max(0) as usize, y, density.into());
    (i64::from(next) << 32) | i64::from(top as u32)
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_count(
    _: *mut JNIEnv,
    _: jobject,
    token: jlong,
) -> jint {
    super::rnkit_list_count(token as u64)
}
#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_key(
    _: *mut JNIEnv,
    _: jobject,
    token: jlong,
    i: jint,
) -> jlong {
    super::rnkit_list_key(token as u64, i) as jlong
}
#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_height(
    _: *mut JNIEnv,
    _: jobject,
    token: jlong,
    i: jint,
) -> jint {
    lookup(token as u64).map_or(0, |s| s.height(i as usize) as jint)
}
#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_text(
    env: *mut JNIEnv,
    _: jobject,
    token: jlong,
    i: jint,
) -> jstring {
    // SAFETY: Android supplies this thread's environment. The returned
    // String is a local reference in that same native method's frame.
    unsafe {
        rnkit_android_sdk::enter(env, |env| {
            lookup(token as u64)
                .and_then(|s| s.text(i as usize))
                .map_or(std::ptr::null_mut(), |text| {
                    rnkit_jni::string::new(env, &text).as_raw()
                })
        })
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_bind(
    env: *mut JNIEnv,
    _: jobject,
    token: jlong,
    i: jint,
    parent: jobject,
) -> jlong {
    let Some((open, close)) = HOST.with(|host| host.get().copied()) else {
        return 0;
    };
    // SAFETY: JNI lends this thread's environment and a local parent through
    // the synchronous call. The SDK checks the class before opening a host.
    unsafe {
        rnkit_android_sdk::enter(env, |_| {
            let Some(frame) = Any::from_raw(parent).and_then(|obj| obj.cast::<FrameLayout>())
            else {
                return 0;
            };
            rnkit_list::bind_row(token as u64, i as usize, |row| {
                let key = open(frame, row);
                if key == 0 {
                    return None;
                }
                Some(Box::new(move || {
                    rnkit_android_sdk::attach(|env| close(env, key))
                }))
            }) as jlong
        })
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitList_recycle(
    env: *mut JNIEnv,
    _: jobject,
    token: jlong,
    slot: jlong,
) {
    // SAFETY: Android calls recycle with this thread's environment. Run
    // row cleanup in the same JNI frame, including nested callbacks.
    unsafe { rnkit_android_sdk::enter(env, |_| rnkit_list::unbind_row(token as u64, slot as u64)) }
}
