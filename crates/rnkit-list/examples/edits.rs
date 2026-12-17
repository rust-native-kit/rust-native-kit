//! Release timings of keyed edits in Rust. No native work or rendering.
use rnkit_list::list;
use std::{hint::black_box, time::Instant};

fn main() {
    for (keys, factor) in [("consecutive", 1), ("scattered", 0x9e37_79b9_7f4a_7c15)] {
        for measured in [false, true] {
            println!("{keys} keys, variable heights: {measured}");
            measure(black_box(factor), measured);
        }
    }
}

fn measure(factor: u64, measured: bool) {
    const COUNT: u64 = 100_000;
    const ROUNDS: u64 = 51;
    let key = move |i: u64| i.wrapping_mul(factor);
    let mut timings = [
        ("first insert", Vec::new()),
        ("move 3 positions", Vec::new()),
        ("move 40000 positions", Vec::new()),
        ("remove", Vec::new()),
        ("prepend 100", Vec::new()),
    ];
    for _ in 0..ROUNDS {
        let rows = list(100..COUNT + 100)
            .key(move |i| key(*i))
            .render(u64::to_string);
        let h = rows.handle();
        let data = rows.source();
        if measured {
            for i in (100..COUNT).step_by(100) {
                h.set_height(key(i), 64).unwrap();
            }
        }
        let n = 50_000;
        let inserted = COUNT + 100;
        for (index, target) in [n - 100, n - 97, n - 100 + 40_003, u64::MAX, n]
            .into_iter()
            .enumerate()
        {
            let start = Instant::now();
            match index {
                0 => h.insert_before(key(n), [inserted]).unwrap(),
                1 => h.move_before(key(inserted), key(n + 3)).unwrap(),
                2 => h.move_before(key(inserted), key(n + 40_003)).unwrap(),
                3 => {
                    black_box(h.remove(key(inserted)).unwrap());
                }
                _ => h.prepend(0..100).unwrap(),
            }
            timings[index].1.push(start.elapsed().as_nanos());
            let id = if index == 4 { n } else { inserted };
            assert_eq!(
                data.index_of(key(id)),
                (target != u64::MAX).then_some(target as usize)
            );
        }
        assert_eq!(data.len(), (COUNT + 100) as usize);
        assert_eq!(data.height(n as usize), if measured { 64 } else { 48 });
    }
    for (label, mut samples) in timings {
        samples.sort_unstable();
        println!(
            "{label}: median {} ns, p95 {} ns over {ROUNDS} runs",
            samples[samples.len() / 2],
            samples[samples.len() * 95 / 100]
        );
    }
}
