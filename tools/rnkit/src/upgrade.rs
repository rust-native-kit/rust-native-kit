//! The CLI and the crates of an app must have the same version. Move both
//! together, the CLI first.
use anyhow::{Context, Result, bail, ensure};
use rnkit_build::Project;
use std::{fs, path::Path, process::Command};

const CURRENT: &str = env!("CARGO_PKG_VERSION");

type Version = (u64, u64, u64);
fn parse(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(str::parse);
    let version = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    parts.next().is_none().then_some(version)
}

/// `rnkit = "0.2.0"    # Rust Native Kit project tools`
fn published(output: &str) -> Option<&str> {
    output
        .lines()
        .find_map(|line| line.strip_prefix("rnkit = \"")?.split('"').next())
        .filter(|version| parse(version).is_some())
}

fn newest() -> Result<Option<String>> {
    let result = Command::new("cargo")
        .args(["search", "--limit", "1", "rnkit"])
        .output()
        .context("cannot run cargo search")?;
    ensure!(
        result.status.success(),
        "crates.io did not answer\n{}",
        String::from_utf8_lossy(&result.stderr).trim()
    );
    Ok(published(&String::from_utf8_lossy(&result.stdout)).map(str::to_owned))
}

/// The packages that every release publishes with the number of the kit. An
/// app names these with an exact version.
const ALWAYS: [&str; 3] = ["rust-native-kit", "rnkit-test", "rnkit-platform"];

/// Change only exact versions of the kit's own crates. Another package of the
/// kit is published only in a release in which it changed, so it may have no
/// version with this number: it follows `rust-native-kit` instead.
fn pin(manifest: &str, next: &str) -> (String, usize) {
    let line_of = rnkit_build::release_line(next).unwrap_or_else(|| next.to_owned());
    let mut changed = 0;
    let mut text = manifest
        .lines()
        .map(|line| {
            let name = line.split('=').next().unwrap_or_default().trim();
            let ours = name == "rust-native-kit" || name.starts_with("rnkit-");
            let Some((before, after)) = line.split_once("\"=").filter(|_| ours) else {
                return line.to_owned();
            };
            match after.split_once('"') {
                Some((version, rest)) if parse(version).is_some() => {
                    let wanted = if ALWAYS.contains(&name) {
                        format!("={next}")
                    } else {
                        line_of.clone()
                    };
                    if wanted == format!("={version}") {
                        return line.to_owned();
                    }
                    changed += 1;
                    format!("{before}\"{wanted}\"{rest}")
                }
                _ => line.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    if manifest.ends_with('\n') {
        text.push('\n');
    }
    (text, changed)
}

/// Whether the app takes the kit from crates.io and not from a folder.
fn from_registry(manifest: &str) -> bool {
    pin(manifest, "0.0.0").1 > 0
}

/// `replace` is for a CLI that Cargo did not install, such as one built from
/// a checkout.
fn install(version: &str, replace: bool) -> Result<()> {
    // Windows cannot overwrite a running program, but it can rename one.
    let moved = if cfg!(windows) {
        let program = std::env::current_exe()?;
        let old = program.with_extension("old.exe");
        let _ = fs::remove_file(&old);
        fs::rename(&program, &old)?;
        Some((program, old))
    } else {
        None
    };
    let result = Command::new("cargo")
        .args(["install", "--locked", "rnkit", "--version", version])
        .args(replace.then_some("--force"))
        .status()
        .context("cannot run cargo install");
    if let Some((program, old)) = moved
        && !program.exists()
    {
        fs::rename(old, program)?;
    }
    let status = result?;
    ensure!(
        status.success(),
        "installing rnkit {version} failed ({status})"
    );
    Ok(())
}

/// Merge what the kit changed in the native projects of the app.
fn hosts(manifest: &Path, check: bool) -> Result<()> {
    let app = Project::read(manifest)?;
    let changes = if check {
        app.outdated_hosts()?
    } else {
        app.upgrade_hosts()?
    };
    for change in &changes {
        let path = change.path.display();
        match (&change.merged, check) {
            (Some(_), true) => println!("rnkit upgrade will update {path}"),
            (Some(_), false) => {
                println!("Updated {path} and kept your changes. Review it before you commit.")
            }
            (None, _) => println!(
                "{path} has changes of yours in the same lines. Apply this by hand:\n\n{}",
                change.patch
            ),
        }
    }
    Ok(())
}

/// The release that was just installed knows the hosts it needs, so it does
/// the rest. None when the new program is not where this one runs from.
fn continue_with(version: &str, manifest: &Path) -> Result<Option<()>> {
    let program = std::env::current_exe()?;
    let same = Command::new(&program)
        .arg("--version")
        .output()
        .is_ok_and(|result| {
            String::from_utf8_lossy(&result.stdout).trim() == format!("rnkit {version}")
        });
    if !same {
        return Ok(None);
    }
    let status = Command::new(program)
        .args(["upgrade", "--manifest-path"])
        .arg(manifest)
        .status()?;
    ensure!(
        status.success(),
        "rnkit {version} could not finish the upgrade"
    );
    Ok(Some(()))
}

pub(crate) fn run(manifest: &Path, check: bool) -> Result<()> {
    let app = Project::is_app(manifest)?;
    let checkout = rnkit_api::sdk_root().map(|dir| dir.canonicalize().unwrap_or(dir));
    // An app that names versions moves with crates.io, whatever built the CLI.
    if let Some(checkout) = &checkout
        && !(app && from_registry(&fs::read_to_string(manifest)?))
    {
        println!(
            "rnkit {CURRENT} was built from {}.\nUpdate it there with git pull, then run scripts/install.sh. Apps that use this folder follow it.",
            checkout.display()
        );
        return if app { hosts(manifest, check) } else { Ok(()) };
    }
    let Some(next) = newest()? else {
        bail!("No release of rnkit on crates.io");
    };
    println!("Installed {CURRENT}, newest {next}");
    if check {
        return if app { hosts(manifest, true) } else { Ok(()) };
    }
    if parse(&next) > parse(CURRENT) {
        install(&next, checkout.is_some())?;
        if let Some(checkout) = &checkout {
            println!(
                "rnkit now comes from crates.io. To use the one of {} again, run scripts/install.sh there.",
                checkout.display()
            );
        }
        if app && continue_with(&next, manifest)?.is_some() {
            return Ok(());
        }
    }
    if !app {
        println!("rnkit is up to date. Run this in an app folder to update the app too.");
        return Ok(());
    }
    let text = fs::read_to_string(manifest)?;
    let (text, changed) = pin(&text, &next);
    if changed == 0 {
        println!("This app already uses {next}.");
        return hosts(manifest, false);
    }
    fs::write(manifest, text)?;
    let status = Command::new("cargo")
        .args(["update", "--workspace", "--manifest-path"])
        .arg(manifest)
        .status()
        .context("cannot run cargo update")?;
    ensure!(status.success(), "updating Cargo.lock failed ({status})");
    hosts(manifest, false)?;
    println!("Updated this app to {next}. Restart rnkit dev, and commit the changed files.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_exact_kit_versions_move() {
        let before = "[workspace.dependencies]\nrust-native-kit = \"=0.1.0\"\nrnkit-test = { version = \"=0.1.0\", features = [\"a\"] }\nserde = \"=1.0.0\"\nrnkit-local = { path = \"../kit\" }\n";
        let (after, changed) = pin(before, "0.2.0");
        assert_eq!(changed, 2);
        assert!(after.contains("rust-native-kit = \"=0.2.0\""));
        assert!(after.contains("rnkit-test = { version = \"=0.2.0\", features = [\"a\"] }"));
        assert!(after.contains("serde = \"=1.0.0\""));
        assert!(after.ends_with("../kit\" }\n"));
        assert_eq!(pin(&after, "0.2.0").1, 0);
    }
    #[test]
    fn a_package_that_is_not_in_every_release_follows_the_kit() {
        let before = "rust-native-kit = \"=0.1.2\"\nrnkit-platform = \"=0.1.2\"\nrnkit-canvas = \"=0.1.2\"\nrnkit-list = \"0.1\"\n";
        let (after, changed) = pin(before, "0.1.5");
        assert_eq!(changed, 3);
        assert!(after.contains("rust-native-kit = \"=0.1.5\"\nrnkit-platform = \"=0.1.5\""));
        assert!(after.contains("rnkit-canvas = \"0.1\"\nrnkit-list = \"0.1\"\n"));
        assert_eq!(pin(&after, "0.1.5").1, 0);
    }
    #[test]
    fn an_app_that_uses_a_folder_does_not_follow_the_registry() {
        assert!(from_registry(
            "rust-native-kit = { version = \"=0.3.0\" }\n"
        ));
        assert!(!from_registry(
            "rust-native-kit = { path = \"../kit\" }\nserde = \"=1.0.0\"\n"
        ));
    }
    #[test]
    fn reads_the_search_result_and_orders_versions() {
        let output =
            "rnkit = \"0.10.0\"    # Rust Native Kit project tools\n... and 4 crates more\n";
        assert_eq!(published(output), Some("0.10.0"));
        assert_eq!(published("rnkit-other = \"1.0.0\"\n"), None);
        assert!(parse("0.10.0") > parse("0.9.3"));
    }
}
