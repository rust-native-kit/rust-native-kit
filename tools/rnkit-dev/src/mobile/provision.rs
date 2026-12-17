//! Let Xcode create the profile that a real iPhone needs. Xcode owns the
//! Apple account, so the kit never sees a password or a token.
use super::{Device, phone::Signer};
use crate::{device_io, terminal};
use anyhow::{Context, Result, bail, ensure};
use std::{fs, io::IsTerminal, process::Command, time::Duration};

const ACCOUNT: &str = "Open Xcode, Settings, Accounts. Add your Apple account, choose Manage Certificates and add an Apple Development certificate.";

struct Team {
    id: String,
    name: String,
}

fn teams(signer: &Signer) -> Result<Vec<Team>> {
    let result = device_io::capture(
        &mut signer.command(&["teams"]),
        None,
        Duration::from_secs(20),
    )?;
    Ok(String::from_utf8_lossy(&result.stdout)
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(id, _)| id.len() == 10 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(|(id, name)| Team {
            id: id.to_owned(),
            name: name.to_owned(),
        })
        .collect())
}

fn choose(mut teams: Vec<Team>) -> Result<Team> {
    ensure!(
        !teams.is_empty(),
        "No certificate for iPhone apps. {ACCOUNT}"
    );
    if teams.len() == 1 {
        return Ok(teams.remove(0));
    }
    println!("Which team signs this app?");
    for (i, team) in teams.iter().enumerate() {
        println!("  {}  {} ({})", i + 1, team.name, team.id);
    }
    let index = terminal::ask("Number:")?
        .and_then(|answer| answer.parse::<usize>().ok())
        .and_then(|n| n.checked_sub(1))
        .filter(|&i| i < teams.len());
    match index {
        Some(i) => Ok(teams.swap_remove(i)),
        None => bail!(
            "Choose a team in Cargo.toml:\n\n[package.metadata.rnkit.ios]\nteam = \"{}\"",
            teams[0].id
        ),
    }
}

/// Build an empty app with the same identifier. Xcode then registers the
/// identifier and this device, and downloads a matching profile.
pub(super) fn create(signer: &Signer, device: &Device, bundle: &str) -> Result<()> {
    let team = choose(teams(signer)?)?;
    println!(
        "No signing profile covers {bundle} on {}.\nXcode can create one for {} ({}). This registers the app and this device with that Apple account.",
        device.name, team.name, team.id
    );
    ensure!(
        terminal::confirm("Create it now?")?,
        "Running on a real iPhone needs a signing profile. Run rnkit again and accept, or open hosts/ios/App.xcodeproj in Xcode, select your team and run it once"
    );
    let dir = tempfile::tempdir()?;
    let project = dir.path().join("Provision.xcodeproj");
    fs::create_dir(&project)?;
    fs::write(
        project.join("project.pbxproj"),
        include_str!("provision/project.pbxproj"),
    )?;
    fs::write(dir.path().join("main.c"), "int main(void) { return 0; }\n")?;
    let result = {
        let _step = terminal::Progress::new("Creating a signing profile with Xcode");
        device_io::capture(
            Command::new("xcodebuild")
                .current_dir(dir.path())
                .args(["-quiet", "-project", "Provision.xcodeproj"])
                .args(["-scheme", "Provision", "-configuration", "Debug"])
                .arg("-destination")
                .arg(format!("id={}", device.id))
                .args([
                    "-allowProvisioningUpdates",
                    "-allowProvisioningDeviceRegistration",
                ])
                .arg("-derivedDataPath")
                .arg(dir.path().join("build"))
                .arg(format!("PRODUCT_BUNDLE_IDENTIFIER={bundle}"))
                .arg(format!("DEVELOPMENT_TEAM={}", team.id))
                .arg("build"),
            None,
            Duration::from_secs(240),
        )
        .context("Xcode did not finish")?
    };
    if result.status.success() {
        println!("Created a signing profile for {bundle}.");
        return Ok(());
    }
    let text = [result.stdout, result.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    let mut errors: Vec<_> = text
        .lines()
        .filter_map(|line| line.split_once("error: ").map(|(_, message)| message))
        .collect();
    errors.dedup();
    bail!(
        "Xcode could not create a signing profile.\n{}\n{ACCOUNT}",
        errors.join("\n")
    )
}

/// A person has to agree before anything changes in an Apple account.
pub(super) fn possible() -> bool {
    std::io::stdin().is_terminal() && terminal::can_ask()
}
