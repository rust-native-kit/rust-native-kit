//! Read a single trace, including Studio recordings, without loading the
//! project. Existing project and gallery report directories are unchanged.
use super::{Args, Context, Kit, Path, PathBuf, Result, ensure, fs, report};
use std::time::SystemTime;

const SAVED: &str = "target/rnkit/profiles";
const HOW: &str = "In Studio, run the project game, open Profiler and press Save trace.";

#[derive(Args)]
pub(super) struct Report {
    /// A frames.json file, a capture directory, or a project directory for --latest.
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Read the latest saved trace under the project's target/rnkit/profiles.
    #[arg(long)]
    latest: bool,
    /// Compare the latest trace to the one saved immediately before it.
    #[arg(long,requires="latest",conflicts_with_all=["compare","csv"])]
    previous: bool,
    /// Compare with a saved baseline trace recorded under matching conditions.
    #[arg(long, value_name = "FRAMES_JSON", conflicts_with = "csv")]
    compare: Option<PathBuf>,
    /// Report a machine-readable summary of the trace.
    #[arg(long, conflicts_with = "csv")]
    json: bool,
    /// Write raw frame samples to stdout.
    #[arg(long)]
    csv: bool,
    /// Fail if p95 of the main update interval exceeds this many microseconds.
    #[arg(long,value_parser=clap::value_parser!(u64).range(1..))]
    max_p95_us: Option<u64>,
}

#[derive(Default)]
struct Recent {
    latest: Option<(SystemTime, PathBuf)>,
    previous: Option<(SystemTime, PathBuf)>,
}
impl Recent {
    fn insert(&mut self, time: SystemTime, path: PathBuf) {
        let new = (time, path);
        if self.latest.as_ref().is_none_or(|x| x < &new) {
            self.previous = self.latest.replace(new);
        } else if self.previous.as_ref().is_none_or(|x| x < &new) {
            self.previous = Some(new);
        }
    }
    fn scan(root: &Path) -> Result<Self> {
        let dir = root.join(SAVED);
        let mut recent = Self::default();
        for entry in
            fs::read_dir(&dir).with_context(|| format!("Cannot read {}. {HOW}", dir.display()))?
        {
            let entry = entry?;
            if !entry.file_name().to_string_lossy().starts_with("run-")
                || !entry.file_type()?.is_dir()
            {
                continue;
            }
            let path = entry.path().join("frames.json");
            // A new run directory exists briefly before the atomic file appears.
            match fs::symlink_metadata(&path) {
                Ok(info) if info.is_file() => recent.insert(info.modified()?, path),
                Ok(_) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => {
                    return Err(error)
                        .with_context(|| format!("Cannot inspect {}", path.display()));
                }
            }
        }
        ensure!(
            recent.latest.is_some(),
            "No Studio recording in {}. {HOW}",
            dir.display()
        );
        Ok(recent)
    }
}

impl Report {
    pub(super) fn run(self, kit: Option<PathBuf>) -> Result<()> {
        let dir = &self.path;
        if !self.latest && dir.is_dir() {
            ensure!(
                !self.json && !self.csv && self.compare.is_none() && self.max_p95_us.is_none(),
                "Trace options need a frames.json file or --latest with a Studio project directory"
            );
            if dir.join("summary.json").is_file() && !dir.join("report.json").exists() {
                let status = Kit::find(kit)?
                    .tool("rnkit-game-build", &[])?
                    .arg("report")
                    .arg(dir.canonicalize()?)
                    .status()
                    .context("launch the RNKit project report tool")?;
                ensure!(status.success(), "failed to rebuild project report");
                return Ok(());
            }
            if dir.join("frames.json").is_file() && !dir.join("report.json").exists() {
                anyhow::bail!(
                    "Pass the trace file directly using rnkit game report \"{}\"",
                    dir.join("frames.json").display()
                );
            }
            if dir.join("game.json").is_file() && !dir.join("report.json").exists() {
                anyhow::bail!(
                    "To inspect your most recent recording, use rnkit game report --latest \"{}\". {HOW}",
                    dir.display()
                );
            }
            return report::write(dir);
        }
        let (path, baseline) = if self.latest {
            let recent = Recent::scan(dir)?;
            let base = if self.previous {
                Some(
                    recent
                        .previous
                        .context("Save a second Studio trace before using --previous")?
                        .1,
                )
            } else {
                self.compare
            };
            (recent.latest.context(HOW)?.1, base)
        } else {
            (self.path, self.compare)
        };
        ensure!(
            path.is_file(),
            "No trace found at {}. Pass a frames.json file or use --latest in your project.",
            path.display()
        );
        let path = path.canonicalize()?;
        // Only execute the SDK reader. Do not resolve SDK code or a Cargo
        // workspace relative to the directory holding arbitrary input files.
        let mut cmd = Kit::find(kit)?.tool("rnkit-game-profiler", &["--quiet"])?;
        cmd.arg(&path);
        if !self.json && !self.csv {
            eprintln!("Recording   {}", path.display());
        }
        if let Some(baseline) = baseline {
            ensure!(
                baseline.is_file(),
                "Missing baseline {}",
                baseline.display()
            );
            let base = baseline.canonicalize()?;
            if !self.json {
                eprintln!("Baseline    {}", base.display());
            }
            cmd.arg("--compare").arg(base);
        }
        if self.json {
            cmd.arg("--json");
        }
        if self.csv {
            cmd.arg("--csv");
        }
        if let Some(limit) = self.max_p95_us {
            cmd.arg("--max-p95-us").arg(limit.to_string());
        }
        let status = cmd
            .status()
            .context("start rnkit-game-profiler from the SDK")?;
        ensure!(
            status.success(),
            "could not verify trace {}",
            path.display()
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::time::Duration;

    #[derive(Parser)]
    struct Test {
        #[command(flatten)]
        args: Report,
    }

    #[test]
    fn two_most_recent_are_ordered_with_constant_storage() {
        let mut recent = Recent::default();
        for n in [5, 3, 8, 2, 7, 1] {
            recent.insert(
                SystemTime::UNIX_EPOCH + Duration::from_secs(n),
                PathBuf::from(n.to_string()),
            );
        }
        assert_eq!(recent.latest.unwrap().1, Path::new("8"));
        assert_eq!(recent.previous.unwrap().1, Path::new("7"));
    }
    #[test]
    fn ignores_incomplete_runs_and_abandoned_directories() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let no_file = Recent::scan(temp.path()).err().unwrap().to_string();
        assert!(no_file.contains("Save trace"));
        let dir = temp.path().join(SAVED);
        for folder in ["run-empty", "run-only", "other"] {
            fs::create_dir_all(dir.join(folder))?;
        }
        let file = dir.join("run-only/frames.json");
        fs::write(&file, "{}")?;
        fs::write(dir.join("other/frames.json"), "{}")?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("other"), dir.join("run-symlink"))?;
            std::os::unix::fs::symlink(&file, dir.join("run-empty/frames.json"))?;
        }
        let recent = Recent::scan(temp.path())?;
        assert_eq!(recent.latest.unwrap().1, file);
        assert!(recent.previous.is_none());
        let mut cli = Test::try_parse_from(["report", "--latest", "--previous"])?;
        cli.args.path = temp.path().into();
        assert!(
            cli.args
                .run(None)
                .unwrap_err()
                .to_string()
                .contains("second")
        );
        Ok(())
    }
    #[test]
    fn invalid_output_combinations_fail_before_running_a_tool() {
        for flags in [
            "--csv --json",
            "--csv --compare a",
            "--previous",
            "--latest --previous --csv",
            "--latest --previous --compare b",
            "--max-p95-us 0",
        ] {
            assert!(
                Test::try_parse_from(std::iter::once("report").chain(flags.split_whitespace()))
                    .is_err()
            );
        }
        let options = Test::try_parse_from([
            "report",
            "--latest",
            "--previous",
            "--json",
            "--max-p95-us",
            "16667",
        ])
        .unwrap();
        assert_eq!(options.args.path, Path::new("."));
        assert_eq!(options.args.max_p95_us, Some(16667));
    }
}
