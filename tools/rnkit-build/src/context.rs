//! Read-only application discovery for the CLI and the target-bound MCP server.
//! No Cargo subprocess, workspace scripts, source contents, credentials, or
//! application values are necessary to answer these questions.
use crate::Target;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::Read,
    path::Path,
};

const MANIFEST: u64 = 1024 * 1024;
const LOCK: u64 = 8 * 1024 * 1024;
const MAX_FILES: usize = 128;
const MAX_VISITED: usize = 2048;

fn read(path: &Path, max: u64) -> Result<String> {
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= max,
        "invalid project file or size"
    );
    let mut data = String::new();
    File::open(path)?.take(max + 1).read_to_string(&mut data)?;
    ensure!(data.len() as u64 <= max, "project file is too large");
    Ok(data)
}

#[derive(Deserialize)]
struct Manifest {
    package: Package,
    workspace: Option<Workspace>,
}
#[derive(Deserialize)]
struct Package {
    name: String,
    metadata: Metadata,
}
#[derive(Deserialize)]
struct Metadata {
    rnkit: Selection,
}
#[derive(Deserialize)]
struct Selection {
    targets: Vec<Target>,
}
#[derive(Deserialize)]
struct Parent {
    workspace: Option<Workspace>,
}
#[derive(Deserialize)]
struct Workspace {
    #[serde(default)]
    members: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
}
#[derive(Deserialize)]
struct Lock {
    package: Vec<Pinned>,
}
#[derive(Deserialize)]
struct Pinned {
    name: String,
    version: String,
}

fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.+-".contains(&c))
}

fn matches(relative: &str, entry: &str) -> bool {
    let entry = entry.trim_start_matches("./").trim_end_matches('/');
    entry == relative
        || entry.strip_suffix("/*").is_some_and(|prefix| {
            relative
                .rsplit_once('/')
                .is_some_and(|(parent, _)| parent == prefix)
        })
}

// Honor an enclosing, explicitly listed workspace member (such as the kit's
// counter). A neighboring project or arbitrary relative path is not a lock.
fn versions(root: &Path, nested: bool) -> Result<Value> {
    let mut path = root.join("Cargo.lock");
    let mut kind = "app";
    if nested && !path.exists() {
        for parent in root.ancestors().skip(1).take(8) {
            let file = parent.join("Cargo.toml");
            if !file.is_file() || file.is_symlink() {
                continue;
            }
            let Ok(text) = read(&file, MANIFEST) else {
                break;
            };
            let Ok(Parent { workspace: Some(w) }) = toml::from_str(&text) else {
                break;
            };
            let relative = root
                .strip_prefix(parent)?
                .to_string_lossy()
                .replace('\\', "/");
            let listed = |items: &[String]| items.iter().any(|p| matches(&relative, p));
            if listed(&w.members) && !listed(&w.exclude) {
                kind = "workspace";
                path = parent.join("Cargo.lock");
            }
            break;
        }
    }
    if !path.try_exists()? {
        return Ok(json!({"source":"missing","versions":[],"status":"unknown"}));
    }
    let lock: Lock = toml::from_str(&read(&path, LOCK)?).context("invalid Cargo.lock")?;
    let versions = lock
        .package
        .into_iter()
        .filter(|p| p.name == "rust-native-kit")
        .map(|p| p.version)
        .collect::<BTreeSet<_>>();
    ensure!(
        versions.len() <= 16 && versions.iter().all(|v| identifier(v)),
        "invalid SDK versions"
    );
    let status = match versions.len() {
        0 => "unknown",
        1 if versions
            .iter()
            .all(|v| crate::same_line(v, env!("CARGO_PKG_VERSION"))) =>
        {
            "matching"
        }
        1 => "mismatch",
        _ => "multiple",
    };
    Ok(json!({"source":kind,"versions":versions,"status":status}))
}

/// Attach lock information only for RNKit application manifests. Keep lookups
/// available from other folders and while a lockfile is being regenerated.
/// Re-read for each call in long-running stdio sessions, without walking src.
pub fn sdk_lock(manifest: &Path) -> Option<Value> {
    let file = manifest.canonicalize().ok()?;
    let config: Manifest = toml::from_str(&read(&file, MANIFEST).ok()?).ok()?;
    Some(
        versions(file.parent()?, config.workspace.is_none())
            .unwrap_or_else(|_| json!({"source":"unknown","versions":[],"status":"unreadable"})),
    )
}

#[derive(Default)]
struct Sources {
    files: Vec<String>,
    visited: usize,
    truncated: bool,
}
impl Sources {
    fn collect(&mut self, root: &Path, dir: &Path, depth: usize) -> Result<()> {
        if dir.is_symlink() || !dir.is_dir() {
            return Ok(());
        }
        if depth > 12 {
            self.truncated = true;
            return Ok(());
        }
        let mut entries = Vec::new();
        for item in fs::read_dir(dir)? {
            if self.visited == MAX_VISITED {
                self.truncated = true;
                break;
            }
            self.visited += 1;
            entries.push(item?.path());
        }
        entries.sort();
        for path in entries {
            let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
                continue;
            };
            if !identifier(name) || name.starts_with('.') || path.is_symlink() {
                continue;
            }
            if path.is_dir() {
                if !matches!(
                    name,
                    "Pods"
                        | "target"
                        | "obj"
                        | "bin"
                        | "node_modules"
                        | "build"
                        | "xcuserdata"
                        | "pkg"
                ) {
                    self.collect(root, &path, depth + 1)?;
                }
            } else if path.is_file()
                && (matches!(name, "Cargo.toml" | "AndroidManifest.xml" | "Info.plist")
                    || matches!(
                        path.extension().and_then(|s| s.to_str()),
                        Some(
                            "rs" | "kt"
                                | "java"
                                | "swift"
                                | "m"
                                | "mm"
                                | "cs"
                                | "csproj"
                                | "xaml"
                                | "html"
                                | "gradle"
                                | "pbxproj"
                        )
                    ))
            {
                if self.files.len() == MAX_FILES {
                    self.truncated = true;
                    break;
                }
                let relative = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                if relative.len() <= 240 {
                    self.files.push(relative);
                } else {
                    self.truncated = true;
                }
            }
        }
        Ok(())
    }
}

/// Inspect the explicitly selected app. The caller supplies the manifest at
/// startup. An optional target narrows the returned host paths.
pub fn context(manifest: &Path, target: Option<Target>) -> Result<Value> {
    let file = manifest.canonicalize().context("missing Cargo.toml")?;
    let root = file.parent().context("missing project directory")?;
    let config: Manifest = toml::from_str(&read(&file, MANIFEST)?).context("invalid Cargo.toml")?;
    let targets = config.package.metadata.rnkit.targets;
    ensure!(identifier(&config.package.name), "invalid package name");
    ensure!(
        !targets.is_empty()
            && targets.len() <= 5
            && targets
                .iter()
                .enumerate()
                .all(|(i, t)| !targets[..i].contains(t)),
        "invalid app targets"
    );
    ensure!(
        target.is_none_or(|t| targets.contains(&t)),
        "target is not enabled in this app"
    );
    let lock = versions(root, config.workspace.is_none())?;
    let mut sources = Sources::default();
    sources.collect(root, &root.join("src"), 0)?;
    let mut hosts = Vec::new();
    let base = root.join("hosts");
    for t in targets
        .iter()
        .filter(|t| target.is_none_or(|selected| selected == **t))
    {
        let dir = base.join(t.name());
        let present = !base.is_symlink() && !dir.is_symlink() && dir.is_dir();
        if present {
            sources.collect(root, &dir, 0)?;
        }
        hosts.push(json!({"target":t, "path":format!("hosts/{}",t.name()),"present":present}));
    }
    Ok(
        json!({"schema":1,"package":config.package.name,"toolVersion":env!("CARGO_PKG_VERSION"),
        "targets":targets, "lock":lock,"hosts":hosts,"sources":sources.files,"truncated":sources.truncated}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const MANIFEST_TEXT: &str = r#"
[package]
name="reader"
version="0.1.0"
[package.metadata.rnkit]
targets=["android","web"]
[package.metadata.private]
token="application-secret"
"#;

    #[test]
    fn locked_versions_relative_sources_and_target_filter_are_explicit() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        let app = root.join("apps/reader");
        for dir in [
            "src/screens",
            "hosts/android",
            "hosts/web",
            "hosts/web/target",
        ] {
            fs::create_dir_all(app.join(dir)).unwrap();
        }
        let file = app.join("Cargo.toml");
        fs::write(&file, MANIFEST_TEXT).unwrap();
        fs::write(root.join("Cargo.toml"), "[workspace]\nmembers=['apps/*']\n").unwrap();
        fs::write(
            root.join("Cargo.lock"),
            r#"
version=4
[[package]]
name="rust-native-kit"
version="LOCK_VERSION"
source="private-location"
[[package]]
name="unrelated"
version="0.1.0"
"#
            .replace("LOCK_VERSION", env!("CARGO_PKG_VERSION")),
        )
        .unwrap();
        for f in [
            "src/screens/home.rs",
            "hosts/web/entry.rs",
            "hosts/android/App.kt",
            "hosts/web/target/output.rs",
            "src/.secret.rs",
        ] {
            fs::write(app.join(f), "application-secret").unwrap();
        }
        let result = context(&file, Some(Target::Web)).unwrap();
        assert_eq!(
            result["sources"],
            json!(["src/screens/home.rs", "hosts/web/entry.rs"])
        );
        assert_eq!(
            result["lock"],
            json!({"source":"workspace","versions":[env!("CARGO_PKG_VERSION")],"status":"matching"})
        );
        assert_eq!(sdk_lock(&file).unwrap(), result["lock"]);
        assert!(!result.to_string().contains("private-location"));
        assert!(!result.to_string().contains("application-secret"));
        assert!(!result.to_string().contains(root.to_str().unwrap()));
        assert!(context(&file, Some(Target::Windows)).is_err());
        fs::write(&file, format!("{MANIFEST_TEXT}\n[workspace]\n")).unwrap();
        assert_eq!(context(&file, None).unwrap()["lock"]["source"], "missing");
    }

    #[test]
    fn bounds_metadata_and_file_counts() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Cargo.toml");
        fs::write(&file, MANIFEST_TEXT).unwrap();
        fs::create_dir(dir.path().join("src")).unwrap();
        for i in 0..MAX_FILES + 2 {
            fs::write(dir.path().join(format!("src/p{i}.rs")), "").unwrap();
        }
        let result = context(&file, None).unwrap();
        assert_eq!(result["sources"].as_array().unwrap().len(), MAX_FILES);
        assert_eq!(result["truncated"], true);
        File::create(dir.path().join("Cargo.lock"))
            .unwrap()
            .set_len(LOCK + 1)
            .unwrap();
        assert!(context(&file, None).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn ignores_links_out_of_the_project() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("Cargo.toml");
        fs::write(&file, MANIFEST_TEXT).unwrap();
        let external = tempfile::tempdir().unwrap();
        fs::write(external.path().join("hidden.rs"), "").unwrap();
        for f in ["src", "hosts"] {
            std::os::unix::fs::symlink(external.path(), d.path().join(f)).unwrap();
        }
        assert_eq!(context(&file, None).unwrap()["sources"], json!([]));
        std::os::unix::fs::symlink(
            external.path().join("hidden.rs"),
            d.path().join("Cargo.lock"),
        )
        .unwrap();
        assert!(context(&file, None).is_err());
    }
}
