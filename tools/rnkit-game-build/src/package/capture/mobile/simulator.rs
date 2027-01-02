//! Keep simctl attached to this QA process. A crash used to look like
//! a missing trace for the entire recording window, even for a long run.
use super::*;
use std::process::Child;

pub(super) struct Simulator {
    console: Child,
    stop: Command,
}

impl Simulator {
    pub(super) fn launch(id: &str, app: &str, settings: &str) -> Result<Self> {
        ensure!(app.ends_with(".qa"), "expected an isolated QA app");
        let mut stop = sim();
        stop.args(["terminate", id, app]);
        let console = sim()
            .env("SIMCTL_CHILD_RNKIT_CAPTURE_REQUEST", settings)
            .args([
                "launch",
                "--console",
                "--terminate-running-process",
                id,
                app,
            ])
            .stdin(Stdio::null())
            .spawn()
            .with_context(|| format!("launch {app} in the iOS simulator"))?;
        Ok(Self { console, stop })
    }

    pub(super) fn read(
        &mut self,
        file: &Path,
        request: &CaptureRequest,
    ) -> Result<Option<Vec<u8>>> {
        // An app can finish between polls. Accept a final, atomically
        // published file but never the previous launch's capture.
        let status = self.console.try_wait().context("check iOS simulator app")?;
        let trace = read_local(file, request)?;
        if let Some(status) = status
            && trace.is_none()
        {
            bail!(
                "The iOS simulator app closed before saving this recording ({status}). \
                 Check the launch output and crash report, and verify Capture::mobile is attached."
            );
        }
        Ok(trace)
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        if matches!(self.console.try_wait(), Ok(Some(_))) {
            return;
        }
        if let Err(e) = wait_for_exit(self.stop.stdout(Stdio::null()), SHORT) {
            eprintln!("Could not stop the QA simulator app ({e})");
        }
        // Reap only our own simctl child, even if the simulator disappeared.
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            match self.console.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => thread::sleep(Duration::from_millis(30)),
                Err(_) => break,
            }
        }
        let _ = self.console.kill();
        let _ = self.console.wait();
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn finished_process_requires_its_own_recording() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let file = tmp.path().join("trace.json");
        let req = CaptureRequest {
            id: "new".into(),
            frames: 4,
            warmup: 1,
            render_timing: false,
            gpu_passes: false,
            target_hz: Some(60),
        };
        for code in ["exit 0", "exit 22"] {
            let mut run = Simulator {
                console: Command::new("sh").args(["-c", code]).spawn()?,
                stop: Command::new("false"),
            };
            run.console.wait()?;
            fs::write(&file, r#"{"capture_id":"old"}"#)?;
            let err = run.read(&file, &req).unwrap_err();
            assert!(err.to_string().contains("closed before saving"));
            fs::write(&file, r#"{"capture_id":"new"}"#)?;
            assert!(run.read(&file, &req)?.is_some());
        }
        assert!(Simulator::launch("test", "dev.test.app", "{}").is_err());
        Ok(())
    }
}
