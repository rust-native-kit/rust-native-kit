//! Compile the project as an ordinary Rust dependency of a cached
//! launcher. Only an explicit --with-game can build or run project code.
use super::Kit;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::hash_map::DefaultHasher,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn source_root(project: &Path) -> Result<PathBuf> {
    let root = project
        .ancestors()
        .find(|p| p.join("Cargo.toml").is_file())
        .context("Run --with-game on a Rust game project containing Cargo.toml")?;
    root.canonicalize().context("resolve project directory")
}

fn quote(path: &Path) -> Result<toml_edit::Value> {
    Ok(toml_edit::Value::from(
        path.to_str().context("Studio needs a UTF-8 path")?,
    ))
}

const ENTRY: &str = r#"fn main() -> std::process::ExitCode {
    match rnkit_studio::linked::run(game::ProjectScene::from_document) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Studio game failed ({error:#})");
            std::process::ExitCode::FAILURE
        }
    }
}
"#;

fn companion(
    kit: &Kit,
    root: &Path,
    name: &str,
    package: &str,
    check: bool,
    available: &Value,
) -> Result<String> {
    let studio = kit.source("rnkit-studio")?;
    let source = quote(root)?;
    let package = toml_edit::Value::from(package);
    let ui = if check { "" } else { ", \"desktop\"" };
    let features: Vec<_> = ["scene-audio", "scene-ui", "scene-source"]
        .into_iter()
        .filter(|name| {
            available.get(*name).is_some()
                && (*name != "scene-source" || available.get("scene-window").is_some())
        })
        .collect();
    let mut manifest = format!(
        r#"[workspace]
resolver = "3"

[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false
build = false
autolib = false

[dependencies]
rnkit-studio = {{ {studio}, default-features = false, features = ["project-runtime"{ui}] }}
game = {{ path = {source}, package = {package}, features = {features:?} }}

[profile.dev]
debug = 0

[profile.play]
inherits = "release"
lto = false
strip = "debuginfo"
codegen-units = 16
"#
    );
    if cfg!(windows) && !check {
        let native = kit.source("rust-native-kit")?;
        manifest.push_str(&format!(
            r#"
[target.'cfg(windows)'.dependencies]
rust-native-kit = {{ {native} }}

[lib]
name = "{name}_host"
crate-type = ["cdylib"]
"#
        ));
    }
    manifest.push('\n');
    manifest.push_str(&kit.patches()?);
    Ok(manifest)
}

fn game_package<'a>(metadata: &'a Value, root: &Path) -> Result<&'a Value> {
    let manifest = root.join("Cargo.toml").canonicalize()?;
    let package = metadata["packages"]
        .as_array()
        .context("Cargo package list")?
        .iter()
        .find(|pkg| {
            pkg["manifest_path"]
                .as_str()
                .is_some_and(|path| Path::new(path).canonicalize().as_ref().ok() == Some(&manifest))
        })
        .context("Choose a game package, not a virtual Cargo workspace")?;
    let library = package["targets"].as_array().is_some_and(|targets| {
        targets.iter().any(|t| {
            t["crate_types"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|k| k == "lib" || k == "rlib"))
        })
    });
    ensure!(
        library,
        "Run game requires a library target exporting ProjectScene::from_document"
    );
    Ok(package)
}

// Keep the companion's path and source mtimes stable so Cargo can reuse a
// linked binary across launches. The application's lock is copied by value,
// never changed. A new dependency selection gets its own derived lockfile.
struct Launcher {
    root: PathBuf,
    _lock: fs::File,
}
fn folder(parent: &Path, name: &str) -> Result<PathBuf> {
    let path = parent.join(name);
    match fs::create_dir(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            ensure!(
                fs::symlink_metadata(&path)?.is_dir(),
                "Expected a local build directory at {}",
                path.display()
            );
        }
        Err(e) => return Err(e.into()),
    }
    Ok(path)
}
fn write_if_changed(path: &Path, contents: &[u8]) -> Result<bool> {
    if path.try_exists()? {
        ensure!(
            fs::symlink_metadata(path)?.is_file(),
            "Invalid launcher build file {}",
            path.display()
        );
        if fs::read(path)? == contents {
            return Ok(false);
        }
    }
    let mut temp =
        tempfile::NamedTempFile::new_in(path.parent().context("missing launcher directory")?)?;
    std::io::Write::write_all(&mut temp, contents)?;
    temp.persist(path)?;
    Ok(true)
}
impl Launcher {
    fn open(target: &Path, name: &str, manifest: &str, seed: &Path) -> Result<Self> {
        fs::create_dir_all(target)?;
        let parent = folder(target, "rnkit-studio-build")?;
        let package = folder(&parent, name)?;
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(package.join("build.lock"))?;
        lock.lock()?;
        let bytes = if seed.is_file() {
            fs::read(seed)?
        } else {
            Vec::new()
        };
        let mut tag = DefaultHasher::new();
        (manifest, &bytes).hash(&mut tag);
        let root = folder(&package, &format!("{:016x}", tag.finish()))?;
        let src = folder(&root, "src")?;
        write_if_changed(&root.join("Cargo.toml"), manifest.as_bytes())?;
        write_if_changed(&src.join("main.rs"), ENTRY.as_bytes())?;
        let derived = root.join("Cargo.lock");
        ensure!(
            !derived.is_symlink(),
            "Invalid launcher lock path {}",
            derived.display()
        );
        if !bytes.is_empty() && !derived.try_exists()? {
            write_if_changed(&derived, &bytes)?;
        }
        Ok(Self { root, _lock: lock })
    }
}

pub(super) fn build(kit: &Kit, project: &Path, check: bool) -> Result<Command> {
    ensure!(
        check || cfg!(any(target_os = "macos", windows)),
        "Interactive Studio requires macOS or Windows. Use --check on this host."
    );
    let root = source_root(project)?;
    let meta = Command::new("cargo")
        .current_dir(&root)
        .env_remove("RUSTUP_TOOLCHAIN")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .stderr(Stdio::inherit())
        .output()
        .context("inspect the game package")?;
    ensure!(meta.status.success(), "Unable to read the game manifest");
    let meta: Value = serde_json::from_slice(&meta.stdout)?;
    let pkg = game_package(&meta, &root)?;
    let package = pkg["name"].as_str().context("game package name")?;
    let target = Path::new(
        meta["target_directory"]
            .as_str()
            .context("Cargo target directory")?,
    );
    let mut tag = DefaultHasher::new();
    (&root, kit, check).hash(&mut tag);
    let name = format!("rnkit_studio_link_{:016x}", tag.finish());
    let manifest = companion(kit, &root, &name, package, check, &pkg["features"])?;
    // Never change either source lockfile. Prefer the game's already
    // selected dependencies and resolve missing editor dependencies here.
    let lock =
        Path::new(meta["workspace_root"].as_str().context("Cargo workspace")?).join("Cargo.lock");
    let seed = match kit {
        Kit::Checkout(path) if !lock.is_file() => path.join("Cargo.lock"),
        _ => lock,
    };
    let workspace = Launcher::open(target, &name, &manifest, &seed)?;
    let temp = &workspace.root;
    if cfg!(windows) && !check {
        write_if_changed(
            &temp.join("src/entry.rs"),
            rnkit_build::WINDOWS_ENTRY.as_bytes(),
        )?;
        write_if_changed(
            &temp.join("src/lib.rs"),
            br#"extern crate self as app;
mod entry;
pub fn app() -> impl rust_native::View {
    rnkit_studio::linked::app(game::ProjectScene::from_document)
}
"#,
        )?;
    }
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(&root)
        .env_remove("RUSTUP_TOOLCHAIN")
        .args([
            "build",
            "--message-format=json-render-diagnostics",
            "--manifest-path",
        ])
        .arg(temp.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(target)
        .arg("--bin")
        .arg(&name)
        .stderr(Stdio::inherit());
    if !check {
        cargo.args(["--profile", "play"]);
        if cfg!(windows) {
            cargo.arg("--lib");
        }
    }
    let output = cargo.output().context("build the Studio game companion")?;
    ensure!(
        output.status.success(),
        "Studio could not build {} ({}) at {}. See the Cargo diagnostic above.",
        package,
        output.status,
        root.display()
    );
    let executable = output
        .stdout
        .split(|b| *b == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .find_map(|v| {
            (v["reason"] == "compiler-artifact" && v["target"]["name"] == name)
                .then(|| v["executable"].as_str().map(PathBuf::from))
                .flatten()
        })
        .filter(|p| p.is_file())
        .context("Cargo produced no linked Studio executable")?;
    let mut cmd = Command::new(executable);
    cmd.current_dir(root);
    Ok(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unchanged_launches_keep_the_derived_lock_but_a_new_project_lock_reseeds_it() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let target = temp.path().join("target");
        let seed = temp.path().join("Cargo.lock");
        fs::write(&seed, "project A")?;
        let open = || Launcher::open(&target, "room", "manifest", &seed);
        let first = open()?;
        let root = first.root.clone();
        let source = root.join("src/main.rs");
        let before = source.metadata()?.modified()?;
        assert_eq!(fs::read_to_string(root.join("Cargo.lock"))?, "project A");
        fs::write(root.join("Cargo.lock"), "project A + editor")?;
        drop(first);
        let second = open()?;
        assert_eq!(second.root, root);
        assert_eq!(
            fs::read_to_string(root.join("Cargo.lock"))?,
            "project A + editor"
        );
        assert_eq!(fs::read_to_string(&seed)?, "project A");
        assert_eq!(source.metadata()?.modified()?, before);
        drop(second);
        fs::write(&seed, "project B")?;
        let third = open()?;
        assert_ne!(third.root, root);
        assert_eq!(
            fs::read_to_string(third.root.join("Cargo.lock"))?,
            "project B"
        );
        Ok(())
    }

    #[test]
    fn companion_keeps_the_game_manifest_intact_and_quotes_dependency_paths() -> Result<()> {
        let config = companion(
            &Kit::Checkout("local sdk".into()),
            Path::new("한글 'game'"),
            "test_host",
            "scene-demo",
            false,
            &serde_json::json!({"scene-audio":[],"scene-ui":[],"scene-window":[],"scene-source":[]}),
        )?;
        let file: toml_edit::DocumentMut = config.parse()?;
        assert_eq!(
            file["dependencies"]["game"]["features"][2].as_str(),
            Some("scene-source")
        );
        assert_eq!(
            file["dependencies"]["game"]["features"][1].as_str(),
            Some("scene-ui")
        );
        assert_eq!(
            file["dependencies"]["game"]["package"].as_str(),
            Some("scene-demo")
        );
        assert_eq!(
            file["dependencies"]["game"]["path"].as_str(),
            Some("한글 'game'")
        );
        assert_eq!(
            file["dependencies"]["rnkit-studio"]["features"][1].as_str(),
            Some("desktop")
        );
        assert!(file["patch"]["crates-io"].get("wgpu-hal").is_some());
        let check = companion(
            &Kit::Checkout("kit".into()),
            Path::new("game"),
            "check",
            "demo",
            true,
            &serde_json::json!({}),
        )?;
        assert!(!check.contains("desktop") && !check.contains("scene-audio"));
        Ok(())
    }

    #[test]
    fn a_project_file_resolves_to_its_own_package_and_rejects_binary_only_apps() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().canonicalize()?;
        let manifest = root.join("Cargo.toml");
        fs::write(&manifest, "")?;
        assert_eq!(source_root(&root.join("scenes/main.scene"))?, root);
        let meta = serde_json::json!({"packages":[{"manifest_path":manifest, "targets":[{"crate_types":["bin"]}]}]});
        assert!(game_package(&meta, &root).is_err());
        Ok(())
    }
}
