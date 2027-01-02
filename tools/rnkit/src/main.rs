use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use rnkit_build::{Project, Target};
use std::path::PathBuf;

mod agent;
mod api;
mod compare;
mod doctor;
mod game;
mod inspect;
mod install;
mod operations;
mod ota;
mod release;
mod select;
mod stdio;
mod tidy;
mod upgrade;

/// Create, inspect and build Rust Native Kit applications.
#[derive(Parser)]
#[command(name = "rnkit", version)]
struct Cli {
    /// Application Cargo.toml, not the virtual workspace manifest.
    #[arg(long, default_value = "Cargo.toml", global = true)]
    manifest_path: PathBuf,
    /// One of the environments under [package.metadata.rnkit.env].
    #[arg(long = "env", value_name = "NAME", global = true)]
    environment: Option<String>,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Open RNKit Studio to choose a game or make a new one.
    Studio {
        /// The folder of a game. Without it Studio shows your projects.
        project: Option<PathBuf>,
        /// Local Rust Native Kit checkout to build Studio from.
        #[arg(long)]
        kit_path: Option<PathBuf>,
    },
    /// Create a game or run the local RNKit game SDK.
    Game(game::Options),
    /// Build, sign and verify application updates locally.
    Ota(ota::Options),
    /// Find public Rust signatures, examples or native SDK bindings.
    Api(api::Api),
    /// List selected hosts, locked SDK versions and project source paths without executing code.
    Context {
        #[arg(long)]
        target: Option<Target>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect trees, dependencies and bounded traces of a running rnkit dev session.
    Inspect(inspect::Options),
    /// Serve tools for a coding assistant (MCP) over stdin and stdout.
    Mcp {
        /// By default, the app that runs.
        #[arg(long)]
        target: Option<Target>,
    },
    #[command(flatten)]
    Agent(agent::Action),
    /// Add the guide and the tools for coding assistants to this project.
    Ai,
    /// Open the local inspector and update timeline for a running dev session.
    Devtools {
        #[arg(long)]
        target: Option<Target>,
        /// Listen on a specific loopback port. By default choose an available port.
        #[arg(long)]
        port: Option<u16>,
        /// Print a private, temporary panel link without launching a browser.
        #[arg(long)]
        no_open: bool,
    },
    /// List iOS and Android devices, simulators and emulators.
    Devices {
        /// ios or android. Without one, list every device that is ready.
        #[arg(value_name = "PLATFORM", conflicts_with = "target")]
        platform: Option<Target>,
        #[arg(long)]
        target: Option<Target>,
        #[arg(long)]
        json: bool,
    },
    /// Build and launch an app on a device, desktop or local web server.
    Run {
        #[command(flatten)]
        options: operations::RunOptions,
        #[arg(long)]
        release: bool,
    },
    /// Watch and hot reload the app, using the VM when supported.
    Dev {
        #[command(flatten)]
        options: operations::RunOptions,
        /// Additional local dependency or resource to watch. Repeatable.
        #[arg(long, value_name = "PATH")]
        watch: Vec<PathBuf>,
    },
    /// Compare layout measurements from successful UI tests across hosts.
    CompareLayout(compare::Options),
    /// Run Cargo tests, or select a named UI scenario from tests/ui.rs.
    Test(TestArgs),
    /// Create a standalone application and just the selected native hosts.
    Init(InitArgs),
    /// Add platform hosts to a generated application.
    Target {
        #[command(subcommand)]
        operation: TargetOperation,
    },
    /// Check Rust types and resolve active native extensions for this target.
    Check {
        #[arg(long)]
        target: Option<Target>,
        #[arg(long)]
        release: bool,
        #[arg(long)]
        locked: bool,
        #[arg(long)]
        ios_device: bool,
        /// Enable features of the application package.
        #[arg(long, value_delimiter = ',')]
        features: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    /// Build a release artifact for a platform, without installing it.
    Build(BuildArgs),
    /// Print the validated app configuration as JSON, or emit host build inputs.
    Config {
        #[arg(long)]
        target: Option<Target>,
        /// A dedicated generated directory. Requires --target.
        #[arg(long, requires = "target")]
        out_dir: Option<PathBuf>,
    },
    /// Update rnkit and the kit version of this app to the newest release.
    Upgrade {
        /// Only show which version is available.
        #[arg(long)]
        check: bool,
    },
    /// Delete build output of this app after showing what it takes up.
    Clean {
        /// Only delete the output of this platform's native build.
        platform: Option<Target>,
        /// Show the folders and stop.
        #[arg(long, conflicts_with = "yes")]
        dry_run: bool,
        /// Delete without asking.
        #[arg(long, short)]
        yes: bool,
    },
    /// Show what each platform needs, and offer to install what is missing.
    Doctor {
        /// Only check this platform.
        #[arg(value_name = "PLATFORM", conflicts_with = "target")]
        platform: Option<Target>,
        #[arg(long)]
        target: Option<Target>,
        /// Install missing tools without asking.
        #[arg(long, conflicts_with = "json")]
        install: bool,
        /// Exit with an error when a tool is missing.
        #[arg(long)]
        tools: bool,
        /// Also check what a store asks for: identifier, version, icon and signing.
        #[arg(long)]
        release: bool,
        /// Report host settings and tool availability as JSON.
        #[arg(long)]
        json: bool,
        #[arg(long)]
        ios_device: bool,
    },
}

// Keep the large option groups in separate clap::Args functions. In an
// unoptimized Windows CLI all nested command builders otherwise share
// nearly the entire main thread stack, even when parsing --version.
#[derive(clap::Args)]
struct TestArgs {
    /// An exact UI scenario name. With no scenario, --target adds a host build only.
    scenario: Option<String>,
    /// Android serial, or booted simulator name or UDID for a named scenario.
    #[arg(long, requires = "scenario")]
    device: Option<String>,
    /// Browser for a web scenario (chromium, webkit, firefox).
    #[arg(long, requires = "scenario")]
    browser: Option<String>,
    /// Compare explicitly named app-window snapshots with this baseline profile.
    #[arg(long, value_name = "PROFILE", requires = "scenario")]
    snapshots: Option<String>,
    /// Sign a temporary copy of the release APK with the local Android debug key.
    #[arg(long, requires_all = ["scenario", "release"])]
    android_test_key: bool,
    #[arg(long)]
    target: Option<Target>,
    #[arg(long)]
    release: bool,
    #[arg(long)]
    locked: bool,
    /// Enable features of the application package.
    #[arg(long, value_delimiter = ',')]
    features: Vec<String>,
    /// Only run Rust tests whose names include this string.
    #[arg(long, conflicts_with = "scenario")]
    filter: Option<String>,
    /// Print libtest counts and host build status as one JSON object.
    #[arg(long)]
    json: bool,
}

#[derive(clap::Args)]
struct InitArgs {
    directory: PathBuf,
    #[arg(long)]
    name: Option<String>,
    /// Identifier for the stores, such as com.example.notes.
    #[arg(long)]
    id: Option<String>,
    #[arg(long, value_delimiter = ',')]
    targets: Vec<Target>,
    /// One of the apps that the kit's own checks use.
    #[arg(long, hide = true)]
    example: Option<rnkit_build::Starter>,
    /// Leave out AGENTS.md and the connection for coding assistants.
    #[arg(long)]
    no_ai: bool,
    /// The default. Kept for scripts that name it.
    #[arg(long, hide = true, conflicts_with = "no_ai")]
    ai: bool,
    /// SDK checkout to reference from the new Cargo workspace.
    #[arg(long)]
    kit_path: Option<PathBuf>,
    /// Use the CLI's exact crate versions from Cargo instead of a checkout.
    #[arg(long, conflicts_with = "kit_path")]
    registry: bool,
}

#[derive(clap::Args)]
struct BuildArgs {
    /// ios, android, macos, windows or web. iOS defaults to a device build.
    #[arg(value_name = "PLATFORM", conflicts_with = "target")]
    platform: Option<Target>,
    /// Legacy selector (defaults to debug and the iOS simulator).
    #[arg(long)]
    target: Option<Target>,
    /// Request the debug profile instead of release.
    #[arg(long, conflicts_with = "release")]
    debug: bool,
    /// Build for the iOS simulator.
    #[arg(long, conflicts_with = "ios_device")]
    simulator: bool,
    #[arg(long)]
    release: bool,
    /// Require an up-to-date Cargo.lock.
    #[arg(long)]
    locked: bool,
    /// Enable features of the application package.
    #[arg(long, value_delimiter = ',')]
    features: Vec<String>,
    /// Produce an Android App Bundle (.aab) with --release.
    #[arg(long)]
    android_bundle: bool,
    /// Produce an unsigned, self-contained Windows MSIX with --release.
    #[arg(long)]
    windows_msix: bool,
    /// Publish a Windows ZIP containing WinUI and the .NET runtime.
    #[arg(long)]
    windows_portable: bool,
    /// Sign the release: an .ipa, a signed .apk or .aab, a Mac app or an MSIX.
    #[arg(long)]
    signed: bool,
    /// Emit structured diagnostics or an app-relative artifact path.
    #[arg(long)]
    json: bool,
    /// Build an unsigned iOS device app instead of the simulator app.
    #[arg(long)]
    ios_device: bool,
}

#[derive(Subcommand)]
enum TargetOperation {
    /// Add missing hosts and preserve all existing source files.
    Add {
        #[arg(required = true, value_delimiter = ',')]
        targets: Vec<Target>,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug)]
struct Reported;
impl std::fmt::Display for Reported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("diagnostics already printed")
    }
}
impl std::error::Error for Reported {}

fn main() -> Result<std::process::ExitCode> {
    use std::process::ExitCode;
    // Cargo starts this program in front of rustc while rnkit dev compiles.
    if let Some(code) = rnkit_dev::record_compiler() {
        return Ok(code);
    }
    let mut cli = Cli::parse();
    cli.manifest_path = find_app(cli.manifest_path);
    if let Some(name) = cli.environment.take() {
        rnkit_build::choose_environment(name);
    }
    let machine = match &cli.command {
        Command::Doctor { json: true, .. } => Some((
            "PROJECT_SETTINGS",
            "Check Cargo.toml and run rnkit doctor for details",
        )),
        Command::Api(options) if options.json => Some((
            "API_UNAVAILABLE",
            "Check the query and target. Use --common or specify the SDK with --kit-path",
        )),
        Command::Context { json: true, .. } => Some((
            "PROJECT_CONTEXT",
            "Check the package name, selected targets and Cargo.lock",
        )),
        Command::Test(TestArgs { json: true, .. }) => Some((
            "TEST_BUILD",
            "Check Cargo.lock and retry rnkit test for build details",
        )),
        Command::Target {
            operation: TargetOperation::Add { json: true, .. },
        } => Some((
            "ADD_TARGET",
            "Check the app workspace, SDK path and host file conflicts",
        )),
        Command::Build(BuildArgs { json: true, .. }) => Some((
            "PROJECT_SETTINGS",
            "Check Cargo.toml, choose a target and retry rnkit doctor --tools",
        )),
        Command::Check { json: true, .. } => Some((
            "TYPE_CHECK",
            "Run rnkit doctor --tools for the target, then retry rnkit check",
        )),
        _ => None,
    };
    match run(cli) {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(err) if err.is::<select::Cancelled>() => Ok(ExitCode::from(130)),
        Err(err) => {
            if err.is::<Reported>() {
                return Ok(ExitCode::FAILURE);
            }
            if let Some((code, hint)) = machine {
                if let Some(issue) = err.downcast_ref::<rnkit_build::DevelopmentDependency>() {
                    println!(
                        "{}",
                        serde_json::json!({"schema":1,"ok":false,
                        "diagnostics":[{"code":"DEVELOPMENT_DEPENDENCY","package":issue.0,
                        "suggestion":"Remove the live feature and developer packages from normal release dependencies"}]})
                    );
                    return Ok(ExitCode::FAILURE);
                }
                if let Some(errors) = err.downcast_ref::<rnkit_build::CheckErrors>() {
                    println!(
                        "{}",
                        serde_json::json!({"schema":1,"ok":false,"diagnostics":errors.0})
                    );
                    return Ok(ExitCode::FAILURE);
                }
                let mut diagnostic = serde_json::json!({"code":code,"suggestion":hint});
                if code != "API_UNAVAILABLE" {
                    diagnostic["file"] = serde_json::json!("Cargo.toml");
                }
                println!(
                    "{}",
                    serde_json::json!({"schema":1,"ok":false,"diagnostics":[diagnostic]})
                );
                return Ok(ExitCode::FAILURE);
            }
            Err(err)
        }
    }
}
/// Like Cargo, accept a command from any folder inside the app.
fn find_app(manifest: PathBuf) -> PathBuf {
    let is_app = |path: &std::path::Path| Project::is_app(path).unwrap_or(false);
    if manifest != std::path::Path::new("Cargo.toml") || is_app(&manifest) {
        return manifest;
    }
    std::env::current_dir()
        .ok()
        .and_then(|dir| {
            dir.ancestors()
                .skip(1)
                .map(|parent| parent.join("Cargo.toml"))
                .find(|path| is_app(path))
        })
        .unwrap_or(manifest)
}
fn run(cli: Cli) -> Result<()> {
    let read_project = || Project::read(&cli.manifest_path);
    match cli.command {
        Command::Studio { project, kit_path } => game::studio(project, kit_path)?,
        Command::Game(options) => options.execute()?,
        Command::Ota(options) => options.execute(&cli.manifest_path)?,
        Command::Api(options) => options.execute(&cli.manifest_path)?,
        Command::CompareLayout(options) => options.execute()?,
        Command::Context { target, json } => {
            let summary = rnkit_build::context(&cli.manifest_path, target)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&summary)?);
            } else {
                api::warn_lock(&summary["lock"]);
                println!(
                    "{} • SDK {}",
                    summary["package"].as_str().unwrap(),
                    summary["lock"]["versions"]
                );
                for item in summary["sources"].as_array().unwrap() {
                    println!("  {}", item.as_str().unwrap());
                }
                if summary["truncated"] == true {
                    println!("More files omitted");
                }
            }
        }
        Command::Inspect(options) => options.execute(&cli.manifest_path)?,
        Command::Mcp { target } => stdio::assistant(&cli.manifest_path, target)?,
        Command::Agent(action) => action.run(&cli.manifest_path)?,
        Command::Ai => {
            for file in rnkit_build::assistant_files(&cli.manifest_path)? {
                println!("{file}");
            }
        }
        Command::Devtools {
            target,
            port,
            no_open,
        } => {
            let selected = operations::select(&Project::read(&cli.manifest_path)?, target)?;
            rnkit_dev::devtools(&cli.manifest_path, selected, port.unwrap_or(0), no_open)?;
        }

        Command::Run { options, release } => {
            options.launch(&cli.manifest_path, operations::Mode::Run { release })?
        }
        Command::Dev { options, watch } => {
            options.launch(&cli.manifest_path, operations::Mode::Dev { watch })?
        }
        Command::Devices {
            platform,
            target,
            json,
        } => operations::devices(platform.or(target), json)?,
        Command::Test(TestArgs {
            scenario: Some(name),
            target,
            device,
            browser,
            snapshots,
            android_test_key,
            locked,
            release,
            features,
            json,
            ..
        }) => {
            let app = read_project()?;
            let target = operations::select(&app, target)?;
            let report = rnkit_ui_test::Request {
                name,
                manifest: std::path::absolute(&cli.manifest_path)?,
                target,
                device,
                browser,
                snapshots,
                android_test_key,
                build: rnkit_build::Build {
                    features,
                    release,
                    locked,
                    ..Default::default()
                },
            }
            .run();
            if json {
                println!("{report}");
            } else {
                let ui = &report["ui"];
                println!(
                    "{} on {} · {} ({} of {} steps)",
                    ui["name"].as_str().unwrap_or_default(),
                    target.name(),
                    ui["status"].as_str().unwrap_or_default(),
                    ui["completed"],
                    ui["steps"]
                );
                if let Some(failed) = ui["failedStep"]["number"].as_u64() {
                    let action = ui["failedStep"]["action"].as_str().unwrap_or_default();
                    eprintln!("  Step {failed} · {action}");
                    if let Some(check) = ui["measurements"]
                        .as_array()
                        .and_then(|all| all.iter().find(|item| item["number"] == failed))
                    {
                        eprintln!(
                            "    {}  expected {} ± {}  measured {}",
                            check["kind"].as_str().unwrap_or_default(),
                            check["expected"],
                            check["tolerance"],
                            check["actual"]
                        );
                    }
                }
                if let Some(entries) = ui["snapshots"].as_array() {
                    for item in entries {
                        let name = item["name"].as_str().unwrap_or_default();
                        let status = item["status"].as_str().unwrap_or_default();
                        if let Some(count) = item["changedPixels"].as_u64() {
                            println!("  {name} · {status} · {count} changed pixels");
                        } else {
                            println!("  {name} · {status}");
                        }
                        for key in ["baseline", "actual", "expected", "diff"] {
                            if let Some(path) = item[key].as_str() {
                                println!("    {key}  {path}");
                            }
                        }
                    }
                }
                if let Some(code) = report["code"].as_str() {
                    eprintln!("{code} during {}", report["stage"]);
                }
            }
            if report["ok"] != true {
                return Err(Reported.into());
            }
        }
        Command::Test(TestArgs {
            target,
            release,
            locked,
            filter,
            features,
            json,
            ..
        }) => operations::test(
            &cli.manifest_path,
            target,
            release,
            locked,
            filter,
            features,
            json,
        )?,
        Command::Init(InitArgs {
            directory,
            name,
            id,
            targets,
            no_ai,
            ai: _,
            example,
            kit_path,
            registry,
        }) => {
            use Target::*;
            let example = example.unwrap_or_default();
            let targets = if targets.is_empty() {
                select::select(&[Ios, Android, Macos, Windows, Web], true)?
            } else {
                targets
            };
            let kit = if registry {
                None
            } else {
                // Without a checkout or SDK bundle, use the published crates.
                kit_path.or_else(rnkit_api::sdk_root)
            };
            let init = rnkit_build::Init {
                directory: &directory,
                name: name.as_deref(),
                id: id.as_deref(),
                targets: &targets,
                kit: kit.as_deref(),
                ai: !no_ai,
            };
            let path = init.create_with(example)?;
            let first = init.first_build()?;
            let host = first
                .other_host()
                .map_or_else(String::new, |s| format!(" on {s}"));
            println!(
                "Created {}. Edit {} and run rnkit dev {2} or rnkit build {2} in the project{host}.",
                path.display(),
                example.entry(),
                first.name()
            );
        }
        Command::Target {
            operation: TargetOperation::Add { targets, json },
        } => {
            let added = rnkit_build::add_targets(&cli.manifest_path, &targets)?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({"schema":1,"ok":true,"added":added})
                );
            } else if added.is_empty() {
                println!("All requested hosts are already configured");
            } else {
                println!(
                    "Added {}. Run rnkit check for the new target to update Cargo.lock",
                    added
                        .iter()
                        .map(|t| t.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        Command::Check {
            target,
            release,
            locked,
            ios_device,
            features,
            json,
        } => {
            let app = read_project()?;
            let target = operations::select(&app, target)?;
            let build = rnkit_build::Build {
                release,
                locked,
                ios_device,
                android_bundle: false,
                windows_msix: false,
                windows_portable: false,
                signed: false,
                features,
            };
            let plan = if json {
                build.check_with_diagnostics(&app, target)?
            } else {
                build.check(&app, target)?
            };
            if json {
                let mut result = serde_json::to_value(&plan)?;
                result["schema"] = serde_json::json!(1);
                result["ok"] = serde_json::json!(true);
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                println!(
                    "Checked {} with {} native extensions",
                    target.name(),
                    plan.installed.len()
                );
                for item in plan.installed {
                    println!("  {} via {}", item.id, item.via);
                }
                for id in plan.skipped {
                    println!("  skipped optional extension {id}");
                }
            }
        }
        Command::Build(BuildArgs {
            platform,
            debug,
            simulator,
            android_bundle,
            windows_msix,
            windows_portable,
            signed,
            features,
            target,
            release,
            locked,
            ios_device,
            json,
        }) => {
            let app = read_project()?;
            let legacy = target.is_some();
            let target = operations::select(&app, platform.or(target))?;
            ensure!(
                !simulator || target == Target::Ios,
                "--simulator requires ios"
            );
            let release = release || (!legacy && !debug);
            let ios_device = ios_device || (!legacy && target == Target::Ios && !simulator);
            let build = rnkit_build::Build {
                android_bundle,
                windows_msix,
                windows_portable,
                signed,
                features,
                release,
                locked,
                ios_device,
            };
            if json {
                return operations::build_json(&cli.manifest_path, &app, target, &build);
            }
            let artifact = build.build(&app, target)?;
            println!(
                "Built {} ({})",
                artifact.path.display(),
                artifact.description
            );
        }
        Command::Upgrade { check } => upgrade::run(&cli.manifest_path, check)?,
        Command::Clean {
            platform,
            dry_run,
            yes,
        } => tidy::run(&cli.manifest_path, platform, dry_run, yes)?,
        Command::Doctor {
            platform,
            target,
            install,
            tools,
            release,
            json,
            ios_device,
        } => doctor::run(
            &cli.manifest_path,
            &doctor::Options {
                target: platform.or(target),
                require_tools: tools,
                json,
                device: ios_device,
                install,
                release,
            },
        )?,
        Command::Config { target, out_dir } => {
            let app = read_project()?;
            if let Some(t) = target {
                if let Some(dir) = out_dir {
                    if t == Target::Ios
                        && let Some(tablet) = app.config().ios.supports_tablet
                        && let Ok(family) = std::env::var("TARGETED_DEVICE_FAMILY")
                    {
                        ensure!(
                            family.split(',').any(|s| s.trim() == "2") == tablet,
                            "package.metadata.rnkit.ios.supports_tablet ({tablet}) conflicts with Xcode TARGETED_DEVICE_FAMILY ({family})"
                        );
                    }
                    return app.emit(t, &dir);
                }
                app.check(t)?;
            }
            println!("{}", serde_json::to_string_pretty(app.config())?);
        }
    }
    Ok(())
}
