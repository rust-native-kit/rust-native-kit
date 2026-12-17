//! A temporary instrumentation APK observes the selected app through
//! UiAutomation. The release host and its signing configuration stay intact.
use super::{Context, Device, Driver, Reply, Result, ensure, external, fs, json, testing};
use std::{path::PathBuf, process::Command, time::Duration};

fn adb(device: &Device) -> Command {
    let mut cmd = Command::new(testing::adb_path());
    cmd.args(["-s", &device.id]);
    cmd
}

fn check_install(command: &mut Command, operation: &str) -> Result<()> {
    let output = external::execute(command, Duration::from_secs(90))?;
    ensure!(
        output.status.success()
            && String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|s| s.trim() == "Success"),
        "could not {operation} Android UI test runner"
    );
    Ok(())
}

// An independent runner outlives a failed app launch. Do not attribute
// the missing UI to a selector if the tested process has already exited.
// An unavailable adb or pidof is inconclusive and preserves the UI result.
fn classify_missing(reply: &mut Reply, absent: impl FnOnce() -> bool) {
    if reply.code == "MISSING" && absent() {
        reply.code = "APP_EXITED".into();
        reply.matches = None;
    }
}

fn result(output: &str) -> Result<Reply> {
    let mut reports = output
        .lines()
        .filter_map(|s| s.trim().strip_prefix("INSTRUMENTATION_RESULT: rnkit="));
    let data = reports.next().context("no Android UI driver result")?;
    ensure!(
        data.len() <= 64 * 1024
            && reports.next().is_none()
            && output
                .lines()
                .any(|s| s.trim() == "INSTRUMENTATION_CODE: -1"),
        "invalid Android UI driver result"
    );
    Ok(serde_json::from_str(data)?)
}

impl Driver<'_> {
    fn runner_apk(
        &self,
        app: &str,
        id: &str,
        capture: Option<&str>,
        test_key: bool,
    ) -> Result<PathBuf> {
        let dir = self.dir.join("runner");
        let main = dir.join("src/main");
        fs::create_dir_all(main.join("java/dev/rnkit/scenario"))?;
        fs::create_dir_all(main.join("assets"))?;
        fs::write(
            dir.join("settings.gradle"),
            "rootProject.name = 'Scenario'\n",
        )?;
        fs::write(
            dir.join("build.gradle"),
            include_str!("../drivers/android/build.gradle"),
        )?;
        fs::write(
            main.join("AndroidManifest.xml"),
            include_str!("../drivers/android/AndroidManifest.xml"),
        )?;
        fs::write(
            main.join("java/dev/rnkit/scenario/Scenario.java"),
            include_str!("../drivers/android/Scenario.java"),
        )?;
        fs::write(
            main.join("java/dev/rnkit/scenario/Snapshot.java"),
            include_str!("../drivers/android/Snapshot.java"),
        )?;
        // Keep values outside command lines, source code and shared Gradle caches.
        let request =
            serde_json::to_vec(&json!({"app":app,"steps":self.plan.steps,"capture":capture}))?;
        fs::write(main.join("assets/request.json"), request)?;
        // Never hand the staging path or the release keystore to the test project.
        let task = if test_key {
            ensure!(capture.is_none(), "release snapshots are unavailable");
            fs::copy(&self.artifact.path, dir.join("release-input.apk"))?;
            "verifyReleaseCopy"
        } else {
            "assembleDebug"
        };
        let host = self.workspace.join("hosts/android");
        external::checked(
            Command::new(rnkit_build::gradle_executable(&host))
                .current_dir(&dir)
                .arg(format!("-PrnkitTestId={id}"))
                .arg(format!("-PrnkitTestKey={test_key}"))
                .arg(format!(
                    "-PrnkitInstrumentedApp={}",
                    if capture.is_some() { app } else { id }
                ))
                .arg("-Pkotlin.stdlib.default.dependency=false")
                .args(["--no-build-cache", "--no-configuration-cache", task]),
            Duration::from_secs(240),
        )?;
        let mut apks = fs::read_dir(dir.join("build/outputs/apk/debug"))?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        apks.retain(|p| p.extension().is_some_and(|ext| ext == "apk"));
        ensure!(apks.len() == 1, "expected one Android UI test APK");
        Ok(apks.remove(0))
    }

    fn collect_android_images(
        &self,
        device: &Device,
        app: &str,
        run: &str,
        report: Option<&Reply>,
    ) -> Result<()> {
        let names: Vec<_> = self
            .plan
            .snapshots()
            .map(|(i, _)| (i, format!("cache/rnkit-{run}-{i}.png")))
            .collect();
        if names.is_empty() {
            return Ok(());
        }
        // Fetch only files produced by this instrumented run, under the
        // application's own debug UID. Keep PNG data out of test logs.
        let transferred = (|| -> Result<()> {
            for (index, name) in &names {
                if report.is_none_or(|r| *index >= r.completed) {
                    break;
                }
                let data = external::execute_bounded(
                    adb(device).args(["exec-out", "run-as", app, "cat", name]),
                    Duration::from_secs(45),
                    super::snapshots::MAX_FILE + 1,
                )?;
                ensure!(
                    data.status.success()
                        && data.stdout.len() as u64 <= super::snapshots::MAX_FILE
                        && data.stdout.starts_with(b"\x89PNG\r\n\x1a\n"),
                    "failed to transfer Android snapshot"
                );
                fs::write(self.dir.join(format!("capture-{index}.png")), data.stdout)?;
            }
            Ok(())
        })();
        let removed = external::execute(
            adb(device)
                .args(["shell", "run-as", app, "rm", "-f"])
                .args(names.iter().map(|(_, n)| n)),
            Duration::from_secs(25),
        )?;
        ensure!(
            removed.status.success(),
            "could not remove temporary Android captures"
        );
        transferred
    }

    pub(super) fn android(&self, device: &Device, test_key: bool) -> Result<Reply> {
        let app = self
            .artifact
            .android_id
            .as_deref()
            .context("missing Android package")?;
        let run = self
            .dir
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("rnkit-ui-"))
            .context("missing test run identifier")?;
        ensure!(
            !run.is_empty() && run.bytes().all(|c| c.is_ascii_alphanumeric()),
            "invalid test run identifier"
        );
        let id = format!("dev.rnkit.scenario.run{run}");
        let capture = self.plan.snapshots().next().map(|_| run);
        let apk = self.runner_apk(app, &id, capture, test_key)?;
        let copy = self.dir.join("runner/test-release.apk");
        let application = if test_key {
            ensure!(copy.is_file(), "missing verified Android test copy");
            &copy
        } else {
            &self.artifact.path
        };
        if capture.is_some() {
            testing::install_android(device, application, app)?;
        } else {
            testing::launch_android(device, application, Some(app))?;
        }
        let observed = (|| {
            check_install(
                adb(device).args(["install", "-t", "-R"]).arg(&apk),
                "install",
            )?;
            let name = format!("{id}/dev.rnkit.scenario.Scenario");
            let response = external::execute(
                adb(device).args(["shell", "am", "instrument", "-w", "-r", &name]),
                self.budget(),
            );
            // Always attempt removal, even if the runner timed out or crashed.
            check_install(adb(device).args(["uninstall", &id]), "uninstall")
                .with_context(|| format!("could not remove test-only package {id}"))?;
            let output = response?;
            ensure!(output.status.success(), "Android UI runner failed");
            let mut reply = result(&String::from_utf8(output.stdout)?)?;
            if capture.is_none() {
                classify_missing(&mut reply, || {
                    // launch_android has already validated the applicationId.
                    external::execute(
                        adb(device).args(["shell", "pidof", app]),
                        Duration::from_secs(5),
                    )
                    .is_ok_and(|p| {
                        p.status.code() == Some(1) && p.stdout.is_empty() && p.stderr.is_empty()
                    })
                });
            }
            Ok::<_, anyhow::Error>(reply)
        })();
        let stopped = external::execute(
            adb(device).args(["shell", "am", "force-stop", app]),
            Duration::from_secs(25),
        );
        let captures = self.collect_android_images(device, app, run, observed.as_ref().ok());
        let report = observed?;
        captures?;
        ensure!(stopped?.status.success(), "could not stop tested app");
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_an_exited_process_only_after_a_missing_selector() {
        let mut reply: Reply = serde_json::from_str(
            r#"{"completed":3,"code":"MISSING","matches":0,"measured":[44.0]}"#,
        )
        .unwrap();
        classify_missing(&mut reply, || false);
        assert_eq!(reply.code, "MISSING");
        assert_eq!(reply.matches, Some(0));
        classify_missing(&mut reply, || true);
        assert_eq!(reply.code, "APP_EXITED");
        assert_eq!(reply.matches, None);
        assert_eq!(reply.completed, 3);
        assert_eq!(reply.measured, [44.0]);
        for code in ["ACTION", "LAYOUT", "UNSUPPORTED", "OK"] {
            reply.code = code.into();
            classify_missing(&mut reply, || panic!("unexpected process query"));
            assert_eq!(reply.code, code);
        }
    }

    #[test]
    fn require_one_report_and_an_instrumentation_success_code() {
        let line = "INSTRUMENTATION_RESULT: rnkit={\"completed\":2,\"code\":\"OK\"}\r\n";
        let end = "INSTRUMENTATION_CODE: -1\r\n";
        assert_eq!(result(&format!("{line}{end}")).unwrap().completed, 2);
        assert!(result(line).is_err());
        assert!(result(end).is_err());
        assert!(result(&format!("{line}{line}{end}")).is_err());
        assert!(result(&format!("{line}INSTRUMENTATION_CODE: 0")).is_err());
    }
}
