//! Sensitivity to variable lengths and non-identical recursive subproblems.
//! Keep separate from the paired 385-case corpus. No target-specific knobs.
use rnkit_vm::{Limits, Module};
use std::hint::black_box;
use std::time::Instant;

const GUEST: &str = r#"(module
    (func (export "mix") (param i32) (result i32) (local i32 i32)
        loop
            local.get 1 i32.const 97 i32.add i32.const 331 i32.mul
            local.get 1 i32.xor i32.const 7 i32.rotl
            local.get 2 i32.add local.set 2
            local.get 1 i32.const 1 i32.add local.tee 1
            local.get 0 i32.lt_u br_if 0
        end local.get 2)
    (func $reduce (export "reduce") (param i32) (result i32)
        local.get 0 i32.const 4 i32.lt_u if local.get 0 return end
        local.get 0 i32.const 2 i32.sub call $reduce
        local.get 0 i32.const 3 i32.sub call $reduce
        i32.xor i32.const 7 i32.mul))"#;

fn expected(name: &str, n: i32) -> i32 {
    match name {
        "mix" => (0..n).fold(0i32, |v, i| {
            v.wrapping_add((((i + 97) * 331) ^ i).rotate_left(7))
        }),
        "reduce" if n < 4 => n,
        "reduce" => (expected(name, n - 2) ^ expected(name, n - 3)).wrapping_mul(7),
        _ => unreachable!(),
    }
}

fn main() {
    let wasm = wat::parse_str(GUEST).unwrap();
    let kit = Module::compile(&wasm).unwrap();
    let mut vm = kit.instantiate(Limits::default()).unwrap();
    let engine = wasmi::Engine::default();
    let mut store = wasmi::Store::new(&engine, ());
    let m = wasmi::Module::new(&engine, &wasm[..]).unwrap();
    let w = wasmi::Linker::new(&engine)
        .instantiate_and_start(&mut store, &m)
        .unwrap();
    println!("function\tinput\tround\tcalls\twasmi_ns\trnkit_ns");
    // Optional, separate sweep around both the compact-tile and full-tile cutoffs.
    let sweep = std::env::args().skip(1).any(|s| s == "--sweep");
    let sizes: Vec<_> = if sweep {
        (1..=32).chain(60..=81).chain(125..=145).collect()
    } else {
        Vec::new()
    };
    for (name, inputs) in [
        (
            "mix",
            &[
                1, 8, 31, 63, 64, 65, 96, 127, 128, 129, 255, 256, 511, 1024, 4097,
            ][..],
        ),
        ("reduce", &[4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24][..]),
    ] {
        let inputs = match (sweep, name) {
            (true, "mix") => &sizes[..],
            (true, _) => continue,
            _ => inputs,
        };
        let f = kit.unary::<i32, i32>(name).unwrap();
        let g = w.get_typed_func::<i32, i32>(&store, name).unwrap();
        for &input in inputs {
            let result = expected(name, input);
            assert_eq!(f.call(&mut vm, input).unwrap(), result);
            assert_eq!(g.call(&mut store, input).unwrap(), result);
            let mut measure = |rnkit: bool, calls| {
                let t = Instant::now();
                if rnkit {
                    for _ in 0..calls {
                        black_box(f.call(&mut vm, black_box(input)).unwrap());
                    }
                } else {
                    for _ in 0..calls {
                        black_box(g.call(&mut store, black_box(input)).unwrap());
                    }
                }
                t.elapsed().as_nanos()
            };
            let mut calls = 4;
            for side in [false, true] {
                measure(side, calls);
                while measure(side, calls) < 500_000 && calls < 131072 {
                    calls *= 2;
                }
            }
            for round in 0..21 {
                let mut ns = [0; 2];
                for side in [round % 2, 1 - round % 2] {
                    ns[side] = measure(side == 1, calls);
                }
                println!("{name}\t{input}\t{round}\t{calls}\t{}\t{}", ns[0], ns[1]);
            }
        }
    }
}
