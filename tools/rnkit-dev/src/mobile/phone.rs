//! Use Xcode's paired-device service for USB and wireless deployments.
//! Never bind a debug listener to the local network.
use super::paired::{Link, Pending};
use super::{Device, bundle_id, output, valid_id};
use crate::live::Edit;
use anyhow::{Context, Result, bail, ensure};
use rnkit_inspect_protocol::{Answer, Probe, REPLY_LIMIT};
use rnkit_live_protocol::{
    Receipt, delta,
    module::ModuleEdit,
    restore::{Capture, RESTORE_LIMIT, Snapshot},
};
use std::cell::RefCell;
use std::{
    fs,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

pub(crate) struct Phone {
    pub device: Device,
    pub bundle: Option<String>,
    link: RefCell<Option<Link>>,
    /// The development team from Cargo.toml.
    pub team: Option<String>,
}

/// The signing script with the team that the developer selected.
pub(super) struct Signer {
    dir: tempfile::TempDir,
    team: Option<String>,
}
impl Signer {
    /// No local profile covers this app and device.
    const NO_PROFILE: i32 = 3;

    fn new(team: Option<&str>) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("sign.py"), include_str!("sign_ios.py"))?;
        Ok(Self {
            dir,
            team: team.map(str::to_owned),
        })
    }
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("/usr/bin/python3");
        command
            .arg("-I")
            .arg(self.dir.path().join("sign.py"))
            .args(args);
        if let Some(team) = &self.team
            && std::env::var_os("RNKIT_IOS_TEAM").is_none()
        {
            command.env("RNKIT_IOS_TEAM", team);
        }
        command
    }
    /// False when a new profile could help.
    fn sign(&self, app: &Path, device: &Device, capabilities: &Path) -> Result<bool> {
        let result = crate::device_io::capture(
            self.command(&["sign"])
                .arg(app)
                .arg(&device.id)
                .arg(capabilities),
            None,
            Duration::from_secs(45),
        )?;
        if result.status.success() {
            let note = String::from_utf8_lossy(&result.stderr);
            for line in note.lines().filter(|line| line.contains("does not allow")) {
                eprintln!("{line}");
            }
            return Ok(true);
        }
        if result.status.code() == Some(Self::NO_PROFILE) && super::provision::possible() {
            return Ok(false);
        }
        bail!("{}", String::from_utf8_lossy(&result.stderr).trim())
    }
}
impl Phone {
    pub fn new(device: Device) -> Self {
        Self {
            device,
            bundle: None,
            link: RefCell::default(),
            team: None,
        }
    }
    fn command(&self, what: &[&str]) -> Command {
        let mut cmd = Command::new("xcrun");
        cmd.args(["devicectl", "device"])
            .args(what)
            .args(["--device", &self.device.id]);
        cmd
    }
    pub fn launch(&mut self, app: &Path, dev: bool, capture: Option<&Capture>) -> Result<()> {
        let bundle = bundle_id(app)?;
        ensure!(valid_id(&bundle, true), "Invalid iOS bundle ID");
        let dir = tempfile::tempdir()?;
        let signed = dir.path().join("App.app");
        output(Command::new("ditto").arg(app).arg(&signed))?;
        let signer = Signer::new(self.team.as_deref())?;
        let capabilities = app.with_extension("entitlements");
        if !signer.sign(&signed, &self.device, &capabilities)? {
            super::provision::create(&signer, &self.device, &bundle)?;
            ensure!(
                signer.sign(&signed, &self.device, &capabilities)?,
                "The new signing profile does not cover {bundle} on {}",
                self.device.name
            );
        }
        if self.bundle.as_deref() == Some(&bundle)
            && let Some(capture) = capture
            && let Err(e) = self.capture(capture)
        {
            eprintln!("Could not transfer development state ({e:#}). Restarting with fresh state.");
        }
        {
            let _step =
                crate::terminal::Progress::new(format!("Installing on {}", self.device.name));
            output(
                self.command(&["install", "app"])
                    .arg(&signed)
                    .args(["--timeout", "90"]),
            )
            .context(
                "Cannot install the app. Unlock the device and check that Developer Mode is on.",
            )?;
        }
        let mut cmd = self.command(&["process", "launch"]);
        cmd.args(["--terminate-existing", "--timeout", "20"]);
        let mut pending = None;
        self.link.get_mut().take();
        if dev {
            cmd.env("DEVICECTL_CHILD_RNKIT_LIVE_FILE", "rnkit-live.json");
            pending = Pending::open(&mut self.command(&["info", "details"]));
            if let Some(session) = &pending {
                session.attach(&mut cmd)?;
            }
        }
        // Keep the launch environment out of command diagnostics.
        let launched = crate::device_io::capture(cmd.arg(&bundle), None, Duration::from_secs(25))?;
        ensure!(
            launched.status.success(),
            "Cannot launch iOS app. Unlock your device and check Developer Mode. {}",
            String::from_utf8_lossy(&launched.stderr)
        );
        *self.link.get_mut() = pending.and_then(Pending::accept);
        if dev && std::env::var_os("RNKIT_TRACE_WATCH").is_some() {
            eprintln!(
                "iOS live transport: {}",
                if self.link.get_mut().is_some() {
                    "paired stream"
                } else {
                    "CoreDevice files"
                }
            );
        }
        println!("Launched {bundle} on {}", self.device.name);
        self.bundle = Some(bundle);
        Ok(())
    }
    fn exchange<T>(
        &self,
        body: &str,
        file: &str,
        limit: usize,
        decode: impl Fn(&[u8]) -> Option<T>,
    ) -> Result<T> {
        let id = self.bundle.as_deref().context("no running phone app")?;
        let dir = tempfile::tempdir()?;
        let outgoing = dir.path().join("rnkit-live.json");
        fs::write(&outgoing, body)?;
        let copy = |direction: &str| {
            let mut cmd = self.command(&["copy", direction]);
            cmd.args([
                "--domain-type",
                "appDataContainer",
                "--domain-identifier",
                id,
                "--timeout",
                "5",
            ]);
            cmd
        };
        output(
            copy("to")
                .arg("--source")
                .arg(&outgoing)
                .args(["--destination", "Library/Caches/rnkit-live.json"]),
        )?;
        let remote = format!("Library/Caches/{file}");
        let start = Instant::now();
        let mut attempt = 0;
        let timeout = if body.starts_with("RNKVM1:") { 8 } else { 3 };
        while start.elapsed() < Duration::from_secs(timeout) && !crate::watch::interrupted() {
            std::thread::sleep(Duration::from_millis(75));
            attempt += 1;
            let local = dir.path().join(format!("response-{attempt}"));
            if output(
                copy("from")
                    .args(["--source", &remote, "--destination"])
                    .arg(&local),
            )
            .is_ok()
                && fs::symlink_metadata(&local)
                    .is_ok_and(|m| m.is_file() && m.len() <= limit as u64)
                && let Some(reply) = decode(&fs::read(&local)?)
            {
                return Ok(reply);
            }
        }
        bail!(
            "No matching response from the selected iOS device. Check that the app is in the foreground."
        )
    }
    /// Read the app's output over the live connection, when there is one.
    pub fn poll(&self) {
        let mut connection = self.link.borrow_mut();
        if let Some(link) = connection.as_mut()
            && link.poll().is_err()
        {
            connection.take();
            eprintln!(
                "{} closed the app or lost its connection. Press R to start the app again.",
                self.device.name
            );
        }
    }
    fn direct(&self, edit: &Edit, body: &[u8]) -> Option<Result<usize>> {
        let mut connection = self.link.borrow_mut();
        let link = connection.as_mut()?;
        let failure = match link.apply(body) {
            Ok(reply) => match edit.verify(&reply) {
                Some(result) => return Some(result),
                None => "mismatched receipt".to_owned(),
            },
            Err(error) => error.to_string(),
        };
        connection.take();
        eprintln!("Lost iOS live connection ({failure}). Using CoreDevice file transfer.");
        None
    }
    pub fn module(&self, module: ModuleEdit) -> Result<(usize, usize)> {
        let mut edit = Edit {
            build: module.build.clone(),
            sequence: module.sequence,
            json: String::new(),
        };
        let delta = self
            .link
            .borrow()
            .as_ref()
            .and_then(|link| link.previous.as_ref())
            .and_then(|base| delta::encode(base, &module));
        let receipt = if let Some(data) = delta
            && let Some(result) = self.direct(&edit, &data)
        {
            (result?, data.len())
        } else {
            edit.json = module
                .encode_for_device()
                .context("VM module exceeds the local transport limit")?;
            (self.apply(&edit)?, edit.json.len())
        };
        if let Some(link) = self.link.borrow_mut().as_mut() {
            link.previous = Some(module);
        }
        Ok(receipt)
    }
    pub fn apply(&self, edit: &Edit) -> Result<usize> {
        if let Some(result) = self.direct(edit, edit.json.as_bytes()) {
            return result;
        }
        self.exchange(&edit.json, Receipt::FILE, 512, |b| edit.verify(b))?
    }
    pub fn inspect(&self, probe: &Probe) -> Result<Answer> {
        self.exchange(
            &serde_json::to_string(probe)?,
            Probe::FILE,
            REPLY_LIMIT,
            |b| {
                serde_json::from_slice::<Answer>(b)
                    .ok()
                    .filter(|a| a.matches(probe))
            },
        )
    }
    fn capture(&self, request: &Capture) -> Result<()> {
        let file = Capture::file(&request.next).context("invalid build token")?;
        self.exchange(&request.encode(), &file, RESTORE_LIMIT, |b| {
            Snapshot::decode(b, &request.next)
        })?;
        Ok(())
    }
}
