//! Own only the server and standalone preview windows started here. Studio
//! may contain unsaved work and is never terminated by the supervisor.
use super::{develop, resolve_lock, server};
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant},
};

#[derive(Default, Args)]
pub(super) struct Settings {
    /// Simulate gameplay delay, jitter/loss or a 250ms interruption in both windows.
    #[arg(long, requires="pair", value_parser=["delay", "unstable", "outage"])]
    network: Option<String>,
    /// Write server, traffic and network counters to a new file when the session ends.
    #[arg(long, requires = "pair", value_name = "FILE")]
    report: Option<PathBuf>,
}

// Only accept the requested package's binary. The target directory, Cargo
// configuration and executable suffix may differ on each developer machine.
pub(super) fn binary(mut build: Command, manifest: &Path, name: Option<&str>) -> Result<PathBuf> {
    let manifest = manifest.canonicalize()?;
    let result = build
        .arg("--message-format=json-render-diagnostics")
        .stderr(Stdio::inherit())
        .output()
        .context("build local session")?;
    ensure!(
        result.status.success(),
        "Cannot build {}. See the Cargo diagnostic above.",
        manifest.display()
    );
    let mut binaries = result
        .stdout
        .split(|c| *c == b'\n')
        .filter_map(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
        .filter(|v| {
            v["reason"] == "compiler-artifact"
                && v["target"]["kind"][0] == "bin"
                && name.is_none_or(|n| v["target"]["name"] == n)
                && v["manifest_path"]
                    .as_str()
                    .is_some_and(|p| Path::new(p).canonicalize().ok().as_ref() == Some(&manifest))
        })
        .filter_map(|v| v["executable"].as_str().map(PathBuf::from))
        .filter(|p| p.is_file());
    let exe = binaries
        .next()
        .with_context(|| format!("No executable found for {}", manifest.display()))?;
    ensure!(
        binaries.next().is_none(),
        "Choose one server binary in {} before using --pair.",
        manifest.display()
    );
    Ok(exe)
}

pub(super) struct Session {
    root: PathBuf,
    server: PathBuf,
    client: PathBuf,
    report: Option<PathBuf>,
    network: Option<String>,
}
impl Session {
    pub(super) fn build(root: &Path, kit: Option<PathBuf>, options: &Settings) -> Result<Self> {
        let manifest = server::server_manifest(root)?.canonicalize()?;
        let root = root.canonicalize()?;
        let report = server::new_report(options.report.as_deref())?;
        resolve_lock(&root)?;
        let mut cmd = Command::new("cargo");
        cmd.current_dir(manifest.parent().context("server folder")?)
            .env_remove("RUSTUP_TOOLCHAIN")
            .args(["build", "--locked", "--manifest-path"])
            .arg(&manifest);
        let server = binary(cmd, &manifest, None)?;
        let client = develop::build_game(kit, &root)?;
        Ok(Self {
            root,
            server,
            client,
            report,
            network: options.network.clone(),
        })
    }
    fn start_server(&self) -> Result<(Managed, u16)> {
        let temp = tempfile::Builder::new().prefix("rnkit-pair-").tempdir()?;
        let ready = temp.path().join("ready");
        let mut cmd = Command::new(&self.server);
        cmd.current_dir(self.root.join("server"))
            .arg("--session")
            .arg(&ready);
        if let Some(network) = &self.network {
            cmd.arg("--network").arg(network);
        }
        if let Some(report) = &self.report {
            cmd.arg("--report").arg(report);
        }
        let mut server = Managed::start(&mut cmd, "project server")?;
        let start = Instant::now();
        let port = loop {
            if let Some(exit) = server.status()? {
                bail!(
                    "Project server exited before ready ({exit}). For older projects compare server/src/main.rs and src/preview.rs with a new --multiplayer project."
                )
            }
            match fs::read_to_string(&ready) {
                Ok(value) if value.ends_with('\n') => break parse_port(&value)?,
                Ok(_) => {}
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e).context("read the local server port"),
            }
            ensure!(
                start.elapsed() < Duration::from_secs(15),
                "Timed out waiting for the local port. Verify the project's --session support with rnkit game server --check."
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        eprintln!("Local session on 127.0.0.1:{port}. Player numbers follow connection order.");
        Ok((server, port))
    }
    fn game(&self, port: u16, label: &'static str, args: &[OsString]) -> Result<Managed> {
        let mut game = Command::new(&self.client);
        game.current_dir(&self.root)
            .env("RNKIT_PAIR_WINDOW", label)
            .env("RNKIT_GAME_PORT", port.to_string())
            .args(args);
        Managed::start(
            &mut game,
            if label == "A" {
                "game window A"
            } else {
                "game window B"
            },
        )
    }

    pub(super) fn run(self, studio: Option<Command>, arguments: &[OsString]) -> Result<()> {
        let (mut server, port) = self.start_server()?;
        if let Some(mut studio) = studio {
            let mut partner = self.game(port, "B", &[])?;
            studio.env("RNKIT_GAME_PORT", port.to_string());
            let mut editor = studio.spawn().context("launch linked Studio")?;
            eprintln!(
                "Closing Studio ends this session. The game window reads the last saved scene."
            );
            let mut joined = true;
            loop {
                server.check_alive()?;
                if let Some(status) = editor.try_wait()? {
                    ensure!(status.success(), "Studio exited with {status}");
                    break;
                }
                if joined && let Some(status) = partner.status()? {
                    eprintln!(
                        "Window B closed ({status}). To rejoin, run rnkit game run --connect {port}"
                    );
                    joined = false;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            partner.stop()?;
        } else {
            let mut a = self.game(port, "A", arguments)?;
            let mut b = self.game(port, "B", &[])?;
            eprintln!("Click a window to control its player. Close either game window to finish.");
            loop {
                server.check_alive()?;
                if a.status()?.is_some() || b.status()?.is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(75));
            }
            // Closing both pipes first lets both clients leave before the
            // server records and closes its session.
            a.request_stop();
            b.request_stop();
            a.stop()?;
            b.stop()?;
        }
        server.stop()?;
        if let Some(path) = self.report {
            ensure!(path.is_file(), "No server report at {}", path.display());
        }
        Ok(())
    }
}
fn parse_port(value: &str) -> Result<u16> {
    value
        .trim()
        .parse::<u16>()
        .ok()
        .filter(|&p| p > 0)
        .context("Project server must return a single loopback port from 1 to 65535")
}

struct Managed {
    child: Child,
    name: &'static str,
    finished: Option<ExitStatus>,
}
impl Managed {
    fn start(cmd: &mut Command, name: &'static str) -> Result<Self> {
        let child = cmd
            .stdin(Stdio::piped())
            .spawn()
            .with_context(|| format!("open {name}"))?;
        Ok(Self {
            child,
            name,
            finished: None,
        })
    }
    fn status(&mut self) -> Result<Option<ExitStatus>> {
        if self.finished.is_none() {
            self.finished = self.child.try_wait()?;
        }
        Ok(self.finished)
    }
    fn check_alive(&mut self) -> Result<()> {
        if let Some(status) = self.status()? {
            bail!("{} stopped unexpectedly ({status})", self.name)
        }
        Ok(())
    }
    fn request_stop(&mut self) {
        drop(self.child.stdin.take());
    }
    fn stop(&mut self) -> Result<()> {
        self.request_stop();
        let start = Instant::now();
        loop {
            if let Some(status) = self.status()? {
                ensure!(status.success(), "{} exited with {status}", self.name);
                return Ok(());
            }
            if start.elapsed() > Duration::from_secs(5) {
                if let Err(e) = self.child.kill()
                    && self.status()?.is_none()
                {
                    return Err(e).with_context(|| format!("close {}", self.name));
                }
                self.finished = Some(self.child.wait()?);
                bail!(
                    "{} did not respond to the shutdown signal. Check src/preview.rs.",
                    self.name
                )
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}
impl Drop for Managed {
    fn drop(&mut self) {
        if self.finished.is_none()
            && let Err(e) = self.stop()
        {
            eprintln!("{e}");
        }
    }
}

#[cfg(test)]
#[path = "multiplayer/preview.rs.in"]
mod preview;

#[cfg(test)]
mod tests {
    use super::*;
    // The normal invocation never reads the developer's standard input.
    // Parent tests call precisely this test in a child with piped stdin.
    #[test]
    fn owned_window_stand_in() {
        if std::env::var("RNKIT_TEST_PREVIEW_PIPE").as_deref() == Ok("managed") {
            let closed = preview::owner_closed().unwrap();
            let start = Instant::now();
            while !closed() {
                assert!(start.elapsed() < Duration::from_secs(4));
                std::thread::sleep(Duration::from_millis(5));
            }
            fs::write("closed", b"ok").unwrap();
        }
    }

    #[test]
    fn both_shutdown_and_early_return_release_only_the_owned_window() -> Result<()> {
        for stop in [true, false] {
            let root = tempfile::tempdir()?;
            let mut cmd = Command::new(std::env::current_exe()?);
            cmd.current_dir(root.path())
                .env("RNKIT_TEST_PREVIEW_PIPE", "managed")
                .args(["--exact", "game::pair::tests::owned_window_stand_in"])
                .stdout(Stdio::null());
            {
                let mut window = Managed::start(&mut cmd, "test game")?;
                if stop {
                    window.stop()?;
                    window.stop()?;
                }
            }
            assert_eq!(fs::read(root.path().join("closed"))?, b"ok");
        }
        Ok(())
    }

    #[test]
    fn port_is_never_an_address_or_a_command() {
        assert_eq!(parse_port("47128\r\n").unwrap(), 47128);
        for invalid in [
            "",
            "0",
            "65536",
            "1\n2",
            "somewhere:12",
            "-2",
            "99 --port 8000",
        ] {
            assert!(parse_port(invalid).is_err());
        }
    }
}
