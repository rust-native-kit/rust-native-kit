//! Opt-in Studio window test. No global keystrokes, input injection, or
//! screen capture. Both the project and the report belong to this child.
use anyhow::{Context, Result, ensure};
use clap::Parser;
use std::{
    fs::{self, File},
    io::Write,
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[derive(Parser)]
#[command(about = "Test the Studio controls on a signed-in Windows desktop")]
struct Options {
    /// Build the check host on a machine without an interactive desktop.
    #[arg(long, conflicts_with = "prebuilt")]
    build_host: bool,
    /// Launch the existing check host without requiring Rust or .NET SDKs.
    #[arg(long)]
    prebuilt: bool,
    /// Keep this run's stages, startup diagnostics and result in a new file.
    #[arg(long, conflicts_with = "build_host")]
    report: Option<PathBuf>,
    /// Verify project-defined fields, pickers and undo on the same window.
    #[arg(long, conflicts_with = "build_host")]
    components: bool,
    /// Exercise the Project texture browser, sprite fields and playback.
    #[arg(long,conflicts_with_all=["build_host","components","runtime","review_scene"])]
    sprites: bool,
    /// Paint with this QA surface's input buffer, then use native XAML controls.
    #[arg(long,conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar","bodies","models","characters"])]
    tiles: bool,
    /// Inspect and replay a bounded tile detour.
    #[arg(long, conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar","bodies","models","characters","tiles"])]
    tile_route: bool,
    /// Link a horizontal floor, recover from a blocked start, play and single-step.
    #[arg(long,conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar","bodies","models","characters","tiles","tile_route","planar"])]
    floor_route: bool,
    /// Verify source replacement and a named animation through the Inspector.
    #[arg(long,conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar","bodies"])]
    models: bool,
    /// Author and replay the two physics presets through native controls.
    #[arg(long,conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar"])]
    bodies: bool,
    /// Add a locally controlled character and verify the live inspector.
    #[arg(long, conflicts_with_all=["build_host","components","runtime","review_scene","sprites","sidebar","bodies","models"])]
    characters: bool,
    #[arg(long)]
    planar: bool,
    /// Exercise 2D/3D switching on a copy of a self-contained scene.
    #[arg(long, conflicts_with_all = ["build_host", "components"])]
    review_scene: Option<PathBuf>,
    /// Replay orbit and wheel gestures, then switch between 2D and 3D.
    #[arg(long, requires = "review_scene")]
    camera: bool,
    /// Compare one renderer change, scoped to the isolated check process.
    #[arg(long, requires = "camera", value_parser = [
        "default", "parallel", "indirect",
    ])]
    probe_mode: Option<String>,
    /// Number of complete 3D to 2D and back transitions, each checked in WinUI.
    #[arg(long, requires = "review_scene", value_parser = clap::value_parser!(u16).range(1..=100))]
    switch_pairs: Option<u16>,
    /// Press the 2D control during an active primary orbit gesture.
    #[arg(long, requires = "camera")]
    drag_switch: bool,
    /// Maximize only the temporary check window before navigating.
    #[arg(long, requires = "review_scene")]
    maximize: bool,
    /// Scroll the outliner to the last item and back, and test left controls.
    #[arg(long, requires = "review_scene", conflicts_with = "camera")]
    sidebar: bool,
    /// Test the linked game surface and restoration of the editor.
    #[arg(long, conflicts_with_all = ["components", "review_scene"])]
    runtime: bool,
}

pub(super) fn check() -> Result<()> {
    let options = Options::parse();
    ensure!(
        !options.planar || options.bodies || options.characters,
        "Use --planar with --bodies or --characters."
    );
    // The build PC may not have an interactive desktop on its build
    // connection. Run that exact test host from a signed-in session too.
    let exe = if options.prebuilt {
        std::env::current_exe()?
            .parent()
            .and_then(std::path::Path::parent)
            .context("Missing example output folder")?
            .join("rnkit-studio-winui-check/output/RNKit.Studio.exe")
    } else {
        crate::windows_launch::build(true)?
    };
    ensure!(exe.is_file(), "Build the Studio window check first");
    if options.build_host {
        println!("{}", exe.display());
        return Ok(());
    }
    let dir = tempfile::tempdir()?;
    let project = dir.path().join("Studio 검사");
    fs::create_dir(&project)?;
    if options.runtime {
        super::input_files(&project)?;
    }
    if options.models {
        super::models::prepare(&project)?;
    }
    if options.floor_route {
        super::floor_fixture::prepare(&project)?;
    }
    if options.tile_route {
        super::navigation_fixture::prepare(&project)?;
    }
    if options.tiles {
        super::tiles::prepare(&project)?;
    }
    if options.sprites {
        super::sprites::prepare(&project)?;
    }
    if options.components {
        super::silence::write(&project)?;
        fs::write(
            project.join(rnkit_game::scene::ComponentCatalog::FILE_NAME),
            include_bytes!("../../../../crates/rnkit-game-scene/tests/data/game.components.json"),
        )?;
    }
    let report = std::path::absolute(
        options
            .report
            .unwrap_or_else(|| dir.path().join("window.txt")),
    )?;
    File::create_new(&report).context("Choose a new path for the Studio window report")?;
    let errors = dir.path().join("app-stderr.txt");
    let mut command = Command::new(&exe);
    let scene_path = project.join("scenes/main.scene");
    let original = if let Some(source) = &options.review_scene {
        let scene = rnkit_game::scene::SceneDocument::load(source)?;
        fs::create_dir_all(project.join("scenes"))?;
        scene.save(&scene_path)?;
        command.env("RNKIT_STUDIO_REVIEW_SCENE", "1");
        Some(fs::read(&scene_path)?)
    } else if options.tile_route || options.floor_route {
        command.env_remove("RNKIT_STUDIO_REVIEW_SCENE");
        None
    } else {
        command
            .arg("--create")
            .env_remove("RNKIT_STUDIO_REVIEW_SCENE");
        None
    };
    let mut child = command
        .arg("--project")
        .arg(&project)
        .args([
            "--dimension",
            if options.tile_route || options.planar {
                "2d"
            } else {
                "3d"
            },
            "--hz",
            "120",
        ])
        .env(
            "RNKIT_STUDIO_CHECK_CHARACTERS",
            if options.characters { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_BODIES",
            if options.bodies { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_SPRITES",
            if options.sprites { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_MODELS",
            if options.models { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_TILE_ROUTE",
            if options.floor_route {
                "3"
            } else if options.tile_route {
                "1"
            } else {
                "0"
            },
        )
        .env(
            "RNKIT_STUDIO_CHECK_TILES",
            if options.tiles { "1" } else { "0" },
        )
        .env("RNKIT_STUDIO_WINDOW_REPORT", &report)
        .env(
            "RNKIT_STUDIO_CHECK_SIDEBAR",
            if options.sidebar { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_DRAG_SWITCH",
            if options.drag_switch { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_MAXIMIZE",
            if options.maximize { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_SWITCH_PAIRS",
            options.switch_pairs.unwrap_or(6).to_string(),
        )
        .env(
            "RNKIT_STUDIO_CAMERA_MODE",
            options.probe_mode.as_deref().unwrap_or("default"),
        )
        .env(
            "RNKIT_STUDIO_CAMERA_CHECK",
            if options.camera { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_COMPONENTS",
            if options.components { "1" } else { "0" },
        )
        .env(
            "RNKIT_STUDIO_CHECK_RUNTIME",
            if options.runtime { "1" } else { "0" },
        )
        .env("RUST_BACKTRACE", "1")
        .stderr(File::create_new(&errors)?)
        .spawn()
        .context("launch the WinUI check window")?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if start.elapsed() > Duration::from_secs(75 + u64::from(options.switch_pairs.unwrap_or(6)))
        {
            // Kill only our own temporary test instance if XAML stops pumping.
            let _ = child.kill();
            child.wait()?;
            break None;
        }
        thread::sleep(Duration::from_millis(100));
    };
    let trace = fs::read_to_string(&report).unwrap_or_default();
    eprint!("{trace}");
    let mut journal = fs::OpenOptions::new().append(true).open(&report)?;
    writeln!(journal, "Host exit = {status:?}")?;
    let diagnostics = fs::read_to_string(errors).unwrap_or_default();
    if !diagnostics.is_empty() {
        eprintln!("{diagnostics}");
        writeln!(journal, "{diagnostics}")?;
    }
    let status = status.context("WinUI did not exit before the timeout")?;
    crate::windows_launch::check_exit(status)?;
    ensure!(
        trace.lines().last() == Some("PASS"),
        "WinUI workflow did not complete"
    );
    let scene = rnkit_game::scene::SceneDocument::load(&scene_path)?;
    if options.characters {
        super::bodies::verify_character(&scene_path, options.planar, true)?;
        writeln!(
            journal,
            "Verified character settings, ground contact and unchanged scene. PASS"
        )?;
        return Ok(());
    }
    if options.bodies {
        super::bodies::verify(&scene_path, options.planar)?;
        writeln!(
            journal,
            "Verified rigid bodies and unchanged starting poses. PASS"
        )?;
        return Ok(());
    }
    if options.models {
        super::models::verify(&scene_path)?;
        writeln!(
            journal,
            "Verified GLB source, named clip and playback. PASS"
        )?;
        return Ok(());
    }
    if options.floor_route {
        super::floor_fixture::verify(&scene_path)?;
        writeln!(
            journal,
            "Verified floor route, floor picker and live step. PASS"
        )?;
        return Ok(());
    }
    if options.tile_route {
        super::navigation_fixture::verify(&scene_path)?;
        writeln!(
            journal,
            "Verified tile route, wall picker and live step. PASS"
        )?;
        return Ok(());
    }
    if options.tiles {
        super::tiles::verify(&scene_path)?;
        ensure!(
            diagnostics.contains("RNKIT_TILES local pointer stroke"),
            "No terrain input recorded"
        );
        writeln!(
            journal,
            "Verified tile stroke, atlas and merged terrain. PASS"
        )?;
        return Ok(());
    }
    if options.sprites {
        super::sprites::verify(&scene_path)?;
        writeln!(journal, "Verified sprite source and playback. PASS")?;
        return Ok(());
    }
    if let Some(before) = original {
        if options.drag_switch {
            ensure!(
                diagnostics.contains("RNKIT_DRAG switched_to_2d"),
                "Missing drag before switch"
            );
        }
        if options.camera {
            ensure!(
                diagnostics.contains("RNKIT_CAMERA "),
                "Missing camera timings"
            );
        }
        ensure!(
            before == fs::read(&scene_path)?,
            "Preview changed the scene"
        );
        writeln!(
            journal,
            "Verified {} unchanged nodes. PASS",
            scene.nodes().len()
        )?;
        return Ok(());
    }
    if options.runtime {
        let tick = trace
            .lines()
            .find_map(|s| s.strip_prefix("Export tick=")?.parse::<u64>().ok())
            .context("Missing paused profiler tick")?;
        let recordings =
            fs::read_dir(project.join("target/rnkit/profiles"))?.collect::<Result<Vec<_>, _>>()?;
        ensure!(recordings.len() == 2, "Expected live and replayed captures");
        let replay_tick = trace
            .lines()
            .find_map(|s| s.strip_prefix("Replay tick=")?.parse::<u64>().ok())
            .context("Missing paused replay tick")?;
        let traces = recordings
            .iter()
            .map(|f| rnkit_game::inspect::Trace::open(f.path().join("frames.json")))
            .collect::<Result<Vec<_>, _>>()?;
        let replay = traces
            .iter()
            .find(|t| t.input.is_some())
            .context("Missing replayed trace")?;
        super::check_input_trace(&project, replay, replay_tick)?;
        writeln!(
            journal,
            "Replayed controls match game counters at {replay_tick} ticks {:?}",
            replay.input
        )?;
        let saved = traces
            .iter()
            .find(|t| t.input.is_none())
            .context("Missing live trace")?;
        ensure!(
            saved.profile.simulation_hz == Some(60)
                && saved.profile.target_hz == 120
                && saved.counters.get("Game ticks") == Some(tick),
            "Simulation or profiler budget mismatch"
        );
        ensure!(
            (2..=240).contains(&saved.frames.len()) && saved.summary().interval.samples > 0,
            "Missing or unbounded frame samples"
        );
        writeln!(
            journal,
            "Live profiler frames={} tick={tick} simulation=60 budget=120",
            saved.frames.len()
        )?;
        ensure!(
            scene.nodes().len() == 1,
            "Runtime wrote back an unsaved object"
        );
        let take_tick = trace
            .lines()
            .find_map(|s| s.strip_prefix("Recorded tick=")?.parse::<u64>().ok())
            .context("Missing recording tick")?;
        super::check_saved_input(&project, take_tick, true)?;
        let edges = |run: u8| {
            let tag = format!("RNKIT_TAKE run={run} ");
            diagnostics
                .lines()
                .filter_map(|line| line.split_once(&tag).map(|(_, v)| v))
                .collect::<Vec<_>>()
        };
        let recorded = edges(7);
        let played = edges(8);
        ensure!(
            recorded == played
                && recorded.len() == 2
                && recorded[0].contains("pressed=true")
                && recorded[1].contains("released=true"),
            "Game input differs at the tick boundary. Recorded {recorded:?}, played {played:?}."
        );
        writeln!(journal, "Verified input transitions {played:?}")?;
        writeln!(journal, "Recorded D + Space and replayed {take_tick} ticks")?;
        for run in 1..=8 {
            for event in ["open", "closed"] {
                let needle = format!("RNKIT_RUNTIME {event}={run} ");
                ensure!(
                    diagnostics.matches(&needle).count() == 1,
                    "Expected one {needle}"
                );
            }
        }
        writeln!(
            journal,
            "Verified eight project worlds retired, original document unchanged. PASS"
        )?;
        return Ok(());
    }
    ensure!(scene.nodes().count() == 2, "Edited scene did not persist");
    if options.components {
        let values = scene
            .nodes()
            .filter_map(|(_, node)| node.components.get("demo.control"))
            .collect::<Vec<_>>();
        ensure!(values.len() == 1, "Expected one edited project component");
        let c = values[0];
        ensure!(
            c["active"] == false && c["mode"] == "Monitor" && c["private"]["serial"] == 27,
            "Incorrect component fields or lost private data"
        );
        ensure!(
            c["target"] == rnkit_game::scene::NodeId(1).reference()
                && c["clip"]["$asset"] == "test.silent",
            "References did not persist"
        );
        writeln!(
            journal,
            "Verified component fields, references and private data."
        )?;
    }
    writeln!(journal, "Verified 2 saved nodes. PASS")?;
    println!("Passed WinUI control, viewport, playback and save checks");
    Ok(())
}
