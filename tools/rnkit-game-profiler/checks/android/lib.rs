//! Source for a throwaway RNKit application built by the lifecycle check.
#![cfg(target_os = "android")]
mod heap;

use rnkit_game::{
    GameContext, GameScene, SceneRunner,
    android::{GameViewHandle, game_view_with_handle},
    bevy::{color::Color as Ink, math::Rect},
    sprites::Draw2D,
};
use rust_native::prelude::*;
use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicUsize as Counter, Ordering::SeqCst},
    },
    time::Instant,
};

static START: OnceLock<Instant> = OnceLock::new();
static LOG: OnceLock<PathBuf> = OnceLock::new();
static CREATED: Counter = Counter::new(0);
static SCENES_DROPPED: Counter = Counter::new(0);
static WORLDS_DROPPED: Counter = Counter::new(0);
static FIRST: Counter = Counter::new(0);
static SECOND: Counter = Counter::new(0);
static LATE: Counter = Counter::new(0);
static READY: Counter = Counter::new(0);
static ERRORS: Counter = Counter::new(0);
static DRAWN: Counter = Counter::new(0);
static SINK_DROPS: Counter = Counter::new(0);
static ON_DROP: OnceLock<rust_native::Callback<()>> = OnceLock::new();

struct EventScope;
impl Drop for EventScope {
    fn drop(&mut self) {
        SINK_DROPS.fetch_add(1, SeqCst);
    }
}

fn marker_dropped() {
    static DROPS: Counter = Counter::new(0);
    if let Some(done) = ON_DROP.get()
        && DROPS.fetch_add(1, SeqCst) % 2 == 1
    {
        done.call(());
    }
}

fn check(valid: bool) {
    if !valid {
        ERRORS.fetch_add(1, SeqCst);
    }
}

struct WorldMarker;
impl Drop for WorldMarker {
    fn drop(&mut self) {
        WORLDS_DROPPED.fetch_add(1, SeqCst);
        marker_dropped();
    }
}

#[derive(Default)]
struct Probe {
    ticks: usize,
    draws: Counter,
    sent: bool,
}

impl Drop for Probe {
    fn drop(&mut self) {
        SCENES_DROPPED.fetch_add(1, SeqCst);
        marker_dropped();
    }
}

impl GameScene for Probe {
    type Command = ();
    type Event = ();

    fn update(&mut self, ctx: &mut GameContext<'_, Self>) {
        self.ticks += 1;
        if !self.sent && self.ticks >= 6 && self.draws.load(SeqCst) >= 2 {
            self.sent = true;
            ctx.emit(());
        }
    }

    fn draw(&self, draw: &mut Draw2D) {
        self.draws.fetch_add(1, SeqCst);
        DRAWN.fetch_add(1, SeqCst);
        draw.clear(Ink::srgb(0.09, 0.12, 0.15));
        draw.rect(Rect::new(0., 0., 80., 50.), Ink::srgb(0.12, 0.72, 0.55));
    }
}

fn start_log(files: &std::path::Path) {
    START.get_or_init(Instant::now);
    LOG.get_or_init(|| {
        let path = files.join("lifetime.csv");
        std::fs::write(&path, "stage,elapsed_ms,created,ready,scenes_dropped,worlds_dropped,first,second,late,draws,errors,rust_bytes,rust_blocks,rust_peak,rss_kib,threads,event_sinks_dropped\n").unwrap();
        path
    });
}

fn sample(stage: &str) {
    let elapsed = START.get().unwrap().elapsed().as_millis();
    let (bytes, blocks, peak) = heap::sample();
    let fields = [
        &CREATED,
        &READY,
        &SCENES_DROPPED,
        &WORLDS_DROPPED,
        &FIRST,
        &SECOND,
        &LATE,
        &DRAWN,
        &ERRORS,
    ]
    .map(|c| c.load(SeqCst));
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let proc_value = |key| {
        status
            .lines()
            .find_map(|l| l.strip_prefix(key))
            .and_then(|s| s.split_whitespace().next())
            .unwrap_or("NA")
    };
    let (rss, tasks) = (proc_value("VmRSS:"), proc_value("Threads:"));
    let mut out = OpenOptions::new()
        .append(true)
        .open(LOG.get().unwrap())
        .unwrap();
    let [
        mounted,
        ready,
        scenes,
        worlds,
        first,
        second,
        late,
        draws,
        errors,
    ] = fields;
    let sinks = SINK_DROPS.load(SeqCst);
    writeln!(out, "{stage},{elapsed},{mounted},{ready},{scenes},{worlds},{first},{second},{late},{draws},{errors},{bytes},{blocks},{peak},{rss},{tasks},{sinks}").unwrap();
}

fn completion(counter: &Counter) -> usize {
    let received = counter.fetch_add(1, SeqCst) + 1;
    check(
        [&CREATED, &READY, &SCENES_DROPPED, &WORLDS_DROPPED]
            .iter()
            .all(|value| value.load(SeqCst) == received),
    );
    received
}

#[screen]
pub fn app() -> impl View {
    let limit = option_env!("RNKIT_CYCLES")
        .unwrap_or("100")
        .parse::<usize>()
        .unwrap();
    assert!((1..=1000).contains(&limit));
    let visible = state(|| true);
    let next = timer(move || visible.set(true));
    let after_gc = timer(move || {
        sample("after_gc");
        if CREATED.load(SeqCst) < limit {
            next.start(3200);
        }
    });
    // Deliberately isolated from the SDK. Compare two idle samples from
    // the same mount, one before and one after requesting Java collection.
    let request_gc = timer(move || {
        use rust_native::android::sdk::{attach, java::lang::System};
        attach(|env| {
            System::gc(env);
            System::run_finalization(env);
            System::gc(env);
        });
        after_gc.start(1800);
    });
    let idle = timer(move || {
        sample("idle");
        if option_env!("RNKIT_COMPARE_GC") == Some("1") {
            request_gc.start(3200);
        } else if CREATED.load(SeqCst) < limit {
            // Let the host collect dumpsys meminfo while no view is mounted.
            next.start(4000);
        }
    });
    let finish = move |n: usize| {
        sample("closed");
        visible.set(false);
        if matches!(n, 1 | 10 | 25 | 50 | 75) || n.is_multiple_of(100) || n == limit {
            // Android retains one device per idle worker for five seconds.
            idle.start(7000);
        } else {
            next.start(90);
        }
    };
    let implicit = option_env!("RNKIT_IMPLICIT") == Some("1");
    let previous = state(|| None::<rnkit_game::GameHandle<()>>);
    if implicit {
        let done = rust_native::callback(move |()| {
            let n = CREATED.load(SeqCst);
            let stale = previous.get().expect("a pinned game handle");
            check(stale.is_closed() && stale.try_send(()).is_err());
            previous.set(None);
            check(WORLDS_DROPPED.load(SeqCst) == n && SCENES_DROPPED.load(SeqCst) == n);
            finish(n);
        });
        assert!(ON_DROP.set(done).is_ok());
    }
    let handle = GameViewHandle::default();
    let late = rust_native::callback(move |()| {
        let n = completion(&LATE);
        check(FIRST.load(SeqCst) == n && SECOND.load(SeqCst) == n);
        finish(n);
    });
    // Keep the three subscriptions at screen scope, with distinct counters.
    // Neither callback order nor the worker thread's scheduling is assumed.
    let answer = |this: &'static Counter, other: &'static Counter| {
        let late = late.clone();
        let handle = handle.clone();
        rust_native::callback(move |()| {
            let n = completion(this);
            if other.load(SeqCst) == n {
                handle.close(late.clone());
            }
        })
    };
    let first = answer(&FIRST, &SECOND);
    let second = answer(&SECOND, &FIRST);
    let request = handle.clone();
    let ready = rust_native::callback(move |()| {
        let n = READY.fetch_add(1, SeqCst) + 1;
        check(CREATED.load(SeqCst) == n && LATE.load(SeqCst) == n - 1);
        sample("active");
        request.close(first.clone());
        request.close(second.clone());
    });
    col! {
        text("RNKit GameView lifecycle"),
        when(move || visible.get(), move || {
            if implicit {
                rust_native::android::with_context(|context| {
                    let path = context.get_files_dir().unwrap().get_absolute_path().unwrap();
                    start_log(std::path::Path::new(&path.to_string()));
                }).expect("active RNKit context");
                let view = rnkit_game::game_view(Probe::default);
                let command = view.handle();
                let scope = EventScope;
                return view.configure(|app| {
                    let old = CREATED.fetch_add(1, SeqCst);
                    check(WORLDS_DROPPED.load(SeqCst) == old);
                    app.world_mut().insert_non_send(WorldMarker);
                }).on_event(move |()| {
                    let _keep_until_removed = &scope;
                    let n = READY.fetch_add(1, SeqCst) + 1;
                    check(CREATED.load(SeqCst) == n);
                    previous.set(command.pinned());
                    check(command.try_send(()).is_ok());
                    sample("active");
                    // Remove directly inside event delivery, with a command in flight.
                    visible.set(false);
                }).fill_width().height(192).into_node();
            }
            let ready = ready.clone();
            game_view_with_handle(&handle, move |app, files| {
                start_log(files);
                let previous = CREATED.fetch_add(1, SeqCst);
                check(LATE.load(SeqCst) == previous);
                app.world_mut().insert_non_send(WorldMarker);
                let signal = ready.clone();
                SceneRunner::new(Probe::default())
                    .on_event(move |()| { signal.call(()); }).mount(app);
            }).fill_width().height(192).into_node()
        }).fill_width(),
    }
    .padding(16)
    .safe_area()
}
