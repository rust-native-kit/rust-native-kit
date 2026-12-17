//! Release-only timings for the Rust data path. No views or frames are timed.
use rnkit_list::list;
use std::{hint::black_box, time::Instant};

fn main() {
    for (name, factor) in [("consecutive", 1), ("scattered", 0x9e37_79b9_7f4a_7c15)] {
        println!("{name} keys");
        measure(black_box(factor));
    }
}

fn measure(factor: u64) {
    const COUNT: u64 = 100_000;
    const ROUNDS: u64 = 31;
    let mut construction = Vec::new();
    let mut prepend = Vec::new();
    let mut uniform = Vec::new();
    let mut lookups = Vec::new();
    let mut updates = Vec::new();
    let mut heights = Vec::new();
    let mut offsets = Vec::new();
    for _ in 0..ROUNDS {
        let start = Instant::now();
        let rows = list(100..COUNT + 100)
            .key(move |i| i.wrapping_mul(factor))
            .render(u64::to_string);
        construction.push(start.elapsed().as_nanos());
        let handle = rows.handle();
        let data = rows.source();
        let start = Instant::now();
        handle.prepend(0..100).unwrap();
        prepend.push(start.elapsed().as_nanos());
        let start = Instant::now();
        for i in 0..10000 {
            black_box(data.at((i * 104729) % (COUNT * 48)));
        }
        uniform.push(start.elapsed().as_nanos() / 10000);
        let start = Instant::now();
        for i in 0..1000 {
            let key = ((i * 7919) % COUNT).wrapping_mul(factor);
            handle.set_height(key, 64).unwrap();
        }
        updates.push(start.elapsed().as_nanos() / 1000);
        let start = Instant::now();
        for i in 0..10000 {
            black_box(data.at((i * 104729) % (COUNT * 48)));
        }
        lookups.push(start.elapsed().as_nanos() / 10000);
        let start = Instant::now();
        for i in 0..10000 {
            black_box(data.height(((i * 104729) % COUNT) as usize));
        }
        heights.push(start.elapsed().as_nanos() / 10000);
        let start = Instant::now();
        for i in 0..10000 {
            black_box(data.top(((i * 104729) % COUNT) as usize));
        }
        offsets.push(start.elapsed().as_nanos() / 10000);
    }
    for (operation, mut times) in [
        ("construct 100000", construction),
        ("prepend 100", prepend),
        ("row at uniform offset", uniform),
        ("change one height", updates),
        ("row at offset", lookups),
        ("height of row", heights),
        ("offset of row", offsets),
    ] {
        times.sort_unstable();
        println!(
            "{operation}: median {} ns, p95 {} ns across {ROUNDS} runs",
            times[15], times[29]
        );
    }
}
