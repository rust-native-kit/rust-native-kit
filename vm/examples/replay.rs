//! Compiler-free client of the Reader fixture. No reference engine is used.
#[path = "support/lifecycle.rs"]
mod lifecycle;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: replay reader.rnkb")?;
    let bytes = std::fs::read(path)?;
    let module = rnkit_vm::Module::load(&bytes)?;
    lifecycle::verify(&module);
    println!(
        "Reader: independent windows, reconnect, rejected and committed replacement, stale input"
    );
    Ok(())
}
