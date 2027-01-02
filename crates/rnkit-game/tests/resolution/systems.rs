//! Processor time of every system. Needs `--features bevy/trace`.
use bevy::log::{
    tracing::{
        self, Subscriber,
        field::{Field, Visit},
        span,
    },
    tracing_subscriber::{self, Layer, layer::Context, prelude::*, registry::LookupSpan},
};
use std::{
    cell::RefCell,
    collections::HashMap,
    fmt::Debug,
    sync::Mutex,
    time::{Duration, Instant},
};

static TIMES: Mutex<Option<HashMap<String, (Duration, u32)>>> = Mutex::new(None);
thread_local!(static OPEN: RefCell<Vec<Instant>> = const { RefCell::new(Vec::new()) });

struct Name(String);
#[derive(Default)]
struct Read(Option<String>);
impl Visit for Read {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "name" {
            self.0 = Some(value.to_owned());
        }
    }
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "name" {
            self.0 = Some(format!("{value:?}"));
        }
    }
}
struct Clock;
impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Clock {
    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let mut read = Read::default();
        attrs.record(&mut read);
        let kind = attrs.metadata().name();
        let name = read.0.map_or(kind.to_owned(), |n| format!("{kind} {n}"));
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().insert(Name(name));
        }
    }
    fn on_enter(&self, _: &span::Id, _: Context<'_, S>) {
        OPEN.with_borrow_mut(|open| open.push(Instant::now()));
    }
    fn on_exit(&self, id: &span::Id, ctx: Context<'_, S>) {
        let Some(start) = OPEN.with_borrow_mut(Vec::pop) else {
            return;
        };
        let time = start.elapsed();
        let Some(span) = ctx.span(id) else { return };
        let extensions = span.extensions();
        let Some(Name(name)) = extensions.get() else {
            return;
        };
        if let Some(times) = TIMES.lock().unwrap().as_mut() {
            let entry = times.entry(name.clone()).or_default();
            entry.0 += time;
            entry.1 += 1;
        }
    }
}

/// Listen to the spans of the engine. Call once, before the application.
pub fn listen() {
    let _ = tracing::subscriber::set_global_default(tracing_subscriber::registry().with(Clock));
}
/// Milliseconds per frame of everything that ran in `frames` calls.
pub fn measure(frames: u32, mut frame: impl FnMut()) -> Vec<(f64, u32, String)> {
    *TIMES.lock().unwrap() = Some(HashMap::new());
    (0..frames).for_each(|_| frame());
    let times = TIMES.lock().unwrap().take().unwrap_or_default();
    let mut all: Vec<_> = times
        .into_iter()
        .map(|(name, (time, count))| {
            let each = time.as_secs_f64() * 1000. / f64::from(frames);
            (each, count / frames, name)
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all
}
