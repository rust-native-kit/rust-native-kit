//! The counter on Android views that Rust creates itself. Kotlin passes the
//! root of the Activity and nothing else. Every function runs on the UI thread.
use rnkit_android_sdk::{Any, Env, android::widget::FrameLayout, enter};
use rnkit_jni::sys;
use rust_native::android;

/// # Safety
/// `root` is null or a live reference of the frame of `env`.
unsafe fn frame_layout<'env>(_env: Env<'env>, root: sys::jobject) -> &'env FrameLayout {
    // SAFETY: Forwarded to the caller.
    let root = unsafe { Any::from_raw(root) };
    root.and_then(|root| root.cast::<FrameLayout>())
        .expect("the root is a FrameLayout")
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_NativeCounterHost_open(
    env: *mut sys::JNIEnv,
    _host: sys::jobject,
    root: sys::jobject,
    previous: sys::jlong,
    screen: sys::jint,
) -> sys::jlong {
    // SAFETY: Java passed the environment of this call and a reference that lives as long.
    unsafe {
        enter(env, |env| {
            let root = frame_layout(env, root);
            let previous = previous as u64;
            let key = android::open(root, previous, || crate::screens::build(screen));
            key as sys::jlong
        })
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_NativeCounterHost_systemBack(
    env: *mut sys::JNIEnv,
    _host: sys::jobject,
    key: sys::jlong,
) -> sys::jboolean {
    // SAFETY: Java passed the environment of this call on the Activity thread.
    unsafe {
        enter(env, |env| {
            android::system_back(env, key as u64) as sys::jboolean
        })
    }
}

/// Lets go of the views of an Activity that is going away. The state stays.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_NativeCounterHost_disconnect(
    env: *mut sys::JNIEnv,
    _host: sys::jobject,
    key: sys::jlong,
) {
    // SAFETY: Java passed the environment of this call.
    unsafe { enter(env, |env| android::disconnect(env, key as u64)) }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_NativeCounterHost_close(
    env: *mut sys::JNIEnv,
    _host: sys::jobject,
    key: sys::jlong,
) {
    // SAFETY: Java passed the environment of this call.
    unsafe { enter(env, |env| android::close(env, key as u64)) }
}

/// Debug APK only. The same text changes as `ProbeActivity.measure`, applied
/// by Rust to views it created below `root`. Returns nanoseconds per round.
#[cfg(feature = "jni-probe")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_ProbeActivity_measureNative(
    env: *mut sys::JNIEnv,
    _activity: sys::jobject,
    root: sys::jobject,
    count: sys::jint,
    multiple: sys::jboolean,
    korean: sys::jboolean,
    rounds: sys::jint,
) -> sys::jlong {
    use rust_native::{Axis, Command, Kind, Layout, android::Views};
    use std::{cell::RefCell, time::Instant};
    thread_local! { static PROBE: RefCell<Option<Views>> = const { RefCell::new(None) }; }
    if !matches!(count, 1 | 4 | 16 | 64) || !(1..=1000).contains(&rounds) {
        return -1;
    }
    // SAFETY: Java passed the environment of this call and a reference that lives as long.
    unsafe {
        enter(env, |env| {
            let root = frame_layout(env, root);
            PROBE.with(|probe| {
                let mut probe = probe.borrow_mut();
                let views = probe.get_or_insert_with(|| {
                    let mut views = Views::new(root, |_, _| {});
                    let stack = Kind::Stack(Axis::Vertical);
                    let mut commands = vec![Command::Create(1, 0, stack, Layout::default())];
                    commands.extend(
                        (2..=65).map(|id| Command::Create(id, 1, Kind::Text, Layout::default())),
                    );
                    views.apply(env, &commands);
                    views
                });
                let build = |marker| {
                    (0..count)
                        .map(|index| {
                            let id = if multiple != 0 { index + 2 } else { 2 };
                            let text = if korean != 0 {
                                format!("애랑 {marker}-{index}")
                            } else {
                                format!("{marker}-{index}")
                            };
                            Command::Text(id as u64, text.into())
                        })
                        .collect::<Vec<_>>()
                };
                let sets = [build(0), build(1)];
                let started = Instant::now();
                for round in 0..rounds {
                    views.apply(env, &sets[(round % 2) as usize]);
                }
                (started.elapsed().as_nanos() / rounds as u128) as sys::jlong
            })
        })
    }
}
