//! Offline, local compiler. Refuse to overwrite a source or previous artifact.
use rnkit_vm::Module;
use std::{env, fs, io::Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(src), Some(out), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: rnkit-vmc input.wasm output.rnkb".into());
    };
    let bytes = fs::read(src)?;
    let module = Module::compile(&bytes)?;
    let artifact = module.image()?;
    fs::File::create_new(out)?.write_all(&artifact)?;
    println!(
        "{} Wasm bytes -> {} instructions, {} bytecode bytes",
        bytes.len(),
        module.instruction_count(),
        artifact.len()
    );
    Ok(())
}
