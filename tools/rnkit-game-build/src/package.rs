//! A project file describes the game. Platform entry points remain in the
//! game's crate. Build scripts and external assets are not copied into apps.
pub(crate) mod android;
mod apple;
mod capture;
mod desktop;
pub(crate) mod doctor;
mod reuse;
pub(crate) mod source;
use anyhow::{Context, Result, bail, ensure};
pub(crate) use capture::report::write as write_report;
use clap::{Parser, ValueEnum};
use rnkit_asset_compiler::Options;
use rnkit_game_assets::Platform;
use rnkit_game_save::{FileGuard, read_bounded, unique_json};
use serde::Deserialize;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, ValueEnum, Debug, PartialEq, Eq)]
enum Target {
    Macos,
    IosSim,
    Ios,
    Android,
    Windows,
}
impl Target {
    fn platform(self) -> Platform {
        match self {
            Self::Macos => Platform::Macos,
            Self::IosSim | Self::Ios => Platform::Ios,
            Self::Windows => Platform::Windows,
            Self::Android => Platform::Android,
        }
    }
    fn triple(self) -> Option<&'static str> {
        match self {
            Self::IosSim => Some("aarch64-apple-ios-sim"),
            Self::Ios => Some("aarch64-apple-ios"),
            Self::Android => Some("aarch64-linux-android"),
            Self::Windows if !cfg!(windows) => Some("x86_64-pc-windows-gnullvm"),
            _ => None,
        }
    }
}

#[derive(Parser)]
#[command(name="rnkit-game-build bundle",about="Compile game.json projects and make local apps",long_about=None)]
pub struct BundleArgs {
    /// Game directory. Repeat for multiple packages in the same workspace.
    #[arg(long, required = true)]
    project: Vec<PathBuf>,
    #[arg(long, value_enum)]
    target: Target,
    /// Cargo profile. Use release for workspaces without a play profile.
    #[arg(long, default_value = "play")]
    profile: String,
    /// Opt into each project's non-interactive verification build.
    #[arg(long)]
    qa_replay: bool,
    /// Launch the result locally or on the selected development device.
    #[arg(long)]
    run: bool,
    #[arg(long)]
    device: Option<String>,
    #[command(flatten)]
    capture: capture::Options,
    /// Set the concurrent compiler job count.
    #[arg(short='j',long,default_value_t=5,value_parser=clap::value_parser!(u16).range(1..=256))]
    jobs: u16,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    version: u32,
    package: String,
    title: String,
    bundle_id: String,
    assets: Option<PathBuf>,
    #[serde(default)]
    dimension: Option<String>,
    #[serde(default)]
    simulation_hz: Option<u32>,
    #[serde(default)]
    binary: Option<String>,
    #[serde(default)]
    library: Option<String>,
    /// A PNG of 1024 x 1024 without transparency.
    #[serde(default)]
    icon: Option<PathBuf>,
    /// The version that players see, such as `1.2.0`.
    #[serde(default)]
    release: Option<String>,
    /// Goes up with every upload to a store.
    #[serde(default)]
    build: Option<u32>,
    #[serde(default)]
    orientation: Orientation,
    /// Settings of `[package.metadata.rnkit.android]`, such as `meta_data`. With
    /// it, even empty, Android gets an app that can sell and show leaderboards.
    /// The library has to offer `ProjectScene::load`.
    #[serde(default)]
    android: Option<toml::Table>,
    /// The folder of game.json.
    #[serde(skip)]
    root: PathBuf,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Orientation {
    #[default]
    Landscape,
    Portrait,
    Any,
}
fn identifier(name: &str, hyphen: bool) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && name.as_bytes()[0].is_ascii_alphabetic()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || hyphen && b == b'-')
}
impl Config {
    fn release(&self) -> &str {
        self.release.as_deref().unwrap_or("0.1")
    }
    fn build(&self) -> u32 {
        self.build.unwrap_or(1)
    }
    fn check(&self) -> Result<()> {
        ensure!(self.version == 1, "expected game.json version 1");
        if let Some(release) = &self.release {
            let parts: Vec<_> = release.split('.').collect();
            let number =
                |p: &&str| !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit());
            ensure!(
                (1..=3).contains(&parts.len()) && parts.iter().all(number),
                "expected a release such as 1.2.0 in game.json"
            );
        }
        ensure!(
            self.build != Some(0),
            "expected a build of 1 or more in game.json"
        );
        if let Some(icon) = &self.icon {
            let inside = icon
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
            ensure!(inside, "expected an icon inside of the project");
        }
        ensure!(
            matches!(self.dimension.as_deref(), None | Some("2d" | "3d")),
            "expected dimension 2d or 3d"
        );
        ensure!(
            matches!(self.simulation_hz, None | Some(60 | 120)),
            "expected simulation_hz 60 or 120"
        );
        ensure!(
            identifier(&self.package, true)
                && self.binary.as_ref().is_none_or(|s| identifier(s, true))
                && self.library.as_ref().is_none_or(|s| identifier(s, false)),
            "invalid Cargo target name"
        );
        ensure!(
            self.bundle_id.len() <= 155
                && self.bundle_id.split('.').count() >= 2
                && self
                    .bundle_id
                    .split('.')
                    .all(|p| identifier(p, false) && !p.contains('_')),
            "use a reverse domain ID with alphanumeric labels"
        );
        ensure!(
            !self.title.trim().is_empty()
                && self.title.len() <= 100
                && self.title.chars().all(|c| !c.is_control()),
            "expected a short game title"
        );
        if let Some(path) = &self.assets {
            ensure!(
                !path.is_absolute()
                    && path.components().all(|x| matches!(
                        x,
                        std::path::Component::Normal(_) | std::path::Component::CurDir
                    )),
                "asset manifest must be a project-relative path"
            );
        }
        Ok(())
    }
    fn bin(&self) -> &str {
        self.binary.as_deref().unwrap_or(&self.package)
    }
    fn lib(&self) -> String {
        self.library
            .clone()
            .unwrap_or_else(|| self.package.replace('-', "_"))
    }
    fn pack_key(&self) -> String {
        format!(
            "{}_PACK",
            self.package.to_ascii_uppercase().replace('-', "_")
        )
    }
}
#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    target_directory: PathBuf,
    packages: Vec<Member>,
}
#[derive(Deserialize)]
struct Member {
    name: String,
    manifest_path: PathBuf,
    targets: Vec<CargoTarget>,
    #[serde(default)]
    dependencies: Vec<doctor::Dependency>,
    features: serde_json::Value,
}
#[derive(Deserialize)]
struct CargoTarget {
    name: String,
    kind: Vec<String>,
    crate_types: Vec<String>,
}
impl CargoTarget {
    fn library(&self) -> bool {
        self.crate_types
            .iter()
            .any(|v| matches!(v.as_str(), "lib" | "rlib" | "cdylib"))
    }
    /// Cargo gives these outputs one name for every feature selection, so a
    /// Studio build and a game build replace each other's library.
    fn shares_output(&self) -> bool {
        self.library()
            && self.crate_types.len() > 1
            && self
                .crate_types
                .iter()
                .any(|v| v == "cdylib" || v == "dylib")
    }
}
struct Project {
    root: PathBuf,
    cfg: Config,
}
impl Project {
    fn read(dir: &Path) -> Result<Self> {
        let root = dir
            .canonicalize()
            .with_context(|| format!("open project {}", dir.display()))?;
        let config = root.join("game.json");
        let mut cfg: Config = serde_json::from_value(unique_json(
            &read_bounded(&config, 256 << 10)
                .with_context(|| format!("read {}", config.display()))?,
        )?)?;
        cfg.root = root.clone();
        cfg.check()?;
        if let Some(path) = &cfg.assets {
            ensure!(
                root.join(path)
                    .canonicalize()
                    .with_context(|| format!("open asset manifest {}", path.display()))?
                    .starts_with(&root),
                "asset manifest resolves outside project"
            );
        }
        Ok(Self { root, cfg })
    }
    fn member<'a>(&self, workspace: &'a Metadata) -> Result<&'a Member> {
        let path = self.root.join("Cargo.toml").canonicalize()?;
        let cfg = &self.cfg;
        workspace
            .packages
            .iter()
            .find(|m| {
                m.name == cfg.package && m.manifest_path.canonicalize().ok().as_ref() == Some(&path)
            })
            .with_context(|| {
                format!(
                    "{} must belong to {}",
                    cfg.package,
                    workspace.workspace_root.display()
                )
            })
    }
    fn validate(&self, workspace: &Metadata, target: Target, qa: bool) -> Result<()> {
        let member = self.member(workspace)?;
        let cfg = &self.cfg;
        let found = if target == Target::Android {
            member
                .targets
                .iter()
                .any(|t| t.name == cfg.lib() && t.library())
        } else {
            member
                .targets
                .iter()
                .any(|t| t.name == cfg.bin() && t.kind.iter().any(|v| v == "bin"))
        };
        ensure!(
            found,
            "{} is missing its {:?} Cargo target",
            cfg.package,
            target
        );
        for (feature, enabled) in [("packaged", cfg.assets.is_some()), ("qa-replay", qa)] {
            ensure!(
                !enabled || member.features.get(feature).is_some(),
                "{} requires the {feature} feature",
                cfg.package
            );
        }
        Ok(())
    }
}
// Validate the same files as the starter's scene player before replacing the
// previous package. Custom projects and streaming references opt out.
fn package_assets(
    root: &Path,
    features: &serde_json::Value,
    manifest: &Path,
    options: &Options,
) -> Result<(rnkit_asset_compiler::Report, bool)> {
    let advertised = source::advertises(features, "scene-audio", "rnkit-game/audio");
    let (report, clips) =
        rnkit_asset_compiler::build_project(root, manifest, options, advertised.then_some("main"))?;
    Ok((report, clips.count > 0))
}
// Keep diagnostics and the actual package command on the same selection
// path. Custom game architectures can supply their own UI and sound.
fn scene_features(
    features: &serde_json::Value,
    info: &rnkit_asset_compiler::Report,
    uses_audio: bool,
) -> Vec<&'static str> {
    let mut selected = vec!["packaged"];
    selected.extend(source::select(
        features,
        info.widgets + info.curtains > 0,
        uses_audio,
        info.bodies,
    ));
    selected
}

fn execute(command: &mut Command) -> Result<()> {
    let name = command.get_program().to_string_lossy().into_owned();
    let status = command.status().with_context(|| format!("start {name}"))?;
    ensure!(status.success(), "{name} failed with {status}");
    Ok(())
}
fn cargo() -> Command {
    let mut command = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    if cfg!(all(target_os = "macos", target_arch = "x86_64"))
        && env::var_os("MACOSX_DEPLOYMENT_TARGET").is_none()
    {
        // Rust links for 10.12 by itself, where Swift is no part of the system.
        // A game that uses native views would end as soon as it starts.
        command.env("MACOSX_DEPLOYMENT_TARGET", "10.15");
    }
    command
}
fn metadata(dir: &Path) -> Result<Metadata> {
    let out = cargo()
        .current_dir(dir)
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .output()?;
    ensure!(
        out.status.success(),
        "cargo metadata failed ({})",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(serde_json::from_slice(&out.stdout)?)
}
fn xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

impl BundleArgs {
    pub fn run(self) -> Result<()> {
        self.capture.validate(&self)?;
        if self.run && self.project.len() > 1 {
            bail!("choose a single project to run");
        }
        if self.target == Target::Windows && self.run && !cfg!(windows) {
            bail!("run the Windows artifact on Windows");
        }
        ensure!(identifier(&self.profile, true), "invalid Cargo profile");
        if matches!(self.target, Target::Macos | Target::IosSim | Target::Ios) {
            ensure!(
                cfg!(target_os = "macos"),
                "Apple builds require Xcode on macOS"
            );
        }
        let projects = self
            .project
            .iter()
            .map(|p| Project::read(p))
            .collect::<Result<Vec<_>>>()?;
        let workspace = metadata(&projects[0].root)?;
        let mut ids = std::collections::BTreeSet::new();
        let mut names = std::collections::BTreeSet::new();
        for p in &projects {
            p.validate(&workspace, self.target, self.qa_replay)?;
            ensure!(
                ids.insert(p.cfg.bundle_id.to_ascii_lowercase()) && names.insert(p.cfg.pack_key()),
                "duplicate application or package identifier"
            );
        }
        let triple = self.target.triple();
        let output = workspace
            .target_directory
            .join("rnkit-games")
            .join(triple.unwrap_or_else(|| self.target.platform().name()))
            .join(&self.profile);
        if self.capture.reuse_build {
            let project = &projects[0];
            let (cfg,app)=reuse::latest(project.cfg.clone(),self.target,&self.profile,&output).with_context(||format!(
                "Cannot reuse the latest {:?} verification build of {} in {}. Run the same command without --reuse-build to build it first",
                self.target,project.cfg.package,output.display()
            ))?;
            let session = self
                .capture
                .prepare(&self, &project.root, cfg.simulation_hz)?
                .context("--reuse-build requires --measure")?;
            println!(
                "Reusing {}. Source and asset edits are not applied.",
                app.display()
            );
            return self.measure(&session, &cfg, &app, &output);
        }
        let measurement =
            self.capture
                .prepare(&self, &projects[0].root, projects[0].cfg.simulation_hz)?;
        fs::create_dir_all(&output)?;
        let lock = output.join("packaging");
        let packaging = match FileGuard::try_acquire(&lock) {
            Ok(guard) => guard,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                eprintln!(
                    "Waiting for the current packaging job in {}",
                    output.display()
                );
                FileGuard::acquire(&lock)?
            }
            Err(e) => return Err(e.into()),
        };
        // Projects only declare an ordinary library. Android is the one target
        // that loads it at run time, and cargo rustc takes one package at a time.
        let android = self.target == Target::Android;
        // Measurements keep the small Activity without any other code.
        let as_app = android && projects[0].cfg.android.is_some() && !self.qa_replay;
        let mut packs = Vec::new();
        let mut builds = Vec::new();
        for _ in 0..if android { projects.len() } else { 1 } {
            let mut command = cargo();
            command.current_dir(&workspace.workspace_root);
            if android {
                android::ndk(&mut command)?;
            }
            command.args([
                if android { "rustc" } else { "build" },
                "--locked",
                "--profile",
                &self.profile,
                "-j",
                &self.jobs.to_string(),
            ]);
            if android {
                command.args(["--lib", "--crate-type", "cdylib"]);
            } else {
                if let Some(t) = triple {
                    command.args(["--target", t]);
                }
                for project in &projects {
                    command.args(["--bin", project.cfg.bin()]);
                }
            }
            match self.target {
                Target::IosSim | Target::Ios => apple::configure(&mut command),
                Target::Windows if !cfg!(windows) => desktop::windows(&mut command, &output)?,
                _ => {}
            }
            builds.push((command, Vec::new()));
        }
        for (i, project) in projects.iter().enumerate() {
            let cfg = &project.cfg;
            let (command, features) = &mut builds[if android { i } else { 0 }];
            command.args(["-p", &cfg.package]);
            if self.qa_replay {
                features.push(format!("{}/qa-replay", cfg.package));
            }
            if let Some(assets) = &cfg.assets {
                let options = Options::new(
                    self.target.platform(),
                    output.join(format!("{}.rnp", cfg.package)),
                );
                let member = workspace
                    .packages
                    .iter()
                    .find(|m| m.name == cfg.package)
                    .with_context(|| format!("Missing workspace package {}", cfg.package))?;
                let (info, uses_audio) = package_assets(
                    &project.root,
                    &member.features,
                    &project.root.join(assets),
                    &options,
                )
                .with_context(|| format!("convert {}", cfg.package))?;
                eprintln!(
                    "{} · {} assets · {} rebuilt · {} cached · {} bytes",
                    cfg.package,
                    info.records,
                    info.converted.len(),
                    info.reused.len(),
                    info.packaged
                );
                for feature in scene_features(&member.features, &info, uses_audio) {
                    features.push(source::flag(&cfg.package, feature));
                }
                packs.push(Some((cfg.pack_key(), options.output.clone())));
                command.env(cfg.pack_key(), options.output);
            } else {
                packs.push(None);
            }
        }
        if as_app {
            let mut apps = Vec::new();
            let all = projects.into_iter().zip(builds).zip(packs);
            for ((project, (_, features)), pack) in all {
                let cfg = project.cfg;
                let parts = android::app::Parts {
                    cfg: &cfg,
                    features: &features,
                    pack,
                };
                let (dest, stage) = self.stage(&cfg, &output)?;
                let path = android::app::bundle(parts, stage.path(), &output)?;
                apps.push((self.publish(&cfg, &dest, stage, &path)?, cfg));
            }
            drop(packaging);
            for (path, cfg) in apps.iter().filter(|_| self.run) {
                ensure!(
                    path.extension().is_some_and(|e| e == "apk"),
                    "a package for Google Play cannot start on a device. Take `signing` out of game.json to test"
                );
                android::launch_app(cfg, path, self.device.as_deref())?;
            }
            return Ok(());
        }
        for (mut command, features) in builds {
            if !features.is_empty() {
                command.args(["--features", &features.join(",")]);
            }
            execute(&mut command)?;
        }
        let mut products = workspace.target_directory;
        if let Some(t) = triple {
            products.push(t);
        }
        products.push(if self.profile == "dev" {
            "debug"
        } else {
            &self.profile
        });
        let mut artifacts = Vec::with_capacity(projects.len());
        for project in projects {
            artifacts.push(self.package(project.cfg, &products, &output)?);
        }
        // Product directories are unique. Release the common packaging lock
        // before a long-running game or profiler can block other projects.
        drop(packaging);
        for (cfg, path) in artifacts {
            if let Some(session) = &measurement {
                self.measure(session, &cfg, &path, &output)?;
            }
            if self.run {
                match self.target {
                    Target::Android => android::launch(&cfg, &path, self.device.as_deref()),
                    Target::Windows => execute(&mut Command::new(path)),
                    _ => apple::launch(self.target, &cfg, &path, self.device.as_deref()),
                }?;
            }
        }
        Ok(())
    }

    fn measure(
        &self,
        session: &capture::Session,
        cfg: &Config,
        path: &Path,
        output: &Path,
    ) -> Result<()> {
        let guard = output.join(&cfg.package).join("verification/measurement");
        let _capture = FileGuard::try_acquire(guard)
            .with_context(|| format!("cannot start a second measurement of {}", cfg.package))?;
        session.run(&self.capture, cfg, path)
    }

    fn package(
        &self,
        mut cfg: Config,
        products: &Path,
        output: &Path,
    ) -> Result<(Config, PathBuf)> {
        let (dest, stage) = self.stage(&cfg, output)?;
        if self.qa_replay {
            cfg.bundle_id.push_str(".qa");
            cfg.title.push_str(" QA");
        }
        let path = match self.target {
            Target::Macos | Target::IosSim | Target::Ios => {
                apple::bundle(self.target, &cfg, products, stage.path())?
            }
            Target::Android => android::bundle(&cfg, products, stage.path(), output)?,
            Target::Windows => desktop::bundle(&cfg, products, stage.path())?,
        };
        let path = self.publish(&cfg, &dest, stage, &path)?;
        Ok((cfg, path))
    }

    /// Retain the last complete artifact and publish a new location only
    /// once packaging, signing (if applicable) and verification succeed.
    fn stage(&self, cfg: &Config, output: &Path) -> Result<(PathBuf, tempfile::TempDir)> {
        let dest = output.join(&cfg.package).join(if self.qa_replay {
            "verification"
        } else {
            "game"
        });
        fs::create_dir_all(&dest)?;
        let stage = tempfile::Builder::new()
            .prefix("build-")
            .tempdir_in(&dest)?;
        Ok((dest, stage))
    }
    fn publish(
        &self,
        cfg: &Config,
        dest: &Path,
        stage: tempfile::TempDir,
        path: &Path,
    ) -> Result<PathBuf> {
        ensure!(
            path.exists(),
            "missing packaged artifact {}",
            path.display()
        );
        let receipt = serde_json::json!({
            "version":1,"package":cfg.package,"app_id":cfg.bundle_id,
            "profile":self.profile,"verification":self.qa_replay,
            "platform":self.target.platform().name(),"triple":self.target.triple(),
            "artifact":path.strip_prefix(dest)?,
            "dimension":cfg.dimension,"simulation_hz":cfg.simulation_hz,
        });
        let data = serde_json::to_vec_pretty(&receipt)?;
        fs::write(stage.path().join("build.json"), &data)?;
        let _build = stage.keep();
        rnkit_game_save::atomic_write(dest.join("latest.json"), &data)?;
        println!("{}", path.display());
        Ok(path.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_linked_audio_in_opted_in_starters_enables_device_output() {
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let manifest = root.join("assets.json");
        let opts = Options::new(Platform::Portable, root.join("build/game.rnp"));
        let mut wav=b"RIFF\x44\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\0\x77\x01\0\x02\0\x10\0data\x20\0\0\0".to_vec();
        wav.resize(76, 0);
        fs::write(root.join("ui.wav"), wav).unwrap();
        let features = json!({"scene-audio":["rnkit-game/audio"]});
        fs::write(
            &manifest,
            json!({"version":1,"assets":[
                {"id":"main","kind":"scene","source":"level.scene"},
                {"id":"click","kind":"audio","source":"ui.wav"}
            ]})
            .to_string(),
        )
        .unwrap();
        for enabled in [false, true, false] {
            let mut components = json!({"custom.radio":{"song":{"$asset":"click"}}});
            if enabled {
                components["rnkit.audio_source"] = json!({"clip":{"$asset":"click"}});
            }
            let doc = json!({"version":1,"name":"scene","next_id":2,"nodes":{"1":{"name":"Root","components":components}}});
            fs::write(root.join("level.scene"), doc.to_string()).unwrap();
            assert_eq!(
                package_assets(root, &features, &manifest, &opts).unwrap().1,
                enabled
            );
            assert!(
                !package_assets(root, &json!({}), &manifest, &opts)
                    .unwrap()
                    .1
            );
            assert!(
                !package_assets(root, &json!({"scene-audio":[]}), &manifest, &opts)
                    .unwrap()
                    .1
            );
        }
    }
    #[test]
    fn validate_names_before_creating_commands_or_manifests() {
        let mut cfg:Config=serde_json::from_str(r#"{"version":1,"package":"fire-fly","bundle_id":"dev.studio.firefly","title":"불빛 & 숲"}"#).unwrap();
        cfg.check().unwrap();
        assert_eq!(xml(&cfg.title), "불빛 &amp; 숲");
        assert_eq!(cfg.pack_key(), "FIRE_FLY_PACK");
        assert_eq!(cfg.lib(), "fire_fly");
        for id in [
            "dev.bad-name",
            "dev.0",
            "one",
            "dev. a",
            "../foo",
            "dev..studio",
            "dev.<bad>",
        ] {
            cfg.bundle_id = id.to_owned();
            assert!(cfg.check().is_err());
        }
        cfg.bundle_id = "dev.kit".into();
        cfg.assets = Some("../input".into());
        assert!(cfg.check().is_err());
    }
}
