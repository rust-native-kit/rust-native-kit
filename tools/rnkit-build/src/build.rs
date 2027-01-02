//! Build hosts created by init. The CLI never regenerates the editable files.
use super::{
    Plan, Project, Target,
    extensions::{Built, Graph},
    images::Images,
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Default)]
pub struct Build {
    pub release: bool,
    pub locked: bool,
    pub ios_device: bool,
    /// Request a release Android App Bundle from the selected Gradle variant.
    pub android_bundle: bool,
    /// Build an unsigned, self-contained WinUI package.
    pub windows_msix: bool,
    /// Publish the unpackaged WinUI app and its runtimes as a ZIP.
    pub windows_portable: bool,
    /// Sign the release for a store or for other computers.
    pub signed: bool,
    pub features: Vec<String>,
}

pub struct Artifact {
    pub path: PathBuf,
    pub description: &'static str,
    /// Final ID from Gradle, including applicationIdSuffix if configured.
    pub android_id: Option<String>,
}

type Track<'a> = Option<&'a dyn Fn(&Plan) -> Result<()>>;

struct HostBuild<'a> {
    track: Track<'a>,
    diagnostics: bool,
    options: &'a Build,
    live: Option<&'a str>,
    project: &'a Project,
    root: PathBuf,
    host: PathBuf,
    out: PathBuf,
    generated: PathBuf,
    target: Target,
    triple: &'static str,
}

// Rust links the executable directly. Supply the Swift runtime search paths
// an Xcode app target normally provides and embed the toolchain's back-deployed
// concurrency library for macOS 10.15/11 only if the binary references it.
fn swift_runtime(exe: &Path, contents: &Path, identity: &str) -> Result<()> {
    let scan = Command::new("xcrun")
        .args([
            "swift-stdlib-tool",
            "--print",
            "--platform",
            "macosx",
            "--scan-executable",
        ])
        .arg(exe)
        .stderr(Stdio::inherit())
        .output()
        .context("locating Swift runtime libraries")?;
    ensure!(
        scan.status.success(),
        "cannot inspect Swift libraries ({})",
        scan.status
    );
    let frameworks = contents.join("Frameworks");
    let name = "libswift_Concurrency.dylib";
    let library = frameworks.join(name);
    let files = String::from_utf8(scan.stdout)?;
    if let Some(source) = files
        .lines()
        .map(Path::new)
        .find(|p| p.file_name().is_some_and(|f| f == name))
    {
        ensure!(
            source.is_absolute() && source.is_file(),
            "missing Swift compatibility library {}",
            source.display()
        );
        fs::create_dir_all(&frameworks)?;
        if library.exists() {
            fs::remove_file(&library)?;
        }
        fs::copy(source, &library)?;
        run(Command::new("codesign")
            .args(["--force", "--sign", identity])
            .arg(&library))?;
    } else if library.is_file() {
        fs::remove_file(library)?;
    }
    Ok(())
}

// Ad hoc signing ties macOS keychain access to one build. The developer
// can explicitly opt into a stable identity for their local debug hosts.
// Distribution signing remains separate from development configuration.
fn macos_identity(release: bool, identity: Option<&str>) -> &str {
    identity
        .map(str::trim)
        .filter(|name| !release && !name.is_empty())
        .unwrap_or("-")
}

#[test]
fn development_identity_is_opt_in_and_cannot_sign_release_bundles() {
    assert_eq!(macos_identity(false, None), "-");
    assert_eq!(macos_identity(false, Some("  ")), "-");
    assert_eq!(
        macos_identity(false, Some(" Example Developer ")),
        "Example Developer"
    );
    assert_eq!(macos_identity(true, Some("Example Developer")), "-");
}

/// Native build tools can work for minutes without printing anything.
fn step(text: &str) {
    eprintln!("{text}");
}
fn run(command: &mut Command) -> Result<()> {
    let tool = command.get_program().to_string_lossy().into_owned();
    // Keep stdout available for machine-readable CLI results.
    let status = command
        .stdout(std::io::stderr())
        .status()
        .with_context(|| format!("cannot run {tool}"))?;
    ensure!(status.success(), "{tool} failed ({status})");
    Ok(())
}

impl Build {
    pub fn build(&self, project: &Project, target: Target) -> Result<Artifact> {
        self.build_inner(project, target, None, None, false)
    }

    /// Keep the build and its diagnostics on the same Cargo invocation.
    pub fn build_with_diagnostics(&self, project: &Project, target: Target) -> Result<Artifact> {
        self.build_inner(project, target, None, None, true)
    }

    /// Only local developer sessions opt into runtime property changes.
    pub fn build_for_dev(
        &self,
        project: &Project,
        target: Target,
        stamp: &str,
    ) -> Result<Artifact> {
        self.build_for_dev_watching(project, target, stamp, |_| Ok(()))
    }

    /// Native package inputs can live outside the application tree. Notify
    /// the dev runner before invoking the native toolchain, so a failed
    /// native compile can be fixed by editing the same files.
    pub fn build_for_dev_watching(
        &self,
        project: &Project,
        target: Target,
        stamp: &str,
        watch: impl Fn(&Plan) -> Result<()>,
    ) -> Result<Artifact> {
        ensure!(!self.release, "live editing needs a local debug host");
        self.build_inner(project, target, Some(stamp), Some(&watch), false)
    }

    pub fn check(&self, project: &Project, target: Target) -> Result<Plan> {
        let host = self.prepare(project, target, None)?;
        let _hosts = crate::locks::manifest(&host.root, false)?;
        host.check_targets(false)
    }

    /// Like check, with bounded compiler locations in a CheckErrors value.
    pub fn check_with_diagnostics(&self, project: &Project, target: Target) -> Result<Plan> {
        let host = self.prepare(project, target, None)?;
        let _hosts = crate::locks::manifest(&host.root, false)?;
        host.check_targets(true)
    }
    fn prepare<'a>(
        &'a self,
        project: &'a Project,
        target: Target,
        live: Option<&'a str>,
    ) -> Result<HostBuild<'a>> {
        project.check(target)?;
        ensure!(
            !self.ios_device || target == Target::Ios,
            "--ios-device requires the ios target"
        );
        ensure!(
            !self.android_bundle || (self.release && target == Target::Android && live.is_none()),
            "--android-bundle requires a release build of the android target"
        );
        ensure!(
            !self.windows_msix || (self.release && target == Target::Windows && live.is_none()),
            "--windows-msix requires a release build of the windows target"
        );
        ensure!(
            !self.windows_portable
                || (self.release
                    && target == Target::Windows
                    && !self.windows_msix
                    && live.is_none()),
            "--windows-portable requires a release build of the windows target without --windows-msix"
        );
        ensure!(
            !self.signed || (self.release && live.is_none()),
            "--signed requires a release build"
        );
        ensure!(
            !self.signed
                || match target {
                    Target::Ios => self.ios_device,
                    Target::Windows => self.windows_msix,
                    Target::Android | Target::Macos => true,
                    Target::Web => false,
                },
            "--signed works for iOS devices, Android, macOS and --windows-msix"
        );
        for feature in &self.features {
            ensure!(
                !feature.is_empty()
                    && feature
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_+-.".contains(&c)),
                "invalid app feature {feature:?}"
            );
        }
        let root = std::path::absolute(project.root.join("."))?;
        let host = root.join("hosts").join(target.name());
        let manifest = host.join("Cargo.toml");
        ensure!(
            manifest.is_file(),
            "missing {}. Expected a host created by rnkit init",
            manifest.display()
        );
        if self.locked {
            ensure!(
                root.join("Cargo.lock").is_file(),
                "--locked needs Cargo.lock. Run cargo generate-lockfile first"
            );
        }
        let flavor = if self.ios_device {
            "ios-device"
        } else if self.windows_portable {
            "windows-portable"
        } else if self.windows_msix {
            "windows-msix"
        } else {
            target.name()
        };
        let out = root
            .join("target/rnkit")
            .join(flavor)
            .join(if self.release { "release" } else { "debug" });
        let generated = out.join("generated");
        Ok(HostBuild {
            track: None,
            diagnostics: false,
            options: self,
            live,
            project,
            root,
            host,
            out,
            generated,
            target,
            triple: target.rust_triple(self.ios_device),
        })
    }

    fn build_inner(
        &self,
        project: &Project,
        target: Target,
        live: Option<&str>,
        track: Track<'_>,
        diagnostics: bool,
    ) -> Result<Artifact> {
        let mut build = self.prepare(project, target, live)?;
        build.track = track;
        build.diagnostics = diagnostics;
        if let Some(host) = target.other_host() {
            anyhow::bail!("{} requires {host}", target.name());
        }
        let triples = project.rust_targets(target, self.ios_device);
        crate::tools::require(&build.root, target, &triples)?;
        let _hosts = crate::locks::manifest(&build.root, false)?;
        let _output = crate::locks::host(&build.root, target)?;
        if target != Target::Web {
            project.emit(target, &build.generated)?;
        }
        let mut android_id = None;
        let mut binaries = Vec::new();
        let (path, description) = match target {
            Target::Macos => build.macos(&mut binaries)?,
            Target::Ios => build.ios(&mut binaries)?,
            Target::Windows => build.windows(&mut binaries)?,
            Target::Android => build.android(&mut android_id, &mut binaries)?,
            Target::Web => build.web()?,
        };
        ensure!(path.exists(), "missing build artifact {}", path.display());
        if (target != Target::Ios || self.ios_device)
            && let Some(config) = build.ota()
        {
            crate::ota::record(&build.root, target, config, &binaries)?;
        }
        Ok(Artifact {
            path,
            description,
            android_id,
        })
    }
}

impl HostBuild<'_> {
    fn check_targets(mut self, report: bool) -> Result<Plan> {
        let mut common = None;
        for triple in self
            .project
            .rust_targets(self.target, self.options.ios_device)
        {
            self.triple = triple;
            merge_plan(&mut common, self.check_plan(&self.graph()?, report)?)?;
        }
        common.context("no Rust target configured")
    }
    fn graph(&self) -> Result<Graph> {
        let mut cmd = self.cargo("metadata");
        self.enable_live(&mut cmd);
        let data = cmd
            .args(["--format-version", "1", "--filter-platform", self.triple])
            .stderr(Stdio::inherit())
            .output()?;
        ensure!(
            data.status.success(),
            "cannot resolve dependencies for {}",
            self.triple
        );
        Graph::parse(&data.stdout, &self.host.join("Cargo.toml"))
    }
    fn check_plan(&self, graph: &Graph, report: bool) -> Result<Plan> {
        let mut cmd = self.cargo("check");
        if matches!(self.target, Target::Ios | Target::Macos) && graph.candidates() {
            // Cargo shares build script outputs for check and build in the
            // same profile. Keep the Swift-free resolution pass separate so
            // unchanged native sources are not compiled twice every time.
            cmd.env("CARGO_TARGET_DIR", self.root.join("target/rnkit/check"));
        }
        cmd.env_remove("RNKIT_SWIFT_EXTENSIONS");
        self.enable_live(&mut cmd);
        cmd.args([
            "--target",
            self.triple,
            if report {
                "--message-format=json"
            } else {
                "--message-format=json-render-diagnostics"
            },
        ])
        .stderr(Stdio::inherit());
        self.profile(&mut cmd, false);
        let result = cmd.output().context("cannot run cargo check")?;
        if report
            && !result.status.success()
            && let Some(diagnostics) = crate::CheckErrors::parse(&result.stdout, &self.root)
        {
            return Err(diagnostics.into());
        }
        ensure!(
            result.status.success(),
            "cargo check failed for {}",
            self.triple
        );
        let built = Built::read(&result.stdout, self.triple, graph.root(), None)?;
        if self.options.release {
            graph.require_release(&built)?;
        }
        let plan = graph.plan(self.target, &built)?;
        plan.requirements(self.project)?;
        Ok(plan)
    }
    // The generated web profile only affects Wasm. Preserve normal
    // release behavior for existing workspaces that have not opted in.
    fn profile(&self, cmd: &mut Command, wasm_pack: bool) {
        if self.options.release {
            if self.target == Target::Web && self.project.web_profile {
                cmd.args(["--profile", "rnkit-web"]);
            } else {
                cmd.arg("--release");
            }
        } else if wasm_pack {
            cmd.arg("--dev");
        }
    }
    fn configuration(&self) -> &'static str {
        if self.options.release {
            "Release"
        } else {
            "Debug"
        }
    }

    fn cargo(&self, subcommand: &str) -> Command {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&self.root)
            .arg(subcommand)
            .arg("--manifest-path")
            .arg(self.host.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", self.root.join("target"))
            .env("RNKIT_APP", self.project.facts(self.target));
        if self.options.locked {
            cmd.arg("--locked");
        }
        if self.target == Target::Macos
            && self.target.rust_triple(false).starts_with("x86_64")
            && env::var_os("MACOSX_DEPLOYMENT_TARGET").is_none()
        {
            // Rust links for 10.12 by itself, where Swift is no part of the
            // system. Such an app ends at once: it looks for Swift inside itself.
            cmd.env("MACOSX_DEPLOYMENT_TARGET", "10.15");
        }
        if self.target == Target::Ios && env::var_os("IPHONEOS_DEPLOYMENT_TARGET").is_none() {
            // The Xcode template targets iOS 16. cc-rs otherwise uses the
            // installed SDK version when building C dependencies such as ring.
            cmd.env("IPHONEOS_DEPLOYMENT_TARGET", "16.0");
        }
        // Build scripts that use cc-rs run during both check and build.
        // Native dependencies can occur with or without an OTA feed.
        if self.target == Target::Android
            && let Ok(ndk) = android_ndk()
            && let Some(abi) = crate::AndroidAbi::ALL
                .into_iter()
                .find(|abi| abi.rust_triple() == self.triple)
        {
            abi.configure_native_tools(&mut cmd, &ndk);
        }
        cmd
    }

    fn ota(&self) -> Option<&rnkit_ota::Config> {
        self.project.config.ota.as_ref().filter(|ota| {
            self.options.release
                && self.live.is_none()
                && ota.feeds.contains_key(self.target.name())
        })
    }

    fn enable_live(&self, cmd: &mut Command) {
        // Only a configured release host opts into the update interpreter.
        cmd.env_remove("RNKIT_OTA_CONFIG");
        if let Some(ota) = self.ota() {
            cmd.args(["--features", "rust-native-kit/ota"]).env(
                "RNKIT_OTA_CONFIG",
                serde_json::to_string(ota).expect("validated update metadata"),
            );
        }
        for feature in &self.options.features {
            cmd.arg("--features").arg(format!("app/{feature}"));
        }
        for feature in self.project.config.kit_features() {
            cmd.arg("--features").arg(feature);
        }
        if let Some(stamp) = self.live {
            // Keep app diagnostics enabled. Only the interpreter and its wire
            // codecs execute in a tight loop on every dev-mode UI event.
            if stamp.starts_with("vm-") {
                for package in [
                    "rnkit-vm-engine",
                    "postcard",
                    "base64",
                    "miniz_oxide",
                    "rnkit-live-protocol",
                ] {
                    cmd.arg("--config")
                        .arg(format!("profile.dev.package.{package}.opt-level=3"));
                }
                cmd.args([
                    "--config",
                    "profile.dev.package.rnkit-vm-engine.debug-assertions=false",
                ]);
            }
            cmd.env("RNKIT_LIVE_BUILD", stamp)
                .env("RNKIT_LIVE_ROOT", &self.root)
                .args([
                    "--features",
                    if stamp.starts_with("vm-") {
                        "rust-native-kit/dev-vm"
                    } else {
                        "rust-native-kit/live"
                    },
                ]);
        }
    }

    /// Name the families, which is what code asks for.
    fn fonts(&self, images: &Images) {
        if images.fonts.any() {
            step(&format!("Fonts: {}", images.fonts.summary()));
        }
    }

    fn stage(&self, plan: &Plan, images: &Images) -> Result<()> {
        if let Some(track) = self.track {
            track(plan)?;
        }
        plan.stage_with(self.project, images, &self.out)
    }

    fn compile(
        &self,
        graph: &Graph,
        linker: Option<&Path>,
        extension: Option<&str>,
    ) -> Result<(PathBuf, Plan)> {
        let apple = matches!(self.target, Target::Macos | Target::Ios);
        let images = graph.images(&self.project.images)?;
        // Swift is part of the Rust link, so stage the exact set before
        // linking, then compare with the build which produced the artifact.
        let before = if apple && graph.candidates() {
            let plan = self.check_plan(graph, self.diagnostics)?;
            self.stage(&plan, &images)?;
            Some(plan)
        } else {
            None
        };
        let mut cmd = self.cargo(if matches!(self.target, Target::Macos | Target::Android) {
            "rustc"
        } else {
            "build"
        });
        cmd.env_remove("RNKIT_SWIFT_EXTENSIONS");
        if before
            .as_ref()
            .is_some_and(|plan| !plan.installed.is_empty())
        {
            cmd.env("RNKIT_SWIFT_EXTENSIONS", self.generated.join("extensions"));
        }
        self.enable_live(&mut cmd);
        cmd.arg(if self.diagnostics {
            "--message-format=json"
        } else {
            "--message-format=json-render-diagnostics"
        })
        .stderr(Stdio::inherit());
        self.profile(&mut cmd, false);
        if self.options.release {
            crate::release_flags::apply(&mut cmd, &self.root, graph, self.triple);
        }
        cmd.args(["--target", self.triple]);
        if let Some(linker) = linker {
            let key = self.triple.replace('-', "_").to_ascii_uppercase();
            // NDK r27 can emit 4 KB segments by default. Pass the flags to
            // the final cdylib only, preserving application rustflags.
            cmd.env(format!("CARGO_TARGET_{key}_LINKER"), linker).args([
                "--lib",
                "--",
                "-Clink-arg=-Wl,-z,max-page-size=16384",
                "-Clink-arg=-Wl,-z,common-page-size=16384",
            ]);
        }
        if self.target == Target::Macos {
            let window = self.project.config.window.unwrap_or_default();
            for (name, size) in [
                ("RNKIT_WINDOW_SIZE", window.size),
                ("RNKIT_WINDOW_MIN_SIZE", window.min_size),
                ("RNKIT_WINDOW_MAX_SIZE", window.max_size),
            ] {
                if let Some((w, h)) = size {
                    cmd.env(name, format!("{w},{h}"));
                } else {
                    cmd.env_remove(name);
                }
            }
            cmd.env("RNKIT_WINDOW_RESIZABLE", window.resizable.to_string());
            cmd.env("RNKIT_DISPLAY_NAME", &self.project.config.app.display_name)
                .args([
                    "--bin",
                    "rnkit-host-macos",
                    "--",
                    "-C",
                    "link-arg=-Wl,-rpath,/usr/lib/swift,-rpath,@executable_path/../Frameworks",
                ]);
        }
        let output = cmd.output().context("cannot start cargo build")?;
        if self.diagnostics
            && !output.status.success()
            && let Some(diagnostics) = crate::CheckErrors::parse(&output.stdout, &self.root)
        {
            return Err(diagnostics.into());
        }
        ensure!(
            output.status.success(),
            "cargo build failed ({})",
            output.status
        );
        let built = Built::read(&output.stdout, self.triple, graph.root(), extension)?;
        if self.options.release {
            graph.require_release(&built)?;
        }
        let plan = graph.plan(self.target, &built)?;
        plan.requirements(self.project)?;
        if let Some(prior) = before {
            ensure!(
                prior == plan,
                "native dependencies changed between check and link, rebuild the app"
            );
        } else if self.target != Target::Android {
            self.stage(&plan, &images)?;
        }
        Ok((built.host()?, plan))
    }

    fn windows(&self, binaries: &mut Vec<PathBuf>) -> Result<(PathBuf, &'static str)> {
        if self.options.windows_msix {
            crate::msix::stage(self.project, &self.host, &self.generated)?;
        }
        let graph = self.graph()?;
        let images = graph.images(&self.project.images)?;
        self.fonts(&images);
        images.stage(&self.generated.join("assets"))?;
        let (library, _) = self.compile(&graph, None, Some("dll"))?;
        binaries.push(library.clone());
        let kit = graph.stage_sdk(self.target, &self.generated)?;
        let dir = self.out.join("app");
        step("Building the Windows app with .NET");
        let mut cmd = Command::new("dotnet");
        let action = if self.options.windows_portable {
            "publish"
        } else {
            "build"
        };
        cmd.current_dir(&self.host)
            .args([action, "App.csproj", "-c", self.configuration()])
            .arg(format!("-p:RnkitKit={}", normal_path(&kit)))
            .arg(format!(
                "-p:RnkitGenerated={}",
                normal_path(&self.generated)
            ))
            .arg(format!("-p:RnkitLibrary={}", normal_path(&library)));
        // A game view draws with DirectX. See the comment in App.csproj.
        if graph.links("rnkit-game-windows") {
            cmd.arg("-p:RnkitDirectX=true");
        }
        if self.options.windows_portable {
            let archive = portable_windows(&mut cmd, &self.out)?;
            return Ok((archive, "WinUI x64, self-contained portable ZIP, unsigned"));
        }
        cmd.arg("-o").arg(normal_path(&dir));
        if self.options.windows_msix {
            // A pre-MSIX or locally edited host can succeed without producing
            // a package. Never report a previous build's file as that result.
            let staged = self.generated.join("App.msix");
            if staged.is_file() {
                fs::remove_file(&staged)?;
            }
            if self.options.signed {
                let file = env::var_os(crate::WINDOWS_CERTIFICATE)
                    .map(PathBuf::from)
                    .filter(|file| file.is_file())
                    .with_context(|| {
                        format!("set {} to a .pfx file", crate::WINDOWS_CERTIFICATE)
                    })?;
                cmd.arg("-p:AppxPackageSigningEnabled=true").arg(format!(
                    "-p:PackageCertificateKeyFile={}",
                    normal_path(&std::path::absolute(file)?)
                ));
                // MSBuild reads a property from the environment as well, which
                // keeps the password out of the list of processes.
                if let Some(password) = env::var_os(crate::signing::WINDOWS_PASSWORD) {
                    cmd.env("PackageCertificatePassword", password);
                }
            } else {
                cmd.arg("-p:AppxPackageSigningEnabled=false");
            }
            run(cmd
                .args(["-p:RnkitMsix=true", "-p:Platform=x64"])
                .arg(format!("-p:AppxPackageOutput={}", normal_path(&staged))))?;
            ensure!(
                staged.is_file(),
                "no MSIX produced. Check the RnkitMsix settings in hosts/windows/App.csproj"
            );
            let package = self.out.join("App.msix");
            fs::rename(staged, &package)?;
            return Ok((
                package,
                if self.options.signed {
                    "WinUI x64, self-contained MSIX, signed"
                } else {
                    "WinUI x64, self-contained MSIX, unsigned"
                },
            ));
        }
        run(&mut cmd)?;
        ensure!(
            dir.join("rnkit_host_windows.dll").is_file(),
            "missing Rust DLL"
        );
        // An unpackaged output can retain resources from an older build.
        images.stage(&dir)?;
        Ok((dir.join("App.exe"), "WinUI x64, unpackaged"))
    }

    fn web(&self) -> Result<(PathBuf, &'static str)> {
        let site = self.out.join("site");
        // Resolve --locked before wasm-pack runs its own metadata command.
        let graph = self.graph()?;
        self.project.emit(Target::Web, &site)?;
        let images = graph.images(&self.project.images)?;
        images.stage(&site)?;
        self.fonts(&images);
        if graph.candidates()
            || self.diagnostics
            || (self.options.release && graph.may_link_tools())
        {
            // wasm-pack consumes Cargo's messages internally. Compile the
            // exact same profile first, then let it reuse the output.
            self.compile(&graph, None, Some("wasm"))?;
        } else {
            self.stage(&Plan::new(Target::Web), &images)?;
        }
        step("Building the web app with wasm-pack");
        let mut cmd = Command::new("wasm-pack");
        cmd.current_dir(&self.host)
            .env("CARGO_TARGET_DIR", self.root.join("target"))
            .env("RNKIT_APP", self.project.facts(self.target))
            // Its other messages describe publishing a package to npm.
            .args(["--log-level", "warn"])
            .args(["build", ".", "--target", "web", "--out-dir"])
            .arg(site.join("pkg"))
            .args(["--out-name", "app", "--no-pack"]);
        self.profile(&mut cmd, true);
        if self.options.release {
            crate::release_flags::apply(&mut cmd, &self.root, &graph, self.triple);
        }
        if self.options.locked || self.live.is_some() || !self.options.features.is_empty() {
            cmd.arg("--");
            if self.options.locked {
                cmd.arg("--locked");
            }
            self.enable_live(&mut cmd);
        }
        run(&mut cmd)?;
        for file in ["pkg/app.js", "pkg/app_bg.wasm"] {
            ensure!(site.join(file).is_file(), "missing {file}");
        }
        if self.options.release && self.project.web_profile {
            crate::web::split_symbols(&site, &self.out.join("symbols"))?;
        }
        Ok((site, "web, serve the directory over HTTP"))
    }

    fn macos(&self, binaries: &mut Vec<PathBuf>) -> Result<(PathBuf, &'static str)> {
        let graph = self.graph()?;
        let images = graph.images(&self.project.images)?;
        self.fonts(&images);
        crate::emit::apple_fonts(
            &self.generated,
            Target::Macos,
            &images.fonts.paths().collect::<Vec<_>>(),
        )?;
        let (binary, _) = self.compile(&graph, None, None)?;
        let bundle = self.out.join("App.app");
        let contents = bundle.join("Contents");
        fs::create_dir_all(contents.join("MacOS"))?;
        let exe = contents.join("MacOS/rnkit-host-macos");
        if exe.exists() {
            fs::remove_file(&exe)?;
        }
        fs::copy(binary, &exe)?;
        let identity = env::var("RNKIT_MACOS_DEV_IDENTITY").ok();
        let distributed = if self.options.signed {
            Some(self.project.macos_identity().context(
                "--signed needs a certificate. Set identity under [package.metadata.rnkit.macos] to one of security find-identity -v -p codesigning",
            )?)
        } else {
            None
        };
        let identity = distributed
            .as_deref()
            .unwrap_or_else(|| macos_identity(self.options.release, identity.as_deref()));
        swift_runtime(&exe, &contents, identity)?;
        let plist = contents.join("Info.plist");
        fs::copy(self.host.join("Info.plist"), &plist)?;
        // Merge keeps what the host already has. Cargo.toml owns these.
        let mut owned = Vec::new();
        if self.project.config.id(Target::Macos).is_some() {
            owned.push("CFBundleIdentifier");
        }
        if self.project.config.app.build.is_some() {
            owned.extend(["CFBundleShortVersionString", "CFBundleVersion"]);
        }
        for key in owned {
            // A host without the entry is fine.
            let _ = Command::new("/usr/libexec/PlistBuddy")
                .args(["-c", &format!("Delete :{key}")])
                .arg(&plist)
                .output()?;
        }
        run(Command::new("/usr/libexec/PlistBuddy")
            .current_dir(&self.generated)
            .args(["-c", "Merge Info.plist"])
            .arg(&plist))?;
        images.stage(&contents.join("Resources"))?;
        let icon = contents.join("Resources/rnkit.icns");
        if self.project.adds_icon(Target::Macos) {
            fs::create_dir_all(contents.join("Resources"))?;
            fs::copy(self.generated.join("rnkit.icns"), icon)?;
        } else if icon.is_file() {
            fs::remove_file(icon)?;
        }
        let mut sign = Command::new("codesign");
        sign.args(["--force", "--sign", identity]);
        if self.options.signed {
            // Apple only accepts apps with the hardened runtime.
            sign.args(["--options", "runtime", "--timestamp"]);
        }
        let entitlements = self.generated.join("App.entitlements");
        let granted = if self.options.signed {
            crate::push::macos_profile(self.project, &contents)?
        } else {
            None
        };
        if let Some(granted) = &granted {
            let body = crate::permissions::entries(granted.iter().map(|(k, v)| (k.as_str(), v)));
            fs::write(&entitlements, crate::permissions::document(&body))?;
        } else {
            let old = contents.join("embedded.provisionprofile");
            if old.is_file() {
                fs::remove_file(old)?;
            }
        }
        if granted.is_some() || !self.project.config.macos.entitlements.is_empty() {
            sign.arg("--entitlements").arg(&entitlements);
        }
        run(sign.arg(&bundle))?;
        binaries.push(exe);
        if self.options.signed {
            return crate::signing::mac_zip(&bundle, &self.out, run);
        }
        let description = if identity == "-" {
            "macOS, ad hoc signed"
        } else {
            "macOS, development signed"
        };
        Ok((bundle, description))
    }

    fn ios(&self, binaries: &mut Vec<PathBuf>) -> Result<(PathBuf, &'static str)> {
        let (triple, sdk, dest, description) = if self.options.ios_device {
            (
                "aarch64-apple-ios",
                "iphoneos",
                "generic/platform=iOS",
                "iOS arm64, unsigned device build",
            )
        } else {
            (
                "aarch64-apple-ios-sim",
                "iphonesimulator",
                "generic/platform=iOS Simulator",
                "iOS arm64 simulator",
            )
        };
        debug_assert_eq!(triple, self.triple);
        let graph = self.graph()?;
        let images = graph.images(&self.project.images)?;
        self.fonts(&images);
        crate::emit::apple_fonts(
            &self.generated,
            Target::Ios,
            &images.fonts.paths().collect::<Vec<_>>(),
        )?;
        let (library, plan) = self.compile(&graph, None, Some("a"))?;
        let products = self.out.join("products");
        step("Building the iOS app with Xcode");
        let mut cmd = Command::new("xcodebuild");
        cmd.current_dir(&self.host)
            .args([
                "-quiet",
                "-project",
                "App.xcodeproj",
                "-scheme",
                "App",
                "-configuration",
                self.configuration(),
                "-sdk",
                sdk,
                "-destination",
                dest,
                "-derivedDataPath",
            ])
            .arg(self.out.join("xcode"))
            .arg(format!("CONFIGURATION_BUILD_DIR={}", products.display()))
            .arg(format!("RNKIT_GENERATED={}", self.generated.display()))
            .arg(format!("RNKIT_STATIC_LIB={}", library.display()))
            .arg("ARCHS=arm64");
        // A simulator build needs Xcode's ad-hoc identity and generated
        // application-identifier even when the app has no custom capabilities.
        // A device archive is signed separately with the developer's profile.
        if self.options.ios_device {
            cmd.arg("CODE_SIGNING_ALLOWED=NO");
        }
        let entitlements = self.generated.join("App.entitlements");
        if self.options.signed
            && self.project.config.ios.distribution != crate::Distribution::Development
        {
            crate::push::for_distribution(self.project, &entitlements)?;
        }
        if !self.project.capabilities(Target::Ios).is_empty() {
            cmd.arg(format!("CODE_SIGN_ENTITLEMENTS={}", entitlements.display()));
        }
        let mut settings = self.project.config.ios.settings.clone();
        if self.ota().is_some() || self.live.is_some_and(|stamp| stamp.starts_with("vm-")) {
            // Xcode normally extracts only referenced archive members. An
            // API or view registered by a constructor can live in its own
            // object, even when the bundled screens use that function.
            let flags = settings
                .entry("OTHER_LDFLAGS".into())
                .or_insert_with(|| "$(inherited)".into());
            flags.insert_str(0, r#"-Xlinker -force_load -Xlinker "$(RNKIT_STATIC_LIB)" "#);
        }
        for framework in plan.frameworks() {
            settings
                .entry("OTHER_LDFLAGS".into())
                .or_insert_with(|| "$(inherited)".into())
                .push_str(&format!(" -framework {framework}"));
        }
        if let Some(id) = self.project.config.id(Target::Ios) {
            // The command line reaches every target of the project.
            let file = fs::read_to_string(self.host.join("App.xcodeproj/project.pbxproj"))?;
            ensure!(
                file.matches("isa = PBXNativeTarget;").count() == 1,
                "hosts/ios/App.xcodeproj has more than one target. Set the bundle identifiers in the project and leave out app.id and ios.id for iOS"
            );
            settings.insert("PRODUCT_BUNDLE_IDENTIFIER".into(), id.into());
        }
        if let Some(build) = self.project.config.app.build {
            settings.insert("MARKETING_VERSION".into(), self.project.plain_version());
            settings.insert("CURRENT_PROJECT_VERSION".into(), build.to_string());
        }
        if self.project.config.splash.is_some() {
            // Xcode would write an empty screen over the one of the app.
            settings.insert(
                "INFOPLIST_KEY_UILaunchScreen_Generation".into(),
                "NO".into(),
            );
        }
        for (key, value) in settings {
            cmd.arg(format!("{key}={value}"));
        }
        if let Some(tablet) = self.project.config.ios.supports_tablet {
            cmd.arg(if tablet {
                "TARGETED_DEVICE_FAMILY=1,2"
            } else {
                "TARGETED_DEVICE_FAMILY=1"
            });
        }
        if self.project.adds_icon(Target::Ios) {
            cmd.arg("ASSETCATALOG_COMPILER_APPICON_NAME=AppIcon");
        } else {
            let catalog = self.generated.join("App.xcassets");
            fs::create_dir_all(&catalog)?;
            fs::write(
                catalog.join("Contents.json"),
                r#"{"info":{"author":"rnkit","version":1}}"#,
            )?;
        }
        run(cmd.arg("build"))?;
        let app = products.join("App.app");
        // Only the final Xcode link decides which symbols from the Rust
        // static archive make it into the application.
        if self.ota().is_some() && self.options.ios_device {
            let info = Command::new("/usr/libexec/PlistBuddy")
                .args(["-c", "Print :CFBundleExecutable"])
                .arg(app.join("Info.plist"))
                .output()?;
            ensure!(info.status.success(), "cannot locate the iOS executable");
            binaries.push(app.join(std::str::from_utf8(&info.stdout)?.trim()));
        }
        images.stage(&app)?;
        // A host can bring a privacy manifest of its own.
        let privacy = app.join("PrivacyInfo.xcprivacy");
        if !fs::read_to_string(self.host.join("App.xcodeproj/project.pbxproj"))?
            .contains("PrivacyInfo.xcprivacy")
        {
            fs::copy(self.generated.join("PrivacyInfo.xcprivacy"), privacy)?;
        }
        // Whoever signs the app next finds its capabilities beside it.
        fs::copy(&entitlements, app.with_extension("entitlements"))?;
        if self.options.signed {
            step("Signing the app with Xcode");
            let ipa = crate::signing::ipa(self.project, &app, &entitlements, &self.out, run)?;
            return Ok((ipa, "iOS app, signed"));
        }
        Ok((app, description))
    }

    fn android(
        &mut self,
        android_id: &mut Option<String>,
        binaries: &mut Vec<PathBuf>,
    ) -> Result<(PathBuf, &'static str)> {
        let ndk = android_ndk()?;
        let android = &self.project.config.android;
        let abis = android.abis();
        let mut libraries = Vec::with_capacity(abis.len());
        let mut common = None;
        let mut sdk = None;
        for &abi in abis {
            self.triple = abi.rust_triple();
            let linker = abi.linker(&ndk);
            ensure!(
                linker.is_file(),
                "missing {}. Set ANDROID_NDK_HOME",
                linker.display()
            );
            // Cargo can activate different dependencies for each CPU. Validate
            // all of them before updating the shared Gradle source set.
            let graph = self.graph()?;
            let (library, plan) = self
                .compile(&graph, Some(&linker), Some("so"))
                .with_context(|| format!("building Android ABI {}", abi.name()))?;
            merge_plan(&mut common, plan)?;
            libraries.push((abi, library));
            if sdk.is_none() {
                sdk = Some(graph);
            }
        }
        let plan = common.context("no Android ABI configured")?;
        let sdk = sdk.context("missing Android SDK")?;
        let images = sdk.images(&self.project.images)?;
        self.fonts(&images);
        images.stage(&self.generated.join("assets"))?;
        self.stage(&plan, &images)?;
        let kit = sdk.stage_sdk(self.target, &self.generated)?;
        let dir = self.generated.join("jniLibs");
        for (abi, library) in libraries {
            let libs = dir.join(abi.name());
            fs::create_dir_all(&libs)?;
            let binary = libs.join("librnkit_host_android.so");
            fs::copy(library, &binary)?;
            binaries.push(binary);
        }
        // Remove only outputs owned by the kit. Otherwise switching back to
        // the host's default configuration can resurrect a previous build.
        for abi in crate::AndroidAbi::ALL {
            if !abis.contains(&abi) {
                let stale = dir.join(abi.name()).join("librnkit_host_android.so");
                if stale.is_file() {
                    fs::remove_file(stale)?;
                }
            }
        }
        let gradle = crate::gradle_executable(&self.host);
        step("Building the Android app with Gradle");
        let mut command = Command::new(gradle);
        crate::android_environment(&mut command);
        let script = self.generated.join("extensions/extensions.gradle");
        if !gradle_memory_is_set(&self.host) {
            // The 512 MB that Gradle takes by itself run out while R8 and
            // lint look at a release with a few libraries.
            command
                .arg("-Dorg.gradle.jvmargs=-Xmx2g -XX:MaxMetaspaceSize=1g -Dfile.encoding=UTF-8");
        }
        if !plan.installed.is_empty() || self.project.configure_gradle() || images.any() {
            command.arg("--init-script").arg(script);
        }
        if android.abis.is_some() {
            let filters = abis
                .iter()
                .map(|abi| abi.name())
                .collect::<Vec<_>>()
                .join(",");
            command.arg(format!("-PrnkitAbis={filters}"));
        }
        if let Some(id) = self.project.config.id(Target::Android) {
            command.arg(format!("-PrnkitId={id}"));
        }
        if let Some(build) = self.project.config.app.build {
            command
                .arg(format!("-PrnkitBuild={build}"))
                .arg(format!("-PrnkitVersion={}", self.project.version()));
        }
        if let Some(min) = self.project.config.android.min_sdk {
            command.arg(format!("-PrnkitMinSdk={min}"));
        }
        if let Some(shrink) = self.project.config.android.shrink {
            command.arg(format!("-PrnkitShrink={shrink}"));
        }
        if self.options.signed
            && let Some(signing) = &android.signing
        {
            let store = self.project.keystore().context("keystore path")?;
            ensure!(
                store.is_file(),
                "missing keystore {}. Create one with keytool -genkeypair -keystore {} -alias {} -keyalg RSA -keysize 4096 -validity 10000",
                store.display(),
                store.display(),
                signing.alias
            );
            ensure!(
                env::var_os(crate::STORE_PASSWORD).is_some_and(|text| !text.is_empty()),
                "set {} to the password of the keystore",
                crate::STORE_PASSWORD
            );
            command
                .arg(format!("-PrnkitKeystore={}", store.display()))
                .arg(format!("-PrnkitKeyAlias={}", signing.alias));
        }
        let task = if self.options.android_bundle {
            let init = self.generated.join("bundle.gradle");
            let script = include_bytes!("bundle.gradle");
            if fs::read(&init).ok().as_deref() != Some(script.as_slice()) {
                fs::write(&init, script)?;
            }
            command.arg("--init-script").arg(init);
            "rnkitAppBundle".to_owned()
        } else {
            format!("assemble{}", self.configuration())
        };
        run(command
            .current_dir(&self.host)
            .arg(format!("-PrnkitKit={}", kit.display()))
            .arg(format!("-PrnkitGenerated={}", self.generated.display()))
            .arg(format!("-PrnkitNdk={}", std::path::absolute(&ndk)?.display()))
            .arg(task)).context("Android build failed. Use the host wrapper, Gradle on PATH or set GRADLE to the executable")?;
        if self.options.android_bundle {
            let dir = self.generated.join("bundle");
            let id = fs::read_to_string(dir.join("application-id.txt"))?;
            ensure!(!id.trim().is_empty(), "missing Gradle application ID");
            *android_id = Some(id.trim().to_owned());
            let output = self.out.join("App.aab");
            stage_android(&dir.join("App.aab"), &output)?;
            if self.options.signed {
                crate::signing::check_android(&output, true)?;
                return Ok((output, "Android app bundle, signed"));
            }
            return Ok((output, "Android app bundle, release"));
        }
        let dir = self
            .host
            .join("build/outputs/apk")
            .join(self.configuration().to_lowercase());
        let metadata: Value = serde_json::from_slice(&fs::read(dir.join("output-metadata.json"))?)?;
        *android_id = metadata["applicationId"].as_str().map(str::to_owned);
        let file = metadata["elements"][0]["outputFile"]
            .as_str()
            .context("missing Android APK")?;
        let apk = self.out.join("App.apk");
        stage_android(&dir.join(file), &apk)?;
        if self.options.signed {
            crate::signing::check_android(&apk, false)?;
            return Ok((apk, "Android APK, signed"));
        }
        Ok((
            apk,
            if self.options.release {
                "Android APK, release"
            } else {
                "Android APK, debug signed"
            },
        ))
    }
}

/// Package only this invocation's publish directory. A previous publish
/// can contain retired app resources or an old extension DLL.
fn portable_windows(command: &mut Command, out: &Path) -> Result<PathBuf> {
    let work = tempfile::Builder::new()
        .prefix("portable-")
        .tempdir_in(out)?;
    let app = work.path().join("app");
    run(command
        .args([
            "-r",
            "win-x64",
            "--self-contained",
            "true",
            "-p:WindowsAppSDKSelfContained=true",
            "-p:DebugType=None",
            "-p:DebugSymbols=false",
            "-o",
        ])
        .arg(&app))?;
    for name in [
        "App.exe",
        "App.dll",
        "App.runtimeconfig.json",
        "rnkit_host_windows.dll",
        "hostfxr.dll",
        "hostpolicy.dll",
        "coreclr.dll",
        "Microsoft.ui.xaml.dll",
    ] {
        let file = app.join(name);
        ensure!(
            file.is_file() && fs::metadata(&file)?.len() > 0,
            "missing {name} in the standalone Windows publish output"
        );
    }
    // Fixed relative paths avoid passing the user's directory through XML.
    // The MSBuild task ships with the .NET SDK required by the WinUI host.
    fs::write(
        work.path().join("Archive.proj"),
        r#"<Project DefaultTargets="Package">
  <Target Name="Package">
    <ZipDirectory SourceDirectory="app" DestinationFile="App.zip" />
  </Target>
</Project>"#,
    )?;
    run(Command::new("dotnet").current_dir(work.path()).args([
        "msbuild",
        "Archive.proj",
        "-nologo",
        "-verbosity:quiet",
    ]))?;
    let destination = out.join("App.zip");
    fs::rename(work.path().join("App.zip"), &destination)?;
    Ok(destination)
}

// Kotlin sources and their manifest are shared by every ABI in the APK.
// Reject a package that would silently lose native modules on one CPU.
fn merge_plan(common: &mut Option<Plan>, next: Plan) -> Result<()> {
    if let Some(plan) = common {
        ensure!(
            plan.installed == next.installed,
            "Android ABIs require different native extensions. Use the same extensions for all selected ABIs or build them separately"
        );
        plan.skipped.extend(next.skipped);
        plan.skipped.sort();
        plan.skipped.dedup();
    } else {
        *common = Some(next);
    }
    Ok(())
}

/// Keep the previous artifact usable until the replacement is complete.
/// The app and the person can choose the memory of Gradle themselves.
fn gradle_memory_is_set(host: &Path) -> bool {
    let home = env::var_os("GRADLE_USER_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".gradle")));
    [Some(host.to_owned()), home]
        .into_iter()
        .flatten()
        .filter_map(|dir| fs::read_to_string(dir.join("gradle.properties")).ok())
        .any(|text| {
            text.lines()
                .any(|line| line.trim_start().starts_with("org.gradle.jvmargs"))
        })
}

fn android_ndk() -> Result<PathBuf> {
    env::var_os("ANDROID_NDK_HOME")
        .map(PathBuf::from)
        .or_else(|| crate::android_home().map(|home| home.join("ndk").join(crate::NDK_VERSION)))
        .context("No Android SDK found. Run rnkit doctor --target android")
}

fn stage_android(source: &Path, destination: &Path) -> Result<()> {
    let mut file = fs::File::open(source).with_context(|| source.display().to_string())?;
    let root = destination.parent().context("missing output directory")?;
    let mut staged = tempfile::NamedTempFile::new_in(root)?;
    let bytes = std::io::copy(&mut file, staged.as_file_mut())?;
    ensure!(bytes > 0, "empty Android artifact");
    staged.persist(destination)?;
    Ok(())
}

// std::fs::canonicalize returns verbatim paths on Windows. The '?' in that
// prefix is treated as a wildcard by MSBuild when expanding Compile items, and
// Cargo cannot read it once the separators are turned around.
pub(crate) fn normal_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    if let Some(drive) = path.strip_prefix(r"\\?\")
        && drive.as_bytes().get(1..3) == Some(b":\\")
    {
        return drive.to_owned();
    }
    path.into_owned()
}

#[test]
fn msbuild_globs_have_normal_paths() {
    for (input, expected) in [
        (r"\\?\C:\Kit App\generated", r"C:\Kit App\generated"),
        (r"\\?\UNC\share\x", r"\\share\x"),
        (r"C:\Work\프로젝트", r"C:\Work\프로젝트"),
    ] {
        assert_eq!(normal_path(Path::new(input)), expected);
    }
}
