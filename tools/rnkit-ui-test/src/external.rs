//! Each host driver receives a bounded description of the requested steps.
//! No command line or source interpolation of selector values.
use super::{Context, Device, Driver, Reply, Result, ensure, fs, json, testing};
use std::{
    io::{Read, Seek},
    path::Path,
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Capture stdout outside of the pipe buffer. A wedged automation tool must
/// not keep the CLI waiting indefinitely. Never kill an existing user app.
pub(super) fn execute(cmd: &mut Command, timeout: Duration) -> Result<Output> {
    execute_bounded(cmd, timeout, 8 * 1024 * 1024)
}

pub(super) fn execute_bounded(cmd: &mut Command, timeout: Duration, limit: u64) -> Result<Output> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut process = cmd
        .stdin(Stdio::null())
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()
        .with_context(|| format!("cannot start {}", cmd.get_program().to_string_lossy()))?;
    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = process.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = process.kill();
            let _ = process.wait();
            anyhow::bail!(
                "{} exceeded its time limit",
                cmd.get_program().to_string_lossy()
            );
        }
        thread::sleep(Duration::from_millis(30));
    };
    let bytes = |f: &mut fs::File| -> Result<Vec<u8>> {
        f.rewind()?;
        let mut data = Vec::new();
        f.take(limit).read_to_end(&mut data)?;
        Ok(data)
    };
    Ok(Output {
        status,
        stdout: bytes(&mut stdout)?,
        stderr: bytes(&mut stderr)?,
    })
}

pub(super) fn checked(cmd: &mut Command, timeout: Duration) -> Result<Vec<u8>> {
    let out = execute(cmd, timeout)?;
    if !out.status.success() {
        for data in [&out.stdout, &out.stderr] {
            let tail = &data[data.len().saturating_sub(3000)..];
            if !tail.is_empty() {
                eprintln!("{}", String::from_utf8_lossy(tail));
            }
        }
        anyhow::bail!(
            "{} failed ({})",
            cmd.get_program().to_string_lossy(),
            out.status
        );
    }
    Ok(out.stdout)
}

fn result(file: &Path) -> Result<Reply> {
    ensure!(
        file.metadata().context("no UI driver result")?.len() <= 64 * 1024,
        "unexpected driver output size"
    );
    Ok(serde_json::from_slice(&fs::read(file)?)?)
}

impl Driver<'_> {
    pub(super) fn budget(&self) -> Duration {
        Duration::from_secs(75 + 15 * self.plan.steps.len() as u64)
    }

    fn invoke(&self, cmd: &mut Command, application: &std::ffi::OsStr) -> Result<Reply> {
        let file = self.dir.join("driver.json");
        checked(
            cmd.arg(application).arg(self.spec).arg(&file),
            self.budget(),
        )?;
        result(&file)
    }

    pub(super) fn browser(&self, engine: &str, url: &str) -> Result<Reply> {
        let driver = self.dir.join("browser.cjs");
        fs::write(&driver, include_str!("../drivers/browser.cjs"))?;
        self.invoke(
            Command::new("node")
                .current_dir(self.workspace)
                .arg(driver)
                .arg(engine),
            url.as_ref(),
        )
    }

    pub(super) fn macos(&self) -> Result<Reply> {
        let source = self.dir.join("main.swift");
        fs::write(
            &source,
            concat!(
                include_str!("../drivers/Layout.swift"),
                "\n",
                include_str!("../drivers/mac.swift")
            ),
        )?;
        self.invoke(
            Command::new("xcrun").arg("swift").arg(source),
            self.artifact.path.as_os_str(),
        )
    }

    pub(super) fn windows(&self) -> Result<Reply> {
        let project = self.dir.join("Driver.csproj");
        fs::write(&project, include_str!("../drivers/Driver.csproj"))?;
        fs::write(
            self.dir.join("Program.cs"),
            include_str!("../drivers/Program.cs"),
        )?;
        fs::write(
            self.dir.join("Snapshot.cs"),
            include_str!("../drivers/Snapshot.cs"),
        )?;
        let output = self.dir.join("out");
        checked(
            Command::new("dotnet")
                .current_dir(self.dir)
                .arg("build")
                .arg(&project)
                .args(["--nologo", "-c", "Release", "-o"])
                .arg(&output),
            Duration::from_secs(150),
        )?;
        self.invoke(
            Command::new("dotnet").arg(output.join("Driver.dll")),
            self.artifact.path.as_os_str(),
        )
    }

    pub(super) fn ios(&self, device: &Device) -> Result<Reply> {
        let app = testing::install_ios(device, &self.artifact.path)?;
        let project = self.dir.join("Runner.xcodeproj");
        let schemes = project.join("xcshareddata/xcschemes");
        fs::create_dir_all(&schemes)?;
        fs::write(
            project.join("project.pbxproj"),
            include_str!("../drivers/ios/project.pbxproj"),
        )?;
        fs::write(
            schemes.join("ScenarioTests.xcscheme"),
            include_str!("../drivers/ios/ScenarioTests.xcscheme"),
        )?;
        fs::write(
            self.dir.join("Scenario.swift"),
            concat!(
                include_str!("../drivers/Layout.swift"),
                "\n",
                include_str!("../drivers/ios/Scenario.swift")
            ),
        )?;
        // Results live inside the test runner's own simulator sandbox. Each
        // launch gets a new name to rule out a stale success after an abort.
        let name = format!(
            "{}.json",
            self.dir
                .file_name()
                .context("missing run id")?
                .to_string_lossy()
        );
        let spec = json!({"app":app, "output":name, "steps":self.plan.steps});
        fs::write(self.dir.join("request.json"), serde_json::to_vec(&spec)?)?;
        checked(
            Command::new("xcodebuild")
                .current_dir(self.dir)
                .args([
                    "-project",
                    "Runner.xcodeproj",
                    "-scheme",
                    "ScenarioTests",
                    "-configuration",
                    "Release",
                    "-destination",
                ])
                .arg(format!("platform=iOS Simulator,id={}", device.id))
                .arg("-derivedDataPath")
                .arg(self.dir.join("derived"))
                .args(["-parallel-testing-enabled", "NO", "-jobs", "2", "test"]),
            self.budget() + Duration::from_secs(150),
        )?;
        let container = checked(
            Command::new("xcrun").args([
                "simctl",
                "get_app_container",
                &device.id,
                "dev.rnkit.scenariotests.xctrunner",
                "data",
            ]),
            Duration::from_secs(30),
        )?;
        let data = String::from_utf8(container)?;
        let folder = Path::new(data.trim());
        ensure!(folder.is_absolute(), "expected a simulator data folder");
        let cache = folder.join("Library/Caches");
        let file = cache.join(&name);
        let reply = result(&file);
        let _ = fs::remove_file(file);
        for (index, _) in self.plan.snapshots() {
            let source = cache.join(format!("{name}-{index}.png"));
            if source.try_exists()? {
                let moved = fs::copy(&source, self.dir.join(format!("capture-{index}.png")));
                fs::remove_file(&source)?;
                moved?;
            }
        }
        reply
    }
}
