//! Run named UI scenarios against unmodified host artifacts. A host build,
//! a recorded scenario and an observed result are separate milestones.
mod android;
mod compare;
pub use compare::{LayoutComparison, compare_layout};
mod external;
mod snapshots;
use anyhow::{Context, Result, ensure};
use rnkit_build::{Artifact, Build, Project, Target};
use rnkit_dev::{Device, testing};
use rnkit_test::ui::Scenario;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

pub struct Request {
    pub name: String,
    pub manifest: PathBuf,
    pub target: Target,
    pub device: Option<String>,
    pub browser: Option<String>,
    pub snapshots: Option<String>,
    /// Use only the temporary test runner's debug key on a copy of the APK.
    pub android_test_key: bool,
    pub build: Build,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    completed: usize,
    code: String,
    #[serde(default)]
    matches: Option<usize>,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    measured: Vec<f64>,
}

impl Reply {
    fn measurements(&self, plan: &Scenario) -> Result<Vec<Value>> {
        let mut actual = self.measured.iter().copied();
        let mut report = Vec::new();
        for (step, check) in plan
            .steps
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.measure.map(|m| (i, m)))
        {
            let mismatch = step == self.completed && self.code == "LAYOUT";
            if step >= self.completed && !mismatch {
                break;
            }
            let observed = actual.next().context("missing layout measurement")?;
            let within = (observed - f64::from(check.expected)).abs() <= f64::from(check.tolerance);
            ensure!(
                observed.is_finite() && within != mismatch,
                "inconsistent layout result"
            );
            report.push(json!({
                "number":step + 1,
                "kind":check.kind(),
                "expected":check.expected,
                "actual":observed,
                "tolerance":check.tolerance
            }));
        }
        ensure!(actual.next().is_none(), "unexpected measurement");
        if self.code == "LAYOUT" {
            ensure!(
                plan.steps
                    .get(self.completed)
                    .is_some_and(|s| s.measure.is_some()),
                "unexpected layout failure"
            );
        }
        Ok(report)
    }

    fn verdict(&self, total: usize) -> Result<&'static str> {
        ensure!(
            total != 0 && self.completed <= total,
            "invalid driver step count"
        );
        let status = match self.code.as_str() {
            "OK" if self.completed == total => "passed",
            "LAYOUT" | "MISSING" | "AMBIGUOUS" | "STATE" | "ACTION" | "APP_EXITED"
            | "APP_ERROR" => "failed",
            "PERMISSION" | "ENVIRONMENT" => "environment",
            "INTERACTIVE_DESKTOP_REQUIRED" if self.completed == 0 => "environment",
            "UNSUPPORTED" => "unsupported",
            _ => anyhow::bail!("missing or invalid UI driver report"),
        };
        Ok(status)
    }
}

fn valid_name(name: &str) -> bool {
    // A single exact Rust integration-test name, never additional test options.
    !name.is_empty()
        && name.len() <= 256
        && name
            .split("::")
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_alphanumeric() || c == '_'))
}

impl Request {
    fn record(&self, destination: &Path) -> Result<Scenario> {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(self.manifest.parent().context("missing app directory")?)
            .args(["test", "--test", "ui", "--manifest-path"])
            .arg(&self.manifest)
            .env("RNKIT_UI_SCENARIO", destination)
            .env("RNKIT_UI_TARGET", self.target.name())
            .stdout(Stdio::from(std::io::stderr()));
        if self.build.locked {
            cmd.arg("--locked");
        }
        if self.build.release {
            cmd.arg("--release");
        }
        for feature in &self.build.features {
            cmd.arg("--features").arg(feature);
        }
        let status = cmd
            .args(["--", "--ignored", "--exact", &self.name])
            .status()?;
        ensure!(
            status.success(),
            "could not compile or record the UI scenario"
        );
        let size = fs::metadata(destination)
            .context("no such UI scenario in tests/ui.rs")?
            .len();
        ensure!(size <= 12 * 1024 * 1024, "scenario file too large");
        let plan: Scenario = serde_json::from_slice(&fs::read(destination)?)?;
        plan.validate()?;
        ensure!(
            self.name.rsplit("::").next() == Some(plan.name.as_str()),
            "wrong scenario recorded"
        );
        Ok(plan)
    }

    fn execute(&self, out: &mut Value) -> Result<()> {
        ensure!(
            valid_name(&self.name),
            "specify a single scenario name from tests/ui.rs"
        );
        ensure!(
            self.device.is_none() || matches!(self.target, Target::Ios | Target::Android),
            "--device requires a mobile target"
        );
        ensure!(
            self.browser.is_none() || self.target == Target::Web,
            "--browser requires web"
        );
        ensure!(
            !self.android_test_key || (self.target == Target::Android && self.build.release),
            "--android-test-key requires a named Android release scenario"
        );
        if self.android_test_key {
            out["ui"]["androidTestKey"] = json!(true);
        }
        let driver = match self.target {
            Target::Web => self.browser.as_deref().unwrap_or("chromium"),
            Target::Macos => "appkit-ax",
            Target::Android => "uiautomation",
            Target::Windows => "uia",
            Target::Ios => "xcuitest",
        };
        if self.target == Target::Web {
            ensure!(
                matches!(driver, "chromium" | "webkit" | "firefox"),
                "expected chromium, webkit or firefox"
            );
        }
        out["ui"]["driver"] = json!(driver);
        let mut app = Project::read(&self.manifest)?;
        app.check(self.target)?;
        let (mac, windows) = (cfg!(target_os = "macos"), cfg!(windows));
        let compatible = match self.target {
            Target::Ios | Target::Macos => mac,
            Target::Windows => windows,
            _ => true,
        };
        if !compatible {
            out["ui"]["status"] = json!("unsupported");
            out["code"] = json!("UNSUPPORTED_HOST");
            return Ok(());
        }
        out["stage"] = json!("plan");
        let temp = tempfile::Builder::new()
            .prefix("rnkit-ui-")
            .rand_bytes(12)
            .tempdir()?;
        let spec = temp.path().join("scenario.json");
        let plan = self.record(&spec)?;
        use rnkit_test::ui::Action;
        let mobile = matches!(self.target, Target::Ios | Target::Android);
        if !mobile
            && plan.steps.iter().any(|s| {
                matches!(
                    s.action,
                    Action::Tap | Action::Rotate | Action::AboveKeyboard
                )
            })
        {
            out["ui"]["status"] = json!("unsupported");
            out["code"] = json!("REQUIRES_MOBILE_DRIVER");
            return Ok(());
        }
        out["ui"]["activations"] = json!(
            plan.steps
                .iter()
                .enumerate()
                .filter_map(|(index, s)| {
                    let method = match s.action {
                        Action::Tap => "coordinate-tap",
                        Action::Press if self.target == Target::Android => "accessibility-click",
                        Action::Press if self.target == Target::Ios => "xcui-tap",
                        Action::Press => driver,
                        _ => return None,
                    };
                    Some(json!({"number":index+1,"method":method}))
                })
                .collect::<Vec<_>>()
        );

        out["ui"]["steps"] = json!(plan.steps.len());
        out["stage"] = json!("options");
        snapshots::validate(&plan, self.snapshots.as_deref())?;
        if self.target == Target::Android && self.build.release && self.snapshots.is_some() {
            out["ui"]["status"] = json!("unsupported");
            out["code"] = json!("SNAPSHOTS_REQUIRE_DEBUG");
            return Ok(());
        }
        out["stage"] = json!("device");
        let device = if matches!(self.target, Target::Android | Target::Ios) {
            let selected = testing::resolve(self.target, self.device.as_deref())?;
            out["ui"]["device"] = json!({"name":selected.name, "id":selected.id});
            if self.target == Target::Android {
                let supported = testing::android_abis(&selected)?;
                out["stage"] = json!("abi");
                let abi = app.select_android_abi(&supported, false)?;
                out["ui"]["device"]["abi"] = json!(abi.name());
                out["stage"] = json!("device");
            }
            Some(selected)
        } else {
            None
        };
        out["stage"] = json!("build");
        let artifact = self.build.build(&app, self.target)?;
        out["host"] = json!("built");
        out["stage"] = json!("driver");
        let run = Driver {
            workspace: self.manifest.parent().context("missing workspace")?,
            dir: temp.path(),
            spec: &spec,
            plan: &plan,
            artifact: &artifact,
        };
        let result = match self.target {
            Target::Web => testing::with_site(&artifact.path, |url| run.browser(driver, url))?,
            Target::Macos => run.macos()?,
            Target::Windows => run.windows()?,
            Target::Ios => run.ios(device.as_ref().context("missing simulator")?)?,
            Target::Android => run.android(
                device.as_ref().context("missing Android device")?,
                self.android_test_key,
            )?,
        };
        let status = result.verdict(plan.steps.len())?;
        let measurements = result.measurements(&plan)?;
        if !measurements.is_empty() {
            out["ui"]["measurements"] = json!(measurements);
        }
        out["ui"]["completed"] = json!(result.completed);
        out["ui"]["status"] = json!(status);
        out["ui"]["version"] = json!(result.version);
        if result.code == "INTERACTIVE_DESKTOP_REQUIRED" {
            out["code"] = json!(result.code);
            out["suggestion"] = json!("Run the Windows UI test from a signed-in desktop session.");
            return Ok(());
        }
        if let Some(profile) = &self.snapshots {
            out["stage"] = json!("snapshots");
            let run = snapshots::Run {
                root: run.workspace,
                dir: run.dir,
                target: self.target.name(),
                driver,
                profile,
                scenario: &self.name,
            };
            let mismatch = run.check(&plan, result.completed, &mut out["ui"])?;
            // Preserve any action or environment failure from the driver.
            // Image comparisons are evaluated on the build host after playback.
            if status == "passed"
                && let Some(failed) = mismatch
            {
                out["code"] = json!(failed.code);
                out["ui"]["status"] = json!("failed");
                out["ui"]["observed"] = json!(result.completed);
                out["ui"]["completed"] = json!(failed.index);
                out["ui"]["failedStep"] = json!({"number":failed.index+1,"action":"snapshot"});
                return Ok(());
            }
            out["stage"] = json!("driver");
        }
        if status == "passed" {
            out["ok"] = json!(true);
            out["stage"] = json!("complete");
        } else {
            out["code"] = json!(result.code);
            out["ui"]["matches"] = json!(result.matches);
            if let Some(step) = plan.steps.get(result.completed) {
                out["ui"]["failedStep"] = json!({"number":result.completed+1,"action":step.action});
            }
        }
        Ok(())
    }

    /// Only a validated, complete driver response can set `ok`.
    pub fn run(&self) -> Value {
        let started = Instant::now();
        let mut report = json!({"schema":1,"target":self.target,"host":null,"ok":false,
            "stage":"options","code":null,"release":self.build.release,
            "ui":{"name":self.name,"status":"not_run","completed":0}});
        if let Err(error) = self.execute(&mut report) {
            eprintln!("{error:#}");
            let (status, code) = match report["stage"].as_str() {
                Some("options") => ("not_run", "UI_OPTIONS"),
                Some("plan") => ("not_run", "SCENARIO_UNAVAILABLE"),
                Some("snapshots") => ("environment", "SNAPSHOT_UNAVAILABLE"),
                Some("device") => ("environment", "DEVICE_UNAVAILABLE"),
                Some("abi") => ("environment", "DEVICE_ABI_MISMATCH"),
                Some("build") => ("not_run", "HOST_BUILD_FAILED"),
                _ => ("environment", "DRIVER_UNAVAILABLE"),
            };
            report["code"] = json!(code);
            report["ui"]["status"] = json!(status);
        }
        report["elapsedMs"] = json!(started.elapsed().as_millis());
        report
    }
}

struct Driver<'a> {
    workspace: &'a Path,
    dir: &'a Path,
    spec: &'a Path,
    plan: &'a Scenario,
    artifact: &'a Artifact,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_recordings_are_not_success() {
        let mut reply = Reply {
            completed: 1,
            code: "OK".into(),
            matches: None,
            version: None,
            measured: Vec::new(),
        };
        assert!(reply.verdict(0).is_err());
        assert!(reply.verdict(2).is_err());
        assert_eq!(reply.verdict(1).unwrap(), "passed");
        reply.code = "AMBIGUOUS".into();
        assert_eq!(reply.verdict(2).unwrap(), "failed");
        reply.code = "PERMISSION".into();
        assert_eq!(reply.verdict(2).unwrap(), "environment");
        reply.code = "UNSUPPORTED".into();
        assert_eq!(reply.verdict(2).unwrap(), "unsupported");
        reply.code = "INTERACTIVE_DESKTOP_REQUIRED".into();
        assert!(reply.verdict(2).is_err());
        reply.completed = 0;
        assert_eq!(reply.verdict(2).unwrap(), "environment");
    }

    #[test]
    fn measurements_must_match_reported_steps() {
        let scenario: Scenario = serde_json::from_value(json!({
            "schema":1,"name":"reader","steps":[
                {"action":"measure","value":"cover","id":"cover","measure":{
                    "from":0,"to":2,"expected":88,"tolerance":1
                }},
                {"action":"text","value":"Ready"},
                {"action":"measure","value":"cover","id":"title","measure":{
                    "from":2,"to":0,"expected":12,"tolerance":0
                }}
            ]
        }))
        .unwrap();
        scenario.validate().unwrap();
        let mut reply = Reply {
            completed: 3,
            code: "OK".into(),
            matches: None,
            version: None,
            measured: vec![87.0, 12.0],
        };
        let entries = reply.measurements(&scenario).unwrap();
        assert_eq!(entries[0]["kind"], "width");
        assert_eq!(entries[1]["number"], 3);
        assert_eq!(entries[1]["kind"], "right_of");
        for invalid in [
            vec![],
            vec![88.0],
            vec![88.0, 12.0, 0.0],
            vec![f64::NAN, 12.0],
            vec![86.9, 12.0],
            vec![88.0, 12.01],
        ] {
            reply.measured = invalid;
            assert!(reply.measurements(&scenario).is_err());
        }
        reply.completed = 2;
        reply.code = "LAYOUT".into();
        assert_eq!(reply.measurements(&scenario).unwrap()[1]["actual"], 12.01);
        reply.measured[1] = 12.0;
        assert!(reply.measurements(&scenario).is_err());
        reply.measured.pop();
        assert!(reply.measurements(&scenario).is_err());
        reply.completed = 1;
        assert!(reply.measurements(&scenario).is_err());
        reply.code = "MISSING".into();
        assert_eq!(reply.measurements(&scenario).unwrap().len(), 1);
    }

    #[test]
    fn exact_names_cannot_select_test_harness_flags() {
        assert!(valid_name("reader::처음"));
        for name in [
            "",
            "::",
            "reader::",
            "a:b",
            "--list",
            "a b",
            "file/path",
            "reader\n",
        ] {
            assert!(!valid_name(name));
        }
    }
}
