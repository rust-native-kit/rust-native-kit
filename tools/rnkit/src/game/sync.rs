//! Ask Cargo to resolve against the existing lock. Never remove Cargo.lock
//! or use generate-lockfile/update to repair an existing workspace.
use super::{Args, Command, Context, Path, PathBuf, Result, add, ensure, fs};
use std::process::{Output, Stdio};

#[derive(Args)]
pub(super) struct Sync {
    /// Package directory, Cargo.toml or game.json. A member shares the workspace lock.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Verify the current Cargo.lock without creating or updating it.
    #[arg(long)]
    check: bool,
    /// Use only the local Cargo cache.
    #[arg(long)]
    offline: bool,
}

fn resolve(root: &Path, check: bool, offline: bool) -> Result<Output> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["tree", "--depth", "0", "--color", "never"])
        .stdout(Stdio::null());
    if check {
        cmd.arg("--locked");
    }
    if offline {
        cmd.arg("--offline");
    }
    cmd.output()
        .context("ask Cargo to resolve game dependencies")
}

fn stale(out: &Output) -> bool {
    let message = String::from_utf8_lossy(&out.stderr);
    !out.status.success()
        && message.contains("--locked")
        && (message.contains("lock file") || message.contains("lockfile"))
}

fn repair(root: &Path, offline: bool) -> String {
    let option = if offline { " --offline" } else { "" };
    format!(
        "In {} run rnkit game sync{option}, then review the workspace Cargo.lock.",
        root.display()
    )
}

/// Avoid a second dependency resolution on the successful build path. Only
/// suggest a lock change when a failed command reproduces a lock conflict.
pub(super) fn failure(root: &Path, message: &str) -> anyhow::Error {
    if resolve(root, true, true).is_ok_and(|out| stale(&out)) {
        anyhow::anyhow!(
            "{message}. Cargo.lock needs an update. {}",
            repair(root, true)
        )
    } else {
        anyhow::anyhow!("{message}")
    }
}

impl Sync {
    fn root(&self) -> Result<PathBuf> {
        let path = self
            .project
            .canonicalize()
            .with_context(|| format!("open {}", self.project.display()))?;
        let root = if path.is_file()
            && path
                .file_name()
                .is_some_and(|f| f == "game.json" || f == "Cargo.toml")
        {
            path.parent().context("find package directory")?.to_owned()
        } else {
            path
        };
        let manifest = root.join("Cargo.toml");
        ensure!(
            manifest.is_file(),
            "No Cargo.toml at {}. Use --project with a package directory, Cargo.toml or game.json.",
            root.display()
        );
        let package: toml_edit::DocumentMut = fs::read_to_string(&manifest)?
            .parse()
            .with_context(|| format!("read {}", manifest.display()))?;
        ensure!(
            package.get("package").is_some(),
            "Choose a package in this workspace with --project path/to/member."
        );
        Ok(root)
    }

    pub(super) fn run(&self) -> Result<()> {
        let root = self.root()?;
        let lock = add::workspace(&root.join("Cargo.toml"))?.with_file_name("Cargo.lock");
        let before = match fs::read(&lock) {
            Ok(data) => Some(data),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e).with_context(|| format!("read {}", lock.display())),
        };
        ensure!(
            !self.check || before.is_some(),
            "Missing {}. {}",
            lock.display(),
            repair(&root, self.offline)
        );
        eprintln!("Checking {}", lock.display());
        let out = resolve(&root, self.check, self.offline)?;
        if !out.status.success() {
            let reason = String::from_utf8_lossy(&out.stderr);
            let hint = if self.check && stale(&out) {
                repair(&root, self.offline)
            } else if self.offline && reason.contains("--offline") {
                "If Cargo needs uncached dependencies, retry without --offline when connected."
                    .into()
            } else {
                String::new()
            };
            anyhow::bail!("{}\n{hint}", reason.trim_end());
        }
        if !out.stderr.is_empty() {
            eprint!("{}", String::from_utf8_lossy(&out.stderr));
        }
        let after = fs::read(&lock).with_context(|| format!("read {}", lock.display()))?;
        let status = match before {
            Some(data) if data == after => "Up to date",
            _ if self.check => anyhow::bail!(
                "{} changed during verification. Check again.",
                lock.display()
            ),
            Some(_) => "Updated",
            None => "Created",
        };
        println!("{status}   {}", lock.display());
        Ok(())
    }
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
