//! Compare identical images on the same VM build. Only the attached
//! precompiled table differs. All timings exclude compilation and rendering.
use rnkit_renderer::commands::Command;
use rnkit_vm_bridge::{Input, Op, decode};
use rnkit_vm_engine::{Limits, Module, screen::Screen};
use rnkit_vm_hybrid::{BASELINE, READER};
use std::{hint::black_box, path::Path, time::Instant};

#[path = "../../embedded/src/clock.rs"]
mod clock;

fn stats(label: &str, mut ns: Vec<u128>, divisor: f64) {
    ns.sort_unstable();
    let median = ns[ns.len() / 2] as f64 / divisor;
    let p95 = ns[(ns.len() * 95).div_ceil(100) - 1] as f64 / divisor;
    println!("{label} median={median:.1} p95={p95:.1}");
}

fn math(name: &str, source: &str) {
    const REPEATS: usize = 100_000;
    let wasm = wat::parse_str(source).unwrap();
    let bytes = Module::compile(&wasm).unwrap().image().unwrap();
    let plain = Module::load(&bytes).unwrap();
    let mixed = Module::load(&bytes).unwrap().with_native(BASELINE);
    let mut a = plain.instantiate(Limits::default()).unwrap();
    let mut b = mixed.instantiate(Limits::default()).unwrap();
    let mut times = [Vec::new(), Vec::new()];
    macro_rules! run {
        ($ty:ty, $entry:expr) => {{
            let fns = [
                plain.unary::<$ty, $ty>($entry).unwrap(),
                mixed.unary::<$ty, $ty>($entry).unwrap(),
            ];
            let vms = [&mut a, &mut b];
            for round in 0..32 {
                let mut answers = [0; 2];
                for i in [round % 2, 1 - round % 2] {
                    let mut x = black_box(round as $ty + 1);
                    let start = Instant::now();
                    for _ in 0..REPEATS {
                        x = fns[i].call(vms[i], x).unwrap();
                    }
                    let elapsed = start.elapsed().as_nanos();
                    answers[i] = black_box(x);
                    if round != 0 {
                        times[i].push(elapsed);
                    }
                }
                assert_eq!(answers[0], answers[1]);
            }
        }};
    }
    if name == "curve" {
        run!(i64, "curve");
    } else {
        run!(i32, "score");
    }
    println!(
        "{name}: {} native blocks per invocation",
        b.native_blocks() / (32 * REPEATS) as u64
    );
    let [a, b] = times;
    stats("VM ns/call", a, REPEATS as f64);
    stats("hybrid ns/call", b, REPEATS as f64);
}

fn start(module: &Module) -> Screen<'_> {
    let hosts = module
        .imports()
        .filter_map(|(from, name)| clock::resolve(from, name))
        .collect();
    Screen::resume_linked(module, Limits::default(), &[], |_| true, |_| {}, hosts).unwrap()
}

fn reader(folder: &Path, name: &str) {
    let wasm = std::fs::read(folder.join(format!("{name}.wasm"))).unwrap();
    let bytes = Module::compile(&wasm).unwrap().image().unwrap();
    let mut bind = vec![];
    for _ in 0..31 {
        let module = Module::load(&bytes).unwrap();
        let start = Instant::now();
        let bound = black_box(module.with_native(READER));
        bind.push(start.elapsed().as_nanos());
        drop(bound);
    }
    let plain = Module::load(&bytes).unwrap();
    let mixed = Module::load(&bytes).unwrap().with_native(READER);
    let (matched, total) = mixed.native_coverage();
    println!("{name}: {matched}/{total} matched functions");
    assert!(
        matched > 0,
        "set RNKIT_HYBRID_WASM to initial.wasm at build time"
    );
    stats("bind us", bind, 1000.);
    let mut screens = [start(&plain), start(&mixed)];
    assert_eq!(screens[0].commands(), screens[1].commands());
    let commands = decode(screens[0].commands().unwrap()).unwrap();
    let press = |label: &str| {
        let id = commands
            .iter()
            .find_map(|op| match op {
                Op::Standard(Command::Text(id, title)) if &**title == label => Some(*id),
                _ => None,
            })
            .unwrap();
        Input::Press(id).bytes()
    };
    let mut events = vec![press("Next page"), press("Previous page")];
    if name == "added" {
        events.push(press("Previous page"));
    }
    let ids = [screens[0].attachment(), screens[1].attachment()];
    let mut times = [vec![], vec![]];
    let before = screens[1].native_blocks();
    for i in 0..1024 {
        let input = &events[i % events.len()];
        for j in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            let commands = screens[j].input(&ids[j], input).unwrap();
            let elapsed = start.elapsed().as_nanos();
            if i >= 24 {
                times[j].push(elapsed);
            }
            if i == 0 {
                let expected = if name == "added" { "3 / 12" } else { "2 / 12" };
                assert!(decode(commands).unwrap().iter().any(|op| {
                    matches!(op, Op::Standard(Command::Text(_, s)) if &**s == expected)
                }));
            }
        }
        assert_eq!(screens[0].commands(), screens[1].commands(), "input {i}");
    }
    let blocks = screens[1].native_blocks() - before;
    assert!(blocks > 0);
    assert_eq!(
        screens[0].snapshot().unwrap(),
        screens[1].snapshot().unwrap()
    );
    println!("1024 equal input batches, {blocks} native blocks");
    let [a, b] = times;
    stats("VM us/input", a, 1000.);
    stats("hybrid us/input", b, 1000.);
}

fn main() {
    let source = include_str!("../baseline.wat");
    math("curve", source);
    math("pair", source);
    math(
        "edited callee",
        &source.replace("i32.const 3 i32.mul", "i32.const 5 i32.mul"),
    );
    math(
        "edited caller",
        &source.replace("i32.const 7 i32.add", "i32.const 9 i32.add"),
    );
    if let Some(folder) = std::env::args_os().nth(1) {
        for name in ["initial", "added", "removed"] {
            reader(Path::new(&folder), name);
        }
    }
}
