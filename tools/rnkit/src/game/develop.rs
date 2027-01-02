//! The CLI must stay lightweight for ordinary RNKit apps. Ask the SDK
//! tool to read the scene using the same typed loader as the runtime.
use super::{Kit, project::game_root, resolve_lock, server};
use anyhow::{Context, Result, ensure};
use clap::Args;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Args)]
pub(super) struct Run {
    /// Trusted game directory, game.json or Cargo.toml.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Join the local development server on port 7777 or the supplied port.
    #[arg(long,conflicts_with="build_only",num_args=0..=1,default_missing_value="7777",value_parser=clap::value_parser!(u16).range(1..))]
    connect: Option<u16>,
    /// Play on an online server, such as play.example.com:7777.
    #[arg(long, conflicts_with_all=["connect","pair","build_only"])]
    server: Option<String>,
    /// Fingerprint that the server prints. Leave it out for a certificate of a public authority.
    #[arg(long, requires = "server")]
    key: Option<String>,
    /// Start this project's local server and two game windows. Closing either ends the session.
    #[arg(long, conflicts_with_all=["connect","build_only"])]
    pair: bool,
    #[command(flatten)]
    settings: super::pair::Settings,
    /// Build the same executable without opening a window.
    #[arg(long)]
    build_only: bool,
    /// Pass everything after -- to your game unchanged (window A in a pair).
    #[arg(last = true, conflicts_with = "build_only", value_name = "GAME_ARGS")]
    game_args: Vec<std::ffi::OsString>,
}

struct Plan {
    package: String,
    binary: String,
    features: Vec<String>,
}

impl Plan {
    fn read(kit: Option<PathBuf>, root: &Path, source: bool) -> Result<Self> {
        let kit = Kit::of(kit, root)?;
        eprintln!(
            "Checking {} with the RNKit SDK. The first run builds the scene checker.",
            root.join("scenes/main.scene").display()
        );
        let out = kit
            // Let Cargo report build locks and first-time compilation on
            // stderr. Only the checker's JSON is read from stdout.
            .tool("rnkit-game-build", &["--message-format=short"])?
            .arg("source-plan")
            .arg(root)
            .stderr(Stdio::inherit())
            .output()
            .context("read game scene with the SDK")?;
        ensure!(
            out.status.success(),
            "Unable to prepare the saved scene. Run rnkit game doctor in the project directory."
        );
        let value: serde_json::Value =
            serde_json::from_slice(&out.stdout).context("read game feature selection")?;
        let get = |key: &str| {
            value[key]
                .as_str()
                .map(String::from)
                .with_context(|| format!("missing {key} in SDK result"))
        };
        let mut features: Vec<String> = serde_json::from_value(value["features"].clone())?;
        if source && has_scene_source(root)? {
            features.push("scene-source".into());
        }
        Ok(Self {
            package: get("package")?,
            binary: get("binary")?,
            features,
        })
    }
    fn configure(&self, command: &mut Command) {
        if !self.features.is_empty() {
            eprintln!(
                "{} · scenes/main.scene · {}",
                self.package,
                self.features.join(", ")
            );
            let flags = self
                .features
                .iter()
                .map(|name| {
                    if name.contains('/') {
                        name.clone()
                    } else {
                        format!("{}/{name}", self.package)
                    }
                })
                .collect::<Vec<_>>();
            command.args(["--features", &flags.join(",")]);
        }
    }
    fn command(&self, root: &Path, build_only: bool) -> Command {
        let mut c = Command::new("cargo");
        c.current_dir(root).args([
            if build_only { "build" } else { "run" },
            "--locked",
            "--profile",
            "play",
            "--package",
            &self.package,
            "--bin",
            &self.binary,
        ]);
        self.configure(&mut c);
        c
    }
}

fn has_scene_source(root: &Path) -> Result<bool> {
    let manifest =
        fs::read_to_string(root.join("Cargo.toml"))?.parse::<toml_edit::DocumentMut>()?;
    Ok(manifest.get("features").is_some_and(|features| {
        features.get("scene-window").is_some() && features.get("scene-source").is_some()
    }))
}

pub(super) fn standard(root: &Path) -> bool {
    // Keep custom Cargo projects and the previous gallery template on
    // their own launch path unless they declare the scene capabilities.
    root.join("game.json").is_file()
        && fs::read_to_string(root.join("Cargo.toml"))
            .ok()
            .and_then(|s| s.parse::<toml_edit::DocumentMut>().ok())
            .is_some_and(|m| {
                m.get("features").is_some_and(|f| {
                    [
                        "scene-audio",
                        "scene-ui",
                        "scene-physics2d",
                        "scene-physics3d",
                    ]
                    .iter()
                    .any(|key| f.get(key).is_some())
                })
            })
}

// Explicit opt-in. A project retaining a direct renderer dependency
// cannot disable it from the command line. Never rewrite its manifest.
fn simulation_feature(name: &str) -> bool {
    !matches!(name, "scene-window" | "scene-ui" | "scene-audio")
}
pub(super) fn simulation_defaults(root: &Path) -> Result<Vec<String>> {
    let manifest =
        fs::read_to_string(root.join("Cargo.toml"))?.parse::<toml_edit::DocumentMut>()?;
    let features = manifest.get("features");
    let window = features
        .and_then(|f| f.get("scene-window"))
        .and_then(|v| v.as_array());
    let dep = manifest
        .get("dependencies")
        .and_then(|d| d.get("rnkit-game"));
    let explicit = dep
        .and_then(|d| d.get("features"))
        .and_then(|v| v.as_array());
    ensure!(
        root.join("game.json").is_file()
            && window.is_some_and(|values| values
                .iter()
                .any(|v| v.as_str() == Some("rnkit-game/window")))
            && dep
                .and_then(|d| d.get("default-features"))
                .and_then(|v| v.as_bool())
                == Some(false)
            && !explicit.is_some_and(|values| values
                .iter()
                .filter_map(|v| v.as_str())
                .any(|name| matches!(name, "2d" | "3d" | "native" | "window" | "audio"))),
        "This project has no separate scene-window feature. Run without --headless or use a recent game init template."
    );
    let mut defaults = Vec::new();
    if let Some(list) = features
        .and_then(|f| f.get("default"))
        .and_then(|v| v.as_array())
    {
        for name in list
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|s| simulation_feature(s))
        {
            ensure!(
                !name.starts_with("dep:") && !name.contains("?/"),
                "Give {name} a named game feature in Cargo.toml before using --headless, or run without --headless."
            );
            defaults.push(name.to_string());
        }
    }
    Ok(defaults)
}

pub(super) fn headless(
    kit: Option<PathBuf>,
    root: &Path,
    command: &mut Command,
    defaults: Vec<String>,
) -> Result<()> {
    let mut plan = Plan::read(kit, root, true)?;
    plan.features.retain(|name| simulation_feature(name));
    for name in defaults {
        if !plan.features.contains(&name) {
            plan.features.push(name);
        }
    }
    command.args(["--no-default-features", "--package", &plan.package]);
    plan.configure(command);
    Ok(())
}

pub(super) fn test(kit: Option<PathBuf>, root: &Path, command: &mut Command) -> Result<()> {
    if standard(root) {
        Plan::read(kit, root, true)?.configure(command);
    }
    Ok(())
}

pub(super) fn build_game(kit: Option<PathBuf>, root: &Path) -> Result<PathBuf> {
    let plan = Plan::read(kit, root, true)?;
    super::pair::binary(
        plan.command(root, true),
        &root.join("Cargo.toml"),
        Some(&plan.binary),
    )
}

impl Run {
    pub(super) fn from_demo(project: PathBuf, connect: Option<u16>) -> Self {
        Self {
            project,
            connect,
            server: None,
            key: None,
            pair: false,
            settings: Default::default(),
            build_only: false,
            game_args: Vec::new(),
        }
    }
    pub(super) fn execute(&self, kit: Option<PathBuf>) -> Result<()> {
        let root = game_root(&self.project)
            .with_context(|| {
                format!(
                    "No game.json in {}. Choose a project with --project or create one with rnkit game init my-game.",
                    self.project.display()
                )
            })?
            .canonicalize()?;
        if self.pair {
            return super::pair::Session::build(&root, kit, &self.settings)?
                .run(None, &self.game_args);
        }
        resolve_lock(&root)?;
        let plan = Plan::read(kit, &root, !self.build_only)?;
        let mut cargo = plan.command(&root, self.build_only);
        if !self.game_args.is_empty() {
            cargo.arg("--").args(&self.game_args);
        }
        if let Some(port) = self.connect {
            server::connect(&mut cargo, &root, port)?;
        }
        if let Some(address) = &self.server {
            server::server_manifest(&root)?;
            cargo.env("RNKIT_GAME_SERVER", address);
            cargo.env(
                "RNKIT_GAME_SERVER_KEY",
                self.key.as_deref().unwrap_or_default(),
            );
        }
        if !cargo
            .status()
            .context("start Cargo in the game project")?
            .success()
        {
            return Err(super::sync::failure(
                &root,
                &format!("game command failed in {}", root.display()),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_missing_scene_still_runs_the_scene_diagnostics() -> Result<()> {
        let root = tempfile::tempdir()?;
        fs::write(root.path().join("game.json"), "{}")?;
        let manifest = root.path().join("Cargo.toml");
        fs::write(&manifest, "[features]\nscene-ui = ['rnkit-game/2d']\n")?;
        assert!(standard(root.path()));
        fs::write(&manifest, "[features]\ncustom = []\n")?;
        assert!(!standard(root.path()));
        Ok(())
    }

    #[test]
    fn headless_requires_independent_window_features_and_keeps_game_defaults() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let p = dir.path();
        let manifest = p.join("Cargo.toml");
        fs::write(p.join("game.json"), "{}")?;
        let src = r#"
        [dependencies]
        rnkit-game = { path="sdk",default-features=false,features=["net"] }
        [features]
        default=["scene-window","scene-ui","scene-audio","scene-physics3d","rules"]
        scene-window=["rnkit-game/window","rnkit-game/3d"]
        rules=[]
        "#;
        fs::write(&manifest, src)?;
        assert_eq!(simulation_defaults(p)?, ["scene-physics3d", "rules"]);
        for invalid in [
            src.replace("false", "true"),
            src.replace("\"net\"", "\"window\""),
            src.replace("rnkit-game/window", "rnkit-game/2d"),
            src.replace("\"rules\"", "\"dep:custom\""),
        ] {
            fs::write(&manifest, &invalid)?;
            let err = simulation_defaults(p).unwrap_err();
            assert!(err.to_string().contains("--headless"));
            assert_eq!(fs::read_to_string(&manifest)?, invalid);
        }
        Ok(())
    }

    #[test]
    fn only_the_requested_binary_receives_scene_features() {
        let plan = Plan {
            package: "workshop".into(),
            binary: "custom-game".into(),
            features: vec![
                "scene-ui".into(),
                "scene-audio".into(),
                "scene-physics2d".into(),
                "rnkit-game/physics3d".into(),
            ],
        };
        for build in [true, false] {
            let cmd = plan.command(Path::new("my game"), build);
            assert_eq!(cmd.get_current_dir(), Some(Path::new("my game")));
            assert_eq!(
                cmd.get_args().collect::<Vec<_>>(),
                [
                    if build { "build" } else { "run" },
                    "--locked",
                    "--profile",
                    "play",
                    "--package",
                    "workshop",
                    "--bin",
                    "custom-game",
                    "--features",
                    "workshop/scene-ui,workshop/scene-audio,workshop/scene-physics2d,rnkit-game/physics3d"
                ]
            );
        }
        let no_features = Plan {
            features: vec![],
            ..plan
        };
        assert!(
            no_features
                .command(Path::new("."), false)
                .get_args()
                .all(|a| a != "--features")
        );
    }
}
