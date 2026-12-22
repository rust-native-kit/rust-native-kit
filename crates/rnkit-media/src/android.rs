//! Media3 plays and `MediaRecorder` records, in `RnkitMedia.kt`. Both sides
//! speak through the interfaces of the platform.
use crate::{
    Look, Media, MediaError, Order, PlayerState, PlayerStatus, RecorderStatus, Recording, VideoFit,
};
use rnkit_android_sdk::{
    Env, Global, Null, Reference,
    android::view::View,
    attach, catch,
    java::{
        lang::Object,
        util::function::{BiFunction, Consumer},
    },
};
use rnkit_jni::{Any, ClassSlot, Method};
use rust_native::{
    Native, NativeEvent, NativeProp,
    android::{NativeExt, native_with_cleanup},
};
use std::{cell::RefCell, collections::HashMap};

const SPLIT: char = '\u{1f}';

struct Bridge;
impl Bridge {
    fn class() -> &'static ClassSlot {
        static CLASS: ClassSlot = ClassSlot::new(c"dev/rnkit/media/RnkitMedia");
        &CLASS
    }
    /// A player or a recorder that reports to `report`.
    fn make(kind: &str, report: impl Fn(&str) + 'static) -> Option<Global<BiFunction>> {
        attach(|env| {
            let bridge = Self::new(env)?;
            let report = Consumer::from_fn_local(env, move |_, words| {
                if let Some(words) = words {
                    report(&words.to_string());
                }
            });
            // Kotlin throws when the app left the extension out.
            let made = catch(|| {
                bridge
                    .apply(kind, report.upcast::<Object>())
                    .and_then(|made| made.as_any().cast::<BiFunction>())
                    .map(Reference::global)
            });
            made.ok().flatten()
        })
    }
    fn new(env: Env<'_>) -> Option<&BiFunction> {
        static MAKE: Method = Method::new(Bridge::class, c"<init>", c"()V");
        Self::class().find(env)?;
        // SAFETY: RnkitMedia has this constructor and implements BiFunction.
        Some(unsafe { MAKE.new_object(env, &[]) })
    }
}

thread_local! {
    static PLAYERS: RefCell<HashMap<u64, Global<BiFunction>>> = RefCell::default();
    static RECORDERS: RefCell<HashMap<u64, Global<BiFunction>>> = RefCell::default();
}

fn millis(text: Option<&str>) -> Option<f64> {
    let value: f64 = text?.parse().ok()?;
    (value >= 0.).then_some(value / 1000.)
}
fn status(words: &str) -> PlayerStatus {
    let mut parts = words.splitn(5, SPLIT);
    let state = match parts.next() {
        Some("loading") => PlayerState::Loading,
        Some("playing") => PlayerState::Playing,
        Some("paused") => PlayerState::Paused,
        Some("ended") => PlayerState::Ended,
        Some("failed") => PlayerState::Failed,
        _ => PlayerState::Idle,
    };
    PlayerStatus {
        state,
        position: millis(parts.next()).unwrap_or(0.),
        duration: millis(parts.next()),
        buffered: millis(parts.next()).unwrap_or(0.),
        error: parts.next().filter(|text| !text.is_empty()).map(Into::into),
    }
}

pub(crate) fn open(id: u64, report: NativeEvent<PlayerStatus>) {
    let send = report.clone();
    let made = Bridge::make("player", move |words| {
        if !send.send(status(words)) {
            // The screen went away without saying so, as in a hot reload.
            close(id);
        }
    });
    match made {
        Some(player) => drop(PLAYERS.with_borrow_mut(|all| all.insert(id, player))),
        None => {
            report.send(PlayerStatus {
                state: PlayerState::Failed,
                error: Some("package the RNKit media extension".into()),
                ..Default::default()
            });
        }
    }
}
fn say(id: u64, command: &str, value: Option<&str>) {
    let player = PLAYERS.with_borrow(|all| all.get(&id).cloned());
    let Some(player) = player else { return };
    attach(|env| {
        let player = player.get(env);
        match value {
            Some(value) => player.apply(command, value),
            None => player.apply(command, Null),
        };
    });
}
pub(crate) fn order(id: u64, order: Order) {
    let (command, value) = match order {
        Order::Load(Media::Url(url)) => ("load", Some(url)),
        Order::Load(Media::File(path)) => ("file", Some(path)),
        Order::Play => ("play", None),
        Order::Pause => ("pause", None),
        Order::Seek(to) => ("seek", Some(((to * 1000.) as i64).to_string())),
        Order::Volume(volume) => ("volume", Some(volume.to_string())),
        Order::Rate(rate) => ("rate", Some(rate.to_string())),
        Order::Repeat(on) => ("repeat", Some(on.to_string())),
    };
    say(id, command, value.as_deref());
}
pub(crate) fn close(id: u64) {
    say(id, "release", None);
    PLAYERS.with_borrow_mut(|all| all.remove(&id));
}

fn look(view: &View, words: &str) {
    if let Some(screen) = view.as_any().cast::<Consumer>() {
        screen.accept(words);
    }
}
pub(crate) fn video(input: NativeProp<Look>, id: u64) -> Native {
    native_with_cleanup(move |env, context| {
        let player = PLAYERS.with_borrow(|all| all.get(&id).cloned());
        let view = player.and_then(|player| {
            let made = player.get(env).apply("view", context.upcast::<Object>());
            made.and_then(|view| {
                // SAFETY: A new local reference of this frame, not of the
                // global one that made it.
                unsafe { Any::from_raw(view.as_any().as_raw()) }
            })
        });
        let view = view
            .and_then(|view| view.cast::<View>())
            .unwrap_or_else(|| View::new_context(env, context));
        let shown = view.global();
        (view, move || attach(|env| look(shown.get(env), "")))
    })
    .bind_native(
        move || input.get(),
        |view: &View, now| {
            let fit = match now.fit {
                VideoFit::Contain => "contain",
                VideoFit::Cover => "cover",
                VideoFit::Fill => "fill",
            };
            look(view, &format!("{}{SPLIT}{fit}", now.controls));
        },
    )
}

fn ask(recorder: &Global<BiFunction>, command: &str) -> Result<Option<String>, MediaError> {
    let answer = attach(|env| {
        recorder
            .get(env)
            .apply(command, Null)
            .map(ToString::to_string)
    });
    match answer {
        Some(text) => match text.strip_prefix('!') {
            Some(error) => Err(MediaError::Failed(error.into())),
            None => Ok(Some(text)),
        },
        None => Ok(None),
    }
}
pub(crate) async fn record(id: u64, report: NativeEvent<RecorderStatus>) -> Result<(), MediaError> {
    if RECORDERS.with_borrow(|all| all.contains_key(&id)) {
        return Err(MediaError::NotReady);
    }
    let recorder = Bridge::make("recorder", move |words| {
        let (level, elapsed) = words.split_once(SPLIT).unwrap_or((words, "0"));
        let alive = report.send(RecorderStatus {
            recording: true,
            level: level.parse().unwrap_or(0.),
            elapsed: millis(Some(elapsed)).unwrap_or(0.),
        });
        if !alive {
            cancel(id);
        }
    })
    .ok_or(MediaError::Unsupported)?;
    ask(&recorder, "start")?;
    RECORDERS.with_borrow_mut(|all| all.insert(id, recorder));
    Ok(())
}
pub(crate) async fn finish(id: u64) -> Result<Recording, MediaError> {
    let recorder = RECORDERS.with_borrow_mut(|all| all.remove(&id));
    let recorder = recorder.ok_or(MediaError::NotReady)?;
    let made = ask(&recorder, "stop")?.unwrap_or_default();
    let (path, length) = made.split_once(SPLIT).ok_or(MediaError::NotReady)?;
    Ok(Recording {
        path: path.into(),
        seconds: millis(Some(length)).unwrap_or(0.),
        mime: "audio/mp4".into(),
    })
}
pub(crate) fn cancel(id: u64) {
    if let Some(recorder) = RECORDERS.with_borrow_mut(|all| all.remove(&id)) {
        let _ = ask(&recorder, "cancel");
    }
}
