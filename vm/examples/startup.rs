//! Measure a new Reader module and instance in a running native process.
//! Filesystem, reference output checks and deallocation are off the clock.
use rnkit_vm::{Limits, Module};
use rnkit_vm_reader::{Reader, encode};
use std::time::Instant;

fn check(memory: &[u8], descriptor: i64, expected: &[u8]) {
    let offset = descriptor as u32 as usize;
    let size = (descriptor as u64 >> 32) as usize;
    assert_eq!(&memory[offset..][..size], expected);
}

fn sample(mode: &str, input: &[u8], expected: &[u8]) -> [u128; 4] {
    let start = Instant::now();
    let (loaded, bound, done);
    if mode == "wasmi" {
        let engine = wasmi::Engine::default();
        let module = wasmi::Module::new(&engine, input).unwrap();
        loaded = start.elapsed();
        let mut store = wasmi::Store::new(&engine, ());
        let instance = wasmi::Linker::new(&engine)
            .instantiate_and_start(&mut store, &module)
            .unwrap();
        let invoke = instance
            .get_typed_func::<i64, i64>(&store, "run_event")
            .unwrap();
        bound = start.elapsed();
        let descriptor = invoke.call(&mut store, 0).unwrap();
        done = start.elapsed();
        let mem = instance.get_memory(&store, "memory").unwrap();
        check(mem.data(&store), descriptor, expected);
    } else {
        let module = match mode {
            "rnkit" => Module::compile(input),
            "rnkb" => Module::load(input),
            _ => unreachable!(),
        }
        .unwrap();
        loaded = start.elapsed();
        let mut vm = module.instantiate(Limits::default()).unwrap();
        let invoke = module.unary::<i64, i64>("run_event").unwrap();
        bound = start.elapsed();
        let descriptor = invoke.call(&mut vm, 0).unwrap();
        done = start.elapsed();
        check(vm.memory(), descriptor, expected);
    }
    [
        loaded.as_nanos(),
        (bound - loaded).as_nanos(),
        (done - bound).as_nanos(),
        done.as_nanos(),
    ]
}

fn main() {
    let wasm = std::fs::read(std::env::args_os().nth(1).expect("reader.wasm")).unwrap();
    let rnkb = Module::compile(&wasm).unwrap().image().unwrap();
    let expected = encode(&Reader::default().dispatch(0));
    let mut modes = [("rnkit", &wasm), ("rnkb", &rnkb), ("wasmi", &wasm)];
    for (mode, input) in modes {
        sample(mode, input, &expected);
    }
    println!("round\tmode\tbytes\tload_ns\tbind_ns\tfirst_ns\ttotal_ns");
    for round in 0..21 {
        for (mode, input) in modes {
            let [load, bind, first, total] = sample(mode, input, &expected);
            println!(
                "{round}\t{mode}\t{}\t{load}\t{bind}\t{first}\t{total}",
                input.len()
            );
        }
        modes.rotate_left(1);
    }
}
