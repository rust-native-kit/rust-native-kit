use anyhow::{Context, Result, ensure};
use rnkit_build::Target;
use std::{
    path::Path,
    process::{Child, Command, Stdio},
};

/// A desktop session owns exactly the child it started.
pub(super) struct Desktop {
    child: Child,
    cache: Option<tempfile::TempDir>,
    #[cfg(windows)]
    _snapshot: Option<tempfile::TempDir>,
}

impl Desktop {
    pub fn launch(
        target: Target,
        artifact: &Path,
        dev: bool,
        handoff: Option<super::live::Handoff>,
    ) -> Result<Self> {
        #[cfg(windows)]
        let snapshot = if dev {
            let dir = tempfile::Builder::new().prefix("rnkit-winui-").tempdir()?;
            copy_host(
                artifact.parent().context("WinUI output directory")?,
                dir.path(),
            )?;
            Some(dir)
        } else {
            None
        };
        let path = match target {
            Target::Macos => artifact.join("Contents/MacOS/rnkit-host-macos"),
            Target::Windows => {
                #[cfg(windows)]
                if let Some(dir) = &snapshot {
                    dir.path().join("App.exe")
                } else {
                    artifact.to_owned()
                }
                #[cfg(not(windows))]
                artifact.to_owned()
            }
            _ => unreachable!(),
        };
        let cache = dev.then(tempfile::tempdir).transpose()?;
        let mut command = Command::new(&path);
        if let Some(dir) = &cache {
            if let Some(data) = handoff {
                data.prepare(dir.path())?;
            }
            command.env("RNKIT_LIVE_FILE", dir.path().join("rnkit-live.json"));
        }
        // Each launch runs from a new temporary folder. Keep the app's storage.
        command.env("RNKIT_APP_ID", artifact);
        let mut child = command
            .current_dir(path.parent().context("host directory")?)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("cannot run {}", path.display()))?;
        if let Some(out) = child.stdout.take() {
            super::logs::forward(out);
        }
        if let Some(err) = child.stderr.take() {
            super::logs::forward(err);
        }
        println!("Launched {} (pid {})", target.name(), child.id());
        Ok(Self {
            child,
            cache,
            #[cfg(windows)]
            _snapshot: snapshot,
        })
    }
    pub fn pid(&self) -> u32 {
        self.child.id()
    }
    pub fn cache(&self) -> Option<std::path::PathBuf> {
        Some(self.cache.as_ref()?.path().join("rnkit-live.json"))
    }
    pub fn finished(&mut self) -> Result<bool> {
        let Some(exit) = self.child.try_wait()? else {
            return Ok(false);
        };
        ensure!(exit.success(), "host failed ({exit})");
        Ok(true)
    }
}
impl Drop for Desktop {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

// A running WinUI host locks its own executables. Keep the last successful
// instance alive until its replacement builds, including on compiler errors.
#[cfg(windows)]
fn copy_host(src: &Path, dst: &Path) -> Result<()> {
    use std::fs;
    for file in fs::read_dir(src)? {
        let entry = file?;
        let kind = entry.file_type()?;
        let dest = dst.join(entry.file_name());
        if kind.is_dir() {
            fs::create_dir(&dest)?;
            copy_host(&entry.path(), &dest)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

pub(super) fn open_url(url: &str) -> Result<()> {
    let mut command = if cfg!(windows) {
        let mut cmd = Command::new("rundll32.exe");
        cmd.arg("url.dll,FileProtocolHandler");
        cmd
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let result = command
        .arg(url)
        .status()
        .context("cannot start the browser")?;
    ensure!(result.success(), "opening browser failed ({result})");
    Ok(())
}
