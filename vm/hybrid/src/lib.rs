//! Native code built from the fixed integer fixture and, optionally, a
//! separately supplied local Reader baseline. These tables are independent.
use rnkit_vm_engine::hybrid::Compiled;

pub static BASELINE: &[Compiled] = include!(concat!(env!("OUT_DIR"), "/baseline.rs"));
pub static READER: &[Compiled] = include!(concat!(env!("OUT_DIR"), "/reader.rs"));
