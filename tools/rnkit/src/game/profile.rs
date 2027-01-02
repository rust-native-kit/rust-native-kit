use super::Kit;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Args, Default, PartialEq)]
pub(super) struct Measurement {
    /// Android serial, booted simulator UDID, or development iOS device ID.
    #[arg(long)]
    device: Option<String>,
    /// Reject simulators, Android emulators and unconfirmed Android transports.
    #[arg(long)]
    require_device: bool,
    /// Collect per-pass GPU durations when supported. Adds diagnostic overhead.
    #[arg(long)]
    gpu_passes: bool,
    /// After timing, require visible changes in the game window. For animated scenes only.
    #[arg(long)]
    verify_motion: bool,
    /// Replay JSON inputs in each run. Relative paths start beside game.json.
    #[arg(long, value_name = "FILE")]
    input_script: Option<PathBuf>,
    /// Measure the latest QA build again without applying source or asset edits.
    #[arg(long)]
    reuse_build: bool,
    /// Main updates per run including 90 warmup samples (default 1100).
    #[arg(long,value_parser=clap::value_parser!(u32).range(92..=120000))]
    frames: Option<u32>,
    /// Budget used for missed intervals. Does not change the simulation clock.
    #[arg(long,value_parser=clap::value_parser!(u32).range(1..=1000))]
    target_hz: Option<u32>,
    /// Minimum observed primary-window presentations/s in every run. Missing timing fails.
    #[arg(long,value_parser=positive)]
    min_present_fps: Option<f64>,
    /// Maximum p95 gap in ms between observed presentations in every run.
    #[arg(long,value_parser=positive)]
    max_present_p95_ms: Option<f64>,
}
impl Measurement {
    pub(super) fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub(super) fn command(
        &self,
        kit: &Kit,
        project: &Path,
        target: super::ProfileTarget,
        rounds: u32,
        render: bool,
        out: &Output,
    ) -> Result<std::process::Command> {
        use super::ProfileTarget::*;
        let platform = match target {
            Ios => "ios",
            IosSim => "ios-sim",
            Android => "android",
            Desktop if cfg!(target_os = "macos") => "macos",
            Desktop if cfg!(windows) => "windows",
            Desktop => anyhow::bail!("desktop capture supports macOS or Windows"),
        };
        ensure!(
            !self.require_device || matches!(target, Ios | Android),
            "--require-device excludes simulators and desktop builds"
        );
        ensure!(
            !matches!(target, Ios) || self.device.is_some(),
            "measuring an iPhone or iPad requires --device ID"
        );
        ensure!(
            self.device.is_none() || !matches!(target, Desktop),
            "--device selects mobile targets"
        );
        let mut c = kit.tool("rnkit-game-build", &[])?;
        c.args(["bundle", "--project"]).arg(project).args([
            "--target",
            platform,
            "--qa-replay",
            "--measure",
            "--rounds",
            &rounds.to_string(),
        ]);
        if let Some(rate) = self.min_present_fps {
            c.arg("--min-present-fps").arg(rate.to_string());
        }
        if let Some(ms) = self.max_present_p95_ms {
            c.arg("--max-present-p95-ms").arg(ms.to_string());
        }
        if render || self.min_present_fps.is_some() || self.max_present_p95_ms.is_some() {
            c.arg("--render-stats");
        }
        if self.gpu_passes {
            c.arg("--gpu-passes");
        }
        if self.verify_motion {
            c.arg("--verify-motion");
        }
        if self.reuse_build {
            c.arg("--reuse-build");
        }
        if let Some(file) = &self.input_script {
            let path = std::path::absolute(project.join(file))?;
            ensure!(
                path.is_file(),
                "input script {} is not a file",
                path.display()
            );
            c.arg("--input-script").arg(path);
        }
        if self.require_device {
            c.arg("--require-device");
        }
        if let Some(id) = &self.device {
            c.arg("--device").arg(id);
        }
        if let Some(n) = self.frames {
            c.arg("--frames").arg(n.to_string());
        }
        if let Some(hz) = self.target_hz {
            c.arg("--target-hz").arg(hz.to_string());
        }
        if let Some(dir) = &out.out {
            c.arg("--out").arg(std::path::absolute(dir)?);
        }
        if let Some(rate) = out.min_fps {
            c.arg("--min-fps").arg(rate.to_string());
        }
        if let Some(p95) = out.max_p95_ms {
            c.arg("--max-p95-ms").arg(p95.to_string());
        }
        Ok(c)
    }
}

#[derive(Args, Default)]
pub(super) struct Output {
    /// Save the capture to a new folder. Existing folders are never replaced.
    #[arg(long, value_name = "NEW_DIR")]
    out: Option<PathBuf>,
    /// Minimum loop updates/s in each project run, or mean FPS per gallery scene.
    #[arg(long, value_parser=positive)]
    min_fps: Option<f64>,
    /// Maximum 95th percentile frame interval in milliseconds in each scene.
    #[arg(long, value_parser=positive)]
    max_p95_ms: Option<f64>,
}

fn positive(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n > 0.)
        .ok_or_else(|| "expected a finite positive number".into())
}

impl Output {
    /// Keep the original paths for plain profile commands. New checks always
    /// have a fresh directory, so a previous run can never satisfy a budget.
    pub(super) fn prepare(&self, sdk: &Path, platform: &str) -> Result<Option<PathBuf>> {
        if let Some(path) = &self.out {
            let path = std::path::absolute(path)?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::create_dir(&path)
                .with_context(|| format!("choose a new capture folder: {}", path.display()))?;
            return Ok(Some(path));
        }
        // Original project templates chose the mobile capture path themselves.
        // New templates can write into the same directory as the offline report.
        if self.min_fps.is_none()
            && self.max_p95_ms.is_none()
            && (platform == "desktop"
                || !fs::read_to_string(sdk.join("mobile/profile.sh"))?
                    .contains("RNKIT_CAPTURE_OUT"))
        {
            return Ok(None);
        }
        let base = sdk.join("target/captures").join(platform);
        fs::create_dir_all(&base)?;
        Ok(Some(
            tempfile::Builder::new()
                .prefix("profile-")
                .tempdir_in(base)?
                .keep(),
        ))
    }

    pub(super) fn verify(&self, dir: &Path, rounds: u32) -> Result<()> {
        let file = dir.join("summary.json");
        let data =
            fs::read(&file).with_context(|| format!("missing capture: {}", file.display()))?;
        let summary: Vec<Value> = serde_json::from_slice(&data)?;
        self.check(&summary, rounds)
    }

    fn check(&self, rows: &[Value], rounds: u32) -> Result<()> {
        ensure!(
            rows.len() == 2,
            "expected two scenes, each at a single resolution"
        );
        let mut names = BTreeSet::new();
        let mut missed = Vec::new();
        for row in rows {
            let scene = row["name"].as_str().context("missing scene name")?;
            ensure!(
                !scene.is_empty() && names.insert(scene),
                "missing or duplicate scene: {scene}"
            );
            ensure!(
                row["samples"].as_u64() == Some(180 * u64::from(rounds)),
                "{scene}: incomplete timing samples"
            );
            let fps = row["mean_fps"]
                .as_f64()
                .filter(|n| *n > 0.)
                .with_context(|| {
                    format!("{scene}: missing average FPS, update the game profiler")
                })?;
            let p95 = row["frame_ms_p50_p95_p99"][1]
                .as_f64()
                .filter(|n| *n > 0.)
                .with_context(|| format!("{scene}: missing p95 frame interval"))?;
            println!("{scene}   {fps:.2} FPS   p95 {p95:.3} ms");
            if let Some(min) = self.min_fps.filter(|min| fps < *min) {
                missed.push(format!("{scene} averaged {fps:.3} FPS (minimum {min})"));
            }
            if let Some(max) = self.max_p95_ms.filter(|max| p95 > *max) {
                missed.push(format!("{scene} p95 was {p95:.3} ms (maximum {max})"));
            }
        }
        ensure!(missed.is_empty(), "{}", missed.join("\n"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rows() -> [Value; 2] {
        ["harbor", "grove"].map(|name| {
            json!({
                "name":name, "samples":360, "mean_fps":55., "frame_ms_p50_p95_p99":[16.,22.,28.]
            })
        })
    }

    #[test]
    fn rejects_invalid_limits() {
        for s in ["-1", "", "0", "NaN", "inf", "1e999", "3ms"] {
            assert!(positive(s).is_err());
        }
        assert_eq!(positive("16.67"), Ok(16.67));
    }

    #[test]
    fn checks_both_limits_in_each_scene() -> Result<()> {
        let limits = Output {
            min_fps: Some(55.),
            max_p95_ms: Some(22.),
            ..Default::default()
        };
        let mut rows = rows();
        limits.check(&rows, 2)?;
        rows[0]["mean_fps"] = json!(54.5);
        rows[1]["frame_ms_p50_p95_p99"][1] = json!(22.01);
        let message = limits.check(&rows, 2).unwrap_err().to_string();
        assert!(message.contains("harbor") && message.contains("grove"));
        Ok(())
    }

    #[test]
    fn rejects_incomplete_reports() {
        let check = Output::default();
        let mut rows = rows();
        assert!(check.check(&rows, 3).is_err());
        assert!(check.check(&rows[..1], 2).is_err());
        rows[1] = rows[0].clone();
        assert!(check.check(&rows, 2).is_err());
        rows[1]["name"] = json!("other");
        rows[1]["mean_fps"] = Value::Null;
        assert!(check.check(&rows, 2).is_err());
    }

    #[test]
    fn preserves_existing_captures() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let sdk = dir.path();
        let limits = Output {
            min_fps: Some(30.),
            ..Default::default()
        };
        let path = limits.prepare(sdk, "desktop")?.unwrap();
        assert_ne!(path, limits.prepare(sdk, "desktop")?.unwrap());
        fs::write(path.join("summary.json"), serde_json::to_vec(&rows())?)?;
        let same = Output {
            out: Some(path.clone()),
            ..Default::default()
        };
        assert!(same.prepare(sdk, "desktop").is_err());
        limits.verify(&path, 2)?;
        assert!(Output::default().prepare(sdk, "desktop")?.is_none());
        Ok(())
    }
}

#[cfg(test)]
mod project_tests {
    use super::*;
    use crate::game::ProfileTarget;

    #[test]
    fn input_scripts_resolve_inside_the_selected_project_before_entering_the_sdk() -> Result<()> {
        let project = tempfile::tempdir()?;
        let path = project.path().join("a walk.json");
        let measurement = Measurement {
            input_script: Some("a walk.json".into()),
            reuse_build: true,
            ..Default::default()
        };
        let command = || {
            measurement.command(
                &Kit::Checkout("/sdk".into()),
                project.path(),
                ProfileTarget::Android,
                3,
                false,
                &Output::default(),
            )
        };
        assert!(command().unwrap_err().to_string().contains("a walk.json"));
        fs::write(&path, b"{}")?;
        let cmd = command()?;
        let args = cmd.get_args().collect::<Vec<_>>();
        assert!(
            args.windows(2)
                .any(|s| s[0] == "--input-script" && s[1] == path)
        );
        assert!(args.iter().any(|s| *s == "--qa-replay"));
        assert!(args.iter().any(|s| *s == "--reuse-build"));
        Ok(())
    }

    #[test]
    fn presentation_thresholds_enable_timing_even_without_render_stats() -> Result<()> {
        let m = Measurement {
            min_present_fps: Some(58.),
            max_present_p95_ms: Some(17.5),
            device: Some("test".into()),
            ..Default::default()
        };
        let command = m.command(
            &Kit::Checkout("/sdk".into()),
            Path::new("/project"),
            ProfileTarget::Ios,
            1,
            false,
            &Output::default(),
        )?;
        let args = command
            .get_args()
            .map(|s| s.to_str().unwrap())
            .collect::<Vec<_>>();
        assert!(args.contains(&"--render-stats"));
        assert!(args.windows(2).any(|s| s == ["--min-present-fps", "58"]));
        assert!(
            args.windows(2)
                .any(|s| s == ["--max-present-p95-ms", "17.5"])
        );
        assert!(!args.contains(&"--min-fps"));
        Ok(())
    }
    #[test]
    fn measurements_keep_device_budget_and_game_clock_separate() -> Result<()> {
        let p = Measurement {
            require_device: true,
            device: Some("abc123".into()),
            frames: Some(4800),
            gpu_passes: true,
            verify_motion: true,
            target_hz: Some(120),
            ..Default::default()
        };
        let out = Output {
            out: Some("new run".into()),
            min_fps: Some(102.),
            max_p95_ms: Some(10.),
        };
        let cmd = p.command(
            &Kit::Checkout("/sdk".into()),
            Path::new("/project space"),
            ProfileTarget::Android,
            3,
            true,
            &out,
        )?;
        let args = cmd
            .get_args()
            .map(|a| a.to_str().unwrap())
            .collect::<Vec<_>>();
        for pair in [
            ["--device", "abc123"],
            ["--target", "android"],
            ["--project", "/project space"],
            ["--target-hz", "120"],
            ["--min-fps", "102"],
            ["--max-p95-ms", "10"],
            ["--rounds", "3"],
            ["--frames", "4800"],
        ] {
            assert!(args.windows(2).any(|v| v == pair));
        }
        assert!(
            args.contains(&"--measure")
                && args.contains(&"--require-device")
                && args.contains(&"--gpu-passes")
                && args.contains(&"--verify-motion")
                && args.contains(&"--qa-replay")
        );
        assert!(!args.contains(&"--hz"));
        assert!(
            p.command(
                &Kit::Checkout(".".into()),
                Path::new("."),
                ProfileTarget::IosSim,
                1,
                false,
                &out
            )
            .is_err()
        );
        assert!(
            Measurement::default()
                .command(
                    &Kit::Checkout(".".into()),
                    Path::new("."),
                    ProfileTarget::Ios,
                    1,
                    false,
                    &out
                )
                .is_err()
        );
        Ok(())
    }
}
