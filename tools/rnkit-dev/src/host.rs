//! The active process stays alive through compilation. Prepare the next
//! launch only when its artifact has been built successfully.
use super::{
    DevicePicker, Launch,
    desktop::{self, Desktop},
    live, logs,
    mobile::{self, Device},
    web::Preview,
};
use anyhow::{Context, Result, ensure};
use rnkit_build::{AndroidAbi, Artifact, Project, Target};
use rnkit_live_protocol::restore::Capture;
use std::path::PathBuf;

pub(super) enum Host {
    Desktop(Option<Desktop>),
    Web(Option<Preview>),
    Ios {
        device: Device,
        cache: Option<PathBuf>,
        output: Option<logs::Files>,
    },
    Phone(mobile::phone::Phone),
    Android {
        device: Device,
        abis: Vec<AndroidAbi>,
        package: Option<String>,
        output: Option<logs::Logcat>,
    },
}
impl Host {
    pub fn select(args: &Launch, picker: Option<DevicePicker>) -> Result<Self> {
        Ok(match args.target {
            Target::Android => {
                let device = mobile::destination::launch_android(args.device.as_deref(), picker)?;
                Self::Android {
                    abis: mobile::android_abis(&device)?,
                    device,
                    package: None,
                    output: None,
                }
            }
            Target::Ios => {
                let (device, physical) =
                    mobile::simulator::launch_device(args.device.as_deref(), picker)?;
                if physical {
                    Self::Phone(mobile::phone::Phone::new(device))
                } else {
                    Self::Ios {
                        device,
                        cache: None,
                        output: None,
                    }
                }
            }
            Target::Web => Self::Web(None),
            Target::Macos | Target::Windows => Self::Desktop(None),
        })
    }

    /// A phone, simulator or emulator that only one session may use.
    pub fn device(&self) -> Option<&Device> {
        match self {
            Self::Ios { device, .. } | Self::Android { device, .. } => Some(device),
            Self::Phone(phone) => Some(&phone.device),
            Self::Desktop(_) | Self::Web(_) => None,
        }
    }

    /// Collect output from a device that only answers requests.
    pub fn poll(&self) {
        if let Self::Phone(phone) = self {
            phone.poll();
        }
    }

    pub fn pid(&self) -> Option<u32> {
        if let Self::Desktop(Some(app)) = self {
            Some(app.pid())
        } else {
            None
        }
    }
    pub fn physical_ios(&self) -> bool {
        matches!(self, Self::Phone(_))
    }
    pub fn configure(&mut self, app: &mut Project) -> Result<()> {
        match self {
            Self::Android { abis, .. } => {
                app.select_android_abi(abis, true)?;
            }
            Self::Phone(phone) => phone.team.clone_from(&app.config().ios.team),
            _ => {}
        }
        Ok(())
    }

    pub fn launch(
        &mut self,
        args: &Launch,
        artifact: Artifact,
        build: &str,
        previous: Option<&str>,
    ) -> Result<()> {
        let request = previous.and_then(|old| Capture::new(old, build));
        match self {
            Self::Desktop(instance) => {
                let snapshot = instance
                    .as_ref()
                    .and_then(Desktop::cache)
                    .and_then(|path| live::handoff(&path, request.as_ref()));
                *instance = Some(Desktop::launch(
                    args.target,
                    &artifact.path,
                    args.dev,
                    snapshot,
                )?);
            }
            Self::Phone(phone) => phone.launch(&artifact.path, args.dev, request.as_ref())?,
            Self::Ios {
                device,
                cache,
                output,
            } => {
                let snapshot = cache
                    .as_deref()
                    .and_then(|file| live::handoff(file, request.as_ref()));
                *output = None;
                if args.dev {
                    match mobile::simulator_folder(device).and_then(|dir| logs::Files::new(&dir)) {
                        Ok(files) => *output = Some(files),
                        Err(e) => eprintln!("Cannot read the app's output ({e:#})."),
                    }
                }
                *cache = mobile::ios(device, &artifact.path, args.dev, snapshot, output.as_ref())?;
            }
            Self::Android {
                device,
                package,
                output,
                ..
            } => {
                // The handoff never leaves the package's private cache.
                if let (Some(request), Some(id)) = (request, package.as_ref())
                    && artifact.android_id.as_ref() == Some(id)
                    && let Err(err) = mobile::capture(device, id, &request)
                {
                    eprintln!("Previous screen unavailable ({err:#}). Starting with fresh state.");
                }
                *output = None;
                if args.dev
                    && let Some(id) = &artifact.android_id
                {
                    match mobile::follow_android(device, id) {
                        Ok(log) => *output = Some(log),
                        Err(e) => eprintln!("Cannot read the app's output ({e:#})."),
                    }
                }
                mobile::android(device, &artifact.path, artifact.android_id.as_deref())?;
                *package = artifact.android_id;
            }
            Self::Web(server) => {
                if let Some(web) = server {
                    // A restart asks for fresh state, so there is no handoff.
                    web.replace(&artifact.path, previous.map(|_| build))?;
                } else {
                    let web = Preview::start(&artifact.path, args.port.unwrap_or(0), args.dev)?;
                    println!("Local {}", web.url);
                    if !args.no_open
                        && let Err(err) = desktop::open_url(&web.url)
                    {
                        eprintln!("{err:#}. Open {} manually.", web.url);
                    }
                    *server = Some(web);
                }
            }
        }
        Ok(())
    }

    pub fn failed(&self) {
        if let Self::Web(Some(web)) = self {
            web.failed()
        }
    }

    /// True once a non-watching launch has completed.
    pub fn finished(&mut self, dev: bool) -> Result<bool> {
        match self {
            Self::Web(Some(web)) => ensure!(web.healthy(), "local web listener stopped"),
            Self::Phone(_) | Self::Ios { .. } | Self::Android { .. } => return Ok(!dev),
            Self::Desktop(slot @ Some(_)) => {
                let status = slot.as_mut().unwrap().finished();
                match status {
                    Ok(false) => return Ok(false),
                    Ok(true) if !dev => return Ok(true),
                    Ok(true) => println!("Window closed. Waiting for the next edit."),
                    Err(err) if dev => eprintln!("{err}. Waiting for the next edit."),
                    Err(err) => return Err(err),
                }
                *slot = None;
            }
            _ => {}
        }
        Ok(false)
    }
    pub fn inspect(
        &self,
        probe: &rnkit_inspect_protocol::Probe,
    ) -> Result<rnkit_inspect_protocol::Answer> {
        match self {
            Self::Desktop(Some(app)) => {
                super::inspect::file(&app.cache().context("missing live cache")?, probe)
            }
            Self::Ios {
                cache: Some(file), ..
            } => super::inspect::file(file, probe),
            Self::Android {
                device,
                package: Some(id),
                ..
            } => mobile::inspect(device, id, probe),
            Self::Web(Some(web)) => web.inspect(probe),
            Self::Phone(phone) => phone.inspect(probe),
            _ => anyhow::bail!("no running host"),
        }
    }
    pub fn apply(&self, edit: live::Edit) -> Result<Option<usize>> {
        let mounted = match self {
            Self::Web(Some(web)) => {
                web.publish(edit.json)?;
                return Ok(None);
            }
            Self::Android {
                device,
                package: Some(id),
                ..
            } => mobile::apply(device, id, &edit)?,
            Self::Ios {
                cache: Some(path), ..
            } => live::apply(path, &edit)?,
            Self::Desktop(Some(app)) => {
                live::apply(&app.cache().context("missing live cache")?, &edit)?
            }
            Self::Phone(phone) => phone.apply(&edit)?,
            _ => anyhow::bail!("missing host"),
        };
        Ok(Some(mounted))
    }
}
