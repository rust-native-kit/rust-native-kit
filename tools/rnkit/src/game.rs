//! Project templates use the same rnkit-game dependency as other RNKit apps.
mod add;
mod app;
mod develop;
#[cfg(test)]
mod guide_check;
mod kit;
mod level;
mod lifetime;
mod pair;
mod profile;
mod project;
mod replay;
mod report;
mod server;
mod suite;
mod sync;
mod trace;

use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand, ValueEnum};
use kit::Kit;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
#[derive(Args)]
pub struct Options {
    /// Local Rust Native Kit checkout containing crates/rnkit-game/Cargo.toml.
    #[arg(long, global = true)]
    kit_path: Option<PathBuf>,
    #[command(subcommand)]
    action: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Add rnkit-game to an existing RNKit app or Cargo workspace member.
    Add(add::Add),
    /// Resolve the package against its workspace Cargo.lock without compiling it.
    Sync(sync::Sync),
    /// Create a standalone game in a new directory.
    Init(InitArgs),
    /// Play the saved scene, automatically enabling its HUD and sound.
    Run(develop::Run),
    /// Add a scene to the project, or list the existing ones.
    Level(level::Level),
    /// Run a project or the built-in sample games.
    Demo(DemoArgs),
    /// Open RNKit Studio or check an authored project headlessly.
    Studio(project::Studio),
    /// Check a Cargo game dependency or validate a game.json project before building.
    Doctor {
        /// A package directory, Cargo.toml or game.json.
        #[arg(long, default_value = ".")]
        project: PathBuf,
        /// Also check target-specific assets, Rust target and packaging prerequisites.
        #[arg(long, value_enum)]
        target: Option<BuildTarget>,
        /// Emit one machine-readable report, including errors and suggested fixes.
        #[arg(long)]
        json: bool,
    },
    /// Test the current game.json project or, from the SDK, the engine and tools.
    Test(TestArgs),
    /// Create an optimized local app with the project's packaging scripts.
    Build {
        #[arg(long, value_enum)]
        target: BuildTarget,
        /// Defaults to the game in this directory or the SDK samples outside a project.
        #[arg(long)]
        project: Option<PathBuf>,
        /// Open the build on this desktop or the connected development device.
        #[arg(long)]
        run: bool,
    },
    /// Run the current project server or, outside a game, the sample server.
    Server(server::Server),
    /// List Studio tile layers, or export one as a seekable .rntiles file.
    Tiles(TilesArgs),
    /// Convert an orthogonal Tiled JSON layer or LDtk IntGrid into a map.
    Import(ImportArgs),
    /// Measure a game.json project, or run the bundled gallery benchmark.
    Profile(ProfileArgs),
    /// Inspect a trace, compare Studio recordings, or rebuild a capture directory's frames.html.
    Report(trace::Report),
    /// Measure game view teardown on a Mac, emulator or simulator, or verify a trace.
    Lifetime(lifetime::Check),
}

// Keep the debug Windows CLI within its main-thread stack budget. Each
// Args type builds its options in a separate function during clap setup.

#[derive(Args)]
struct InitArgs {
    directory: PathBuf,
    #[arg(long, default_value = "2d")]
    dimension: Dimension,
    /// Simulation rate for a new editable project.
    #[arg(long,value_parser=["60","120"],conflicts_with="with_studio")]
    hz: Option<String>,
    /// Start with an editable player, floor, physics and follow camera.
    #[arg(long, conflicts_with_all = ["multiplayer", "with_studio"])]
    player: bool,
    /// Give --player an editable analog stick and touch buttons.
    #[arg(long, requires = "player")]
    touch: bool,
    /// Replace the 2D --player floor with paintable tiles and collision.
    #[arg(long, requires = "player")]
    tiles: bool,
    /// Replace the 3D --player floor with hills, grass and a lake.
    #[arg(long, requires = "player", conflicts_with = "tiles")]
    landscape: bool,
    /// Add shared rules, a headless server and loopback clients for this scene.
    #[arg(long, conflicts_with = "with_studio")]
    multiplayer: bool,
    /// Copy the legacy sample maps, games and their dedicated editor.
    #[arg(long)]
    with_studio: bool,
}

#[derive(Args)]
struct DemoArgs {
    /// Path to a generated game. Defaults to the built-in games.
    #[arg(long)]
    project: Option<PathBuf>,
    #[arg(long)]
    dimension: Option<Dimension>,
    /// Join this project's loopback server. Defaults to port 7777.
    #[arg(long,requires="project",conflicts_with_all=["race","sfx","dimension"],num_args=0..=1,default_missing_value="7777",value_parser=clap::value_parser!(u16).range(1..))]
    connect: Option<u16>,
    /// Connect to the local two-player sample server.
    #[arg(long)]
    race: bool,
    /// Open a smaller local race window for player one or two.
    #[arg(long, requires = "race", value_parser=clap::value_parser!(u8).range(1..=2))]
    seat: Option<u8>,
    /// Enable synthesized game effects.
    #[arg(long)]
    sfx: bool,
}

#[derive(Args)]
struct TestArgs {
    /// A package folder, Cargo.toml or game.json, including existing RNKit app libraries.
    #[arg(long)]
    project: Option<PathBuf>,
    /// Run tests/NAME.rs, including ignored tests in that file (e.g. walk).
    #[arg(long, value_name = "NAME", conflicts_with_all = ["full","vendor"])]
    check: Option<String>,
    /// Replay one saved input file headlessly. Paths start at the game folder.
    #[arg(long,value_name="PATH",conflicts_with_all=["check","full","vendor"])]
    input_script: Option<PathBuf>,
    /// Add the missing tests/replay.rs to an existing ProjectScene game. Never replace files.
    #[arg(long, requires = "input_script")]
    install_replay: bool,
    /// Require a final game counter, e.g. --expect "Player grounded=1". Repeatable.
    #[arg(long,value_name="NAME=VALUE",requires="input_script",value_parser=replay::expectation)]
    expect: Vec<replay::Expected>,
    /// Build a scene-window project without graphics or audio output.
    #[arg(long, conflicts_with_all = ["full","vendor"])]
    headless: bool,
    /// Include every workspace crate and optional feature, including the renderer.
    #[arg(long)]
    full: bool,
    /// Run unit tests of the patched SDK dependencies. Combine with --full for both suites.
    #[arg(long, conflicts_with = "project")]
    vendor: bool,
}

#[derive(Args)]
struct TilesArgs {
    /// A saved .scene, .prefab or game project. Defaults to the current project.
    #[arg(default_value = ".")]
    source: PathBuf,
    /// Write a separate .rntiles archive. Omit to list layers and IDs.
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Exact layer name, useful across pages.
    #[arg(long, conflicts_with = "node", requires = "out")]
    layer: Option<String>,
    /// Numeric node ID shown in the layer list.
    #[arg(long, requires = "out")]
    node: Option<u64>,
    /// Add a page using the same layout and non-overlapping local chunk coordinates.
    #[arg(long, requires = "out")]
    page: Vec<PathBuf>,
    /// Allow replacement after the complete archive passes verification.
    #[arg(long, requires = "out")]
    replace: bool,
}

#[derive(Args)]
struct ImportArgs {
    source: PathBuf,
    output: PathBuf,
    #[arg(long, default_value = "Gameplay")]
    layer: String,
    /// Identifier to select in a multi-level LDtk project.
    #[arg(long)]
    level: Option<String>,
    /// Allow a valid conversion to replace the output file.
    #[arg(long)]
    replace: bool,
}

#[derive(Args)]
struct ProfileArgs {
    /// Defaults to the current game.json project or, outside a project, the gallery.
    #[arg(long)]
    project: Option<PathBuf>,
    /// Compare the same 180 ticks on different displays, one tick per frame.
    #[arg(long)]
    fixed_step: bool,
    /// A mobile profile installs the development build on the selected test device.
    #[arg(long, value_enum, default_value = "desktop")]
    target: ProfileTarget,
    /// Independent launches of the project, or repetitions of both gallery scenes.
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(u32).range(1..=1000))]
    rounds: u32,
    /// Collect render CPU timing and available OS presentation times in a game.json project.
    #[arg(long)]
    render_stats: bool,
    #[command(flatten)]
    output: profile::Output,
    #[command(flatten)]
    measurement: profile::Measurement,
}

#[derive(Clone, Copy, ValueEnum)]
enum ProfileTarget {
    /// This Mac or Windows PC. Also accepts its native name, macos or windows.
    #[cfg_attr(target_os = "macos", value(alias = "macos"))]
    #[cfg_attr(windows, value(alias = "windows"))]
    Desktop,
    Android,
    IosSim,
    /// Development-signed iPhone or iPad QA bundle. Requires --device.
    Ios,
}
#[derive(Clone, Copy, ValueEnum)]
enum BuildTarget {
    /// Build a Mac app. On macOS, desktop selects the same target.
    #[cfg_attr(target_os = "macos", value(alias = "desktop"))]
    Macos,
    /// Build a Windows app. On Windows, desktop selects the same target.
    #[cfg_attr(windows, value(alias = "desktop"))]
    Windows,
    Android,
    /// Physical iPhone or iPad. Development signing is optional for a build.
    Ios,
    IosSim,
}
fn build(root: &Path, target: BuildTarget, run: bool) -> Result<()> {
    let script = match target {
        BuildTarget::Macos => "desktop/macos.sh",
        BuildTarget::Windows if !cfg!(windows) => {
            ensure!(!run, "run the cross-compiled executable on a Windows PC");
            "desktop/windows-cross.sh"
        }
        BuildTarget::Windows => "desktop/windows.ps1",
        BuildTarget::Android => "mobile/android.sh",
        BuildTarget::Ios | BuildTarget::IosSim => "mobile/ios.sh",
    };
    ensure!(
        root.join("Cargo.toml").is_file() && root.join(script).is_file(),
        "expected game project at {}",
        root.display()
    );
    let windows = cfg!(windows) && matches!(target, BuildTarget::Windows);
    let mut command = if windows {
        let mut ps = Command::new("powershell.exe");
        ps.args(["-NoProfile", "-File"]);
        ps
    } else {
        Command::new("bash")
    };
    command
        .current_dir(root)
        .arg(script)
        .env("GAME_PROFILE", "play");
    if matches!(target, BuildTarget::Ios | BuildTarget::IosSim) {
        command.env(
            "RNKIT_IOS_TARGET",
            if matches!(target, BuildTarget::Ios) {
                "device"
            } else {
                "sim"
            },
        );
    }
    // Generated games resolve once, then all builds use their project lock.
    resolve_lock(root)?;
    if run {
        command.arg(if windows { "-Run" } else { "run" });
    }
    ensure!(
        command
            .env_remove("RUSTUP_TOOLCHAIN")
            .status()
            .with_context(|| format!("run {script}"))?
            .success(),
        "game package failed"
    );
    Ok(())
}
#[derive(Clone, Copy, ValueEnum)]
enum Dimension {
    #[value(name = "2d")]
    Flat,
    #[value(name = "3d")]
    Deep,
}
fn resolve_lock(root: &Path) -> Result<()> {
    // A workspace member shares the root lock. Running generate-lockfile
    // from a member with no local Cargo.lock would rewrite the existing one.
    let workspace = add::workspace(&std::path::absolute(root)?.join("Cargo.toml"))?;
    if !workspace.with_file_name("Cargo.lock").try_exists()? {
        ensure!(
            Command::new("cargo")
                .env_remove("RUSTUP_TOOLCHAIN")
                .current_dir(root)
                .arg("generate-lockfile")
                .status()?
                .success(),
            "resolve game dependencies"
        );
    }
    Ok(())
}
impl Options {
    pub fn execute(mut self) -> Result<()> {
        self.action.select_project(Path::new("."))?;
        if let Action::Sync(ref sync) = self.action {
            return sync.run();
        }
        if let Action::Add(ref add) = self.action {
            return add.run(self.kit_path);
        }
        if let Action::Run(ref args) = self.action {
            return args.execute(self.kit_path);
        }
        if let Action::Demo(DemoArgs {
            project: Some(ref path),
            dimension: None,
            connect,
            race: false,
            sfx: false,
            ..
        }) = self.action
            && let Some(root) = project::game_root(path)
            && develop::standard(&root)
        {
            return develop::Run::from_demo(root, connect).execute(self.kit_path);
        }
        if let Action::Level(ref level) = self.action {
            return level.run();
        }
        if let Action::Studio(ref args) = self.action
            && !args.sample
        {
            return args.run(self.kit_path);
        }
        if let Action::Server(ref server) = self.action
            && let Some(project) = server.project.as_ref()
        {
            return server.run(project);
        }
        if let Action::Init(InitArgs {
            directory,
            player,
            touch,
            tiles,
            landscape,
            multiplayer,
            dimension,
            with_studio,
            hz,
        }) = self.action
        {
            let kit = Kit::find(self.kit_path)?;
            return init(
                &kit,
                &directory,
                dimension,
                if player {
                    Template::Player {
                        touch,
                        tiles,
                        land: landscape,
                    }
                } else if multiplayer {
                    Template::Multiplayer
                } else if with_studio {
                    Template::Sample
                } else {
                    Template::Single
                },
                if hz.as_deref() == Some("120") {
                    120
                } else {
                    60
                },
            );
        }
        if let Action::Doctor {
            project,
            target,
            json,
        } = self.action
        {
            // Use the SDK reader even when the project's manifest is damaged.
            let kit = Kit::of(self.kit_path, &project).or_else(|_| Kit::find(None))?;
            let mut cmd = kit.tool("rnkit-game-build", &["--quiet"])?;
            cmd.args(["doctor", "--project"])
                .arg(std::path::absolute(&project)?);
            if let Some(target) = target {
                cmd.arg("--target")
                    .arg(target.to_possible_value().unwrap().get_name());
            }
            if json {
                cmd.arg("--json");
            }
            ensure!(
                cmd.status()
                    .context("start the SDK diagnostic tool")?
                    .success(),
                "game project checks failed"
            );
            return Ok(());
        }
        if let Action::Report(args) = self.action {
            return args.run(self.kit_path);
        }
        if let Action::Profile(ProfileArgs {
            project,
            target,
            rounds,
            render_stats,
            fixed_step,
            output,
            measurement,
        }) = &self.action
        {
            if let Some(root) = project.as_deref().and_then(project::game_root) {
                ensure!(
                    !fixed_step,
                    "--fixed-step is for the gallery. Project captures use the game's clock"
                );
                let kit = Kit::of(self.kit_path.clone(), &root)?;
                let dir = root.canonicalize()?;
                resolve_lock(&dir)?;
                let mut cmd =
                    measurement.command(&kit, &dir, *target, *rounds, *render_stats, output)?;
                if !cmd.status().context("launch project profiler")?.success() {
                    return Err(sync::failure(
                        &dir,
                        "project capture or timing checks failed",
                    ));
                }
                return Ok(());
            }
            ensure!(
                measurement.is_default() && !matches!(target, ProfileTarget::Ios),
                "device selection, configuration and iOS hardware profiling need --project with game.json"
            );
        }
        if let Action::Build {
            target,
            project: Some(ref root),
            run,
        } = self.action
        {
            if let Some(root) = project::game_root(root) {
                let kit = Kit::of(self.kit_path.clone(), &root)?;
                let project = root.canonicalize().context("open game project")?;
                resolve_lock(&project)?;
                let mut cmd = kit.tool("rnkit-game-build", &[])?;
                cmd.args(["bundle", "--project"])
                    .arg(&project)
                    .arg("--target")
                    .arg(target.to_possible_value().unwrap().get_name());
                if run {
                    cmd.arg("--run");
                }
                if !cmd.status()?.success() {
                    return Err(sync::failure(&project, "game packaging failed"));
                }
                return Ok(());
            }
            return build(root, target, run);
        }
        if let Action::Test(TestArgs {
            full,
            vendor,
            project,
            check,
            input_script,
            install_replay,
            expect,
            headless,
        }) = self.action
        {
            if let Some(p) = project {
                let replay = input_script.as_deref().map(|path| replay::Options {
                    path,
                    expect: &expect,
                    install: install_replay,
                });
                return suite::project(&p, full, self.kit_path, check.as_deref(), headless, replay);
            }
            return suite::sdk(Kit::find(self.kit_path)?.folder()?, full, vendor);
        }
        if let Action::Tiles(TilesArgs {
            source,
            out,
            layer,
            node,
            page,
            replace,
        }) = self.action
        {
            let source = std::path::absolute(source)?;
            let kit = Kit::of(self.kit_path, &source)?;
            let mut cmd = kit.tool("rnkit-game-build", &["--quiet"])?;
            cmd.arg("tiles").arg(source);
            if let Some(out) = out {
                cmd.arg("--out").arg(std::path::absolute(out)?);
            }
            if let Some(name) = layer {
                cmd.arg("--layer").arg(name);
            }
            if let Some(id) = node {
                cmd.arg("--node").arg(id.to_string());
            }
            for path in page {
                cmd.arg("--page").arg(std::path::absolute(path)?);
            }
            if replace {
                cmd.arg("--replace");
            }
            ensure!(
                cmd.status().context("launch tile archive tool")?.success(),
                "game tile export failed"
            );
            return Ok(());
        }
        if let Action::Import(ImportArgs {
            source,
            output,
            layer,
            level,
            replace,
        }) = self.action
        {
            let mut c = Kit::find(self.kit_path)?.tool("rnkit-game-build", &[])?;
            c.arg(std::path::absolute(source)?)
                .arg(std::path::absolute(output)?)
                .arg(layer)
                .arg(level.unwrap_or_default());
            if replace {
                c.arg("--replace");
            }
            ensure!(
                c.status().context("launch asset importer")?.success(),
                "game import failed"
            );
            return Ok(());
        }
        let project = match &self.action {
            Action::Studio(args) => args.project.as_deref(),
            Action::Demo(DemoArgs { project, .. })
            | Action::Profile(ProfileArgs { project, .. }) => project.as_deref(),
            _ => None,
        };
        let built_in = project.is_none();
        let sdk = if let Some(project) = project {
            let path = project.canonicalize().context("game project not found")?;
            ensure!(
                path.join("Cargo.toml").is_file() && path.join("src/main.rs").is_file(),
                "expected a game project at {}",
                path.display()
            );
            if matches!(
                self.action,
                Action::Studio(_)
                    | Action::Profile(_)
                    | Action::Demo(DemoArgs { race: true, .. })
                    | Action::Demo(DemoArgs { sfx: true, .. })
            ) {
                ensure!(
                    path.join("src/editor.rs").is_file(),
                    "this command requires a project created with --with-studio"
                );
            }
            resolve_lock(&path)?;
            path
        } else {
            let kit = Kit::find(self.kit_path)?;
            let sdk = kit
                .folder()?
                .join("examples/sunward")
                .canonicalize()
                .context("Sunward examples not found under --kit-path")?;
            ensure!(
                sdk.join("Cargo.toml").is_file(),
                "missing examples/sunward/Cargo.toml"
            );
            sdk
        };
        let game_cargo = || {
            let mut command = Command::new("cargo");
            command.current_dir(&sdk);
            command
        };
        let mut cargo = game_cargo();
        if let Action::Lifetime(check) = self.action {
            return check.run(&sdk, cargo);
        }
        if let Action::Demo(DemoArgs {
            connect: Some(port),
            ..
        }) = &self.action
        {
            server::connect(&mut cargo, &sdk, *port)?;
        }
        cargo.args(["run", "--locked"]);
        match self.action {
            Action::Init(_) => unreachable!(),
            Action::Server(_) => {
                cargo.args(["-p", "sunward-rules"]);
            }
            Action::Build { target, run, .. } => return build(&sdk, target, run),
            Action::Test(_) | Action::Tiles(_) | Action::Import(_) => unreachable!(),
            action => {
                if built_in {
                    cargo.args(["-p", "rnkit-gallery", "--bin", "rnkit-gallery"]);
                }
                if !matches!(action, Action::Profile(_)) && std::env::var_os("RNKIT_ART").is_none()
                {
                    let art = sdk.join(if built_in { "gallery/art" } else { "art" });
                    if art.is_dir() {
                        cargo.env("RNKIT_ART", art);
                    }
                }
                cargo.args(["--profile", "play"]);
                if matches!(action, Action::Demo(DemoArgs { sfx: true, .. })) {
                    cargo.args(["--features", "sfx"]);
                }
                if let Action::Profile(ProfileArgs {
                    target,
                    rounds,
                    render_stats,
                    fixed_step,
                    output,
                    ..
                }) = action
                {
                    if !matches!(target, ProfileTarget::Desktop) {
                        let (platform, name) = match target {
                            ProfileTarget::Android => (BuildTarget::Android, "android"),
                            ProfileTarget::IosSim => (BuildTarget::IosSim, "ios-sim"),
                            ProfileTarget::Desktop | ProfileTarget::Ios => unreachable!(),
                        };
                        let destination = output.prepare(&sdk, name)?;
                        let mut script = Command::new("bash");
                        if let Some(dir) = &destination {
                            script.env("RNKIT_CAPTURE_OUT", dir);
                        } else {
                            script.env_remove("RNKIT_CAPTURE_OUT");
                        }
                        build(&sdk, platform, false)?;
                        ensure!(
                            script
                                .current_dir(&sdk)
                                .args([
                                    "mobile/profile.sh",
                                    name,
                                    &rounds.to_string(),
                                    if render_stats { "1" } else { "0" },
                                    if fixed_step { "1" } else { "0" },
                                    if built_in { "0" } else { "1" },
                                ])
                                .status()?
                                .success(),
                            "mobile profiling failed"
                        );
                        if let Some(dir) = destination {
                            report::write(&dir)?;
                            output.verify(&dir, rounds)?;
                        }
                        return Ok(());
                    }
                    cargo.env("RNKIT_ROUNDS", rounds.to_string());
                    if fixed_step {
                        cargo.env("RNKIT_STEP_PER_FRAME", "1");
                    }
                    if !built_in {
                        cargo.env("RNKIT_PROFILE_MAPS", "1");
                    }
                    if render_stats {
                        cargo.env("RNKIT_RENDER_STATS", "1");
                    }
                    let destination = output.prepare(&sdk, "desktop")?;
                    let out = destination
                        .clone()
                        .unwrap_or_else(|| sdk.join("target/captures"));
                    fs::create_dir_all(&out)?;
                    cargo.env("RNKIT_CAPTURE", &out);
                    println!("Captures in {}", out.display());
                    ensure!(
                        cargo.status().context("launch game profiler")?.success(),
                        "game profiling failed"
                    );
                    if destination.is_some() || out.join("frames.csv").is_file() {
                        report::write(&out)?;
                    }
                    return destination
                        .as_deref()
                        .map_or(Ok(()), |dir| output.verify(dir, rounds));
                }
                cargo.arg("--");
                match action {
                    Action::Studio(_) => {
                        cargo.arg("--studio");
                    }
                    Action::Demo(DemoArgs {
                        race: true, seat, ..
                    }) => {
                        if let Some(seat) = seat {
                            cargo.env("RNKIT_SEAT", seat.to_string());
                        }
                        cargo.arg("--race");
                    }
                    Action::Demo(DemoArgs {
                        dimension: Some(Dimension::Deep),
                        ..
                    }) => {
                        cargo.arg("--3d");
                    }
                    Action::Demo(DemoArgs {
                        dimension: Some(Dimension::Flat),
                        ..
                    }) => {
                        cargo.arg("--2d");
                    }
                    _ => (),
                }
            }
        }
        ensure!(
            cargo.status().context("launch cargo")?.success(),
            "game command failed"
        );
        Ok(())
    }
}
/// `rnkit studio`, which works in any folder.
pub fn studio(project: Option<PathBuf>, kit: Option<PathBuf>) -> Result<()> {
    project::start(project, kit)
}
// A shared, lower-case identifier for Apple and Android. Escape punctuation,
// upper-case letters and the escape byte so two projects never share saves.
fn application_id(name: &str) -> String {
    use std::fmt::Write;
    let mut id = String::from("dev.rnkit.game");
    for b in name.bytes() {
        if (b.is_ascii_lowercase() && b != b'x') || b.is_ascii_digit() {
            id.push(char::from(b));
        } else {
            write!(id, "x{b:02x}").unwrap();
        }
    }
    id
}
#[cfg(test)]
fn kit_root(example: &Path) -> Result<&Path> {
    example
        .parent()
        .and_then(Path::parent)
        .filter(|kit| kit.join("crates/rnkit-game/Cargo.toml").is_file())
        .context("the RNKit checkout is missing crates/rnkit-game")
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Template {
    Single,
    Player {
        touch: bool,
        tiles: bool,
        land: bool,
    },
    Multiplayer,
    Sample,
}

fn init(kit: &Kit, dir: &Path, dimension: Dimension, template: Template, hz: u32) -> Result<()> {
    ensure!(
        !matches!(
            (template, dimension),
            (Template::Player { tiles: true, .. }, Dimension::Deep)
        ),
        "Tile floors need a 2D scene. Use --player --tiles --dimension 2d or remove --tiles for 3D."
    );
    ensure!(
        !matches!(
            (template, dimension),
            (Template::Player { land: true, .. }, Dimension::Flat)
        ),
        "A landscape needs a 3D scene. Use --player --landscape --dimension 3d."
    );
    let with_studio = template == Template::Sample;
    let multiplayer = template == Template::Multiplayer;
    let name = dir
        .file_name()
        .and_then(|s| s.to_str())
        .context("choose a new directory with an ASCII package name")?;
    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c)),
        "use letters, digits, - or _ and start with a letter"
    );
    kit.check()?;
    let sdk_source = kit.source("rnkit-game")?;
    // The 3D template can activate Mesh2d later via scene-ui. Patching
    // the source does not enable the renderer until this feature is used.
    let patches = kit.patches()?;
    let (feature, scene) = match dimension {
        Dimension::Flat => ("2d", include_str!("game/flat.rs.in")),
        Dimension::Deep => ("3d", include_str!("game/deep.rs.in")),
    };
    let features = if with_studio {
        r#""window", "2d", "3d""#
    } else if multiplayer {
        r#""net-online""#
    } else {
        ""
    };
    // Keep the library an rlib only. Cargo gives a combined rlib/cdylib one
    // file name for all feature selections, so Studio and the game would
    // overwrite each other's build. Android packaging requests the cdylib.
    // Its unversioned name still has to differ between projects.
    let app_id = application_id(name);
    let entry = format!("{}_entry", app_id.rsplit('.').next().unwrap());
    let mut manifest = format!(
        r#"[workspace]

[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
name = "{entry}"
crate-type = ["rlib"]

[dependencies]
rnkit-game = {{ {sdk_source}, default-features = false, features = [{features}] }}

{patches}
[profile.dev]
debug = 0

[profile.release]
opt-level = 3
lto = "thin"

[profile.play]
inherits = "release"
lto = false
strip = "debuginfo"
codegen-units = 16
"#
    );
    if multiplayer {
        manifest=manifest.replacen("[workspace]", "[workspace]\nmembers = [\"rules\", \"server\"]\ndefault-members = [\".\"]\nresolver = \"3\"",1)
            .replacen("[dependencies]", &format!("[dependencies]\ngame-rules = {{ path = \"rules\", package = \"{name}-rules\" }}"),1);
    }
    if !with_studio {
        return project::Starter {
            kit,
            net_sdk: multiplayer.then_some(sdk_source.as_str()),
            template,
            name,
            library: &entry,
            bundle: &app_id,
            manifest: &manifest,
            dimension: feature,
            presenter: scene,
            hz,
        }
        .create(dir);
    }
    let folder = kit.folder()?;
    let sdk = folder.join("examples/sunward");
    // Read the templates first. An incomplete SDK must not leave a half
    // initialized project, and an existing directory must never be overwritten.
    let mut files = Vec::new();
    let context = |file: &Path| {
        format!(
            "--with-studio requires the legacy sample in examples/sunward. Cannot read {}",
            file.display()
        )
    };
    let read_text = |file: PathBuf| fs::read_to_string(&file).with_context(|| context(&file));
    let art = sdk.join("gallery/art/player.png");
    let player_art = fs::read(&art).with_context(|| context(&art))?;
    for path in [
        "mobile/android.sh",
        "mobile/profile.sh",
        "mobile/ios.sh",
        "mobile/Info.plist",
        "mobile/AndroidManifest.xml",
        "desktop/windows.ps1",
        "desktop/windows-cross.sh",
        "desktop/check-windows.cmd",
        "desktop/macos.sh",
    ] {
        let data = read_text(sdk.join(path))?;
        files.push((
            path,
            data.replace("dev.rnkit.sunward", &app_id)
                .replace("rnkit_gallery", &entry)
                .replace("rnkit-gallery", name)
                .replace("Sunward", name),
        ));
    }
    {
        let dep = |part: &str| toml_edit::Value::from(folder.join(part).to_string_lossy().as_ref());
        manifest.push_str(&format!(
            r#"
[dependencies.sunward-rules]
path = "rules"

[dependencies.serde_json]
version = "1"

[dependencies.bevy]
version = "=0.20.1"
default-features = false

[dependencies.png]
version = "0.18"

[build-dependencies.png]
version = "0.18"

[build-dependencies.rnkit-game-scene]
path = {}

[dev-dependencies]
tempfile = "3"

[features]
sfx = ["rnkit-game/audio"]
"#,
            dep("crates/rnkit-game-scene")
        ));
        // Keep gameplay code local. Tweaking gravity, AI or the server should
        // never mean editing the shared SDK or affecting a sibling game.
        files.push((
            "rules/Cargo.toml",
            format!(
                r#"[package]
name = "sunward-rules"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
rnkit-game = {{ {sdk_source}, default-features = false }}
"#
            ),
        ));
        for file in [
            "rules/src/lib.rs",
            "rules/src/main.rs",
            "rules/src/race.rs",
            "rules/assets/harbor.json",
            "rules/assets/grove.json",
        ] {
            files.push((file, read_text(sdk.join(file))?));
        }
        for file in [
            "build.rs",
            "src/lib.rs",
            "src/editor.rs",
            "src/layout.rs",
            "src/view.rs",
            "src/sound.rs",
            "src/strip.rs",
            "src/online.rs",
            "src/profile.rs",
            "src/pip.gltf",
        ] {
            let mut data = read_text(sdk.join("gallery").join(file))?;
            if file == "src/lib.rs" {
                data = data.replace("RNKit   /   Sunward", name);
                if matches!(dimension, Dimension::Deep) {
                    data = data.replace(
                        r#"std::env::args().any(|a| a == "--3d")"#,
                        r#"!std::env::args().any(|a| a == "--2d")"#,
                    );
                }
            }
            files.push((file, data));
        }
        for (dest, source) in [
            ("levels/harbor.json", "harbor.json"),
            ("levels/grove.json", "grove.json"),
        ] {
            files.push((dest, read_text(sdk.join("rules/assets").join(source))?));
        }
    }
    fs::create_dir(dir).with_context(|| format!("create new directory {}", dir.display()))?;
    {
        fs::create_dir(dir.join("art"))?;
        fs::write(dir.join("art/player.png"), player_art)?;
    }
    for (relative, contents) in files {
        let dest = dir.join(relative);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(&dest, contents)?;
        #[cfg(unix)]
        if relative.ends_with(".sh") {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dest, fs::Permissions::from_mode(0o755))?;
        }
    }
    fs::write(dir.join("Cargo.toml"), manifest)?;
    fs::write(
        dir.join("src/main.rs"),
        format!(
            "#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = \"windows\")]\nfn main() -> rnkit_game::bevy::app::AppExit {{ {entry}::run() }}\n"
        ),
    )?;
    fs::write(
        dir.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.97.1\"\nprofile = \"minimal\"\n",
    )?;
    fs::write(dir.join(".gitignore"), "/target/\n")?;
    let tips = {
        "Run `cargo run -- --studio` to paint maps. Use Tab to switch dimensions, S to save, L to reload, Z/Y to undo/redo and F2 to play.\n\nEdit `rules/src/lib.rs` for game logic and `src/view.rs` for the visuals. Use `rnkit game test --project .` to check your maps and gameplay. The scripts package your saved `levels/` maps. F5 always plays a recording on the original maps.\n"
    };
    fs::write(
        dir.join("README.md"),
        format!(
            "# {name}\n\nRun `cargo run` here to generate Cargo.lock and play.\n\n{tips}\nBuild locally with `desktop/macos.sh` or `desktop/windows.ps1`. For development devices use `mobile/ios.sh run` on a booted Apple Silicon iOS simulator or `mobile/android.sh run` on an arm64 Android device. See the SDK game README for prerequisites.\n"
        ),
    )?;
    println!("Created {feature} game. Run cargo run in {}", dir.display());
    println!("Press F2 to edit or run cargo run -- --studio");
    println!("After the first build, use the scripts in mobile/ or desktop/ to package it.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn game_run_defaults_to_the_project_and_allows_a_custom_port() {
        let cli = || Options::augment_args(clap::Command::new("game"));
        let m = cli()
            .try_get_matches_from(["game", "run", "--connect"])
            .unwrap();
        let forwarded = cli()
            .try_get_matches_from(["game", "run", "--", "--level", "test scene", "--connect"])
            .unwrap();
        assert_eq!(
            forwarded
                .subcommand_matches("run")
                .unwrap()
                .get_many::<std::ffi::OsString>("game_args")
                .unwrap()
                .map(|a| a.to_string_lossy())
                .collect::<Vec<_>>(),
            ["--level", "test scene", "--connect"]
        );
        assert!(
            cli()
                .try_get_matches_from(["game", "run", "--build-only", "--", "--level"])
                .is_err()
        );
        let opts = m.subcommand_matches("run").unwrap();
        assert_eq!(opts.get_one::<PathBuf>("project").unwrap(), Path::new("."));
        assert_eq!(opts.get_one::<u16>("connect"), Some(&7777));
        assert!(
            cli()
                .try_get_matches_from(["game", "run", "--connect", "9123", "--project", "my game"])
                .is_ok()
        );
        assert!(
            cli()
                .try_get_matches_from(["game", "run", "--connect", "--build-only"])
                .is_err()
        );
    }
    #[test]
    fn doctor_infers_the_current_package_and_accepts_target_and_json() {
        let cli = || Options::augment_args(clap::Command::new("game"));
        let m = cli().try_get_matches_from(["game", "doctor"]).unwrap();
        assert_eq!(
            m.subcommand_matches("doctor")
                .unwrap()
                .get_one::<PathBuf>("project")
                .unwrap(),
            Path::new(".")
        );
        let m = cli()
            .try_get_matches_from([
                "game",
                "doctor",
                "--project",
                "A project/game.json",
                "--target",
                "ios-sim",
                "--json",
            ])
            .unwrap();
        let doctor = m.subcommand_matches("doctor").unwrap();
        assert!(doctor.get_flag("json"));
        assert!(matches!(
            doctor.get_one::<BuildTarget>("target"),
            Some(BuildTarget::IosSim)
        ));
        assert!(
            cli()
                .try_get_matches_from(["game", "doctor", "--target", "web"])
                .is_err()
        );
    }
    #[test]
    fn patched_packages_can_be_checked_independently_of_game_projects() {
        let cli = || Options::augment_args(clap::Command::new("game"));
        for args in [
            vec!["game", "test", "--vendor"],
            vec!["game", "test", "--full", "--vendor"],
        ] {
            let matches = cli().try_get_matches_from(args).unwrap();
            assert!(
                matches
                    .subcommand_matches("test")
                    .unwrap()
                    .get_flag("vendor")
            );
        }
        let conflict = cli()
            .try_get_matches_from(["game", "test", "--project", "isle", "--vendor"])
            .unwrap_err();
        assert_eq!(conflict.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    #[test]
    fn project_identifiers_keep_names_distinct() {
        let names = ["my-world", "my_world", "myworld", "MyWorld", "myx2dworld"];
        let ids: std::collections::HashSet<_> = names.into_iter().map(application_id).collect();
        assert_eq!(ids.len(), names.len());
        for id in ids {
            assert!(
                id.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')
            );
        }
    }
    #[test]
    fn only_the_legacy_template_requires_the_sample_checkout() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        for relative in [
            "crates/rnkit-game",
            "vendor/game/bevy_render",
            "vendor/game/bevy_shader",
            "vendor/game/bevy_sprite_render",
            "vendor/game/wgpu-hal",
        ] {
            let dir = tmp.path().join(relative);
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("Cargo.toml"), "")?;
        }
        let dir = tmp.path().join("independent");
        let err = init(
            &Kit::Checkout(tmp.path().into()),
            &dir,
            Dimension::Deep,
            Template::Sample,
            60,
        )
        .unwrap_err();
        assert!(err.to_string().contains("player.png"));
        assert!(!dir.exists());
        init(
            &Kit::Checkout(tmp.path().into()),
            &dir,
            Dimension::Deep,
            Template::Single,
            60,
        )?;
        assert!(dir.join("scenes/main.scene").is_file());
        Ok(())
    }

    #[test]
    fn editable_player_is_opt_in_and_keeps_only_its_world_enabled() -> Result<()> {
        let cli = || Options::augment_args(clap::Command::new("game"));
        for conflict in ["--multiplayer", "--with-studio"] {
            assert!(
                cli()
                    .try_get_matches_from(["game", "init", "sample", "--player", conflict])
                    .is_err()
            );
        }
        assert!(
            cli()
                .try_get_matches_from(["game", "init", "sample", "--player", "--hz", "120"])
                .is_ok()
        );
        let tmp = tempfile::tempdir()?;
        let kit = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?;
        for (dimension, d, mode, keys) in [
            (Dimension::Flat, "2d", "platformer", "A/D"),
            (Dimension::Deep, "3d", "walker", "WASD"),
        ] {
            let name = format!("player-{d}");
            let dir = tmp.path().join(&name);
            init(
                &Kit::Checkout(kit.clone()),
                &dir,
                dimension,
                Template::Player {
                    touch: false,
                    tiles: false,
                    land: false,
                },
                120,
            )?;
            let scene: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("scenes/main.scene"))?)?;
            assert_eq!(scene["name"], name);
            assert_eq!(
                scene["nodes"]["1"]["components"]["rnkit.body"]["kind"],
                "fixed"
            );
            let c = &scene["nodes"]["2"]["components"];
            assert_eq!(c["rnkit.body"]["space"], d);
            assert_eq!(c["rnkit.character"]["mode"], mode);
            let manifest = fs::read_to_string(dir.join("Cargo.toml"))?;
            assert!(manifest.contains(&format!(
                "default = [\"scene-window\", \"scene-physics{d}\"]"
            )));
            let guide = fs::read_to_string(dir.join("README.md"))?;
            assert!(guide.contains("rnkit game test --check walk") && guide.contains(keys));
            let walk = fs::read_to_string(dir.join("tests/walk.rs"))?;
            assert!(walk.contains("game.play_input_with") && !walk.contains("__"));
            assert!(walk.contains(if d == "2d" {
                "BodySpace::Planar"
            } else {
                "BodySpace::Spatial"
            }));
            assert!(!guide.contains("__") && !guide.contains("## Move an object"));
            let source = fs::read_to_string(dir.join("src/lib.rs"))?;
            assert!(
                source.contains("self.player.follow_camera(self.camera)")
                    && source.contains("self.player.step_context(ctx)")
            );
        }
        Ok(())
    }

    #[test]
    fn touch_projects_bind_their_own_buttons_and_enable_the_spatial_overlay() -> Result<()> {
        let cli = || Options::augment_args(clap::Command::new("game"));
        assert!(
            cli()
                .try_get_matches_from(["game", "init", "touch", "--touch"])
                .is_err()
        );
        assert!(
            cli()
                .try_get_matches_from(["game", "init", "touch", "--touch", "--player"])
                .is_ok()
        );
        let tmp = tempfile::tempdir()?;
        let kit = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?;
        for (name, dimension, count) in [
            ("touch-2d", Dimension::Flat, 5),
            ("touch-3d", Dimension::Deep, 5),
        ] {
            let dir = tmp.path().join(name);
            init(
                &Kit::Checkout(kit.clone()),
                &dir,
                dimension,
                Template::Player {
                    touch: true,
                    tiles: false,
                    land: false,
                },
                60,
            )?;
            let doc: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("scenes/main.scene"))?)?;
            assert_eq!(doc["nodes"].as_object().unwrap().len(), count);
            assert_eq!(doc["next_id"], count + 1);
            let replay: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("checks/walk.input.json"))?)?;
            let steps = replay["steps"].as_array().unwrap();
            assert_eq!(
                steps
                    .iter()
                    .map(|v| v["ticks"].as_u64().unwrap())
                    .sum::<u64>(),
                120
            );
            assert_eq!(steps[1]["pointers"][0]["phase"], "down");
            assert_eq!(steps[5]["pointers"][0]["at"][0], 23);
            assert!(
                steps
                    .iter()
                    .all(|s| s["action"].is_null() && s["direction"].is_null())
            );
            let widget = |key: &str| &doc["nodes"][key]["components"]["rnkit.widget"];
            assert_eq!(widget("3")["kind"], "stick");
            assert_eq!(widget("4")["action"], 0);
            if matches!(dimension, Dimension::Flat) {
                assert_eq!(widget("5")["action"], 2);
            } else {
                let cargo = fs::read_to_string(dir.join("Cargo.toml"))?;
                assert!(
                    cargo.contains(
                        "default = [\"scene-window\", \"scene-physics3d\", \"scene-ui\"]"
                    )
                );
            }
            let guide = fs::read_to_string(dir.join("README.md"))?;
            assert!(guide.contains("Drag **Move**") && !guide.contains("__"));
        }
        Ok(())
    }

    #[test]
    fn tile_floor_keeps_the_player_and_combines_with_touch() -> Result<()> {
        let cli = || Options::augment_args(clap::Command::new("game"));
        assert!(
            cli()
                .try_get_matches_from(["game", "init", "stage", "--tiles"])
                .is_err()
        );
        assert!(
            cli()
                .try_get_matches_from(["game", "init", "stage", "--player", "--touch", "--tiles"])
                .is_ok()
        );
        let tmp = tempfile::tempdir()?;
        let kit = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()?;
        let player = |touch| Template::Player {
            touch,
            tiles: true,
            land: false,
        };
        let dir = tmp.path().join("wrong-world");
        let err = init(
            &Kit::Checkout(kit.clone()),
            &dir,
            Dimension::Deep,
            player(false),
            60,
        )
        .unwrap_err();
        assert!(err.to_string().contains("--dimension 2d") && !dir.exists());
        for (name, touch, hz) in [("level", false, 60), ("phone", true, 120)] {
            let dir = tmp.path().join(name);
            init(
                &Kit::Checkout(kit.clone()),
                &dir,
                Dimension::Flat,
                player(touch),
                hz,
            )?;
            let doc: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("scenes/main.scene"))?)?;
            let floor = &doc["nodes"]["1"]["components"];
            assert!(floor.get("rnkit.primitive").is_none());
            assert_eq!(floor["rnkit.body"]["kind"], "fixed");
            assert_eq!(
                floor["rnkit.tilemap"]["chunks"].as_array().unwrap().len(),
                2
            );
            assert_eq!(
                doc["nodes"]["2"]["components"]["rnkit.character"]["mode"],
                "platformer"
            );
            assert_eq!(doc["next_id"], if touch { 6 } else { 3 });
            let check: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("checks/walk.input.json"))?)?;
            assert_eq!(check["hz"], hz);
            let guide = fs::read_to_string(dir.join("README.md"))?;
            assert!(guide.contains("Select **Floor**") && !guide.contains("__"));
            assert_eq!(guide.contains("Drag **Move**"), touch);
        }
        Ok(())
    }

    #[test]
    fn create_both_without_overwriting() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let sdk = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/sunward")
            .canonicalize()?;
        for (name, d, studio) in [
            ("sky-2d", Dimension::Flat, false),
            ("cube_3d", Dimension::Deep, false),
            ("my-world", Dimension::Deep, true),
        ] {
            let dir = tmp.path().join(name);
            init(
                &Kit::Checkout(kit_root(&sdk)?.into()),
                &dir,
                d,
                if studio {
                    Template::Sample
                } else {
                    Template::Single
                },
                120,
            )?;
            let manifest = fs::read_to_string(dir.join("Cargo.toml"))?;
            let parsed = manifest.parse::<toml_edit::DocumentMut>()?;
            assert_eq!(
                parsed["dependencies"]["rnkit-game"]["path"].as_str(),
                kit_root(&sdk)?.join("crates/rnkit-game").to_str()
            );
            assert_eq!(parsed["dependencies"].get("bevy").is_some(), studio);
            assert_eq!(
                parsed["patch"]["crates-io"]["bevy_shader"]["path"].as_str(),
                kit_root(&sdk)?.join("vendor/game/bevy_shader").to_str()
            );
            assert_eq!(
                parsed["patch"]["crates-io"]["bevy_render"]["path"].as_str(),
                kit_root(&sdk)?.join("vendor/game/bevy_render").to_str()
            );
            assert_eq!(
                parsed["patch"]["crates-io"]["wgpu-hal"]["path"].as_str(),
                kit_root(&sdk)?.join("vendor/game/wgpu-hal").to_str()
            );
            assert_eq!(
                parsed["patch"]["crates-io"]["bevy_sprite_render"]["path"].as_str(),
                kit_root(&sdk)?
                    .join("vendor/game/bevy_sprite_render")
                    .to_str()
            );
            let entry = parsed["lib"]["name"].as_str().unwrap();
            assert_ne!(entry, "game_entry");
            assert!(
                fs::read_to_string(dir.join("src/main.rs"))?.contains(&format!("{entry}::run()"))
            );
            assert_eq!(dir.join("levels/harbor.json").is_file(), studio);
            assert_eq!(dir.join("src/layout.rs").is_file(), studio);
            assert_eq!(dir.join("src/strip.rs").is_file(), studio);
            assert_eq!(dir.join("art/player.png").is_file(), studio);
            assert_eq!(dir.join("desktop/check-windows.cmd").is_file(), studio);
            assert_eq!(dir.join("mobile/profile.sh").is_file(), studio);
            if studio {
                assert!(
                    fs::read_to_string(dir.join("mobile/android.sh"))?
                        .contains(&format!("lib{entry}.so"))
                );
                let profile = fs::read_to_string(dir.join("mobile/profile.sh"))?;
                assert!(profile.contains(&application_id(name)));
                assert!(profile.contains(&format!("{name}.apk")));
                assert!(profile.contains("RNKIT_STEP_PER_FRAME"));
                assert!(!profile.contains("dev.rnkit.sunward"));
                assert!(
                    fs::read_to_string(dir.join("mobile/AndroidManifest.xml"))?.contains(entry)
                );
                assert!(fs::read_to_string(dir.join("mobile/ios.sh"))?.contains(name));
                assert!(
                    !fs::read_to_string(dir.join("desktop/windows.ps1"))?.contains("rnkit-gallery")
                );
            } else {
                let source = fs::read_to_string(dir.join("src/lib.rs"))?;
                assert!(source.contains("fn scene_advances_one_second_without_a_window()"));
                assert!(source.contains("SceneTest::new(ProjectScene::load()"));
                let guide = fs::read_to_string(dir.join("README.md"))?;
                let target = if matches!(d, Dimension::Flat) {
                    "Rectangle"
                } else {
                    "Box"
                };
                assert!(guide.contains(&format!("let node = doc.find({target:?})?;")));
                assert!(guide.contains("move_by(self.node") && guide.contains("Copy Rust"));
                assert!(!guide.contains("__NODE__") && !guide.contains("__ROOM__"));
                assert!(!source.contains("__PACK_KEY__") && !source.contains("__PRESENTER__"));
                assert_eq!(
                    source.contains("install_scene_renderer"),
                    matches!(d, Dimension::Deep)
                );
                for hook in [
                    "streaming::project_sprites::<Self>",
                    "streaming::packed_sprites::<Self>",
                ] {
                    assert!(source.contains(hook), "{hook}");
                }
                assert_eq!(
                    source.contains("lens.draw_scene(canvas, &self.player)"),
                    matches!(d, Dimension::Flat)
                );
                assert_eq!(parsed["dependencies"].as_table().unwrap().len(), 1);
                let cfg: serde_json::Value =
                    serde_json::from_slice(&fs::read(dir.join("game.json"))?)?;
                assert_eq!(cfg["simulation_hz"], 120);
                assert_eq!(cfg["library"], entry);
                assert_eq!(cfg["bundle_id"], application_id(name));
                assert!(dir.join("scenes/main.scene").is_file());
                assert!(dir.join("assets.json").is_file());
                assert!(!dir.join("mobile").exists());
            }
            fs::write(dir.join("src/lib.rs"), "edited")?;
            assert!(
                init(
                    &Kit::Checkout(kit_root(&sdk)?.into()),
                    &dir,
                    d,
                    if studio {
                        Template::Sample
                    } else {
                        Template::Single
                    },
                    120
                )
                .is_err()
            );
            assert_eq!(fs::read_to_string(dir.join("src/lib.rs"))?, "edited");
        }
        assert!(
            init(
                &Kit::Checkout(tmp.path().into()),
                &tmp.path().join("bad.name"),
                Dimension::Flat,
                Template::Single,
                60
            )
            .is_err()
        );
        Ok(())
    }
}
