use anyhow::{Context, Result, ensure};
use clap::Args;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Args)]
pub(super) struct Check {
    /// Expected close count. Without a source, run the test in one Mac window.
    #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(11..))]
    cycles: u32,
    /// Read a recorded Mac lifetimes.tsv instead of opening a new window.
    #[arg(long, group = "trace", value_name = "TSV")]
    macos: Option<PathBuf>,
    /// Read a single-view lifetime.json produced by the iOS diagnostic build.
    #[arg(long, groups = ["trace", "ios_input"], value_name = "JSON")]
    ios: Option<PathBuf>,
    /// Read a single-view view-qa.tsv or events JSON from Android.
    #[arg(long, groups = ["trace", "android_input"], value_name = "FILE")]
    android: Option<PathBuf>,
    /// Build and measure on a running, dedicated Android emulator (e.g. emulator-5554).
    #[arg(long, groups = ["trace", "android_input"], value_name = "SERIAL")]
    emulator: Option<String>,
    /// Build and measure on an iOS simulator. Use its UDID or booted.
    #[arg(long, groups = ["trace", "ios_input"], value_name = "UDID")]
    simulator: Option<String>,
    /// Request iOS teardown after just five display frames, while pipelines can still be compiling.
    #[arg(long, requires = "simulator", conflicts_with_all = ["ios", "android_input", "macos"])]
    early_close: bool,
    /// Exercise the iOS game_view display link. Swift only samples the game.
    #[arg(long, requires = "simulator", conflicts_with_all = ["ios", "android_input", "macos"])]
    auto_clock: bool,
    /// Fail if any iOS GPU handles are live at the instant the view closes.
    #[arg(long, requires = "ios_input")]
    require_immediate: bool,
    /// Compare Android Rust samples taken after a garbage collection request.
    #[arg(long, requires = "android_input")]
    after_gc: bool,
    /// Also require all tracked Java wrappers to be gone after the request.
    #[arg(long, requires = "after_gc")]
    require_collected: bool,
    /// Allowed increase in live Rust allocations from close 10 to the last close.
    #[arg(long)]
    max_extra_allocations: Option<u64>,
    /// Allowed increase in live Rust bytes from close 10 to the last close.
    #[arg(long)]
    max_extra_bytes: Option<u64>,
    /// Save an offline chart in a new file. Live runs default to lifetime.html beside the trace.
    #[arg(long, value_name = "NEW_FILE")]
    html: Option<PathBuf>,
}

impl Check {
    fn record_mobile(&self, sdk: &Path, python: &std::ffi::OsStr) -> Result<PathBuf> {
        ensure!(self.cycles <= 2000, "record at most 2000 cycles at a time");
        let (option, device, trace) = if let Some(serial) = self.emulator.as_ref() {
            ("--emulator", serial, "view-qa.tsv")
        } else {
            (
                "--simulator",
                self.simulator.as_ref().context("missing simulator")?,
                "lifetime.json",
            )
        };
        let sdk = sdk.canonicalize()?;
        let output = sdk.join("target");
        fs::create_dir_all(&output)?;
        let dir = tempfile::Builder::new()
            .prefix("lifetime-")
            .tempdir_in(output)?
            .keep();
        println!(
            "Recording {} closes on {} in {}",
            self.cycles,
            device,
            dir.display()
        );
        let success = Command::new(python)
            .arg("-B")
            .arg(sdk.join("diagnostics/mobile.py"))
            .arg(option)
            .arg(device)
            .arg("--cycles")
            .arg(self.cycles.to_string())
            .arg("--rnkit")
            .arg(std::env::current_exe()?)
            .arg("--out")
            .arg(&dir)
            .args(self.early_close.then_some("--early-close"))
            .args(self.auto_clock.then_some("--auto-clock"))
            .status()
            .context("launch the mobile lifetime test with Python 3")?;
        ensure!(success.success(), "mobile game view lifetime test failed");
        let result = dir.join(trace);
        ensure!(result.is_file(), "missing {}", result.display());
        Ok(result)
    }

    fn record(&self, sdk: &Path, mut cargo: Command) -> Result<PathBuf> {
        ensure!(
            cfg!(target_os = "macos"),
            "recording needs macOS. Supply --android, --ios or --macos to verify a trace"
        );
        ensure!(self.cycles <= 2000, "record at most 2000 cycles at a time");
        let output = sdk.join("target");
        fs::create_dir_all(&output)?;
        // Keep even an incomplete trace for diagnosing a crash during a long run.
        let file = tempfile::Builder::new()
            .prefix("lifetime-")
            .tempdir_in(output)?
            .keep()
            .join("lifetimes.tsv");
        println!("Recording {} closes in {}", self.cycles, file.display());
        let status = cargo
            .args([
                "run",
                "--locked",
                "--profile",
                "play",
                "-p",
                "sunward-apple",
                "--example",
                "lifetime",
                "--",
            ])
            .arg(&file)
            .arg(self.cycles.to_string())
            .status()
            .context("launch the Mac game view lifetime test")?;
        ensure!(status.success(), "Mac lifetime test failed");
        Ok(file)
    }

    pub(super) fn run(self, sdk: &Path, cargo: Command) -> Result<()> {
        let script = sdk.join("verify_lifetimes.py");
        ensure!(script.is_file(), "missing {}", script.display());
        if let Some(path) = &self.html {
            ensure!(
                !path.try_exists()?,
                "preserving existing report {}",
                path.display()
            );
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                ensure!(parent.is_dir(), "missing folder {}", parent.display());
            }
        }
        let python = std::env::var_os("PYTHON")
            .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into());
        let mut check = Command::new(&python);
        // Keep the caller's working directory for relative trace paths.
        check
            .arg("-B")
            .arg(script)
            .arg("--cycles")
            .arg(self.cycles.to_string());
        let recording = self.android.is_none() && self.ios.is_none() && self.macos.is_none();
        let file = if self.android.is_some() || self.emulator.is_some() {
            let file = match self.android {
                Some(path) => path,
                None => self.record_mobile(sdk, &python)?,
            };
            check.arg("--android").arg(&file);
            if self.after_gc {
                check.arg("--after-gc");
            }
            if self.require_collected {
                check.arg("--require-collected");
            }
            file
        } else if self.ios.is_some() || self.simulator.is_some() {
            let file = match self.ios {
                Some(path) => path,
                None => self.record_mobile(sdk, &python)?,
            };
            check.arg("--ios").arg(&file);
            if self.require_immediate {
                check.arg("--require-immediate");
            }
            file
        } else {
            let file = match self.macos {
                Some(path) => path,
                None => self.record(sdk, cargo)?,
            };
            check.arg("--macos").arg(&file);
            file
        };
        if let Some(html) = self
            .html
            .or_else(|| recording.then(|| file.with_file_name("lifetime.html")))
        {
            check.arg("--html").arg(html);
        }
        if let Some(limit) = self.max_extra_allocations {
            check.arg("--max-extra-allocations").arg(limit.to_string());
        }
        if let Some(limit) = self.max_extra_bytes {
            check.arg("--max-extra-bytes").arg(limit.to_string());
        }
        let status = check
            .status()
            .context("start Python 3 for the lifetime check (set PYTHON to its path)")?;
        ensure!(status.success(), "game view lifetime check failed");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifetime_has_one_source_and_a_warm_baseline() {
        let parse = |args: &str| {
            Check::augment_args(clap::Command::new("lifetime"))
                .try_get_matches_from(args.split_whitespace())
        };
        for args in [
            "lifetime",
            "lifetime --cycles 500 --max-extra-allocations 0",
            "lifetime --ios file --max-extra-bytes 0",
            "lifetime --ios file --html report.html",
            "lifetime --android file --after-gc --require-collected",
            "lifetime --emulator emulator-5554 --after-gc --require-collected",
            "lifetime --simulator booted --cycles 11",
            "lifetime --simulator booted --auto-clock",
            "lifetime --simulator booted --auto-clock --early-close",
            "lifetime --simulator booted --early-close --require-immediate",
            "lifetime --ios file --require-immediate",
            "lifetime --macos file",
        ] {
            parse(args).unwrap();
        }
        for args in [
            "lifetime --cycles 10",
            "lifetime --macos one --ios two",
            "lifetime --ios file --after-gc",
            "lifetime --macos file --require-collected",
            "lifetime --after-gc",
            "lifetime --require-collected",
            "lifetime --android file --require-collected",
            "lifetime --simulator booted --after-gc",
            "lifetime --emulator emulator-5554 --early-close",
            "lifetime --early-close",
            "lifetime --auto-clock",
            "lifetime --ios file --auto-clock",
            "lifetime --emulator emulator-5554 --auto-clock",
            "lifetime --ios file --early-close",
            "lifetime --macos file --require-immediate",
            "lifetime --simulator booted --emulator emulator-5554",
            "lifetime --android one --emulator emulator-5554",
        ] {
            assert!(parse(args).is_err(), "{args}");
        }
    }
}
