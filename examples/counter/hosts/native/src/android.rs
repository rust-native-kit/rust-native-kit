//! JNI functions are synchronous on the owning Activity's UI thread.
use jni::{
    JNIEnv,
    objects::JObject,
    sys::{jboolean, jlong},
};
use rust_native::{Command, Connections};

thread_local! {static WINDOWS:Connections=Connections::default();}

fn send(
    env: &mut JNIEnv<'_>,
    target: &JObject<'_>,
    key: u64,
    commands: &[Command],
    packed: jboolean,
) -> bool {
    if let Err(error) = rnkit_android::send(env, target, commands, packed != 0) {
        // Do not continue with a partially updated host. Propagate any Java exception.
        WINDOWS.with(|windows| windows.close(key));
        if matches!(env.exception_check(), Ok(false)) {
            let _ = env.throw_new("java/lang/IllegalStateException", error.to_string());
        }
        return false;
    }
    true
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_open(
    mut env: JNIEnv,
    target: JObject,
    previous: jlong,
    packed: jboolean,
    screen: i32,
) -> jlong {
    let result = WINDOWS.with(|windows| {
        if previous == 0 {
            Some(windows.open(crate::screens::build(screen)))
        } else {
            windows.reconnect(previous as u64)
        }
    });
    let Some((key, ops)) = result else { return 0 };
    if send(&mut env, &target, key, &ops, packed) {
        key as jlong
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_edit(
    mut env: JNIEnv,
    target: JObject,
    key: jlong,
    id: jlong,
    text: jni::objects::JString,
    packed: jboolean,
) -> jboolean {
    let edit = if text.is_null() {
        rust_native::Edit::Composing
    } else {
        let Ok(value) = env.get_string(&text) else {
            return 0;
        };
        rust_native::Edit::Commit(value.into())
    };
    let ops = WINDOWS.with(|windows| windows.edit(key as u64, id as u64, edit));
    ops.is_some_and(|ops| send(&mut env, &target, key as u64, &ops, packed))
        .into()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_adjust(
    mut env: JNIEnv,
    target: JObject,
    key: jlong,
    id: jlong,
    code: i32,
    packed: jboolean,
) {
    if let Ok(value) = u16::try_from(code)
        && let Some(ops) = WINDOWS.with(|windows| windows.adjust(key as u64, id as u64, value))
        && !ops.is_empty()
    {
        send(&mut env, &target, key as u64, &ops, packed);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_changePress(
    mut env: JNIEnv,
    target: JObject,
    key: jlong,
    id: jlong,
    code: i32,
    packed: jboolean,
) {
    if let Ok(code) = u8::try_from(code)
        && let Some(change) = rust_native::PressChange::from_wire(code)
        && let Some(ops) =
            WINDOWS.with(|windows| windows.interaction(key as u64, id as u64, change))
        && !ops.is_empty()
    {
        send(&mut env, &target, key as u64, &ops, packed);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_report(
    mut env: JNIEnv,
    target: JObject,
    key: jlong,
    id: jlong,
    offset: i32,
    maximum: i32,
    packed: jboolean,
) {
    let (key, id) = (key as u64, id as u64);
    if maximum < 0 {
        WINDOWS.with(|windows| windows.save_scroll(key, id, offset as u32));
    } else if let Some(ops) =
        WINDOWS.with(|windows| windows.scrolled(key, id, offset as u32, maximum as u32))
    {
        send(&mut env, &target, key, &ops, packed);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_press(
    mut env: JNIEnv,
    target: JObject,
    key: jlong,
    id: jlong,
    packed: jboolean,
) -> jboolean {
    let commands = WINDOWS.with(|windows| windows.press(key as u64, id as u64));
    commands
        .is_some_and(|ops| send(&mut env, &target, key as u64, &ops, packed))
        .into()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_CounterHost_close(
    _env: JNIEnv,
    _target: JObject,
    key: jlong,
) {
    WINDOWS.with(|windows| windows.close(key as u64));
}

/// Debug APK only. Repeat identical mutations against Android TextViews.
/// Include serialization in each round, excluding preparation of test data.
#[cfg(feature = "jni-probe")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_ProbeActivity_measure(
    mut env: JNIEnv,
    _activity: JObject,
    target: JObject,
    count: i32,
    multiple: jboolean,
    korean: jboolean,
    packed: jboolean,
    rounds: i32,
) -> jlong {
    use std::time::Instant;
    if !matches!(count, 1 | 4 | 16 | 64) || !(1..=1000).contains(&rounds) {
        return -1;
    }
    let build = |marker| {
        (0..count)
            .map(|i| {
                let id = if multiple != 0 { i + 2 } else { 2 };
                let text = if korean != 0 {
                    format!("애랑 {marker}-{i}")
                } else {
                    format!("{marker}-{i}")
                };
                Command::Text(id as u64, text.into())
            })
            .collect::<Vec<_>>()
    };
    let sets = [build(0), build(1)];
    let started = Instant::now();
    for n in 0..rounds {
        if !send(&mut env, &target, 0, &sets[(n % 2) as usize], packed) {
            return -1;
        }
    }
    (started.elapsed().as_nanos() / rounds as u128) as jlong
}

// PhotoTrialActivity is a diagnostic-only Android host. No test callbacks
// are added to the SDK or the application templates.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_PhotoTrialActivity_decodedBytes(
    _: JNIEnv,
    _: JObject,
) -> jlong {
    rust_native::image_cache().stats().bytes as jlong
}
