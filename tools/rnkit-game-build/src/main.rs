//! Command-line adapter for rnkit game import. All arguments are local files
//! or data. Only a validated grid is allowed to replace existing work.
mod package;
mod tiles;
use rnkit_game_scene::import::{LIMIT, import};
use std::{
    env, fs,
    io::{Read, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if env::args_os()
        .nth(1)
        .is_some_and(|v| v == "--help" || v == "-h")
    {
        use clap::CommandFactory;
        package::BundleArgs::command().print_help()?;
        println!(
            "\nInspect a game project with doctor --project DIRECTORY [--target TARGET] [--json]"
        );
        println!("\nRebuild a project frame report with report CAPTURE_DIR");
        println!(
            "\nList or export a Studio layer with tiles SCENE [--layer NAME --out world.rntiles]"
        );
        println!("\nFor Tiled import, pass INPUT OUTPUT LAYER [LEVEL] [--replace]");
        return Ok(());
    }
    if env::args_os().nth(1).is_some_and(|v| v == "tiles") {
        use clap::Parser;
        return tiles::Tiles::parse_from(env::args_os().skip(1))
            .run()
            .map_err(Into::into);
    }
    if env::args_os().nth(1).is_some_and(|v| v == "source-plan") {
        let dir = env::args_os().nth(2).ok_or("missing project path")?;
        return package::source::plan(&PathBuf::from(dir)).map_err(Into::into);
    }
    if env::args_os().nth(1).is_some_and(|v| v == "android-app") {
        let dir = env::args_os().nth(2).ok_or("missing project path")?;
        return package::android::app::build(&PathBuf::from(dir)).map_err(Into::into);
    }
    if env::args_os().nth(1).is_some_and(|v| v == "doctor") {
        return package::doctor::run().map_err(Into::into);
    }
    if env::args_os().nth(1).is_some_and(|v| v == "bundle") {
        use clap::Parser;
        return package::BundleArgs::parse_from(env::args_os().skip(1))
            .run()
            .map_err(Into::into);
    }
    if env::args_os().len() == 3 && env::args_os().nth(1).is_some_and(|v| v == "report") {
        let dir = PathBuf::from(env::args_os().nth(2).unwrap());
        return package::write_report(&dir).map_err(Into::into);
    }
    let mut args = env::args_os().skip(1);
    let src = PathBuf::from(args.next().ok_or("missing input path")?);
    let out = PathBuf::from(args.next().ok_or("missing output path")?);
    let layer = args
        .next()
        .ok_or("missing layer")?
        .into_string()
        .map_err(|_| "invalid layer")?;
    let id = args
        .next()
        .unwrap_or_default()
        .into_string()
        .map_err(|_| "invalid level")?;
    let replace = args.next().is_some_and(|s| s == "--replace");
    if out.exists() && src.canonicalize()? == out.canonicalize()? {
        return Err("choose a different output file".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(&src)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    let map = import(&bytes, &layer, (!id.is_empty()).then_some(id.as_str()))?;
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir)?;
    }
    if replace {
        map.save(&out)?;
    } else {
        let data = serde_json::to_vec_pretty(&map)?;
        let mut file = fs::File::create_new(&out)?;
        file.write_all(&data)?;
        file.sync_all()?;
    }
    println!(
        "Imported {} x {} map into {}",
        map.size().0,
        map.size().1,
        out.display()
    );
    Ok(())
}
