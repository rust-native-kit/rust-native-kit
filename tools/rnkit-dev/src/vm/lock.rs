//! Locked development builds add a local wrapper around the app. Cargo
//! prunes host-only packages and adds that one path package to a private
//! lock. Verify the projection before running build scripts or rustc.
use super::{GUEST, TARGET};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    process::{Command, Stdio},
};

#[derive(Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(Deserialize, Eq, PartialEq, Ord, PartialOrd)]
struct Package {
    name: String,
    version: String,
    source: Option<String>,
    checksum: Option<String>,
}

pub(super) fn verify(application: &str, projected: &str) -> Result<()> {
    let pinned = toml::from_str::<Lock>(application)?
        .package
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut wrapper = false;
    for package in toml::from_str::<Lock>(projected)?.package {
        if package.name == GUEST
            && package.version == "0.0.0"
            && package.source.is_none()
            && package.checksum.is_none()
            && !wrapper
        {
            wrapper = true;
            continue;
        }
        ensure!(
            pinned.contains(&package),
            "the VM requires {} {} outside the app's Cargo.lock",
            package.name,
            package.version
        );
    }
    ensure!(wrapper, "missing generated VM package");
    Ok(())
}

pub(super) fn prepare(root: &Path, wrapper: &Path, seed: &Path, output: bool) -> Result<()> {
    let lock = wrapper.join("Cargo.lock");
    let project = || -> Result<std::process::Output> {
        fs::copy(seed, &lock)?;
        Command::new("cargo")
            .current_dir(root)
            .args([
                "metadata",
                "--format-version=1",
                "--offline",
                "--filter-platform",
                TARGET,
            ])
            .arg("--manifest-path")
            .arg(wrapper.join("Cargo.toml"))
            .arg("--features")
            .arg(if output {
                "properties,output"
            } else {
                "properties"
            })
            .stdout(Stdio::null())
            .output()
            .context("reading the locked VM dependency graph")
    };
    let result = project()?;
    if !result.status.success() {
        // A fresh checkout may have the native graph but no browser crates
        // in the cache. Only fetch from the application under --locked.
        // Never let Cargo resolve the generated wrapper online.
        let fetch = Command::new("cargo")
            .current_dir(root)
            .args(["fetch", "--locked", "--target", TARGET, "--manifest-path"])
            .arg(root.join("Cargo.toml"))
            .output()
            .context("fetching locked screen dependencies")?;
        ensure!(
            fetch.status.success(),
            "cannot fetch locked screen dependencies: {}",
            String::from_utf8_lossy(&fetch.stderr).trim()
        );
        let retry = project()?;
        ensure!(
            retry.status.success(),
            "cannot prepare the locked VM dependency graph: {}",
            String::from_utf8_lossy(&retry.stderr).trim()
        );
    }
    verify(&fs::read_to_string(seed)?, &fs::read_to_string(lock)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_local_wrapper_can_be_added_to_the_application_lock() {
        let app = r#"
[[package]]
name = "kit"
version = "1.0.0"
source = "registry+https://example.com"
checksum = "abc"
"#;
        let wrapper = r#"
[[package]]
name = "rnkit_vm_guest"
version = "0.0.0"
"#;
        let projected = format!("{app}{wrapper}");
        assert!(verify(app, &projected).is_ok());
        assert!(verify(app, app).is_err());
        for (old, new) in [
            ("kit\"", "other\""),
            ("1.0.0", "1.0.1"),
            ("abc", "def"),
            ("example.com", "other.example"),
        ] {
            assert!(verify(app, &projected.replace(old, new)).is_err());
        }
        assert!(verify(app, &format!("{projected}source = \"registry+other\"\n")).is_err());
    }
}
