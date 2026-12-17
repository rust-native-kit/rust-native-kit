//! Discovery is a snapshot. After selection, only the pinned ID is ever used.
use super::{Device, adb_path, devices, output};
use anyhow::{Context, Result, bail, ensure};
use rnkit_build::Target;
use serde_json::Value;
use std::{
    env,
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Simulator,
    IPhone,
    IPad,
    Emulator,
    Android,
}
impl DeviceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Simulator => "Simulator",
            Self::IPhone => "iPhone",
            Self::IPad => "iPad",
            Self::Emulator => "Emulator",
            Self::Android => "Device",
        }
    }
    pub fn os(self) -> &'static str {
        match self {
            Self::Emulator | Self::Android => "Android",
            Self::IPad => "iPadOS",
            _ => "iOS",
        }
    }
    pub fn physical_ios(self) -> bool {
        matches!(self, Self::IPhone | Self::IPad)
    }
}

#[derive(Clone, Debug)]
pub struct Destination {
    pub device: Device,
    pub kind: DeviceKind,
    pub version: String,
    pub booted: bool,
    /// An emulator without a window runs, but nobody can see its screen.
    pub hidden: bool,
}
impl Destination {
    pub fn status(&self) -> &'static str {
        if self.hidden {
            return "Booted, no window";
        }
        match (self.kind, self.booted) {
            (DeviceKind::Emulator | DeviceKind::Simulator, true) => "Booted",
            (DeviceKind::Emulator | DeviceKind::Simulator, false) => "Shutdown",
            (_, true) => "Connected",
            (_, false) => "Paired",
        }
    }
}
pub type DevicePicker = fn(&[Destination]) -> Result<usize>;

fn physical(list: &str) -> Result<Vec<Destination>> {
    let data: Value = serde_json::from_str(list)?;
    let items = data["result"]["devices"]
        .as_array()
        .context("missing CoreDevice list")?;
    let mut result = vec![];
    for item in items {
        let h = &item["hardwareProperties"];
        let p = &item["deviceProperties"];
        let c = &item["connectionProperties"];
        if h["reality"] != "physical" || h["platform"] != "iOS" || c["pairingState"] != "paired" {
            continue;
        }
        let Some(id) = h["udid"]
            .as_str()
            .filter(|s| !s.is_empty() && s.bytes().all(|v| v.is_ascii_hexdigit() || v == b'-'))
        else {
            continue;
        };
        let model = h["marketingName"].as_str().unwrap_or("iPhone");
        let name = p["name"].as_str().unwrap_or(model);
        result.push(Destination {
            device: Device {
                id: id.into(),
                name: name.into(),
            },
            kind: if model.starts_with("iPad") {
                DeviceKind::IPad
            } else {
                DeviceKind::IPhone
            },
            version: p["osVersionNumber"].as_str().unwrap_or("").to_owned(),
            booted: c["tunnelState"] == "connected",
            hidden: false,
        });
    }
    result.sort_by_key(|s| !s.booted);
    Ok(result)
}

fn phones() -> Result<Vec<Destination>> {
    physical(&device_list()?)
}
fn device_list() -> Result<String> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("devices.json");
    output(
        Command::new("xcrun")
            .args([
                "devicectl",
                "list",
                "devices",
                "--timeout",
                "6",
                "--json-output",
            ])
            .arg(&path),
    )?;
    Ok(std::fs::read_to_string(path)?)
}

fn emulator() -> PathBuf {
    let exe = if cfg!(windows) {
        "emulator.exe"
    } else {
        "emulator"
    };
    rnkit_build::android_home()
        .map(|dir| dir.join("emulator").join(exe))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| exe.into())
}

fn avd(id: &str) -> Option<String> {
    if !id.starts_with("emulator-") {
        return None;
    }
    output(Command::new(adb_path()).args(["-s", id, "emu", "avd", "name"]))
        .ok()?
        .lines()
        .next()
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// Every running emulator describes itself in a file with its port and
/// command line. Read nothing else. The file also holds an access token.
fn hidden_emulators() -> Vec<String> {
    let home = env::home_dir();
    let folders = [
        home.as_ref()
            .map(|p| p.join("Library/Caches/TemporaryItems/avd/running")),
        env::var_os("XDG_RUNTIME_DIR").map(|p| PathBuf::from(p).join("avd/running")),
        home.as_ref().map(|p| p.join(".android/avd/running")),
        env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Temp/avd/running")),
    ];
    folders
        .into_iter()
        .flatten()
        .filter_map(|dir| dir.read_dir().ok())
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "ini"))
        .filter_map(|entry| windowless(&std::fs::read_to_string(entry.path()).ok()?))
        .collect()
}
fn windowless(details: &str) -> Option<String> {
    let value = |key: &str| {
        details
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
    };
    let command = value("cmdline")?;
    (command.contains("\"-no-window\"") || command.contains("-headless\""))
        .then(|| Some(format!("emulator-{}", value("port.serial")?.trim())))?
}

/// A paired phone and what still stops a development build from starting.
pub struct Phone {
    pub name: String,
    pub model: String,
    pub version: String,
    /// None when the phone has not reported it since it was paired.
    pub developer_mode: Option<bool>,
}
pub fn paired_phones() -> Result<Vec<Phone>> {
    let data: Value = serde_json::from_str(&device_list()?)?;
    Ok(data["result"]["devices"]
        .as_array()
        .context("missing CoreDevice list")?
        .iter()
        .filter(|item| {
            item["hardwareProperties"]["reality"] == "physical"
                && item["hardwareProperties"]["platform"] == "iOS"
                && item["connectionProperties"]["pairingState"] == "paired"
        })
        .map(|item| {
            let text = |group: &str, key: &str| item[group][key].as_str().unwrap_or("").to_owned();
            Phone {
                name: text("deviceProperties", "name"),
                model: text("hardwareProperties", "marketingName"),
                version: text("deviceProperties", "osVersionNumber"),
                developer_mode: item["deviceProperties"]["developerModeStatus"]
                    .as_str()
                    .map(|status| status == "enabled"),
            }
        })
        .collect())
}

fn android() -> Result<Vec<Destination>> {
    let mut active = Vec::new();
    let mut choices = Vec::new();
    let hidden = hidden_emulators();
    for mut device in devices(Target::Android)? {
        if let Some(name) = avd(&device.id) {
            device.name = format!("{name} ({})", device.name);
            active.push(name);
        }
        let version = output(Command::new(adb_path()).args([
            "-s",
            &device.id,
            "shell",
            "getprop",
            "ro.build.version.release",
        ]))
        .unwrap_or_default();
        let kind = if device.id.starts_with("emulator-") {
            DeviceKind::Emulator
        } else {
            DeviceKind::Android
        };
        choices.push(Destination {
            hidden: hidden.contains(&device.id),
            device,
            kind,
            version,
            booted: true,
        });
    }
    if let Ok(names) = output(Command::new(emulator()).arg("-list-avds")) {
        for name in names.lines().map(str::trim).filter(|n| {
            !n.is_empty()
                && !n.starts_with('-')
                && n.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        }) {
            if !active.iter().any(|a| a == name) {
                choices.push(Destination {
                    device: Device {
                        id: format!("avd:{name}"),
                        name: name.into(),
                    },
                    kind: DeviceKind::Emulator,
                    version: String::new(),
                    booted: false,
                    hidden: false,
                });
            }
        }
    }
    // Prefer a screen that the developer can see.
    choices.sort_by_key(|d| (!d.booted, d.hidden));
    Ok(choices)
}

pub fn destinations(target: Target) -> Result<Vec<Destination>> {
    match target {
        Target::Ios => {
            let mut all = phones().unwrap_or_else(|e| {
                eprintln!("iOS device discovery unavailable: {e}");
                Vec::new()
            });
            let sims = output(Command::new("xcrun").args([
                "simctl",
                "list",
                "devices",
                "available",
                "--json",
            ]))
            .and_then(|list| super::simulator::parse(&list));
            match sims {
                Ok(v) => all.extend(v),
                Err(e) if all.is_empty() => return Err(e),
                Err(e) => eprintln!("Simulator discovery unavailable: {e}"),
            }
            Ok(all)
        }
        Target::Android => android(),
        _ => bail!("devices supports ios and android"),
    }
}

pub(super) fn select(
    mut choices: Vec<Destination>,
    requested: Option<&str>,
    picker: Option<DevicePicker>,
) -> Result<Destination> {
    ensure!(
        !choices.is_empty(),
        "No available devices. Pair and unlock an iPhone, install a simulator, or start an Android emulator and authorize adb."
    );
    if let Some(id) = requested {
        if let Some(i) = choices.iter().position(|d| d.device.id == id) {
            return Ok(choices.swap_remove(i));
        }
        choices.retain(|s| s.device.name == id);
        ensure!(
            !choices.is_empty(),
            "No device matches {id:?}. Check rnkit devices ios or rnkit devices android."
        );
        if choices.iter().all(|s| s.kind == DeviceKind::Simulator)
            && choices.iter().any(|s| s.booted)
        {
            choices.retain(|s| s.booted);
        }
    } else if let Some(pick) = picker {
        let i = pick(&choices)?;
        ensure!(i < choices.len(), "Invalid device selection");
        return Ok(choices.swap_remove(i));
    } else {
        choices.retain(|s| s.booted && !s.kind.physical_ios());
    }
    ensure!(
        choices.len() == 1,
        "Specify --device <id>. Use rnkit devices ios or rnkit devices android to list devices."
    );
    Ok(choices.remove(0))
}

pub(crate) fn launch_android(
    requested: Option<&str>,
    picker: Option<DevicePicker>,
) -> Result<Device> {
    if requested.map_or(picker.is_none(), |s| !s.starts_with("avd:")) {
        return super::resolve(Target::Android, requested);
    }
    let choices = android()?;
    let dest = select(choices, requested, picker)?;
    if dest.booted {
        return Ok(dest.device);
    }
    let name = &dest.device.name;
    eprintln!("Booting Android emulator {name}…");
    let mut process = Command::new(emulator())
        .args(["-avd", name])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(150) && !crate::watch::interrupted() {
        let matching: Vec<_> = devices(Target::Android)?
            .into_iter()
            .filter(|d| avd(&d.id).as_deref() == Some(name))
            .collect();
        ensure!(
            matching.len() <= 1,
            "Multiple emulators for {name}, select an adb serial."
        );
        if let Some(d) = matching.into_iter().next()
            && output(Command::new(adb_path()).args([
                "-s",
                &d.id,
                "shell",
                "getprop",
                "sys.boot_completed",
            ]))
            .is_ok_and(|s| s == "1")
        {
            return Ok(d);
        }
        if let Some(status) = process.try_wait()?
            && !status.success()
        {
            bail!("Emulator {name} failed to start ({status})");
        }
        std::thread::sleep(Duration::from_millis(650));
    }
    bail!("Android emulator {name} not ready, retry with --device <serial>")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emulators_without_a_window_are_told_apart_by_port() {
        let file = |program: &str, flags: &str| {
            format!("port.serial=5554\ncmdline=\"/sdk/{program}\" \"-avd\" \"a\"{flags}\n")
        };
        let id = Some("emulator-5554".to_owned());
        assert_eq!(windowless(&file("qemu-system-aarch64-headless", "")), id);
        assert_eq!(windowless(&file("qemu", " \"-no-window\"")), id);
        assert_eq!(windowless(&file("qemu-system-aarch64", "")), None);
    }
    #[test]
    fn physical_phones_are_explicit_and_pinned() {
        let d=physical(r#"{"result":{"devices":[
         {"hardwareProperties":{"reality":"physical","platform":"iOS","udid":"AA-1","marketingName":"iPhone 17"},"deviceProperties":{"name":"Phone"},"connectionProperties":{"pairingState":"paired","tunnelState":"connected"}},
         {"hardwareProperties":{"reality":"simulated","platform":"iOS","udid":"BB"},"connectionProperties":{"pairingState":"paired"}}
        ]}}"#).unwrap();
        assert_eq!(d.len(), 1);
        assert!(select(d.clone(), None, None).is_err());
        assert_eq!(
            select(d.clone(), None, Some(|_| Ok(0))).unwrap().device.id,
            "AA-1"
        );
        assert_eq!(
            select(d, Some("Phone"), None).unwrap().kind,
            DeviceKind::IPhone
        );
    }
}
