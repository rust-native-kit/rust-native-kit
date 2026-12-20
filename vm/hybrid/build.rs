//! The only place where native code is generated. Never build an edit here.
use rnkit_vm_engine::Module;
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=baseline.wat");
    let wasm = wat::parse_file("baseline.wat").unwrap();
    let baseline = Module::compile(&wasm).unwrap();
    fs::write(out.join("baseline.rs"), baseline.native_source()).unwrap();

    println!("cargo:rerun-if-env-changed=RNKIT_HYBRID_WASM");
    let source = match env::var_os("RNKIT_HYBRID_WASM") {
        None => "&[]".to_owned(),
        Some(file) => {
            let file = PathBuf::from(file).canonicalize().unwrap();
            println!("cargo:rerun-if-changed={}", file.display());
            Module::compile(&fs::read(file).unwrap())
                .unwrap()
                .native_source()
        }
    };
    fs::write(out.join("reader.rs"), source).unwrap();
}
