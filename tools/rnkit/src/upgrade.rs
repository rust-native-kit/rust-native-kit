//! The CLI and the crates of an app must have the same version. Move both
//! together, the CLI first.
use anyhow::{Context, Result, bail, ensure};
use rnkit_build::Project;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml_edit::{DocumentMut, Item, TableLike};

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

/// What to write in place of a requirement of one of the kit's own crates, or
/// None to leave it. Another package of the kit is published only in a release
/// in which it changed, so it may have no version with this number: it follows
/// the release line and `rust-native-kit`.
fn requirement(name: &str, found: &str, next: &str) -> Option<String> {
    let line = rnkit_build::release_line(next).unwrap_or_else(|| next.to_owned());
    if let Some(version) = found.strip_prefix('=').map(str::trim) {
        parse(version)?;
        let wanted = if ALWAYS.contains(&name) {
            format!("={next}")
        } else {
            line
        };
        return (wanted != found).then_some(wanted);
    }
    // `"0.3"` never reaches 0.4. Beside the new kit it would add a second copy
    // of the package, whose types and running host are not the ones of the app.
    let mut parts = found
        .trim_start_matches('^')
        .split('.')
        .map(str::parse::<u64>);
    let old_major = parts.next()?.ok()?;
    let (major, minor, _) = parse(next)?;
    let behind = match parts.next() {
        Some(old_minor) => old_major < major || (major == 0 && old_minor.ok()? < minor),
        // `"0"` takes every release before 1.0.
        None => old_major < major,
    };
    behind.then_some(line)
}

/// Move the versions of the kit in every table of dependencies and leave the
/// rest of the file as it was written.
fn pin(manifest: &str, next: &str) -> Result<(String, usize)> {
    let mut document: DocumentMut = manifest.parse().context("cannot read Cargo.toml")?;
    let mut changed = 0;
    tables(document.as_table_mut(), next, &mut changed);
    let mut text = document.to_string();
    if manifest.contains("\r\n") {
        text = text.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    Ok((text, changed))
}

fn tables(table: &mut dyn TableLike, next: &str, changed: &mut usize) {
    for (key, item) in table.iter_mut() {
        let Some(inner) = item.as_table_like_mut() else {
            continue;
        };
        match key.get() {
            "dependencies" | "dev-dependencies" | "build-dependencies" => {
                for (name, dependency) in inner.iter_mut() {
                    *changed += usize::from(move_one(name.get(), dependency, next));
                }
            }
            // [target.'cfg(…)'.dependencies]
            "workspace" | "target" => tables(inner, next, changed),
            _ if key.get().starts_with("cfg(") || key.get().contains('-') => {
                tables(inner, next, changed)
            }
            _ => {}
        }
    }
}

fn move_one(key: &str, dependency: &mut Item, next: &str) -> bool {
    let renamed = dependency
        .get("package")
        .and_then(Item::as_str)
        .map(str::to_owned);
    let name = renamed.as_deref().unwrap_or(key);
    if name != "rust-native-kit" && !name.starts_with("rnkit-") {
        return false;
    }
    let value = if dependency.is_str() {
        dependency.as_value_mut()
    } else {
        dependency
            .as_table_like_mut()
            .and_then(|table| table.get_mut("version"))
            .and_then(Item::as_value_mut)
    };
    let Some(value) = value else { return false };
    let Some(wanted) = value
        .as_str()
        .and_then(|found| requirement(name, found, next))
    else {
        return false;
    };
    let decor = value.decor().clone();
    *value = wanted.into();
    *value.decor_mut() = decor;
    true
}

/// One spelling for each file. Windows starts a canonical path with `\\?\`,
/// which Cargo does not print and some programs do not read.
fn plain(path: &Path) -> Result<PathBuf> {
    let path = path
        .canonicalize()
        .with_context(|| format!("missing {}", path.display()))?;
    Ok(
        match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
            Some(rest) if rest.as_bytes().get(1) == Some(&b':') => rest.into(),
            _ => path,
        },
    )
}

/// The other manifests of the project that can name a version of the kit: the
/// crates that the app uses by path, and the workspaces that they belong to.
/// A folder outside the repository of the app is somebody else's to change.
fn neighbors(manifest: &Path) -> Vec<PathBuf> {
    let Some(top) = manifest
        .ancestors()
        .find(|folder| folder.join(".git").exists())
    else {
        return Vec::new();
    };
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(manifest)
        .output();
    let Some(data) = output
        .ok()
        .filter(|result| result.status.success())
        .and_then(|result| serde_json::from_slice::<serde_json::Value>(&result.stdout).ok())
    else {
        return Vec::new();
    };
    let mut found = BTreeSet::new();
    for package in data["packages"].as_array().into_iter().flatten() {
        let Some(path) = package["manifest_path"]
            .as_str()
            .filter(|_| package["source"].is_null())
            .and_then(|path| plain(Path::new(path)).ok())
        else {
            continue;
        };
        let root = path
            .ancestors()
            .skip(2)
            .take_while(|folder| folder.starts_with(top))
            .map(|folder| folder.join("Cargo.toml"))
            .find(|file| {
                fs::read_to_string(file)
                    .ok()
                    .and_then(|text| text.parse::<DocumentMut>().ok())
                    .is_some_and(|document| document.contains_key("workspace"))
            });
        found.extend(root);
        found.insert(path);
    }
    found.remove(manifest);
    found.retain(|path| path.starts_with(top));
    found.into_iter().collect()
}

/// The manifests of a project that name an earlier version, with their new text.
fn behind(manifest: &Path, next: &str) -> Result<Vec<(PathBuf, String)>> {
    let mut found = Vec::new();
    for path in std::iter::once(manifest.to_owned()).chain(neighbors(manifest)) {
        let (text, changed) = pin(&fs::read_to_string(&path)?, next)
            .with_context(|| format!("cannot update {}", path.display()))?;
        if changed > 0 {
            found.push((path, text));
        }
    }
    Ok(found)
}

/// Whether the app takes the kit from crates.io and not from a folder.
fn from_registry(manifest: &str) -> bool {
    pin(manifest, "0.0.0").is_ok_and(|(_, changed)| changed > 0)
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
                "You and the kit changed the same lines of {path}, so it stays as it is. Lines with + are new in the kit, and lines with - are yours:\n\n{}",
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

fn update_lock(manifest: &Path) -> Result<()> {
    let status = Command::new("cargo")
        .args(["update", "--workspace", "--manifest-path"])
        .arg(manifest)
        .status()
        .context("cannot run cargo update")?;
    ensure!(
        status.success(),
        "updating the Cargo.lock of {} failed ({status})",
        manifest.display()
    );
    Ok(())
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
        if !app {
            return Ok(());
        }
        for (path, _) in behind(&plain(manifest)?, &next)? {
            println!(
                "rnkit upgrade will update the versions in {}",
                path.display()
            );
        }
        return hosts(manifest, true);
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
    // Look before the first change. Cargo cannot read a half-moved project.
    let manifest = &plain(manifest)?;
    let moved = behind(manifest, &next)?;
    if moved.is_empty() {
        println!("This app already uses {next}.");
        return hosts(manifest, false);
    }
    for (path, text) in &moved {
        fs::write(path, text)?;
        if path != manifest {
            println!("Updated the versions in {}", path.display());
        }
    }
    // Only a workspace has a lock file, and the one of the app always follows.
    for (path, _) in &moved {
        if path != manifest && path.with_file_name("Cargo.lock").exists() {
            update_lock(path)?;
        }
    }
    update_lock(manifest)?;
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
        let (after, changed) = pin(before, "0.2.0").unwrap();
        assert_eq!(changed, 2);
        assert!(after.contains("rust-native-kit = \"=0.2.0\""));
        assert!(after.contains("rnkit-test = { version = \"=0.2.0\", features = [\"a\"] }"));
        assert!(after.contains("serde = \"=1.0.0\""));
        assert!(after.ends_with("../kit\" }\n"));
        assert_eq!(pin(&after, "0.2.0").unwrap().1, 0);
    }
    #[test]
    fn a_package_that_is_not_in_every_release_follows_the_kit() {
        let before = "[dependencies]\nrust-native-kit = \"=0.1.2\"\nrnkit-platform = \"=0.1.2\"\nrnkit-canvas = \"=0.1.2\"\nrnkit-list = \"0.1\"\n";
        let (after, changed) = pin(before, "0.1.5").unwrap();
        assert_eq!(changed, 3);
        assert!(after.contains("rust-native-kit = \"=0.1.5\"\nrnkit-platform = \"=0.1.5\""));
        assert!(after.contains("rnkit-canvas = \"0.1\"\nrnkit-list = \"0.1\"\n"));
        assert_eq!(pin(&after, "0.1.5").unwrap().1, 0);
    }
    #[test]
    fn an_open_requirement_moves_to_a_new_line_only() {
        let before = "# mine\n[dependencies]\nrnkit-renderer = \"0.3\"  # drawing\nnet = { package = \"rnkit-http\", version = \"^0.3.1\", optional = true }\nother = \"0.3\"\nrnkit-wide = \">=0.3, <0.5\"\n\n[target.'cfg(unix)'.dependencies.rnkit-list]\nversion = \"0.3\"\nfeatures = [\"a\"]\n\n[package.metadata.rnkit]\nrnkit-x = \"0.3\"\n";
        let (after, changed) = pin(before, "0.4.1").unwrap();
        assert_eq!(changed, 3, "{after}");
        assert_eq!(
            after,
            before
                .replace("rnkit-renderer = \"0.3\"", "rnkit-renderer = \"0.4\"")
                .replace("^0.3.1", "0.4")
                .replace("version = \"0.3\"", "version = \"0.4\"")
        );
        assert_eq!(pin(&after, "0.4.2").unwrap().1, 0);
        assert_eq!(
            pin("[dependencies]\nrnkit-a = \"0.4\"\n", "0.3.9")
                .unwrap()
                .1,
            0
        );
        assert_eq!(
            pin("[dependencies]\nrnkit-a = \"0.9\"\n", "1.0.0")
                .unwrap()
                .0,
            "[dependencies]\nrnkit-a = \"1\"\n"
        );
    }
    #[test]
    fn line_ends_of_windows_stay() {
        let before =
            "# mine\r\n\r\n[dependencies]\r\nrnkit-list = \"0.3\" # list\r\nserde = \"1\"\r\n";
        let (after, _) = pin(before, "0.4.2").unwrap();
        assert_eq!(after, before.replace("0.3", "0.4"));
    }
    #[test]
    fn finds_the_crates_of_the_same_repository() {
        let folder = tempfile::tempdir().unwrap();
        let root = plain(folder.path()).unwrap();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        let package = |name: &str, rest: &str| {
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{rest}")
        };
        fs::create_dir_all(root.join("repo/.git")).unwrap();
        write(
            "repo/Cargo.toml",
            "[workspace]\nmembers = [\"crates/core\"]\nresolver = \"3\"\n",
        );
        write("repo/crates/core/Cargo.toml", &package("core-part", ""));
        write("repo/crates/core/src/lib.rs", "");
        write("away/Cargo.toml", &package("away", "[workspace]\n"));
        write("away/src/lib.rs", "");
        write(
            "repo/app/Cargo.toml",
            &package(
                "app",
                "[dependencies]\ncore-part = { path = \"../crates/core\" }\naway = { path = \"../../away\" }\n[workspace]\n",
            ),
        );
        write("repo/app/src/lib.rs", "");
        assert_eq!(
            neighbors(&root.join("repo/app/Cargo.toml")),
            [
                root.join("repo/Cargo.toml"),
                root.join("repo/crates/core/Cargo.toml")
            ]
        );
    }
    #[test]
    fn an_app_that_uses_a_folder_does_not_follow_the_registry() {
        assert!(from_registry(
            "[dependencies]\nrust-native-kit = { version = \"=0.3.0\" }\n"
        ));
        assert!(!from_registry(
            "[dependencies]\nrust-native-kit = { path = \"../kit\" }\nserde = \"=1.0.0\"\n"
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
