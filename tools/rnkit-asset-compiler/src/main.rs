use rnkit_asset_compiler::{Options, build};
use rnkit_game_assets::Bundle;
use std::{
    env,
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

const HELP: &str = "rnkit-asset-compiler build MANIFEST.json --target ios|android|macos|windows|portable --out FILE.rnp [--cache DIR] [--jobs N]\nrnkit-asset-compiler inspect FILE.rnp [--verify]";
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let Some(cmd) = args.next() else {
        return Err(HELP.into());
    };
    if cmd == "-h" || cmd == "--help" {
        writeln!(io::stdout(), "{HELP}")?;
        return Ok(());
    }
    let path = PathBuf::from(args.next().ok_or(HELP)?);
    let result = if cmd == "inspect" {
        let mut pack = Bundle::open(path)?;
        let verify = match args.next() {
            None => false,
            Some(v) if v == "--verify" => true,
            _ => return Err(HELP.into()),
        };
        if args.next().is_some() {
            return Err(HELP.into());
        }
        if verify {
            pack.verify_all()?;
        }
        serde_json::json!({"platform":pack.index().platform,"verified":verify,"records":pack.index().records().collect::<Vec<_>>()})
    } else if cmd == "build" {
        let mut target = None;
        let mut out = None;
        let mut cache = None;
        let mut jobs = 2;
        while let Some(opt) = args.next() {
            let value = args.next().ok_or(HELP)?;
            match opt.to_str() {
                Some("--out") => out = Some(PathBuf::from(value)),
                Some("--cache") => cache = Some(PathBuf::from(value)),
                Some("--jobs") => jobs = value.to_str().ok_or(HELP)?.parse()?,
                Some("--target") => target = Some(value.to_str().ok_or(HELP)?.parse()?),
                _ => return Err(HELP.into()),
            }
        }
        let mut options = Options::new(target.ok_or(HELP)?, out.ok_or(HELP)?);
        if let Some(cache) = cache {
            options.cache = cache;
        }
        options.jobs = jobs;
        serde_json::to_value(build(&path, &options)?)?
    } else {
        return Err(HELP.into());
    };
    match writeln!(
        io::stdout().lock(),
        "{}",
        serde_json::to_string_pretty(&result)?
    ) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e.into()),
    }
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
