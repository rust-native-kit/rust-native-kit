//! CPU time per press through a no-op renderer. Includes two writes, scheduling,
//! one recalculation and one label change. Excludes OS layout, I/O and frames.
//!
//! Use CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true for comparisons with and
//! without --features live. An ordinary release compile omits inspection.
use rust_native::{
    Hook, Kind, Layout, Paint, Point, Renderer, Runtime, ScrollTarget, ViewId, prelude::*,
};
use std::{hint::black_box, time::Instant};

#[derive(Default)]
struct Sink {
    button: Option<ViewId>,
    writes: usize,
}

impl Renderer for Sink {
    fn create(&mut self, id: ViewId, _: Option<ViewId>, kind: Kind, _: Layout) {
        if matches!(kind, Kind::Button) {
            self.button = Some(id);
        }
    }
    fn configure(&mut self, _: ViewId, _: usize, _: &Hook) {}
    fn set_translation(&mut self, _: ViewId, _: Point) {}
    fn scroll_to(&mut self, _: ViewId, _: ScrollTarget) {}
    fn set_paint(&mut self, _: ViewId, _: Paint) {}
    fn set_text(&mut self, _: ViewId, text: &str) {
        black_box(text);
        self.writes += 1;
    }
    fn set_level(&mut self, _: ViewId, _: u16) {}
    fn set_enabled(&mut self, _: ViewId, _: bool) {}
    fn remove(&mut self, _: ViewId) {}
}

#[screen]
fn counter() -> impl View {
    let value = state(|| 0_u32);
    row! {
        text(move || value.get().to_string()),
        button("Add").on_press(move || { value.inc(); value.inc(); }),
    }
}

const BATCH: usize = 1_000;
const RUNS: usize = 101;
const WARM: usize = 8;

fn measure(app: &mut Runtime<Sink>, label: &str) {
    let id = app.renderer().button.unwrap();
    let start = app.renderer().writes;
    let mut samples = Vec::with_capacity(RUNS);
    for i in 0..RUNS + WARM {
        let clock = Instant::now();
        for _ in 0..BATCH {
            assert!(app.press(black_box(id)));
        }
        let elapsed = clock.elapsed();
        if i >= WARM {
            samples.push(elapsed.as_nanos() / BATCH as u128);
        }
    }
    assert_eq!(app.renderer().writes - start, (RUNS + WARM) * BATCH);
    samples.sort_unstable();
    println!(
        "{label}: {} / {} ns per press (p50 / p95 of {RUNS} batches)",
        samples[50], samples[95]
    );
}

fn main() {
    let mut app = Runtime::new(Sink::default());
    app.mount(counter());
    #[cfg(not(all(feature = "live", debug_assertions)))]
    measure(&mut app, "unobserved");
    #[cfg(all(feature = "live", debug_assertions))]
    {
        use rnkit_inspect_protocol::{Call, Params, Probe, Report, VERSION};
        let query = |method, params| {
            let p = Probe {
                version: VERSION,
                build: "benchmark".to_owned(),
                sequence: 1,
                call: Call::new(1, method, params),
            };
            rnkit_inspect::handle(p, "benchmark").reply.result.unwrap()
        };
        let Report::Session { run, .. } = query("session.open", Params::default()) else {
            unreachable!()
        };
        let args = Params {
            run: Some(run),
            ..Params::default()
        };
        measure(&mut app, "inspector idle");
        query("profile.start", args.clone());
        measure(&mut app, "recording");
        let Report::Stopped { profile } = query("profile.stop", args) else {
            unreachable!()
        };
        assert_eq!(profile.counts.inputs, ((RUNS + WARM) * BATCH) as u64);
        assert_eq!(profile.counts.applied, profile.counts.inputs);
        assert_eq!(profile.counts.coalesced, profile.counts.inputs);
        assert!(profile.dropped > 0);
        measure(&mut app, "recording stopped");
    }
}
