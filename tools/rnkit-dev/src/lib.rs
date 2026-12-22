//! Host selection, local preview and native process ownership for the CLI.
//! Applications do not depend on this crate.
mod api;
mod desktop;
mod devtools;
pub use devtools::devtools;
mod device_io;
mod host;
mod inspect;
pub use inspect::Client as Inspector;
use terminal::{note, problem};
/// What the app printed and how the last reloads ended.
pub const LOG: &str = "dev.log";
/// A file that a session leaves for other tools, such as [`LOG`].
pub fn session_file(manifest: &Path, target: Target, name: &str) -> Result<PathBuf> {
    let root = manifest.canonicalize()?;
    let root = root.parent().context("project root")?;
    Ok(root.join("target/rnkit").join(target.name()).join(name))
}
/// Whether a development session of this app answers on this computer.
pub fn is_running(manifest: &std::path::Path, target: rnkit_build::Target) -> bool {
    Inspector::connect(manifest, target).is_ok_and(|client| client.reachable())
}
mod keys;
mod live;
mod logs;
mod mobile;
mod session;
mod terminal;
pub use terminal::{can_ask, confirm, shown as shown_path};
mod vm;
pub use vm::{Update, intercept as record_compiler, release_image};
mod watch;
mod web;
use anyhow::{Context, Result, ensure};
pub use mobile::destination::{
    Destination, DeviceKind, DevicePicker, Phone, destinations, paired_phones,
};
pub use mobile::{Device, devices};

/// Use the same device selection, launch validation and local site as the
/// normal CLI. Tests do not open a live editing or inspection channel.
pub mod testing {
    pub use crate::mobile::{
        adb_path, android as launch_android, android_abis, install_android, install_ios, resolve,
    };

    pub fn with_site<T>(
        root: &std::path::Path,
        test: impl FnOnce(&str) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let site = crate::web::Preview::start(root, 0, false)?;
        test(&site.url)
    }
}
use rnkit_build::{Build, Project, Target};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};

pub struct Launch {
    pub target: Target,
    pub device: Option<String>,
    pub port: Option<u16>,
    pub no_open: bool,
    pub release: bool,
    pub locked: bool,
    pub dev: bool,
    pub watch: Vec<PathBuf>,
    pub features: Vec<String>,
}
impl Launch {
    fn validate(&self) -> Result<()> {
        let mobile = matches!(self.target, Target::Android | Target::Ios);
        ensure!(
            self.device.is_none() || mobile,
            "--device requires ios or android"
        );
        ensure!(
            (self.port.is_none() && !self.no_open) || self.target == Target::Web,
            "--port and --no-open require web"
        );
        ensure!(!self.release || !self.dev, "dev uses debug builds");
        ensure!(self.watch.is_empty() || self.dev, "--watch requires dev");
        ensure!(
            !(self.release && self.target == Target::Android),
            "Android release APKs are unsigned. Use rnkit build --release and sign with your host's distribution settings"
        );
        Ok(())
    }

    /// Own the active launch until the process exits, the user interrupts
    /// or the mobile host takes over. Run once from the command line.
    pub fn run(&self, manifest: &Path) -> Result<()> {
        self.run_with_device_picker(manifest, None)
    }

    /// Prompt once after validating the project, before launching or watching.
    /// Explicit device selections and desktop and web targets bypass the picker.
    pub fn run_with_device_picker(
        &self,
        manifest: &Path,
        picker: Option<DevicePicker>,
    ) -> Result<()> {
        self.validate()?;
        let manifest = manifest.canonicalize()?;
        let root = manifest.parent().context("missing project directory")?;
        let target = self.target;
        terminal::project(root);
        Project::read(&manifest)?.check(target)?;
        let mut host = host::Host::select(self, picker)?;
        let _claim = match host.device() {
            Some(device) => session::claim(target, device)?,
            None => None,
        };
        if self.dev {
            let log = session_file(&manifest, target, LOG)?;
            if let Some(folder) = log.parent() {
                std::fs::create_dir_all(folder)?;
            }
            // Notes of an earlier session point at another screen.
            let _ = std::fs::remove_file(session_file(&manifest, target, "notes.json")?);
            terminal::log_to(log)?;
        }
        let events = watch::Events::new(root, target, self.dev, &self.watch)?;
        let mut inspector = self
            .dev
            .then(|| inspect::Server::start(root, target, events.notifier()))
            .transpose()?;
        let mut keys = None;
        let mut first = true;
        let mut panel: Option<devtools::Served> = None;
        let mut embedded: Option<vm::Embedded> = None;
        let mut number = 0;
        let mut baseline: Option<live::Baseline> = None;
        // While a gesture owns its native view, the host keeps the image
        // and we keep only its property baseline and original start time.
        struct PendingScreen {
            baseline: Option<live::Baseline>,
            started: Instant,
            last_attempt: Instant,
        }
        let mut deferred: Option<PendingScreen> = None;
        let mut active: Option<String> = None;
        let mut edits = 0;
        let mut rebuild = true;
        let mut apis = api::Parts::default();
        if self.dev {
            if cfg!(debug_assertions) {
                problem!(
                    "This rnkit CLI is a debug build. Use the installed release CLI for faster reloads."
                );
            }
            note!(
                "Watching {} for {} changes",
                terminal::shown(root),
                target.name()
            );
        }
        loop {
            if rebuild {
                let started = Instant::now();
                let result = (|| -> Result<()> {
                    let mut app = Project::read(&manifest)?;
                    host.configure(&mut app)?;
                    // Before the compiler starts, like the coordinates below.
                    let parts = self.dev.then(|| api::Parts::read(root));
                    let mut stamp = live::stamp();
                    let mut prepared = None;
                    // Why this build reloads no screens, to say once it runs.
                    let mut unreloadable = None;
                    // Capture coordinates before either compiler starts.
                    let candidate = self
                        .dev
                        .then(|| live::Baseline::read(root, &stamp))
                        .flatten();
                    if self.dev {
                        match vm::Embedded::prepare(self, &manifest, root)
                            .and_then(|vm| Ok((vm.build(root, false)?, vm)))
                        {
                            Ok(app) => {
                                stamp = format!("vm-{stamp}");
                                prepared = Some(app);
                            }
                            Err(e) => match e.downcast::<vm::Unreloadable>() {
                                // The cause is known before the app is built.
                                Ok(cause @ vm::Unreloadable::Package { .. }) => {
                                    problem!("Hot reload is off: {cause}.\n{}", cause.advice())
                                }
                                // A plain mistake stops the build below too.
                                // Only an app that builds has more to hear.
                                Ok(cause) => unreloadable = Some(cause),
                                Err(e) => problem!("Using native dev ({e:#})."),
                            },
                        }
                    }
                    if events.stopping() {
                        return Ok(());
                    }
                    // Never attach coordinates from a save during compilation
                    // to an already compiled binary.
                    let candidate = candidate.map(|base| {
                        if let Some((_, driver)) = &prepared {
                            base.for_guest(driver.next_property_stamp(&stamp))
                        } else {
                            base
                        }
                    });
                    let build = Build {
                        signed: false,
                        release: self.release,
                        locked: self.locked,
                        ios_device: host.physical_ios(),
                        android_bundle: false,
                        windows_msix: false,
                        windows_portable: false,
                        features: self.features.clone(),
                    };
                    let artifact = if self.dev {
                        build.build_for_dev_watching(&app, target, &stamp, |plan| {
                            events.remember_lock(root);
                            events.track_extensions(plan)
                        })?
                    } else {
                        build.build(&app, target)?
                    };
                    if events.stopping() {
                        return Ok(());
                    }
                    if prepared.is_some() && target != Target::Web {
                        terminal::hold();
                    }
                    host.launch(self, artifact, &stamp, active.as_deref())?;
                    if let Some(parts) = parts {
                        apis = parts;
                    }
                    if let Some(cause) = unreloadable {
                        problem!("Hot reload is off: {cause} for it.\n{}", cause.advice());
                    }
                    embedded = None;
                    let mut candidate = candidate;
                    let mut stopped = false;
                    if let Some((image, mut driver)) = prepared {
                        match driver.send(&host, &stamp, Some(image), target) {
                            Ok(()) => embedded = Some(driver),
                            Err(e) => {
                                candidate = None;
                                stopped = true;
                                terminal::release();
                                problem!("Hot reload did not start ({e:#}).");
                            }
                        }
                    }
                    active = Some(stamp);
                    baseline = candidate.filter(|base| base.unchanged(root));
                    if stopped {
                        problem!("Save a change or press R to start the app again.");
                        return Ok(());
                    }
                    if self.dev && baseline.is_none() {
                        problem!(
                            "Source changed during compilation or was unavailable. The next edit will rebuild."
                        );
                    }
                    number += 1;
                    note!(
                        "Ready {} #{number} ({:.2}s, native launch)",
                        target.name(),
                        started.elapsed().as_secs_f32()
                    );
                    Ok(())
                })();
                if let Err(e) = result {
                    terminal::release();
                    if !self.dev {
                        return Err(e);
                    }
                    host.failed();
                    problem!("Build or launch failed: {e:#}\nWaiting for the next edit.");
                }
                // The first launch can still ask about signing. Take single
                // keys only after it.
                if self.dev && std::mem::take(&mut first) {
                    keys = keys::Keys::start(events.notifier())?;
                }
                if keys.is_some() {
                    println!("{}", terminal::dim(keys::SUMMARY));
                }
            }
            if events.stopping() || host.finished(self.dev)? {
                return Ok(());
            }
            if let Some(inspector) = &mut inspector {
                inspector.process(&host, active.as_deref());
            }
            host.poll();
            terminal::release_late();
            let event = match keys.as_ref().and_then(keys::Keys::next) {
                None => events.next(deferred.is_some(), embedded.as_ref().map(|_| root)),
                Some(keys::Key::Quit) => return Ok(()),
                Some(keys::Key::Help) => {
                    println!("{}", keys::HELP);
                    watch::EventReason::Idle
                }
                Some(keys::Key::DevTools) => {
                    if panel.is_none() {
                        match devtools::Served::start(&manifest, target, 0) {
                            Ok(served) => panel = Some(served),
                            Err(e) => problem!("Cannot open DevTools: {e:#}"),
                        }
                    }
                    if let Some(panel) = &panel {
                        panel.show(target, false);
                    }
                    watch::EventReason::Idle
                }
                Some(keys::Key::Reload) if embedded.is_some() => {
                    note!("Reloading {}", target.name());
                    // Send a whole guest, even when no source has changed.
                    baseline = None;
                    watch::EventReason::Sources(Default::default())
                }
                Some(keys::Key::Reload) => watch::EventReason::Rebuild,
                Some(keys::Key::Restart) => {
                    note!("Restarting {}", target.name());
                    active = None;
                    watch::EventReason::Rebuild
                }
            };
            // The screens reload in place. A save that changes the app itself,
            // such as an `#[api]` function, needs the app built again.
            let mut checked = api::Checked::default();
            let event = match event {
                watch::EventReason::Sources(mut saved) if !saved.is_empty() => {
                    apis.retain_runtime_sources(&mut saved);
                    if saved.is_empty() {
                        watch::EventReason::Idle
                    } else if embedded.is_none() {
                        watch::EventReason::Sources(saved)
                    } else {
                        let reloadable = embedded.as_ref().and_then(|driver| driver.sources(root));
                        let mut decision = apis.check(root, &saved, reloadable.as_ref());
                        if decision.is_err() {
                            events.merge_sources(&mut saved);
                            apis.retain_runtime_sources(&mut saved);
                            decision = apis.check(root, &saved, reloadable.as_ref());
                        }
                        match decision {
                            Err(file) => {
                                note!("Native rebuild required by {}.", apis.reason(root, &file));
                                watch::EventReason::Rebuild
                            }
                            Ok(save) => {
                                checked = save;
                                watch::EventReason::Sources(saved)
                            }
                        }
                    }
                }
                other => other,
            };
            // Continue servicing the inspector and source watcher. A newer
            // save supersedes the waiting image, even when it fails to build.
            let retry = match event {
                watch::EventReason::Retry => deferred.take(),
                // Continuous inspector traffic must not starve an edit.
                watch::EventReason::Idle => deferred.take_if(|screen| {
                    screen.last_attempt.elapsed() >= std::time::Duration::from_secs(2)
                }),
                _ => {
                    deferred = None;
                    None
                }
            };
            let event = if retry.is_some() {
                watch::EventReason::Sources(Default::default())
            } else {
                event
            };
            rebuild = match event {
                watch::EventReason::Idle | watch::EventReason::Retry => false,
                watch::EventReason::Stop => return Ok(()),
                watch::EventReason::Rebuild => {
                    embedded = None;
                    // A host or dependency must still build even if the next
                    // event only fixes a syntax error.
                    baseline = None;
                    true
                }
                watch::EventReason::Sources(paths) => {
                    if let Some((file, error)) = checked.invalid {
                        host.failed();
                        problem!(
                            "Could not update preview: {}: {error}. Waiting for the next edit.",
                            file.display()
                        );
                        // Preserve the mounted guest. An exact undo sends a fresh
                        // snapshot to clear the overlay without recompiling Rust.
                        if let Some(base) = baseline.as_mut() {
                            base.defer(paths);
                        }
                        rebuild = false;
                        continue;
                    }
                    let started = Instant::now();
                    if let (Some(driver), Some(stamp)) = (&mut embedded, active.as_deref()) {
                        // A patch is cumulative relative to the mounted guest. A new
                        // structure or callback always gets a fresh coordinate map.
                        if let Some(base) = baseline.as_mut() {
                            match base.update_checked(root, paths.clone(), checked.screens) {
                                live::Update::Publish(edit) => match host.apply(edit) {
                                    Ok(_) => {
                                        note!(
                                            "Patched {} in {}ms",
                                            target.name(),
                                            started.elapsed().as_millis()
                                        );
                                        rebuild = false;
                                        continue;
                                    }
                                    Err(e) => {
                                        // The host may have missed the patch. Its slot
                                        // baseline is no longer known to be in sync.
                                        baseline = None;
                                        problem!(
                                            "Property update unavailable ({e:#}). Compiling guest."
                                        );
                                    }
                                },
                                live::Update::Idle => {
                                    rebuild = false;
                                    continue;
                                }
                                live::Update::Build => {}
                            }
                        }
                        let next = driver.next_property_stamp(stamp);
                        let resuming = retry.is_some();
                        let (candidate, started, image) = match retry {
                            Some(screen) => (
                                screen.baseline.map(|b| b.for_guest(next)),
                                screen.started,
                                Ok(None),
                            ),
                            None => (
                                live::Baseline::read(root, &next),
                                started,
                                driver.build(root, true).map(Some),
                            ),
                        };
                        match image {
                            Ok(image) => match driver.send(&host, stamp, image, target) {
                                Ok(()) => {
                                    baseline = candidate.filter(|base| base.unchanged(root));
                                    note!(
                                        "Hot reloaded {} in {}ms (process retained)",
                                        target.name(),
                                        started.elapsed().as_millis()
                                    );
                                    rebuild = false;
                                    continue;
                                }
                                Err(e) if e.is::<live::Deferred>() => {
                                    if !resuming {
                                        note!("{e}. The current screen is still active.");
                                    }
                                    deferred = Some(PendingScreen {
                                        baseline: candidate,
                                        started,
                                        last_attempt: Instant::now(),
                                    });
                                    baseline = None;
                                    rebuild = false;
                                    continue;
                                }
                                Err(e) if e.is::<live::Stopped>() => {
                                    host.failed();
                                    host.poll();
                                    problem!("{e}. Keeping the last working screen.");
                                    rebuild = false;
                                    continue;
                                }
                                Err(e) if e.is::<live::NoReply>() => {
                                    // A late receipt makes both the old and the proposed
                                    // property map uncertain. Resend a full module next.
                                    baseline = None;
                                    problem!(
                                        "Hot reload unconfirmed ({e}). Bring the app to the front and press r to resend. R restarts the app."
                                    );
                                    rebuild = false;
                                    continue;
                                }
                                Err(e) if e.is::<live::ApiChanged>() => {
                                    note!("{e}. Building the app again.")
                                }
                                Err(e) => {
                                    problem!("VM unavailable ({e:#}). Rebuilding native host.")
                                }
                            },
                            Err(e) => {
                                host.failed();
                                problem!(
                                    "VM update failed ({e:#}). Keeping the last working screen."
                                );
                                if let Some(hint) = e
                                    .downcast_ref::<vm::Unreloadable>()
                                    .and_then(vm::Unreloadable::hint)
                                {
                                    problem!("{hint}");
                                }
                                rebuild = false;
                                continue;
                            }
                        }
                        embedded = None;
                        baseline = None;
                    }
                    let update = baseline
                        .as_mut()
                        .map_or(live::Update::Build, |b| b.update(root, paths));
                    match update {
                        live::Update::Idle => false,
                        live::Update::Build => true,
                        live::Update::Publish(edit) => match host.apply(edit) {
                            Ok(count) => {
                                edits += 1;
                                let kind = count.map_or_else(
                                    || "published to preview".to_string(),
                                    |n| format!("{n} properties updated"),
                                );
                                note!(
                                    "Patched {} #{edits} ({}ms, {kind})",
                                    target.name(),
                                    started.elapsed().as_millis()
                                );
                                false
                            }
                            Err(e) => {
                                baseline = None;
                                problem!("Could not apply changes ({e:#}). Rebuilding.");
                                true
                            }
                        },
                    }
                }
            };
        }
    }
}
