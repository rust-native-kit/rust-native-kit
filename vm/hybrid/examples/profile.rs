//! Sample current VM work in a separate process from the timing comparison.
mod reader;
use rnkit_vm_engine::Module;
use std::{
    collections::BTreeMap,
    path::Path,
    thread,
    time::{Duration, Instant},
};
use wasmparser::{KnownCustom, Name, Parser, Payload};

fn labels(wasm: &[u8]) -> BTreeMap<u32, String> {
    let mut names = BTreeMap::new();
    for item in Parser::new(0).parse_all(wasm) {
        if let Payload::CustomSection(s) = item.unwrap()
            && let KnownCustom::Name(parts) = s.as_known()
        {
            for part in parts {
                if let Name::Function(map) = part.unwrap() {
                    for entry in map {
                        let entry = entry.unwrap();
                        names.insert(
                            entry.index,
                            format!("{:#}", rustc_demangle::demangle(entry.name)),
                        );
                    }
                }
            }
        }
    }
    names
}

fn profile(folder: &Path, name: &str) {
    let wasm = std::fs::read(folder.join(format!("{name}.wasm"))).unwrap();
    let module = Module::compile(&wasm).unwrap();
    let names = labels(&wasm);
    let mut screen = reader::start(&module);
    let id = screen.attachment();
    let events = reader::events(&screen, name);
    for event in &events {
        event.check(screen.input(&id, &event.bytes).unwrap());
    }
    let sampler = screen.sampler();
    let (top, phases, n) = thread::scope(|scope| {
        let deadline = Instant::now() + Duration::from_millis(1000);
        let observer = scope.spawn(move || {
            let mut top = BTreeMap::new();
            let mut phases = BTreeMap::new();
            let mut n = 0;
            let mut seed = 1u32;
            while Instant::now() < deadline {
                if let Some((index, phase)) = sampler.sample() {
                    *top.entry(index).or_insert(0usize) += 1;
                    *phases.entry(phase).or_insert(0usize) += 1;
                    n += 1;
                }
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                thread::sleep(Duration::from_micros(25 + (seed >> 27) as u64));
            }
            (top, phases, n)
        });
        while Instant::now() < deadline {
            for event in &events {
                screen.input(&id, &event.bytes).unwrap();
            }
        }
        observer.join().unwrap()
    });
    assert!(n > 0);
    println!("{name}: {n} samples");
    for (phase, count) in phases {
        println!("  {phase:?} {:.1}%", 100. * count as f64 / n as f64);
    }
    let mut top: Vec<_> = top.into_iter().collect();
    top.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    for (index, count) in top.into_iter().take(12) {
        let label = names.get(&index).map_or("?", String::as_str);
        println!("  {:.1}% #{index} {label}", 100. * count as f64 / n as f64);
    }
}

fn main() {
    let folder = std::env::args_os()
        .nth(1)
        .expect("path to captured Wasm files");
    for name in ["initial", "rich", "collection"] {
        profile(Path::new(&folder), name)
    }
}
