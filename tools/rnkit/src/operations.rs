use anyhow::{Context, Result, ensure};
use clap::Args;
use rnkit_build::{Project, Target};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) fn select(project: &Project, target: Option<Target>) -> Result<Target> {
    Ok(match target {
        Some(t) => t,
        None => crate::select::select(&project.config().targets, false)?[0],
    })
}
#[derive(Args)]
pub(crate) struct RunOptions {
    /// Enable features of the application package.
    #[arg(long, value_delimiter = ',')]
    features: Vec<String>,
    /// ios, android, macos, windows or web.
    #[arg(value_name = "PLATFORM", conflicts_with = "target")]
    platform: Option<Target>,
    /// Pick one of the targets enabled in Cargo.toml.
    #[arg(long)]
    target: Option<Target>,
    /// Device name, UDID, adb serial or avd:NAME (skips the picker).
    #[arg(long)]
    device: Option<String>,
    /// Local web port. Defaults to a free port on 127.0.0.1.
    #[arg(long)]
    port: Option<u16>,
    /// Serve the web host without opening a browser.
    #[arg(long)]
    no_open: bool,
    /// Require an up-to-date Cargo.lock.
    #[arg(long)]
    locked: bool,
}
pub(crate) enum Mode {
    Run { release: bool },
    Dev { watch: Vec<PathBuf> },
}

impl RunOptions {
    pub fn launch(self, manifest: &Path, mode: Mode) -> Result<()> {
        let (release, dev, watch) = match mode {
            Mode::Run { release } => (release, false, Vec::new()),
            Mode::Dev { watch } => (false, true, watch),
        };
        let target = select(&Project::read(manifest)?, self.platform.or(self.target))?;
        crate::doctor::prepare(manifest, target, dev && !self.locked)?;
        let launch = rnkit_dev::Launch {
            target,
            device: self.device,
            features: self.features,
            port: self.port,
            no_open: self.no_open,
            release,
            locked: self.locked,
            dev,
            watch,
        };
        launch.run_with_device_picker(manifest, crate::select::device_picker())
    }
}

/// Every platform with devices that this computer can reach.
fn device_targets() -> Vec<Target> {
    let mut targets = Vec::new();
    if cfg!(target_os = "macos") {
        targets.push(Target::Ios);
    }
    if rnkit_build::android_home().is_some() || crate::doctor::present("adb") {
        targets.push(Target::Android);
    }
    targets
}

pub(crate) fn devices(target: Option<Target>, json: bool) -> Result<()> {
    let all = target.is_none();
    let targets = target.map_or_else(device_targets, |t| vec![t]);
    let mut found = Vec::new();
    for target in targets {
        match rnkit_dev::destinations(target) {
            Ok(devices) => found.push((target, devices)),
            // One broken toolchain must not hide the other platform.
            Err(e) if all => eprintln!("{}: {e:#}", crate::doctor::label(target)),
            Err(e) => return Err(e),
        }
    }
    if json {
        let records = found
            .iter()
            .flat_map(|(target, devices)| devices.iter().map(move |d| (target, d)))
            .map(|(target, d)| serde_json::json!({"id":d.device.id,"name":d.device.name,"target":target,"kind":d.kind.label(),"version":d.version,"status":d.status(),"window":!d.hidden}))
            .collect::<Vec<_>>();
        println!("{}", serde_json::to_string(&records)?);
        return Ok(());
    }
    for (index, (target, devices)) in found.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("{}", crate::doctor::label(*target));
        // Xcode installs dozens of simulators. Summarize those that are off.
        let ready = |d: &&rnkit_dev::Destination| !all || d.booted || d.kind.physical_ios();
        let shown: Vec<_> = devices.iter().filter(ready).collect();
        let width = shown.iter().map(|d| columns(&d.device.name)).max();
        for d in &shown {
            let space = " ".repeat(width.unwrap_or(0) - columns(&d.device.name));
            println!(
                "  {}{space}  {:<9}  {:<8} {:<7}  {:<17}  {}",
                d.device.name,
                d.kind.label(),
                d.kind.os(),
                d.version,
                d.status(),
                d.device.id
            );
        }
        let off = devices.len() - shown.len();
        if devices.is_empty() {
            println!("  No devices. Run rnkit doctor {} for help.", target.name());
        } else if off > 0 {
            println!(
                "  {off} more can be started. rnkit devices {} lists them.",
                target.name()
            );
        }
    }
    if found.is_empty() {
        println!("No Android SDK or Xcode found. Run rnkit doctor.");
    }
    Ok(())
}

/// Korean, Chinese and Japanese names take two columns per character.
fn columns(text: &str) -> usize {
    text.chars()
        .map(|c| if matches!(c as u32, 0x1100..=0x115f | 0x2e80..=0xa4cf | 0xac00..=0xd7a3 | 0xf900..=0xfaff | 0xfe30..=0xfe6f | 0xff00..=0xff60) { 2 } else { 1 })
        .sum()
}

pub(crate) fn test(
    manifest: &Path,
    target: Option<Target>,
    release: bool,
    locked: bool,
    filter: Option<String>,
    features: Vec<String>,
    json: bool,
) -> Result<()> {
    let app = Project::read(manifest)?;
    let manifest = manifest.canonicalize()?;
    if let Some(t) = target {
        app.check(t)?;
    }
    let mut cmd = Command::new("cargo");
    cmd.current_dir(manifest.parent().context("missing project directory")?)
        .arg("test")
        .arg("--manifest-path")
        .arg(&manifest);
    if locked {
        cmd.arg("--locked");
    }
    if release {
        cmd.arg("--release");
    }
    for feature in &features {
        cmd.arg("--features").arg(feature);
    }
    if let Some(filter) = &filter {
        ensure!(
            !filter.starts_with('-'),
            "a test filter cannot be a libtest option"
        );
        cmd.arg("--").arg(filter);
    }
    use std::io::{BufRead, BufReader};
    let mut process = cmd
        .stdout(std::process::Stdio::piped())
        .spawn()
        .context("cannot run cargo test")?;
    let mut counts = Counts::default();
    let reader = BufReader::new(process.stdout.take().context("missing cargo test output")?);
    let parsed = reader.split(b'\n').try_for_each(|item| -> Result<()> {
        let data = item?;
        let line = String::from_utf8_lossy(&data);
        if !json {
            println!("{line}");
        }
        counts.read(line.trim_end());
        Ok(())
    });
    let result = process.wait()?;
    parsed?;
    let empty = counts.known && counts.passed + counts.failed == 0;
    let passed = result.success() && counts.failed == 0 && !(empty && filter.is_some());
    let report = |ok: bool, code: Option<&str>, host: Option<&str>| {
        println!(
            "{}",
            serde_json::json!({"schema":1,"ok":ok,"code":code,"target":target,"host":host,
            "ui":{"status":"not_run"},
            "tests":counts.known.then(||serde_json::json!({"passed":counts.passed,"failed":counts.failed,"ignored":counts.ignored,"filtered":counts.filtered}))})
        );
    };
    if !passed && json {
        let code = if result.success() && empty {
            "NO_MATCHING_TESTS"
        } else {
            "TEST_FAILED"
        };
        report(false, Some(code), None);
        return Err(super::Reported.into());
    }
    ensure!(
        result.success() && counts.failed == 0,
        "tests failed ({result})"
    );
    ensure!(
        !empty || filter.is_none(),
        "no tests ran for the selected filter"
    );
    if let Some(target) = target {
        let artifact = rnkit_build::Build {
            features,
            release,
            locked,
            ios_device: false,
            android_bundle: false,
            windows_msix: false,
            windows_portable: false,
            signed: false,
        }
        .build(&app, target);
        if json {
            match artifact {
                Ok(artifact) => {
                    report(true, None, Some(artifact.description));
                    return Ok(());
                }
                Err(_) => {
                    report(false, Some("HOST_BUILD_FAILED"), None);
                    return Err(super::Reported.into());
                }
            }
        }
        let artifact = artifact?;
        println!(
            "Host build passed for {} ({})",
            target.name(),
            artifact.path.display()
        );
    } else if json {
        report(true, None, None);
    }
    Ok(())
}

/// Count the standard libtest summary lines, including integration and doc
/// tests. Unknown custom harnesses must not be reported as passing tests.
#[derive(Default)]
struct Counts {
    passed: usize,
    failed: usize,
    ignored: usize,
    filtered: usize,
    known: bool,
}
impl Counts {
    fn read(&mut self, line: &str) {
        let Some(line) = line.strip_prefix("test result: ") else {
            return;
        };
        let Some(line) = line
            .strip_prefix("ok. ")
            .or_else(|| line.strip_prefix("FAILED. "))
        else {
            return;
        };
        for item in line.split(';') {
            let Some((number, kind)) = item.trim().split_once(' ') else {
                continue;
            };
            let Ok(n) = number.parse::<usize>() else {
                continue;
            };
            match kind {
                "passed" => {
                    self.passed += n;
                    self.known = true;
                }
                "failed" => self.failed += n,
                "ignored" => self.ignored += n,
                "filtered out" => self.filtered += n,
                _ => (),
            }
        }
    }
}

pub(crate) fn build_json(
    manifest: &Path,
    project: &Project,
    target: Target,
    build: &rnkit_build::Build,
) -> Result<()> {
    use serde_json::json;
    let started = std::time::Instant::now();
    let root = std::path::absolute(manifest)?
        .parent()
        .context("missing app directory")?
        .to_owned();
    let triples = project.rust_targets(target, build.ios_device);
    let mut output = json!({"schema":1, "target":target, "release":build.release,
        "triple":triples[0], "triples":triples, "locked":build.locked});
    let result = build.build_with_diagnostics(project, target);
    output["elapsedMs"] = json!(started.elapsed().as_millis());
    output["ok"] = json!(result.is_ok());
    match result {
        Ok(artifact) => {
            let file = artifact
                .path
                .strip_prefix(&root)
                .context("unexpected artifact location")?;
            output["stage"] = json!("complete");
            output["artifact"] = json!({
                "path":file.to_string_lossy().replace('\\',"/"),
                "description":artifact.description,
                "androidId":artifact.android_id
            });
            println!("{output}");
            Ok(())
        }
        Err(err) => {
            let (stage, diagnostics) = if let Some(errors) =
                err.downcast_ref::<rnkit_build::CheckErrors>()
            {
                ("rust", json!(errors.0))
            } else if let Some(dep) = err.downcast_ref::<rnkit_build::DevelopmentDependency>() {
                (
                    "release",
                    json!([{"code":"DEVELOPMENT_DEPENDENCY","package":dep.0,
                    "suggestion":"Remove developer packages and the live feature from normal dependencies"}]),
                )
            } else if build.android_bundle
                && (!build.release || target != Target::Android || build.ios_device)
            {
                (
                    "options",
                    json!([{"code":"INVALID_ANDROID_BUNDLE",
                    "suggestion":"Select --target android --release --android-bundle without --ios-device"}]),
                )
            } else if build.windows_portable
                && (!build.release
                    || target != Target::Windows
                    || build.ios_device
                    || build.android_bundle
                    || build.windows_msix)
            {
                (
                    "options",
                    json!([{"code":"INVALID_WINDOWS_PORTABLE",
                "suggestion":"Use --target windows --release --windows-portable without another package option"}]),
                )
            } else if build.windows_msix
                && (!build.release
                    || target != Target::Windows
                    || build.ios_device
                    || build.android_bundle)
            {
                (
                    "options",
                    json!([{"code":"INVALID_WINDOWS_MSIX",
                    "suggestion":"Select --target windows --release --windows-msix without --ios-device or --android-bundle"}]),
                )
            } else if build.locked && !root.join("Cargo.lock").is_file() {
                (
                    "resolve",
                    json!([{"code":"LOCKFILE_MISSING","file":"Cargo.lock",
                    "suggestion":"Run cargo generate-lockfile and verify the selected versions"}]),
                )
            } else {
                (
                    "build",
                    json!([{"code":"HOST_BUILD_FAILED",
                    "suggestion":"Check the selected target with rnkit doctor --tools, then retry the build without --json"}]),
                )
            };
            output["stage"] = json!(stage);
            output["diagnostics"] = diagnostics;
            println!("{output}");
            Err(super::Reported.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Counts;

    #[test]
    fn ignores_unrelated_messages_and_adds_suites() {
        let mut counts = Counts::default();
        counts.read("running 4 tests");
        assert!(!counts.known);
        counts.read("test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s");
        counts.read("test result: FAILED. 0 passed; 1 failed; 1 ignored; 0 measured; 1 filtered out; finished in 0.04s");
        assert_eq!(
            (
                counts.passed,
                counts.failed,
                counts.ignored,
                counts.filtered
            ),
            (2, 1, 1, 5)
        );
    }
}
