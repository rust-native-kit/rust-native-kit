//! Delete build output that a later build creates again. Sources, signing
//! files and everything outside the application stay.
use anyhow::{Context, Result, ensure};
use rnkit_build::{Project, Target};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const ALL: [Target; 5] = [
    Target::Ios,
    Target::Android,
    Target::Macos,
    Target::Windows,
    Target::Web,
];

/// Never follow a link. Its destination is not ours to measure or delete.
fn size(path: &Path) -> io::Result<u64> {
    let meta = path.symlink_metadata()?;
    if !meta.is_dir() {
        return Ok(meta.len());
    }
    fs::read_dir(path)?.try_fold(0, |sum, entry| Ok(sum + size(&entry?.path())?))
}
fn readable(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit < 2 {
        format!("{value:.0} {}", units[unit])
    } else {
        format!("{value:.1} {}", units[unit])
    }
}

/// Fixed folders below the application. No pattern can reach a source file.
fn folders(target: Option<Target>) -> Vec<(PathBuf, &'static str)> {
    let mut list = Vec::new();
    match target {
        Some(target) => list.push((
            Path::new("target/rnkit").join(target.name()),
            "native build",
        )),
        None => list.push(("target".into(), "Rust and native builds")),
    }
    if target.is_none_or(|t| t == Target::Android) {
        list.push(("hosts/android/build".into(), "Gradle output"));
        list.push(("hosts/android/app/build".into(), "Gradle output"));
        list.push(("hosts/android/.gradle".into(), "Gradle cache"));
    }
    if target.is_none_or(|t| t == Target::Windows) {
        list.push(("hosts/windows/bin".into(), ".NET output"));
        list.push(("hosts/windows/obj".into(), ".NET cache"));
    }
    list
}

pub(crate) fn run(manifest: &Path, target: Option<Target>, dry_run: bool, yes: bool) -> Result<()> {
    Project::read(manifest)?;
    let manifest = manifest.canonicalize()?;
    let root = manifest.parent().context("missing project directory")?;
    let found: Vec<_> = folders(target)
        .into_iter()
        .filter(|(path, _)| {
            root.join(path)
                .symlink_metadata()
                .is_ok_and(|meta| meta.is_dir())
        })
        .map(|(path, kind)| Ok((size(&root.join(&path))?, path, kind)))
        .collect::<io::Result<_>>()?;
    if found.is_empty() {
        println!("Nothing to clean.");
        return Ok(());
    }
    println!("Build output of {}", rnkit_dev::shown_path(root));
    for (bytes, path, kind) in &found {
        println!("  {:>9}  {:<26} {kind}", readable(*bytes), path.display());
    }
    let total = readable(found.iter().map(|(bytes, ..)| bytes).sum());
    println!("Source files, signing files and devices are not touched.");
    if dry_run {
        println!("Cleaning would free {total}.");
        return Ok(());
    }
    if let Some(target) = ALL
        .into_iter()
        .filter(|&t| target.is_none_or(|only| only == t))
        .find(|&t| rnkit_dev::is_running(&manifest, t))
    {
        anyhow::bail!(
            "rnkit dev {} is running in this app. Press q in its terminal first.",
            target.name()
        );
    }
    if !yes {
        ensure!(
            rnkit_dev::can_ask(),
            "Nothing was deleted. Pass --yes to clean without a terminal"
        );
        if !rnkit_dev::confirm(&format!("Delete these folders and free {total}?"))? {
            println!("Nothing was deleted.");
            return Ok(());
        }
    }
    for (_, path, _) in &found {
        fs::remove_dir_all(root.join(path))
            .with_context(|| format!("delete {}", path.display()))?;
    }
    println!("Freed {total}. The next build takes longer.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_use_the_units_of_a_file_manager() {
        assert_eq!(readable(999), "999 B");
        assert_eq!(readable(1_500_000), "1.5 MB");
        assert_eq!(readable(62_000_000_000), "62.0 GB");
    }
    #[test]
    fn one_platform_keeps_the_shared_rust_build() {
        let names = |target| -> Vec<_> {
            folders(target)
                .into_iter()
                .map(|(path, _)| path.to_string_lossy().replace('\\', "/"))
                .collect()
        };
        assert_eq!(names(Some(Target::Web)), ["target/rnkit/web"]);
        assert!(names(None).contains(&"target".to_owned()));
        assert!(!names(Some(Target::Android)).contains(&"target".to_owned()));
    }
}
