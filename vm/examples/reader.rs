//! Compare Reader output with native Rust and wasmi, with optional timings.
mod support;
use rnkit_vm::Module;
use std::time::Instant;
fn main() {
    let mut args = std::env::args_os().skip(1);
    let bytes = std::fs::read(args.next().expect("path to rnkit_vm_reader.wasm")).unwrap();
    let verify_only = match args.next() {
        Some(arg) if arg == "--verify-only" => true,
        None => false,
        _ => panic!("expected --verify-only"),
    };
    assert!(args.next().is_none());
    let start = (!verify_only).then(Instant::now);
    let module = Module::compile(&bytes).unwrap();
    let elapsed = start.map(|t| t.elapsed());

    let count = module.instruction_count();
    let mut cases = support::prepare(&bytes, module);
    println!("27 batches match native, wasmi, RNKit plain and RNKit optimized");
    let Some(elapsed) = elapsed else {
        return;
    };
    println!(
        "Wasm {} bytes, compile {:?}, {} optimized ops",
        bytes.len(),
        elapsed,
        count
    );
    let names = [
        "native",
        "host-wasmi",
        "host-rnkit",
        "wasmi",
        "rnkit-plain",
        "rnkit-optimized",
    ];
    // Alternate the order on each round, using longer batches for the
    // sub-microsecond model path. All sequences end on the starting page.
    measure(&mut cases[..3], &names[..3], 2048);
    cases.swap(4, 5);
    measure(&mut cases[3..5], &[names[3], names[5]], 128);
    measure(&mut cases[5..], &names[4..5], 128);
}

fn measure(cases: &mut [support::Case], names: &[&str], n: usize) {
    let mut times = vec![Vec::with_capacity(31); cases.len()];
    for case in cases.iter_mut() {
        case(n);
    }
    for round in 0..31 {
        for j in 0..cases.len() {
            let i = (round + j) % cases.len();
            let start = Instant::now();
            cases[i](n);
            times[i].push(start.elapsed().as_secs_f64() * 1e6 / n as f64);
        }
    }
    for (name, mut samples) in names.iter().zip(times) {
        samples.sort_by(f64::total_cmp);
        println!(
            "{name:18} p50 {:8.4} us  p95 {:8.4} us",
            samples[15], samples[29]
        );
    }
}
