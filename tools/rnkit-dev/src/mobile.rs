//! Resolve once per session. A disconnected device must never cause the
//! following build to be installed on a different phone.
pub(crate) mod destination;
mod paired;
pub(crate) mod phone;
pub(crate) mod simulator;
use super::live::{Edit, Handoff};
use super::terminal;
use anyhow::{Context, Result, bail, ensure};
use rnkit_build::{AndroidAbi, Target};
use rnkit_live_protocol::{Receipt, restore::Capture};

use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub name: String,
}

fn parse_abis(value: &str) -> Result<Vec<AndroidAbi>> {
    let mut supported = Vec::new();
    for name in value.trim().split(',') {
        if let Some(abi) = AndroidAbi::ALL
            .into_iter()
            .find(|abi| abi.name() == name.trim())
            && !supported.contains(&abi)
        {
            supported.push(abi);
        }
    }
    ensure!(
        !supported.is_empty(),
        "Android device reports no supported ABI"
    );
    Ok(supported)
}

/// Ask the selected device once. Keep the device's order of preference,
/// including emulators which can translate a secondary instruction set.
pub fn android_abis(device: &Device) -> Result<Vec<AndroidAbi>> {
    let value = output(Command::new(adb_path()).args([
        "-s",
        &device.id,
        "shell",
        "getprop",
        "ro.product.cpu.abilist",
    ]))?;
    parse_abis(&value)
}

fn android_devices(list: &str) -> Vec<Device> {
    list.lines()
        .filter_map(|line| {
            let mut parts = line.split_ascii_whitespace();
            let serial = parts.next()?;
            if parts.next() != Some("device") {
                return None;
            }
            let name = parts
                .find_map(|s| s.strip_prefix("model:"))
                .unwrap_or(serial);
            Some(Device {
                id: serial.to_owned(),
                name: name.replace('_', " "),
            })
        })
        .collect()
}
fn choose(mut available: Vec<Device>, requested: Option<&str>, target: Target) -> Result<Device> {
    if let Some(id) = requested
        && let Some(index) = available.iter().position(|d| d.id == id)
    {
        return Ok(available.swap_remove(index));
    }
    let choices = available
        .iter()
        .map(|d| format!("{} ({})", d.id, d.name))
        .collect::<Vec<_>>()
        .join(", ");
    if available.is_empty() {
        bail!(
            "no ready {} devices. {}",
            target.name(),
            if target == Target::Ios {
                "Boot an iPhone or iPad simulator."
            } else {
                "Start an emulator or authorize the device for adb."
            }
        );
    }
    if let Some(name) = requested {
        available.retain(|d| d.name == name);
        ensure!(
            !available.is_empty(),
            "no device matches {name:?}. Available devices: {choices}"
        );
    }
    ensure!(
        available.len() == 1,
        "specify --device <id>. Available devices: {choices}"
    );
    Ok(available.remove(0))
}

pub fn adb_path() -> PathBuf {
    if let Some(tool) = env::var_os("ADB") {
        return tool.into();
    }
    let name = if cfg!(windows) { "adb.exe" } else { "adb" };
    if let Some(home) = env::var_os("ANDROID_HOME").or_else(|| env::var_os("ANDROID_SDK_ROOT")) {
        let path = PathBuf::from(home).join("platform-tools").join(name);
        if path.is_file() {
            return path;
        }
    }
    name.into()
}
fn output(command: &mut Command) -> Result<String> {
    let timeout = if command
        .get_args()
        .any(|arg| arg == "install" || arg == "bootstatus")
    {
        Duration::from_secs(120)
    } else {
        Duration::from_secs(45)
    };
    let result = super::device_io::capture(command, None, timeout)
        .with_context(|| format!("cannot run {command:?}"))?;
    let stdout = String::from_utf8_lossy(&result.stdout);
    ensure!(
        result.status.success(),
        "{command:?} failed ({})\n{}{}",
        result.status,
        stdout,
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(stdout.trim().to_string())
}

pub fn devices(target: Target) -> Result<Vec<Device>> {
    match target {
        Target::Android => Ok(android_devices(&output(
            Command::new(adb_path()).args(["devices", "-l"]),
        )?)),
        Target::Ios => simulator::ready(&output(
            Command::new("xcrun").args(["simctl", "list", "devices", "booted", "--json"]),
        )?),
        _ => bail!("devices supports ios and android"),
    }
}
pub fn resolve(target: Target, requested: Option<&str>) -> Result<Device> {
    choose(devices(target)?, requested, target)
}

fn bundle_id(app: &Path) -> Result<String> {
    output(
        Command::new("/usr/bin/plutil")
            .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
            .arg(app.join("Info.plist")),
    )
}
pub fn install_ios(device: &Device, app: &Path) -> Result<String> {
    let id = bundle_id(app)?;
    ensure!(valid_id(&id, true), "invalid iOS bundle identifier");
    output(
        Command::new("xcrun")
            .args(["simctl", "install", &device.id])
            .arg(app),
    )?;
    Ok(id)
}
pub(super) fn ios(
    device: &Device,
    app: &Path,
    dev: bool,
    handoff: Option<Handoff>,
    output_to: Option<&super::logs::Files>,
) -> Result<Option<PathBuf>> {
    let id = {
        let _step = terminal::Progress::new(format!("Installing on {}", device.name));
        install_ios(device, app)?
    };
    let mut launch = Command::new("xcrun");
    let mut endpoint = None;
    if dev {
        let container = output(Command::new("xcrun").args([
            "simctl",
            "get_app_container",
            &device.id,
            &id,
            "data",
        ]))?;
        let cache = PathBuf::from(container).join("Library/Caches");
        ensure!(
            cache.is_absolute() && cache.is_dir(),
            "simulator cache not found"
        );
        if let Some(data) = handoff {
            data.prepare(&cache)?;
        }
        let file = cache.join("rnkit-live.json");
        launch.env("SIMCTL_CHILD_RNKIT_LIVE_FILE", &file);
        endpoint = Some(file);
    }
    launch.args(["simctl", "launch", "--terminate-running-process"]);
    if let Some(files) = output_to {
        launch.args(files.options());
    }
    let result = output(launch.args([&device.id, &id]))?;
    println!("Launched {result} on {} ({})", device.name, device.id);
    Ok(endpoint)
}

fn valid_id(name: &str, apple: bool) -> bool {
    !name.is_empty()
        && name.split('.').all(|segment| {
            !segment.is_empty()
                && segment.bytes().all(|c| {
                    c.is_ascii_alphanumeric() || (!apple && c == b'_') || (apple && c == b'-')
                })
        })
        && !name.starts_with('-')
}
fn launcher<'a>(package: &str, result: &'a str) -> Result<&'a str> {
    let entry = result.lines().last().unwrap_or_default().trim();
    ensure!(
        entry
            .split_once('/')
            .is_some_and(|(id, class)| id == package
                && !class.is_empty()
                && class
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._$".contains(&c))),
        "no launcher activity for {package}: {result}"
    );
    Ok(entry)
}
pub fn install_android(device: &Device, apk: &Path, id: &str) -> Result<()> {
    ensure!(valid_id(id, false), "invalid Android applicationId");
    let adb = || {
        let mut cmd = Command::new(adb_path());
        cmd.args(["-s", &device.id]);
        cmd
    };
    let installed = output(adb().args(["install", "-r"]).arg(apk))?;
    ensure!(
        installed.lines().any(|l| l.trim() == "Success"),
        "could not install {id}: {installed}"
    );
    Ok(())
}

pub fn android(device: &Device, apk: &Path, app_id: Option<&str>) -> Result<()> {
    let id = app_id.context("Gradle did not report an applicationId")?;
    {
        let _step = terminal::Progress::new(format!("Installing on {}", device.name));
        install_android(device, apk, id)?;
    }
    let adb = || {
        let mut cmd = Command::new(adb_path());
        cmd.args(["-s", &device.id]);
        cmd
    };
    let resolved = output(adb().args([
        "shell",
        "cmd",
        "package",
        "resolve-activity",
        "--brief",
        "-a",
        "android.intent.action.MAIN",
        "-c",
        "android.intent.category.LAUNCHER",
        id,
    ]))?;
    let activity = launcher(id, &resolved)?;
    // Keep a '$' in an inner activity class literal in the device shell.
    let activity = format!("'{activity}'");
    let result = output(adb().args(["shell", "am", "start", "-W", "-S", "-n", &activity]))?;
    ensure!(
        result.lines().any(|s| s.trim() == "Status: ok"),
        "launch failed: {result}"
    );
    // The external test runner shares this launch path. Its stdout may be
    // reserved for the single JSON report consumed by the caller.
    eprintln!("Launched {id} on {} ({})", device.name, device.id);
    Ok(())
}

/// Call before the launch. The device's own clock selects what is new.
pub(super) fn follow_android(device: &Device, id: &str) -> Result<super::logs::Logcat> {
    ensure!(valid_id(id, false), "invalid Android applicationId");
    let now = output(Command::new(adb_path()).args([
        "-s",
        &device.id,
        "shell",
        "date '+%m-%d %H:%M:%S.000'",
    ]))?;
    super::logs::Logcat::follow(&adb_path(), &device.id, id, &now)
}

/// The data folder of a simulator on this Mac.
pub(super) fn simulator_folder(device: &Device) -> Result<PathBuf> {
    let path = output(Command::new("xcrun").args([
        "simctl",
        "getenv",
        &device.id,
        "SIMULATOR_SHARED_RESOURCES_DIRECTORY",
    ]))?;
    Ok(path.into())
}

/// The debuggable app owns the files. The remote command uses fixed names
/// or a validated build ID. Neither source values nor saved data enter it.
enum Exchange<'a> {
    Patch,
    Inspect,
    Capture(&'a str),
}
fn exchange(device: &Device, package: &str, body: &str, kind: Exchange<'_>) -> Result<Vec<u8>> {
    ensure!(valid_id(package, false), "invalid Android applicationId");
    let (file, after) = match kind {
        Exchange::Inspect => {
            let file = rnkit_inspect_protocol::Probe::FILE;
            let limit = rnkit_inspect_protocol::REPLY_LIMIT;
            (
                file.to_owned(),
                format!(" && head -c {limit} cache/{file} && rm -f cache/{file}"),
            )
        }
        Exchange::Capture(stamp) => (
            Capture::file(stamp).context("invalid build identifier")?,
            String::new(),
        ),
        Exchange::Patch => (
            Receipt::FILE.to_string(),
            format!(" && head -c 512 cache/{}", Receipt::FILE),
        ),
    };
    let polls = if body.starts_with("RNKVM1:") { 240 } else { 45 };
    let cmd = format!(
        "'set -e; rm -f cache/{file}; cat > cache/rnkit-live.tmp; mv cache/rnkit-live.tmp cache/rnkit-live.json; i=0; while [ ! -e cache/{file} ] && [ \"$i\" -lt {polls} ]; do sleep 0.03; i=$((i+1)); done; test -e cache/{file}{after}'"
    );
    let result = super::device_io::capture(
        Command::new(adb_path()).args([
            "-s", &device.id, "shell", "-T", "run-as", package, "sh", "-c", &cmd,
        ]),
        Some(body.as_bytes()),
        Duration::from_secs(if polls == 240 { 12 } else { 4 }),
    )?;
    ensure!(
        result.status.success(),
        "no reply from Android ({})",
        result.status
    );
    Ok(result.stdout)
}
pub(super) fn inspect(
    device: &Device,
    package: &str,
    probe: &rnkit_inspect_protocol::Probe,
) -> Result<rnkit_inspect_protocol::Answer> {
    let body = serde_json::to_string(probe)?;
    let bytes = exchange(device, package, &body, Exchange::Inspect)?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub(super) fn apply(device: &Device, package: &str, edit: &Edit) -> Result<usize> {
    let bytes = exchange(device, package, &edit.json, Exchange::Patch)?;
    edit.verify(&bytes).context("mismatched Android reply")?
}
pub(super) fn capture(device: &Device, package: &str, req: &Capture) -> Result<()> {
    exchange(device, package, &req.encode(), Exchange::Capture(&req.next))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn android_architectures_follow_the_device_order() {
        assert_eq!(
            parse_abis("x86_64,x86,arm64-v8a,x86,unknown\r\n").unwrap(),
            [AndroidAbi::X86_64, AndroidAbi::X86, AndroidAbi::Arm64]
        );
        assert!(parse_abis("unknown").is_err());
        assert!(parse_abis("").is_err());
    }

    #[test]
    fn only_ready_android_targets_are_eligible() {
        let connected = android_devices(
            "List of devices attached\n123 unauthorized\n343 offline\nemulator-5554 device product:sdk model:Pixel_9 transport_id:3\n",
        );
        assert_eq!(
            connected,
            [Device {
                id: "emulator-5554".into(),
                name: "Pixel 9".into()
            }]
        );
        assert!(choose(connected.clone(), Some("123"), Target::Android).is_err());
        assert_eq!(
            choose(connected, None, Target::Android).unwrap().id,
            "emulator-5554"
        );
    }
    #[test]
    fn exact_simulator_id_wins_and_duplicate_names_require_an_id() {
        let ready=simulator::ready(r#"{"devices":{
            "com.apple.CoreSimulator.SimRuntime.watchOS-26-1":[{"name":"Watch","udid":"W","state":"Booted"}],
            "com.apple.CoreSimulator.SimRuntime.iOS-26-1":[
                {"name":"A","udid":"old","state":"Shutdown"},
                {"name":"A","udid":"X","state":"Booted","isAvailable":false},
                {"name":"Phone","udid":"A","state":"Booted"},
                {"name":"Phone","udid":"B","state":"Booted"}]
        }}"#).unwrap();
        assert_eq!(ready.len(), 2);
        for q in [Some("Phone"), None, Some("X")] {
            assert!(choose(ready.clone(), q, Target::Ios).is_err());
        }
        assert_eq!(choose(ready, Some("B"), Target::Ios).unwrap().id, "B");
    }
    #[test]
    fn app_id_and_resolved_launcher_must_belong_to_the_build() {
        assert!(valid_id("dev.rnkit.my_app", false));
        assert!(valid_id("dev.rnkit.my-app", true));
        for s in ["", "a.b; echo", "a b", "a..b", "-p", "a.b/c"] {
            assert!(!valid_id(s, false) && !valid_id(s, true));
        }
        assert_eq!(
            launcher("a.b", "priority=0\na.b/.Main").unwrap(),
            "a.b/.Main"
        );
        assert!(launcher("a.b", "a.c/.Main").is_err());
        assert!(launcher("a.b", "No activity").is_err());
        assert!(launcher("a.b", "a.b/.Main other").is_err());
    }
}
