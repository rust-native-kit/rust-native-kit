//! Sparse native motion updates. Measures command creation, excluding playback,
//! transport, native layout and GPU time. Use a release build.
use rnkit_renderer::commands::Commands;
use rust_native::{Runtime, prelude::*};
use std::{cell::Cell, hint::black_box, rc::Rc, time::Instant};

#[screen]
fn fields(n: usize, handle: Rc<Cell<Option<Animatable>>>) -> impl View {
    (0..n).fold(view(), |stack, i| {
        let x = animatable(0.);
        if i == n / 2 {
            handle.set(Some(x))
        }
        stack.child(view().size(2).offset_x(x).opacity(0.91))
    })
}
fn main() {
    for n in [1, 100, 1_000, 10_000] {
        let mut ui = Runtime::new(Commands::default());
        let handle = Rc::new(Cell::new(None));
        ui.mount(fields(n, handle.clone()));
        let x = handle.get().unwrap();
        let counts = ui.live_counts();
        ui.take_stats();
        ui.renderer_mut().take();
        let mut results = Vec::with_capacity(3_000);
        for i in 1..=3_100 {
            let start = Instant::now();
            x.snap_to(black_box((i % 300) as f32));
            ui.flush();
            let cost = start.elapsed().as_nanos();
            if i > 100 {
                results.push(cost)
            }
            let s = ui.take_stats();
            assert_eq!(
                (s.calculations, s.writes, s.created, s.removed),
                (1, 1, 0, 0)
            );
            assert_eq!(ui.renderer_mut().take().len(), 1);
        }
        assert_eq!(counts, ui.live_counts());
        ui.unmount();
        assert_eq!(ui.live_counts(), Default::default());
        results.sort_unstable();
        println!(
            "{n:5} views, updating one offset in ns. median {}, p95 {}, p99 {}, 1 calculation, 1 write, 0 created, 0 removed",
            results[1_500], results[2_849], results[2_969]
        );
    }
}
