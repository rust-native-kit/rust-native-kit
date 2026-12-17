//! Cost of unchanged projections with 1, 256 and 4096 consumers. The second
//! case reads a cached total of many independent rows alongside an unrelated
//! changing value, without applying any native layout or paint.
use rnkit_test::TestRenderer;
use rust_native::{Runtime, prelude::*};
use std::{cell::Cell, hint::black_box, rc::Rc, time::Instant};

type Input = Rc<Cell<Option<State<u32>>>>;

#[screen]
fn projection(n: usize, shared: bool, change: Input) -> impl View {
    let source = state(|| 0u32);
    change.set(Some(source));
    let parity = derived(move || source.get() & 1);
    (0..n).fold(view(), |stack, _| {
        if shared {
            stack.child(text(move || parity.get().to_string()))
        } else {
            stack.child(text(move || (source.get() & 1).to_string()))
        }
    })
}
#[screen]
fn unrelated(n: usize, change: Input) -> impl View {
    let frame = state(|| 0u32);
    change.set(Some(frame));
    let tick = derived(move || frame.get() * 2);
    let items = (0..n).map(|_| state(|| 1u32)).collect::<Vec<_>>();
    let total = derived(move || items.iter().map(|s| s.get()).sum::<u32>());
    text(move || format!("{} / {}", tick.get(), total.get()))
}
fn main() {
    for n in [1, 256, 4096] {
        for mode in ["direct", "shared", "unrelated"] {
            let input = Input::default();
            let mut ui = Runtime::new(TestRenderer::default());
            if mode == "unrelated" {
                ui.mount(unrelated(n, input.clone()));
            } else {
                ui.mount(projection(n, mode == "shared", input.clone()));
            }
            let source = input.get().unwrap();
            let mut durations = Vec::new();
            let expected = usize::from(mode == "unrelated");
            for batch in 0..111 {
                let count = if n == 4096 && mode == "direct" { 8 } else { 64 };
                ui.renderer_mut().take_changes();
                ui.take_stats();
                let start = Instant::now();
                for _ in 0..count {
                    source.update(|v| *v += black_box(2));
                    ui.flush();
                }
                let time = start.elapsed().as_nanos() / count as u128;
                if batch >= 10 {
                    durations.push(time)
                }
                assert_eq!(ui.take_stats().writes, expected * count);
            }
            durations.sort_unstable();
            println!(
                "{mode} n={n} p50={}ns p95={}ns",
                durations[50], durations[95]
            );
            ui.unmount();
            assert_eq!(ui.live_counts(), Default::default());
        }
    }
}
