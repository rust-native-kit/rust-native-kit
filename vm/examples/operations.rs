//! Time the same complete functions on both engines, in alternating order.
#[path = "support/operations.rs"]
mod operations;
use operations::Operations;
use std::time::Instant;
fn main() {
    let bytes = std::fs::read(std::env::args_os().nth(1).expect("suite.wasm")).unwrap();
    let mut suite = Operations::prepare(&bytes);
    println!("index\tround\tcalls\twasmi_ns\trnkit_ns");
    for i in 0..suite.len() {
        let mut n = 256;
        let mut measure = |kit, n| {
            let t = Instant::now();
            suite.run(i, kit, n);
            t.elapsed().as_nanos()
        };
        for kit in [false, true] {
            measure(kit, n);
            while measure(kit, n) < 500_000 && n < 131072 {
                n *= 2
            }
        }
        for round in 0..21 {
            let mut ns = [0; 2];
            for side in [round % 2, 1 - round % 2] {
                ns[side] = measure(side == 1, n);
            }
            println!("{i}\t{round}\t{n}\t{}\t{}", ns[0], ns[1]);
        }
    }
}
