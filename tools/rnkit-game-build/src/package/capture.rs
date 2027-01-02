//! Run a QA package and keep raw, per-launch traces. A CPU update does not
//! establish that the compositor delivered a frame to the panel.
use super::{BundleArgs, Config, Target, android};
use anyhow::{Context, Result, bail, ensure};
use rnkit_game_inspect::{CaptureRequest, InputScript, Summary, Trace};
use rnkit_game_save::atomic_write;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod mobile;
pub(crate) mod report;
mod surface;
use mobile::Device;

#[derive(clap::Args, Default)]
pub(super) struct Options {
    /// Install the verification build and collect a new, bounded timing trace.
    #[arg(long, requires = "qa_replay", conflicts_with = "run")]
    measure: bool,
    /// Measure the latest QA app without rebuilding it. Source and asset edits are ignored.
    #[arg(long, requires = "measure")]
    pub(super) reuse_build: bool,
    /// Empty destination for a new capture. Existing directories are protected.
    #[arg(long, requires = "measure")]
    out: Option<PathBuf>,
    /// Total main updates per launch, including 90 warmup samples.
    #[arg(long, requires="measure",value_parser=clap::value_parser!(u32).range(92..=120000))]
    frames: Option<u32>,
    #[arg(long, requires="measure",value_parser=clap::value_parser!(u32).range(1..=1000))]
    rounds: Option<u32>,
    /// Only allow iOS device builds or an Android USB transport without virtual device markers.
    #[arg(long, requires = "measure")]
    require_device: bool,
    /// Collect renderer timing and, where available, a separate Android layer sample.
    #[arg(long, requires = "measure")]
    render_stats: bool,
    /// Record GPU pass durations on backends with timestamp queries.
    #[arg(long, requires = "measure")]
    gpu_passes: bool,
    /// Check for changing, non-uniform game frames after timing. Skips the Android layer sample.
    #[arg(long, requires = "measure")]
    verify_motion: bool,
    /// Replay a bounded fixed-tick input document in each verification launch.
    #[arg(long, requires = "measure", value_name = "FILE")]
    input_script: Option<PathBuf>,
    /// Main-loop budget, independent of the simulation frequency and OS display mode.
    #[arg(long, requires="measure",value_parser=clap::value_parser!(u32).range(1..=1000))]
    target_hz: Option<u32>,
    /// Minimum main-loop rate in each round, in updates per second.
    #[arg(long, requires = "measure")]
    min_fps: Option<f64>,
    /// Maximum p95 interval in each round, in ms.
    #[arg(long, requires = "measure")]
    max_p95_ms: Option<f64>,
    /// Minimum primary-window presentation rate. Requires OS timestamps.
    #[arg(long, requires = "measure")]
    min_present_fps: Option<f64>,
    /// Maximum p95 gap between presented images in milliseconds.
    #[arg(long, requires = "measure")]
    max_present_p95_ms: Option<f64>,
}
impl Options {
    pub(super) fn validate(&self, a: &BundleArgs) -> Result<()> {
        ensure!(
            a.device.is_none()
                || (a.run || self.measure)
                    && matches!(a.target, Target::IosSim | Target::Ios | Target::Android),
            "--device requires --run or --measure with a mobile target"
        );
        ensure!(
            !self.reuse_build || self.measure,
            "--reuse-build requires --measure"
        );
        if !self.measure {
            return Ok(());
        }
        ensure!(
            a.project.len() == 1 && a.qa_replay && !a.run,
            "measure a single --qa-replay project"
        );
        ensure!(
            self.min_fps
                .into_iter()
                .chain(self.max_p95_ms)
                .chain(self.min_present_fps)
                .chain(self.max_present_p95_ms)
                .all(|v| v.is_finite() && v > 0.),
            "use finite positive budgets"
        );
        ensure!(
            !self.require_device || matches!(a.target, Target::Android | Target::Ios),
            "--require-device excludes desktop and simulator runs"
        );
        ensure!(
            a.target != Target::Windows || cfg!(windows),
            "capture a Windows app on Windows"
        );
        if let Some(id) = &a.device {
            ensure!(
                !id.trim().is_empty() && !id.starts_with('-') && !id.chars().any(char::is_control),
                "invalid development device identifier"
            );
        }
        Ok(())
    }

    pub(super) fn prepare(
        &self,
        a: &BundleArgs,
        project: &Path,
        hz: Option<u32>,
    ) -> Result<Option<Session>> {
        if !self.measure {
            return Ok(None);
        }
        let input = self
            .input_script
            .as_ref()
            .map(|file| -> Result<_> {
                let script = InputScript::open(file)
                    .with_context(|| format!("read input script {}", file.display()))?;
                if let Some(hz) = hz {
                    script
                        .check_rate(hz)
                        .with_context(|| format!("input script {}", file.display()))?;
                }
                Ok(script)
            })
            .transpose()?;
        let device = Device::select(a.target, a.device.as_deref(), self.require_device)?;
        let dest = if let Some(dir) = &self.out {
            let dir = std::path::absolute(dir)?;
            fs::create_dir_all(dir.parent().context("choose a destination directory")?)?;
            fs::create_dir(&dir).with_context(|| {
                format!(
                    "choose a new folder for timing reports, {} exists or cannot be created",
                    dir.display()
                )
            })?;
            dir
        } else {
            let root = project.join("target/captures");
            fs::create_dir_all(&root)?;
            tempfile::Builder::new()
                .prefix("run-")
                .tempdir_in(root)?
                .keep()
        };
        println!("Timing output  {}", dest.display());
        if let Some(s) = &input {
            fs::write(dest.join("input-script.json"), serde_json::to_vec(s)?)?;
            println!(
                "Input script   {} steps   {} ticks at {} Hz   repeat {}",
                s.steps().len(),
                s.ticks(),
                s.hz(),
                s.repeats()
            );
        }
        Ok(Some(Session {
            device,
            dir: dest,
            input,
        }))
    }

    fn missed(&self, s: &Summary) -> Vec<String> {
        let mut reasons = vec![];
        if let Some(min) = self.min_fps.filter(|n| s.hz < *n) {
            reasons.push(format!("{:.3} updates/s below {min}", s.hz));
        }
        let p95 = s.interval.p95 as f64 / 1000.;
        if let Some(max) = self.max_p95_ms.filter(|n| p95 > *n) {
            reasons.push(format!("p95 {p95:.3} ms above {max} ms"));
        }
        if self.check_presentations() {
            let Some((display, fps)) = s
                .display
                .as_ref()
                .and_then(|d| d.verified_hz().map(|rate| (d, rate)))
            else {
                reasons.push("OS presentation times missing or incomplete".into());
                return reasons;
            };
            if let Some(min) = self.min_present_fps.filter(|n| fps < *n) {
                reasons.push(format!("{fps:.3} presented frames/s below {min}"));
            }
            let gap = display.interval.p95 as f64 / 1000.;
            if let Some(max) = self.max_present_p95_ms.filter(|n| gap > *n) {
                reasons.push(format!("presentation p95 {gap:.3} ms above {max} ms"));
            }
        }
        reasons
    }
    fn check_presentations(&self) -> bool {
        self.min_present_fps.is_some() || self.max_present_p95_ms.is_some()
    }

    fn issues(&self, trace: &Trace, stats: &Summary, input: Option<&InputScript>) -> Vec<String> {
        let mut issues = self.missed(stats);
        if let Some(script) = input {
            if let Err(e) = script.verify(trace) {
                issues.push(format!("input replay failed: {e}"));
            }
        } else if trace.input.is_some() {
            issues.push("unexpected scripted input in this trace".into());
        }
        if trace.profile.startup_timeout {
            issues.push("renderer startup timed out".to_owned());
        }
        if self.verify_motion {
            match trace.motion {
                Some(result) if result.passed() => {}
                Some(result) => issues.push(format!("motion not confirmed: {result:?}")),
                None => issues.push("motion check missing from game trace".into()),
            }
        }
        issues
    }
}

#[derive(Default)]
struct Checks<'a> {
    motion: bool,
    input: Option<&'a InputScript>,
}

pub(super) struct Session {
    dir: PathBuf,
    input: Option<InputScript>,
    device: Device,
}
impl Session {
    pub(super) fn run(&self, plan: &Options, cfg: &Config, path: &Path) -> Result<()> {
        ensure!(
            cfg.bundle_id.ends_with(".qa"),
            "only install the separate QA package"
        );
        let build = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|v| v.to_str())
            .filter(|v| super::reuse::build_name(v));
        let platform = self.device.platform();
        let env = self.device.info();
        println!("Execution  {}   {platform}", env["kind"]);
        self.device.install(cfg, path)?;
        let mut records = vec![];
        let mut errors = vec![];
        let rounds = plan.rounds.unwrap_or(1);
        for round in 1..=rounds {
            let request = CaptureRequest {
                id: format!(
                    "{:x}-{:x}-{round}",
                    SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
                    std::process::id()
                ),
                warmup: 90,
                frames: plan.frames.unwrap_or(1100) as usize,
                render_timing: plan.render_stats || plan.check_presentations(),
                gpu_passes: plan.gpu_passes,
                target_hz: plan.target_hz,
            };
            let filename = format!("trace-{round:03}.json");
            let trace_path = self.dir.join(&filename);
            let limit = Duration::from_secs(60 + request.frames as u64 / 10);
            println!(
                "Round {round}/{rounds}   {} warmup + {} measured",
                request.warmup,
                request.frames - request.warmup
            );
            let layer = self.device.capture(
                cfg,
                path,
                &request,
                Checks {
                    motion: plan.verify_motion,
                    input: self.input.as_ref(),
                },
                &trace_path,
                limit,
            )?;
            let trace = Trace::open(&trace_path)?;
            request.verify(&trace, platform)?;
            let stats = trace.summary();
            let issues = plan.issues(&trace, &stats, self.input.as_ref());
            if let Some(i) = &trace.input {
                let mut parts = vec![format!("{} ticks", i.ticks)];
                if i.pointers != 0 {
                    parts.push(format!("{} pointer events", i.pointers));
                }
                for (n, label) in [
                    (i.movement_ticks, "direct axis ticks"),
                    (i.actions, "direct action presses"),
                    (i.secondary, "direct secondary presses"),
                    (i.resets, "resets"),
                ] {
                    if n != 0 {
                        parts.push(format!("{n} {label}"));
                    }
                }
                println!("Replay   {}", parts.join("   "));
            }
            if let Some(check) = trace.motion {
                println!("Post-capture window motion   {check:?}");
            }
            if stats.dropped_us > 0 {
                eprintln!("Discarded {} us of simulation time", stats.dropped_us);
            }
            println!(
                "{:.2} updates/s   {:.2} ticks/s   p95 {:.3} ms   p99 {:.3} ms   {} / {} over budget",
                stats.hz,
                stats.tick_hz,
                stats.interval.p95 as f64 / 1000.,
                stats.interval.p99 as f64 / 1000.,
                stats.over_budget,
                stats.interval.samples
            );
            if !stats.counters.is_empty() {
                let values = stats
                    .counters
                    .iter()
                    .map(|(key, value)| format!("{key} {value}"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                println!("Game counters at last sample   {values}");
            }
            if plan.gpu_passes {
                if stats.gpu.is_empty() {
                    println!("GPU pass timestamps unavailable");
                } else {
                    println!("GPU timestamps recorded for {} passes", stats.gpu.len());
                }
            }
            if let Some(d) = &stats.display {
                let rate = d
                    .verified_hz()
                    .map(|v| format!("{v:.2} frames/s"))
                    .unwrap_or("incomplete".into());
                println!(
                    "OS presentation {rate}   shown {}   skipped {}   pending {}   unavailable {}   p95 {:.3} ms",
                    d.presented,
                    d.skipped,
                    d.pending,
                    d.unavailable,
                    d.interval.p95 as f64 / 1000.
                );
                if let Some(cadence) = d.cadence {
                    println!(
                        "Display at {} Hz budget   >1.5 periods {}   >2 periods {}   longest late run {}",
                        cadence.target_hz, cadence.late, cadence.stalls, cadence.longest_late_run
                    );
                }
            } else {
                println!("OS presentation timing unavailable");
            }
            if let (Some(start), Some(end)) =
                (&trace.profile.power_at_start, &trace.profile.power_at_end)
            {
                println!(
                    "Thermal state   start {}   end {}",
                    start.thermal.as_deref().unwrap_or("unknown"),
                    end.thermal.as_deref().unwrap_or("unknown")
                );
            }
            if let Some(hidden) = trace.profile.hidden_frames.filter(|n| *n > 0) {
                println!(
                    "The window was hidden for {hidden} measured frames, so the display rate may be too low. Bring the game to the front and measure again."
                );
            }
            errors.extend(issues.iter().map(|s| format!("round {round} {s}")));
            let mut record = json!({"round":round,"file":filename,"profile":trace.profile,"summary":stats,"issues":issues});
            if let Some(input) = &trace.input {
                record["input"] = json!(input);
            }
            if let Some(check) = trace.motion {
                record["motion"] = json!(check);
            }
            if let Some(layer) = layer {
                println!(
                    "SurfaceFlinger after capture   {:.2} frames/s   {} timestamps   p95 {:.3} ms   display {:.2} Hz   excluded from budgets",
                    layer.hz,
                    layer.offsets_ns.len(),
                    layer.p95_ns as f64 / 1e6,
                    1e9 / layer.refresh_period_ns as f64
                );
                record["android_surface"] = json!(layer);
            }
            records.push(record);
            // Keep diagnostic work from early rounds even if the next one fails.
            let data = json!({"version":2,"environment":env,"package":cfg.package,"app_id":cfg.bundle_id,
                "build":build,"reused_build":plan.reuse_build,
                "min_present_fps":plan.min_present_fps,"max_present_p95_ms":plan.max_present_p95_ms,
                "gpu_passes":plan.gpu_passes,
                "verify_motion":plan.verify_motion,
                "input_script":self.input.as_ref().map(|_| "input-script.json"),
                "requested_rounds":rounds,"complete":round==rounds,"rounds":records,
                "min_updates_hz":plan.min_fps,"max_p95_ms":plan.max_p95_ms});
            atomic_write(
                self.dir.join("summary.json"),
                &serde_json::to_vec_pretty(&data)?,
            )?;
        }
        // Publish diagnostics even when a timing budget fails. A report
        // never changes a measurement or decides whether a run passed.
        report::write(&self.dir)?;
        ensure!(
            errors.is_empty(),
            "timing checks failed ({})",
            errors.join(", ")
        );
        Ok(())
    }
}

fn wait_for_exit(cmd: &mut Command, timeout: Duration) -> Result<()> {
    let mut child = cmd
        .spawn()
        .with_context(|| format!("start {:?}", cmd.get_program()))?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            ensure!(
                status.success(),
                "{:?} exited with {status}",
                cmd.get_program()
            );
            return Ok(());
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            bail!("{:?} exceeded the {:?} timeout", cmd.get_program(), timeout);
        }
        thread::sleep(Duration::from_millis(75));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use rnkit_game_inspect::{Frame, Profile};
    #[test]
    fn script_rate_and_syntax_are_checked_before_selecting_a_device() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("play input.json");
        let dest = tmp.path().join("results");
        let args = BundleArgs::try_parse_from([
            "bundle",
            "--project",
            "one",
            "--target",
            "android",
            "--qa-replay",
            "--measure",
            "--out",
            dest.to_str().unwrap(),
            "--input-script",
            file.to_str().unwrap(),
        ])?;
        for (text, reason) in [
            (
                r#"{"version":1,"hz":120,"steps":[{"ticks":3}]}"#,
                "60 ticks/s",
            ),
            (
                r#"{"version":1,"hz":60,"steps":[{"ticks":0}]}"#,
                "steps[0].ticks",
            ),
        ] {
            fs::write(&file, text)?;
            let result = args.capture.prepare(&args, tmp.path(), Some(60));
            let msg = format!("{:#}", result.err().context("expected input error")?);
            assert!(
                msg.contains(reason) && msg.contains("play input.json"),
                "{msg}"
            );
            assert!(!dest.exists());
        }
        Ok(())
    }

    #[test]
    fn timings_are_opt_in_and_missing_device_evidence_is_rejected_before_install() {
        let parse = |options: &[&str]| {
            BundleArgs::try_parse_from(
                ["bundle", "--project", "one"]
                    .into_iter()
                    .chain(options.iter().copied()),
            )
        };
        assert!(parse(&["--target", "android", "--measure"]).is_err());
        let sim = parse(&[
            "--qa-replay",
            "--measure",
            "--target",
            "ios-sim",
            "--require-device",
        ])
        .unwrap();
        assert!(sim.capture.validate(&sim).is_err());
        let real = parse(&[
            "--qa-replay",
            "--measure",
            "--target",
            "android",
            "--device",
            "Abc",
            "--require-device",
            "--target-hz",
            "60",
            "--gpu-passes",
        ])
        .unwrap();
        real.capture.validate(&real).unwrap();
        assert_eq!(real.capture.target_hz, Some(60));
        assert!(real.capture.gpu_passes);
        assert!(
            parse(&[
                "--qa-replay",
                "--measure",
                "--target",
                "android",
                "--frames",
                "91"
            ])
            .is_err()
        );
        assert!(parse(&["--qa-replay", "--measure", "--target", "android", "--run"]).is_err());
    }
    #[test]
    fn only_displayed_frames_can_pass_the_presentation_checks() {
        use rnkit_game_inspect::{DisplayFrame::*, DisplayTrace, PresentationSource};
        let mut t = Trace::new(
            Profile {
                target_hz: 120,
                ..Default::default()
            },
            4,
        );
        for n in 0..4 {
            t.record(Frame {
                number: n,
                interval: 8000,
                ..Default::default()
            });
        }
        let mut o = Options {
            min_present_fps: Some(90.),
            max_present_p95_ms: Some(10.),
            ..Default::default()
        };
        assert_eq!(o.missed(&t.summary()).len(), 1);
        t.display = Some(DisplayTrace {
            source: PresentationSource::MetalDrawable,
            frames: vec![Presented(0), Skipped, Presented(16_000_000), Pending],
        });
        assert_eq!(o.missed(&t.summary()).len(), 2);
        o.min_present_fps = Some(60.);
        o.max_present_p95_ms = Some(17.);
        assert!(o.missed(&t.summary()).is_empty());
    }
    #[test]
    fn a_good_average_does_not_clear_a_tail_budget() {
        let mut data = Trace::new(
            Profile {
                target_hz: 60,
                ..Default::default()
            },
            100,
        );
        for i in 0..100 {
            data.record(Frame {
                number: i,
                interval: if i < 7 { 60_000 } else { 8_000 },
                ..Default::default()
            });
        }
        let budgets = Options {
            min_fps: Some(60.),
            max_p95_ms: Some(20.),
            ..Default::default()
        };
        let misses = budgets.missed(&data.summary());
        assert_eq!(misses.len(), 1);
        assert!(misses[0].contains("p95"));
    }
}
