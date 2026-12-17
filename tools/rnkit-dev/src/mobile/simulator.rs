//! Discover iOS runtimes once and pin the selected simulator by UDID.
use super::{Device, output};
use anyhow::{Context, Result};
use serde_json::Value;
use std::{cmp::Reverse, path::Path, process::Command};

use super::destination::{Destination, DeviceKind, DevicePicker, destinations, select};
use rnkit_build::Target;

pub(super) fn parse(list: &str) -> Result<Vec<Destination>> {
    let data: Value = serde_json::from_str(list)?;
    let runtimes = data["devices"]
        .as_object()
        .context("missing simulator runtimes")?;
    let mut result = Vec::new();
    for (runtime, items) in runtimes {
        let Some(suffix) = runtime.strip_prefix("com.apple.CoreSimulator.SimRuntime.iOS-") else {
            continue;
        };
        // Device-specific runtimes can have an extra suffix, e.g. 27-2-iPhone19-4.
        let version = suffix
            .split('-')
            .map_while(|n| n.parse::<u32>().ok())
            .collect::<Vec<_>>();
        let label = version
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".");
        for d in items.as_array().context("expected simulator list")? {
            if d["isAvailable"] == false {
                continue;
            }
            let booted = match d["state"].as_str() {
                Some("Booted") => true,
                Some("Shutdown") => false,
                _ => continue,
            };
            let device = Device {
                id: d["udid"]
                    .as_str()
                    .context("missing simulator UDID")?
                    .to_owned(),
                name: d["name"]
                    .as_str()
                    .context("missing simulator name")?
                    .to_owned(),
            };
            result.push((
                (!booted, Reverse(version.clone())),
                Destination {
                    kind: DeviceKind::Simulator,
                    device,
                    version: label.clone(),
                    booted,
                    hidden: false,
                },
            ));
        }
    }
    // Preserve Xcode's device order within a runtime.
    result.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(result.into_iter().map(|(_, sim)| sim).collect())
}

pub(super) fn ready(list: &str) -> Result<Vec<Device>> {
    Ok(parse(list)?
        .into_iter()
        .filter(|s| s.booted)
        .map(|s| s.device)
        .collect())
}

// Use the frontend from the same Xcode as simctl, including when the
// developer has selected a different Xcode with DEVELOPER_DIR.
fn open_window(id: &str) -> Result<()> {
    let simctl = output(Command::new("xcrun").args(["--find", "simctl"]))?;
    let developer = Path::new(&simctl)
        .ancestors()
        .nth(3)
        .context("cannot locate Xcode for simctl")?;
    let hub = developer.join("../Applications/DeviceHub.app");
    let mut open = Command::new("open");
    open.arg("-a");
    if hub.is_dir() {
        // Device Hub needs a booted device before the deep link can focus it.
        open.arg(hub).arg(format!("devices://device/open?id={id}"));
    } else {
        open.arg(developer.join("Applications/Simulator.app"))
            .args(["--args", "-CurrentDeviceUDID", id]);
    }
    output(&mut open)?;
    Ok(())
}

pub(crate) fn launch_device(
    requested: Option<&str>,
    picker: Option<DevicePicker>,
) -> Result<(Device, bool)> {
    let sim = select(destinations(Target::Ios)?, requested, picker)?;
    if sim.kind.physical_ios() {
        return Ok((sim.device, true));
    }
    let device = sim.device;
    if !sim.booted {
        eprintln!("Booting {} (iOS {})…", device.name, sim.version);
        output(Command::new("xcrun").args(["simctl", "bootstatus", &device.id, "-b"]))?;
    }
    if picker.is_some() && (requested.is_none() || !sim.booted) {
        eprintln!(
            "Using {} (iOS {}) · {}",
            device.name, sim.version, device.id
        );
        if let Err(e) = open_window(&device.id) {
            eprintln!("Open the selected simulator in Xcode to view the app. {e:#}");
        }
    }
    Ok((device, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices() -> Vec<Destination> {
        parse(
            r#"{"devices": {
          "com.apple.CoreSimulator.SimRuntime.iOS-18-9": [
            {"name":"iPhone Air","udid":"OLDER","state":"Shutdown"},
            {"name":"iPad","udid":"RUNNING","state":"Booted"},
            {"name":"Unavailable","udid":"NO","state":"Shutdown","isAvailable":false},
            {"name":"Deleting","udid":"BUSY","state":"Shutting Down"}
          ],
          "com.apple.CoreSimulator.SimRuntime.iOS-18-10": [
            {"name":"iPhone Air","udid":"NEWER","state":"Shutdown"},
            {"name":"iPad","udid":"OTHER","state":"Shutdown"}
          ],
          "com.apple.CoreSimulator.SimRuntime.iOS-27-2-iPhone19-4": [
            {"name":"iPhone Duo","udid":"DUO","state":"Shutdown"}
          ],
          "com.apple.CoreSimulator.SimRuntime.tvOS-27-2": [
            {"name":"TV","udid":"TV","state":"Booted"}
          ]
        }}"#,
        )
        .unwrap()
    }

    #[test]
    fn picker_gets_ready_first_then_newest_runtimes_and_pins_the_exact_id() {
        let chosen = select(
            choices(),
            None,
            Some(|items| {
                let ids: Vec<_> = items.iter().map(|s| s.device.id.as_str()).collect();
                assert_eq!(ids, ["RUNNING", "DUO", "NEWER", "OTHER", "OLDER"]);
                assert_eq!(items[1].version, "27.2");
                Ok(3)
            }),
        )
        .unwrap();
        assert_eq!(chosen.device.id, "OTHER");
        assert!(!chosen.booted);
        assert!(select(choices(), None, Some(|_| Ok(99))).is_err());
        assert!(select(Vec::new(), None, Some(|_| panic!("empty menu"))).is_err());
    }

    #[test]
    fn explicit_names_prefer_booted_and_ids_bypass_the_picker() {
        let pick = |id| select(choices(), Some(id), Some(|_| panic!("unexpected menu")));
        assert_eq!(pick("iPad").unwrap().device.id, "RUNNING");
        assert_eq!(pick("OTHER").unwrap().device.id, "OTHER");
        assert_eq!(pick("iPhone Duo").unwrap().device.id, "DUO");
        assert!(pick("iPhone Air").is_err());
        assert!(pick("NO").is_err());
    }

    #[test]
    fn unattended_runs_never_guess_or_boot_an_implicit_device() {
        let mut sims = choices();
        assert_eq!(
            select(sims.clone(), None, None).unwrap().device.id,
            "RUNNING"
        );
        sims[1].booted = true;
        assert!(select(sims.clone(), None, None).is_err());
        sims.retain(|s| !s.booted);
        sims.truncate(1);
        assert!(select(sims, None, None).is_err());
    }
}
