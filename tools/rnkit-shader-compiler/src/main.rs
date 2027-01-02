//! Artifacts are immutable by content. Only the index changes on a rebuild.
use rnkit_game_save::{FileGuard, atomic_write, read_bounded};
use rnkit_shader::{Limits, MAX_SOURCE, Program};
use serde_json::json;
use std::{
    env,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "rnkit-shader-compiler <input.wgsl> [--out DIR] [--target wgsl|msl|hlsl|spv|all] [--desktop]\nWithout --out, validate and print the resource interface. Default limits target mobile.";
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        return Err(HELP.into());
    };
    if path == "-h" || path == "--help" {
        writeln!(io::stdout(), "{HELP}")?;
        return Ok(());
    }
    let input = PathBuf::from(path);
    let mut output = None;
    let mut target = "all".to_string();
    let mut desktop = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--desktop") => desktop = true,
            Some("--out") => output = Some(PathBuf::from(args.next().ok_or(HELP)?)),
            Some("--target") => {
                target = args.next().and_then(|v| v.into_string().ok()).ok_or(HELP)?
            }
            _ => return Err(HELP.into()),
        }
    }
    if !matches!(target.as_str(), "wgsl" | "msl" | "hlsl" | "spv" | "all") {
        return Err(HELP.into());
    }
    let limits = if desktop {
        Limits::desktop()
    } else {
        Limits::default()
    };
    let source =
        read_bounded(&input, MAX_SOURCE).map_err(|e| format!("{} ({e})", input.display()))?;
    let program = Program::parse(
        &input.to_string_lossy(),
        std::str::from_utf8(&source)?,
        limits,
    )?;
    let mut index = json!({"version":1,"profile":if desktop{"desktop"}else{"portable"},
        "source":blake3::hash(&source).to_hex().as_str(),"interface":program.interface(),"artifacts":{}});
    if let Some(dir) = output {
        let manifest = dir.join("shader.json");
        if manifest.exists() && manifest.canonicalize()? == input.canonicalize()? {
            return Err("choose a separate output directory".into());
        }
        let _guard = FileGuard::try_acquire(&manifest)?;
        let wants = |ext: &str| target == "all" || target == ext;
        if wants("wgsl") {
            let text = program.wgsl()?;
            Program::parse("export.wgsl", &text, limits)?;
            index["artifacts"]["wgsl"] = json!({"path":put(&dir,"wgsl",text.as_bytes())?});
        }
        if wants("msl") {
            let m = program.metal()?;
            index["artifacts"]["msl"] = json!({"path":put(&dir,"metal",m.source.as_bytes())?,"entries":m.names,"sizes_buffer":30});
        }
        if wants("hlsl") {
            let h = program.hlsl()?;
            index["artifacts"]["hlsl"] = json!({"path":put(&dir,"hlsl",h.source.as_bytes())?,"entries":h.names,
                "sampler_index_space_base":128,"shader_model":"6.0"});
        }
        if wants("spv") {
            index["artifacts"]["spirv"] = json!({"path":put(&dir,"spv",&program.spirv()?)?});
        }
        atomic_write(&manifest, &serde_json::to_vec_pretty(&index)?)?;
    }
    let result = serde_json::to_string_pretty(&index)?;
    match writeln!(io::stdout().lock(), "{result}") {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e.into()),
    }
}
fn put(dir: &Path, ext: &str, bytes: &[u8]) -> io::Result<String> {
    let name = format!("{}.{ext}", blake3::hash(bytes).to_hex());
    let path = dir.join(&name);
    if read_bounded(&path, bytes.len()).ok().as_deref() != Some(bytes) {
        atomic_write(path, bytes)?;
    }
    Ok(name)
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
