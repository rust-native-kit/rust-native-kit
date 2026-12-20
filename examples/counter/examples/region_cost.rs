//! Microbenchmark the runtime, excluding the cost of native controls and layout.
//! Run with cargo run --release -p counter --example region_cost
use rust_native::{
    Hook, Kind, Layout, Paint, Point, Renderer, Runtime, ScrollTarget, ViewId, prelude::*,
};
use std::{cell::Cell, hint::black_box, rc::Rc, time::Instant};

#[derive(Default)]
struct Sink(usize);
impl Renderer for Sink {
    fn create(&mut self, _: ViewId, _: Option<ViewId>, _: Kind, _: Layout) {
        self.0 += 1
    }
    fn configure(&mut self, _: ViewId, _: usize, _: &Hook) {}
    fn set_translation(&mut self, _: ViewId, _: Point) {}
    fn scroll_to(&mut self, _: ViewId, _: ScrollTarget) {}
    fn set_paint(&mut self, _: ViewId, _: Paint) {}
    fn set_text(&mut self, _: ViewId, _: &str) {
        self.0 += 1
    }
    fn set_level(&mut self, _: ViewId, _: u16) {}
    fn set_enabled(&mut self, _: ViewId, _: bool) {}
    fn remove(&mut self, _: ViewId) {
        self.0 += 1
    }
}
#[screen]
fn regions(n: usize, handle: Rc<Cell<Option<State<u32>>>>) -> impl View {
    let key = state(|| 0u32);
    handle.set(Some(key));
    (0..n).fold(view(), |stack, _| {
        stack.child(switch_view(
            move || key.get() / 2,
            |k| text(if k % 2 == 0 { "left" } else { "right" }),
        ))
    })
}
fn main() {
    if std::env::args().any(|arg| arg == "--windows") {
        compare_windows();
        return;
    }

    for n in [1, 32, 256, 1024, 4096] {
        let mut ui = Runtime::new(Sink::default());
        let handle = Rc::new(Cell::new(None));
        ui.mount(regions(n, handle.clone()));
        let before = ui.live_counts();
        let key = handle.get().unwrap();
        let mut swap = Vec::new();
        let mut stable = Vec::new();
        for i in 1..=100 {
            ui.take_stats();
            let start = Instant::now();
            key.set(i);
            ui.flush();
            let dt = start.elapsed().as_nanos();
            let stats = ui.take_stats();
            assert_eq!(stats.calculations, n);
            if i % 2 == 0 {
                assert_eq!(stats.created, n);
                assert_eq!(stats.removed, n);
                swap.push(dt)
            } else {
                assert_eq!(stats.writes + stats.created + stats.removed, 0);
                stable.push(dt)
            }
        }
        assert_eq!(ui.live_counts(), before);
        black_box(ui.renderer().0);
        stable.sort_unstable();
        swap.sort_unstable();
        println!(
            "{n:5} regions, ns per batch. Same key median {} p95 {}, replaced median {} p95 {}",
            stable[25], stable[47], swap[25], swap[47]
        );
    }
}

// Alternate the two orders and skip the first two samples. This measures
// the overhead of making windows available, without opening any OS windows.
#[component]
fn leaf() -> impl View {
    text("Title")
}

#[screen]
fn tree(n: usize) -> impl View {
    (0..n).fold(view(), |stack, _| stack.child(leaf()))
}

fn measure_windows(n: usize, windows: bool) -> (u128, u128) {
    let mut ui = Runtime::new(Sink::default());
    if windows {
        ui.set_window_opener(|_| Err(WindowError::Denied));
    }
    let samples = if n < 1000 { 12 } else { 2 };
    let mut mounted = 0;
    let mut gone = 0;
    for _ in 0..samples {
        let at = Instant::now();
        ui.mount(tree(black_box(n)));
        let time = at.elapsed().as_nanos();
        let now = Instant::now();
        ui.unmount();
        gone += now.elapsed().as_nanos();
        mounted += time;
    }
    (mounted / samples, gone / samples)
}
fn compare_windows() {
    for n in [256, 2048, 8192] {
        let mut data = [Vec::new(), Vec::new()];
        for pass in 0..16 {
            for enable in [pass % 2 == 0, pass % 2 == 1] {
                let r = measure_windows(n, enable);
                if pass >= 2 {
                    data[usize::from(enable)].push(r);
                }
            }
        }
        for (i, s) in data.iter_mut().enumerate() {
            s.sort();
            let m = s[s.len() / 2];
            println!(
                "{n} windows={i} mount_us={} close_us={}",
                m.0 / 1000,
                m.1 / 1000
            );
        }
    }
}
