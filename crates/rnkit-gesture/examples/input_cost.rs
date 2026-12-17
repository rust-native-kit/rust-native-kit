//! Run with cargo run --release -p rnkit-gesture --example input_cost.
//! Times only Rust input validation and recognition. No window, JNI or GPU.
use rnkit_gesture::{
    IntoGesture, PointerEvent, PointerKind, PointerListener, PointerPhase, Subscriptions, drag,
    pinch, rotation, together,
};
use std::{cell::Cell, hint::black_box, rc::Rc, time::Instant};

fn main() {
    let seen = Rc::new(Cell::new(0_usize));
    let record = || {
        let count = seen.clone();
        move |e| {
            black_box(e);
            count.set(count.get() + 1)
        }
    };
    let mut pad = PointerListener::subscribed(Subscriptions {
        recognizers: vec![
            together! {
                drag().minimum_distance(0.).on_event(record()),
                pinch().on_event(record()),rotation().on_event(record()),
            }
            .into_gesture(),
        ],
        ..Default::default()
    });
    let point = |id, phase, x, y, t| PointerEvent::new(id, PointerKind::Touch, phase, x, y, t);
    let mut tick = 0.;
    let mut blocks = Vec::with_capacity(1000);
    let mut inputs = 0;
    for block in 0..1024 {
        let start = Instant::now();
        pad.receive(point(1, PointerPhase::Down, 50., 50., tick).into());
        pad.receive(point(2, PointerPhase::Down, 140., 50., tick).into());
        for i in 0..998 {
            tick += 4.;
            let offset = (i % 73) as f32;
            let (id, x, y) = if i % 2 == 0 {
                (1, 50. + offset, 50. - offset * 0.4)
            } else {
                (2, 140. + offset, 50. + offset)
            };
            let event = point(id, PointerPhase::Move, x, y, tick);
            assert!(pad.receive(black_box(event).into()));
            assert!(pad.next_timer().is_none());
        }
        pad.cancel();
        let duration = start.elapsed();
        if block >= 24 {
            blocks.push(duration.as_nanos());
            inputs += 1000
        }
    }
    blocks.sort_unstable();
    println!(
        "samples={inputs} callbacks={} (including warmup), 1000 samples/block, median={} ns/sample, p95={} ns/sample, p99={} ns/sample",
        seen.get(),
        blocks[500] / 1000,
        blocks[950] / 1000,
        blocks[990] / 1000
    );
}
