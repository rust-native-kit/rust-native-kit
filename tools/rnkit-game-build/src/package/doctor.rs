//! Inspect the same metadata and assets the packager consumes. Never invoke
//! a project's build script, replace an artifact or update its lockfile.
use super::*;
use serde::Serialize;

#[path = "doctor/tools.rs"]
mod tools;

#[derive(Parser)]
#[command(name = "rnkit game doctor")]
struct Args {
    #[arg(long, default_value = ".")]
    project: PathBuf,
    #[arg(long, value_enum)]
    target: Option<Target>,
    #[arg(long)]
    json: bool,
}

#[derive(Deserialize)]
pub(super) struct Dependency {
    name: String,
    kind: Option<String>,
    #[serde(default)]
    features: Vec<String>,
    uses_default_features: bool,
    optional: bool,
    rename: Option<String>,
}

#[derive(Serialize)]
struct Report {
    version: u32,
    project: PathBuf,
    target: Option<String>,
    mode: &'static str,
    package: Option<String>,
    ok: bool,
    checks: Vec<Check>,
    features: Vec<String>,
    assets: Option<Assets>,
    next: Option<String>,
}
#[derive(Serialize)]
struct Assets {
    platform: &'static str,
    records: usize,
    widgets: usize,
    bodies_2d: usize,
    bodies_3d: usize,
    characters_2d: usize,
    characters_3d: usize,
    local_player_2d: Option<u64>,
    local_player_3d: Option<u64>,
    models_3d: usize,
    packaged_bytes: u64,
    decoded_bytes: u64,
}
#[derive(Serialize)]
struct Check {
    id: &'static str,
    level: &'static str,
    location: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
}

impl Report {
    fn add(
        &mut self,
        id: &'static str,
        level: &'static str,
        location: &str,
        message: impl Into<String>,
        hint: Option<String>,
    ) {
        self.ok &= level != "error";
        self.checks.push(Check {
            id,
            level,
            location: location.into(),
            message: message.into(),
            hint,
        });
    }
    fn pass(&mut self, id: &'static str, location: &str, message: impl Into<String>) {
        self.add(id, "ok", location, message, None);
    }
    fn error(
        &mut self,
        id: &'static str,
        location: &str,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.add(id, "error", location, message, Some(hint.into()));
    }
    fn note(
        &mut self,
        id: &'static str,
        location: &str,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.add(id, "warning", location, message, Some(hint.into()));
    }
    fn check(
        &mut self,
        id: &'static str,
        location: &str,
        result: Result<String>,
        hint: impl Into<String>,
    ) {
        match result {
            Ok(detail) => self.pass(id, location, detail),
            Err(error) => self.error(id, location, format!("{error:#}"), hint),
        }
    }
    fn print(&self, json: bool) -> Result<()> {
        if json {
            println!("{}", serde_json::to_string_pretty(self)?);
            return Ok(());
        }
        println!("RNKit Game   {}   {}", self.mode, self.project.display());
        for item in &self.checks {
            let tag = match item.level {
                "error" => "FIX",
                "warning" => "NOTE",
                _ => "OK",
            };
            println!("  {tag:<5} {:<18} {}", item.location, item.message);
            if let Some(hint) = &item.hint {
                println!("        {hint}");
            }
        }
        if !self.features.is_empty() {
            println!("Bundle features   {}", self.features.join(", "));
        }
        if let Some(cmd) = &self.next {
            println!("Next in this directory   {cmd}");
        }
        Ok(())
    }
}

fn inspect(args: &Args) -> Report {
    let selected = args.project.file_name().and_then(|s| s.to_str());
    let directory =
        if matches!(selected, Some("Cargo.toml" | "game.json")) && !args.project.is_dir() {
            args.project
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
        } else {
            &args.project
        };
    let root = directory
        .canonicalize()
        .unwrap_or_else(|_| directory.to_path_buf());
    let packaged =
        selected == Some("game.json") || root.join("game.json").try_exists().unwrap_or(true);
    let mut report = Report {
        version: 1,
        project: root.clone(),
        package: None,
        target: args
            .target
            .map(|t| t.to_possible_value().unwrap().get_name().to_owned()),
        mode: if packaged { "game.json" } else { "Cargo" },
        ok: true,
        checks: vec![],
        features: vec![],
        assets: None,
        next: None,
    };
    if !root.is_dir() {
        report.error(
            "directory",
            "--project",
            "Project directory not found",
            "Choose a package directory, Cargo.toml or game.json.",
        );
        return report;
    }
    // A malformed game.json should not hide an independent Cargo error.
    let project = if packaged {
        match Project::read(&root) {
            Ok(p) => {
                let mut title = p.cfg.title.clone();
                if let Some(dim) = &p.cfg.dimension {
                    title.push_str(&format!(" · {dim}"));
                }
                if let Some(hz) = p.cfg.simulation_hz {
                    title.push_str(&format!(" · {hz} Hz simulation"));
                }
                report.pass("project", "game.json", title);
                Some(p)
            }
            Err(e) => {
                report.error(
                    "project",
                    "game.json",
                    format!("{e:#}"),
                    "Check the project fields and the project-relative assets path.",
                );
                None
            }
        }
    } else {
        None
    };
    let manifest = root.join("Cargo.toml");
    if !manifest.is_file() {
        report.error("manifest","Cargo.toml","No package manifest in this directory","Choose the package containing your Rust game or create one with rnkit game init my-game.");
    } else {
        match metadata(&root){
            Ok(meta)=>inspect_package(&mut report,&manifest,&meta,project.as_ref(),args.target),
            Err(e)=>report.error("manifest","Cargo.toml",format!("{e:#}"),"Check Cargo.toml, workspace members and local dependency paths. Run cargo metadata --no-deps --format-version 1 to reproduce."),
        }
    }
    if let Some(target) = args.target {
        tools::inspect(&mut report, target, packaged);
    }
    if report.ok {
        report.next = Some(match (&report.target, packaged) {
            (Some(target), true) => format!("rnkit game build --project . --target {target}"),
            _ => "rnkit game test --project .".to_owned(),
        });
    }
    report
}

// metadata --no-deps does not resolve the graph, even with --locked.
// Resolve locally without running a project's build scripts or changing
// Cargo.lock. Missing cached sources cannot prove a lockfile is stale.
fn inspect_lock(r: &mut Report, path: &Path) {
    let location = path
        .strip_prefix(&r.project)
        .unwrap_or(path)
        .display()
        .to_string();
    let update = "In the package directory run rnkit game sync --offline and review the workspace Cargo.lock. If required sources are not cached, retry without --offline when connected.";
    match path.try_exists() {
        Ok(false) => return r.note("lock", &location, "No workspace lockfile", update),
        Ok(true) if path.is_file() => {}
        _ => {
            return r.error(
                "lock",
                &location,
                "Cannot open the workspace lockfile",
                "Check that this path is a readable file.",
            );
        }
    }
    let output = cargo()
        .current_dir(&r.project)
        .args([
            "tree",
            "--locked",
            "--offline",
            "--depth",
            "0",
            "--color",
            "never",
        ])
        .stdout(std::process::Stdio::null())
        .output();
    match output {
        Ok(out) if out.status.success() => {
            r.pass("lock", &location, "Dependencies match Cargo.lock")
        }
        Ok(out) => {
            let reason = String::from_utf8_lossy(&out.stderr);
            let detail = reason.trim();
            if detail.contains("--locked")
                && (detail.contains("lock file") || detail.contains("lockfile"))
            {
                r.error(
                    "lock",
                    &location,
                    format!("Cargo.lock needs an update. {detail}"),
                    update,
                );
            } else if detail.contains("--offline") || detail.contains("offline mode") {
                r.note("lock", &location, format!("Cannot verify from the local cache. {detail}"),
                    "When connected, run rnkit game sync --check to verify without changing Cargo.lock.");
            } else {
                r.error(
                    "lock",
                    &location,
                    format!("Cannot resolve the dependency graph. {detail}"),
                    "Check dependencies and run rnkit game sync --check to reproduce.",
                );
            }
        }
        Err(e) => r.error(
            "lock",
            &location,
            format!("Cannot run cargo tree. {e}"),
            "Check the Cargo installation and PATH.",
        ),
    }
}

fn inspect_package(
    r: &mut Report,
    manifest: &Path,
    meta: &Metadata,
    project: Option<&Project>,
    target: Option<Target>,
) {
    let member = manifest.canonicalize().ok().and_then(|path| {
        meta.packages
            .iter()
            .find(|m| m.manifest_path.canonicalize().ok().as_ref() == Some(&path))
    });
    let Some(member) = member else {
        r.error(
            "package",
            "Cargo.toml",
            "No game package at this workspace root",
            "Use --project path/to/package to select a member with its own [package].",
        );
        return;
    };
    r.package = Some(member.name.clone());
    r.pass("package", "Cargo.toml", format!("Package {}", member.name));
    match member
        .dependencies
        .iter()
        .find(|d| d.name == "rnkit-game" && d.kind.is_none())
    {
        Some(dep) => {
            let mut features = dep.features.clone();
            if dep.uses_default_features {
                features.push("default".into());
            }
            let alias = dep
                .rename
                .as_ref()
                .map_or(String::new(), |s| format!(" as {s}"));
            let optional = if dep.optional { " (optional)" } else { "" };
            r.pass(
                "dependency",
                "Cargo.toml",
                format!(
                    "rnkit-game{alias}{optional} · declared features [{}]",
                    features.join(", ")
                ),
            );
            if let Some(dim) = project.and_then(|p| p.cfg.dimension.as_deref())
                && !dep.uses_default_features
                && !dep.features.iter().any(|f| f == dim)
                && dep.features.iter().any(|f| f == "2d" || f == "3d")
            {
                r.note(
                    "dimension",
                    "Cargo.toml",
                    format!(
                        "game.json requests {dim} and the dependency declares {}",
                        features.join(", ")
                    ),
                    format!("Check whether another feature enables {dim} in your project."),
                );
            }
        }
        None => {
            let msg = "No direct rnkit-game dependency";
            let hint =
                "For direct use, preview the changes with rnkit game add --project . --dry-run";
            if r.mode == "Cargo" {
                r.error("dependency", "Cargo.toml", msg, hint)
            } else {
                r.note(
                    "dependency",
                    "Cargo.toml",
                    msg,
                    format!("{hint}. A custom wrapper may already provide it."),
                )
            }
        }
    }
    inspect_lock(r, &meta.workspace_root.join("Cargo.lock"));
    if member.targets.iter().any(CargoTarget::shares_output) {
        r.note(
            "library",
            "Cargo.toml",
            "The [lib] crate-type mixes rlib and cdylib, so Studio and game builds overwrite each other",
            "Set crate-type = [\"rlib\"]. Android packaging adds the shared library by itself.",
        );
    }
    let Some(p) = project else { return };
    let cfg = &p.cfg;
    if cfg.package != member.name {
        r.error(
            "package-name",
            "game.json",
            format!("package {:?} does not match Cargo.toml", cfg.package),
            format!("Set package to {:?}.", member.name),
        );
    } else if let Some(t) = target {
        let hint = if t == Target::Android {
            format!(
                "Add a [lib] named {:?} that exports the Android entry point.",
                cfg.lib()
            )
        } else {
            format!(
                "Check the binary {:?} or set binary in game.json.",
                cfg.bin()
            )
        };
        let check = p
            .validate(meta, t, false)
            .map(|()| format!("Found {} entry point", t.platform().name()));
        r.check(
            "entry",
            "Cargo.toml",
            check,
            if cfg.assets.is_some() && member.features.get("packaged").is_none() {
                "Declare packaged = [] in [features] and load the package in your game.".to_string()
            } else {
                hint
            },
        );
    } else if cfg.assets.is_some() && member.features.get("packaged").is_none() {
        r.error(
            "packaged",
            "Cargo.toml",
            "Missing packaged feature",
            "Declare packaged = [] in [features] and load the package in your game.",
        );
    }
    let Some(path) = &cfg.assets else { return };
    let location = path.to_string_lossy();
    let platform = target.map_or(Platform::Portable, Target::platform);
    let check = || -> Result<_> {
        let tmp = tempfile::tempdir().context("create temporary asset directory")?;
        let options = Options::new(platform, tmp.path().join("check.rnp"));
        package_assets(&p.root, &member.features, &p.root.join(path), &options)
    };
    match check() {
        Ok((info, audio)) => {
            let selected = scene_features(&member.features, &info, audio);
            let mut details = vec![info.platform.name().to_string(), format!("Assets {}", info.records)];
            for (label, count) in [
                ("HUD widgets", info.widgets),
                ("2D bodies", info.bodies[0]),
                ("3D bodies", info.bodies[1]),
                ("2D characters", info.characters[0]),
                ("3D characters", info.characters[1]),
                ("3D models", info.models),
            ] {
                if count > 0 { details.push(format!("{label} {count}")); }
            }
            details.push(format!("{} bytes",info.packaged));
            r.pass("assets",&location,details.join(" · "));
            let entry = info.entry_physics.unwrap_or_default();
            for (i,dimension) in ["2D","3D"].into_iter().enumerate() {
                if let Some(id) = entry.local_players[i] {
                    let at = format!("{} · main · #{id}", location, id=id.0);
                    if let Some(issue) = entry.support_issues[i] {
                        r.note("ground",&at,format!("{dimension} player has {}",issue.message()),issue.hint());
                    }
                    if cfg.dimension.as_deref().is_some_and(|d| !d.eq_ignore_ascii_case(dimension))
                        && entry.local_players[1-i].is_none() {
                        r.note("controls",&at,format!("{dimension} controls are in a different world from the project's camera"),
                            "Switch the Studio view to match the player. For the standard game, choose a player in the same dimension as game.json.");
                    }
                }
            }
            if info.models>0 && cfg.dimension.as_deref()==Some("2d") {
                r.note("models","game.json","3D models are present in a 2D project",
                    "Use the 3D view in Studio to preview GLBs. For the standard 2D game, assign a sprite to the same node. A 3D game also needs a spatial camera and the 3d feature.");
            }
            if info.widgets>0 && cfg.dimension.as_deref()==Some("3d") && !selected.contains(&"scene-ui") {
                r.note("widgets","Cargo.toml","The scene has HUD widgets and automatic scene-ui selection is disabled",
                    "For the standard 3D template, declare scene-ui = [\"rnkit-game/2d\"] and draw the scene HUD. Custom renderers can draw their own UI.");
            }
            r.features=selected.into_iter().map(String::from).collect();
            r.assets=Some(Assets{platform:info.platform.name(),records:info.records,widgets:info.widgets,bodies_2d:info.bodies[0],bodies_3d:info.bodies[1],characters_2d:info.characters[0],characters_3d:info.characters[1],local_player_2d:entry.local_players[0].map(|id|id.0),local_player_3d:entry.local_players[1].map(|id|id.0),models_3d:info.models,packaged_bytes:info.packaged,decoded_bytes:info.decoded});
        }
        Err(e) => r.error(
            "assets", &location, format!("{e:#}"),
            "Check the listed source path, asset IDs and references in the scene. Save the changes and run doctor again."
        ),
    }
}

pub(crate) fn run() -> Result<()> {
    let args = Args::parse_from(env::args_os().skip(1));
    let report = inspect(&args);
    report.print(args.json)?;
    ensure!(report.ok, "fix the errors in the project report");
    Ok(())
}

#[cfg(test)]
#[path = "doctor/tests.rs"]
mod tests;
