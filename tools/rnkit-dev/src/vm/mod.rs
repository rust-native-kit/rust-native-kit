//! Automatic hot reload. Keep one watcher and one dev session
//! across VM changes and native builds.
mod direct;
mod lock;
use super::{Launch, Target};
use anyhow::{Context, Result, ensure};
pub use direct::intercept;
use direct::{Direct, Outcome};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const TARGET: &str = "wasm32-unknown-unknown";
const MAX_WASM: usize = 16 * 1024 * 1024;

/// Where the guest finds the kit. It must match the application's own copy, or
/// Cargo would compile two kits into one guest.
enum Kit {
    Checkout(PathBuf),
    Registry(String),
}

impl Kit {
    /// Whether the screens can say which format they speak with the app.
    /// The facade up to 0.1.3 does not export the bridge version.
    fn names_format(&self) -> bool {
        self.at_least((0, 1, 4))
    }
    fn has_drawer(&self) -> bool {
        match self {
            Self::Checkout(root) => root.join("crates/rust-native-kit/src/drawer.rs").is_file(),
            Self::Registry(_) => self.at_least((0, 1, 6)),
        }
    }
    fn at_least(&self, minimum: (u32, u32, u32)) -> bool {
        match self {
            Self::Checkout(_) => true,
            Self::Registry(version) => {
                let mut parts = version
                    .split(['.', '-', '+'])
                    .map(|n| n.parse::<u32>().unwrap_or(0));
                let mut next = || parts.next().unwrap_or(0);
                (next(), next(), next()) >= minimum
            }
        }
    }
    /// The value of a dependency in the wrapper's manifest.
    fn dependency(&self, folder: &str) -> Result<String> {
        Ok(match self {
            Self::Checkout(root) => format!(
                "{{ path = {} }}",
                serde_json::to_string(&root.join(folder))?
            ),
            Self::Registry(version) => format!("\"={version}\""),
        })
    }
}

fn locked_version<'a>(lock: &'a str, package: &str) -> Option<&'a str> {
    let name = format!("name = \"{package}\"");
    lock.split("[[package]]")
        .find(|entry| entry.lines().any(|line| line == name))?
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
}

fn legacy_format(lock: &str) -> Result<u16> {
    // A fresh resolution of rust-native-kit 0.1.3 can pull in newer 0.1.x
    // crates. Only the original bridge versions are known to speak format 4.
    let version = locked_version(lock, "rnkit-vm-bridge")
        .context("the OTA build has no locked rnkit-vm-bridge version")?;
    ensure!(
        matches!(version, "0.1.0" | "0.1.1" | "0.1.2" | "0.1.3"),
        "this older kit cannot report the screen format of rnkit-vm-bridge {version}. Restore the store build's Cargo.lock or run rnkit upgrade and make a new store build"
    );
    Ok(4)
}

struct Source {
    kit: Kit,
    package: String,
    lock: PathBuf,
}

impl Source {
    fn read(manifest: &Path) -> Result<Self> {
        let result = Command::new("cargo")
            .args([
                "metadata",
                "--format-version=1",
                "--no-deps",
                "--manifest-path",
            ])
            .arg(manifest)
            .stderr(Stdio::inherit())
            .output()?;
        ensure!(result.status.success(), "cannot read application metadata");
        let meta: Value = serde_json::from_slice(&result.stdout)?;
        let app = meta["packages"]
            .as_array()
            .context("expected packages")?
            .iter()
            .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(manifest))
            .context("pass the application Cargo.toml to --manifest-path")?;
        let sdk = app["dependencies"]
            .as_array()
            .context("expected dependencies")?
            .iter()
            .find(|p| p["name"] == "rust-native-kit" && p["kind"].is_null())
            .context("expected a rust-native-kit dependency")?;
        let lock = Path::new(
            meta["workspace_root"]
                .as_str()
                .context("missing workspace root")?,
        )
        .join("Cargo.lock");
        let kit = if let Some(path) = sdk["path"].as_str() {
            // Use Cargo's spelling for this entire dependency graph. Resolving
            // a symlink only for the guest would link a second copy of the kit.
            let root = Path::new(path)
                .parent()
                .and_then(Path::parent)
                .context("missing SDK root")?
                .to_path_buf();
            for folder in ["vm/bridge", "vm/embedded"] {
                ensure!(
                    root.join(folder).join("Cargo.toml").is_file(),
                    "missing {folder} under {}",
                    root.display()
                );
            }
            Kit::Checkout(root)
        } else {
            // This command translates the guest and the app's kit runs it.
            // Releases whose versions start with the same numbers exchange
            // the same formats, so the two need not be the same release.
            let ours = env!("CARGO_PKG_VERSION");
            let text = fs::read_to_string(&lock).unwrap_or_default();
            let theirs = locked_version(&text, "rust-native-kit").unwrap_or(ours);
            ensure!(
                rnkit_build::same_line(theirs, ours),
                "this app pins rust-native-kit {theirs}. The running rnkit CLI is {ours}. Check `rnkit --version` in a new terminal and restart `rnkit dev` with rnkit {theirs} or a compatible release"
            );
            // The guest is the app, so it takes the kit that the app locked.
            Kit::Registry(theirs.to_owned())
        };
        Ok(Self {
            kit,
            package: app["name"].as_str().context("missing package name")?.into(),
            lock,
        })
    }
}

struct Guest {
    dir: tempfile::TempDir,
    cache: PathBuf,
    production: bool,
    locked: bool,
    /// The compiler can hand over what the application prints.
    output: bool,
    /// The first build compiles every dependency. Show how far it is.
    first: std::cell::Cell<bool>,
    /// The file that Cargo last reported for the app's library.
    library: std::cell::RefCell<Option<String>>,
    /// The name of the app's own package.
    package: std::cell::RefCell<String>,
}

impl Guest {
    fn new(root: &Path) -> Result<Self> {
        let base = root.join("target/rnkit/vm");
        fs::create_dir_all(&base)?;
        let dir = tempfile::Builder::new()
            .prefix("session-")
            .tempdir_in(&base)?;
        fs::create_dir(dir.path().join("src"))?;
        Ok(Self {
            dir,
            cache: base.join("build"),
            production: false,
            locked: false,
            output: false,
            first: std::cell::Cell::new(true),
            library: std::cell::RefCell::default(),
            package: std::cell::RefCell::default(),
        })
    }

    fn configure(&self, root: &Path, source: &Source, features: &[String]) -> Result<()> {
        self.package.replace(source.package.clone());
        // The wrapper is a separate workspace. Never edit the application's
        // source, host, manifest or lockfile to add our cdylib entry point.
        let config = format!(
            r#"[workspace]
resolver = "3"
[package]
name = "rnkit_vm_guest"
version = "0.0.0"
edition = "2024"
publish = false
[lib]
crate-type = ["cdylib"]
[features]
properties = ["rust-native-kit/guest-live"]
output = []
[dependencies]
app = {{ package = {}, path = {}, features = {} }}
rust-native-kit = {}
[profile.release]
opt-level = 1
# DevTools reads the views of the app through these.
debug-assertions = true
overflow-checks = false
incremental = true
codegen-units = 32
[profile.release.package.rnkit_vm_guest]
opt-level = 0
[profile.release.package.{}]
opt-level = 0
debug-assertions = true
overflow-checks = true
"#,
            serde_json::to_string(&source.package)?,
            serde_json::to_string(root)?,
            serde_json::to_string(features)?,
            source.kit.dependency("crates/rust-native-kit")?,
            serde_json::to_string(&source.package)?,
        );
        let config = if self.production {
            let (head, _) = config.split_once("[profile.release]").unwrap();
            format!("{head}[profile.release]\nopt-level = 3\ncodegen-units = 1\n")
        } else {
            config
        };
        // DevTools shows places relative to the app. An update never holds the
        // path of the machine that made it.
        let project = if self.production {
            String::new()
        } else {
            root.to_string_lossy().into_owned()
        };
        fs::write(self.dir.path().join("src/project.txt"), project)?;
        fs::write(self.dir.path().join("Cargo.toml"), config)?;
        let format = if source.kit.names_format() {
            FORMAT
        } else {
            ""
        };
        let drawer = if source.kit.has_drawer() { DRAWER } else { "" };
        let entry = format!("{}{format}{drawer}", include_str!("guest.rs"));
        let src = self.dir.path().join("src");
        fs::write(src.join("lib.rs"), format!("{CAPTURE}\n{entry}"))?;
        if !self.production && self.output {
            fs::write(src.join("entry.rs"), entry)?;
            let library = root.join("src/lib.rs");
            // include! preserves file locations and module-relative paths.
            // Keep the app's crate name, cfgs and Cargo environment.
            fs::write(
                src.join("combined.rs"),
                format!(
                    r#"::std::include!({library:?});
mod __rnkit_entry {{
    // Preserve the public entry required by the separate wrapper crate.
    mod app {{ pub use crate::app; }}
    use ::rnkit_vm_guest::capture;
    ::std::include!("entry.rs");
}}
"#
                ),
            )?;
        }
        ensure!(
            !self.locked || source.lock.is_file(),
            "--locked requires an application Cargo.lock"
        );
        if source.lock.is_file() {
            fs::copy(&source.lock, self.dir.path().join("Cargo.lock"))?;
        }
        Ok(())
    }

    /// `edited` means that only sources below src changed since the last build.
    fn build(&self, root: &Path, edited: bool) -> Result<Vec<u8>> {
        // Share one artifact across sessions instead of accumulating one
        // cdylib per process. Hold the lock through the final read.
        fs::create_dir_all(&self.cache)?;
        let guard = fs::File::create(self.cache.join(".rnkit-guest.lock"))?;
        guard.lock()?;
        // Give Cargo a stable source path. Concurrent phone and browser
        // previews now reuse the same guest when their inputs match.
        let wrapper = self.cache.join("wrapper");
        fs::create_dir_all(wrapper.join("src"))?;
        for file in ["Cargo.toml", "src/lib.rs", "src/project.txt"] {
            let bytes = fs::read(self.dir.path().join(file))?;
            let dst = wrapper.join(file);
            if fs::read(&dst).ok().as_ref() != Some(&bytes) {
                fs::write(dst, bytes)?;
            }
        }
        let seed = self.dir.path().join("Cargo.lock");
        let original = wrapper.join("application.lock");
        let lock = wrapper.join("Cargo.lock");
        if seed.exists() {
            let bytes = fs::read(&seed)?;
            if !lock.is_file() || fs::read(&original).ok().as_ref() != Some(&bytes) {
                fs::write(&lock, &bytes)?;
                fs::write(original, bytes)?;
            }
        } else if original.is_file() {
            fs::remove_file(original)?;
            if lock.exists() {
                fs::remove_file(&lock)?;
            }
        }
        if self.locked {
            if edited {
                // A concurrent preview can have installed a different wrapper.
                lock::verify(&fs::read_to_string(&seed)?, &fs::read_to_string(&lock)?)?;
            } else {
                lock::prepare(root, &wrapper, &seed, self.output)?;
            }
        }
        let direct = if self.production {
            None
        } else {
            Some(Direct::new(&self.cache, self.settings(&wrapper))?)
        };
        if edited && let Some(direct) = &direct {
            match direct.build(root, self.library.borrow().as_deref(), self.dir.path())? {
                Outcome::Built(path) => return read(&path),
                Outcome::Failed(missing) => {
                    return Err(Unreloadable::app(root, missing).into());
                }
                Outcome::Unsure => {}
            }
        }
        let mut cmd = Command::new("cargo");
        cmd.current_dir(root)
            .args([
                "build",
                "--quiet",
                "--lib",
                "--release",
                "--target",
                TARGET,
                "--manifest-path",
            ])
            .arg(wrapper.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&self.cache);
        if self.locked {
            cmd.arg("--locked");
        }
        if !self.production {
            cmd.env("RNKIT_LIVE_ROOT", root)
                .env("RNKIT_LIVE_BUILD", "vm-guest")
                .args([
                    "--features",
                    if self.output {
                        "properties,output"
                    } else {
                        "properties"
                    },
                ]);
            if self.output {
                // Only the generated wrapper may use the capture of std. No
                // crate of the application sees an unstable feature.
                cmd.env("RUSTC_BOOTSTRAP", GUEST);
            }
        } else {
            cmd.env_remove("RNKIT_LIVE_ROOT")
                .env_remove("RNKIT_LIVE_BUILD");
        }
        // Target flags apply only to guest crates, never to native build scripts
        // or procedural macros. Do not leak the cfg into ordinary web builds.
        if let Some(mut flags) = std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
            if !flags.is_empty() {
                flags.push("\x1f");
            }
            flags.push("--cfg\x1frnkit_vm_guest");
            cmd.env("CARGO_ENCODED_RUSTFLAGS", flags);
        } else {
            let mut flags = std::env::var_os("RUSTFLAGS").unwrap_or_default();
            flags.push(" --cfg rnkit_vm_guest");
            cmd.env("RUSTFLAGS", flags);
        }
        let label = self.first.replace(false).then_some(if self.production {
            "Compiling the update"
        } else {
            "Compiling for hot reload"
        });
        let before = direct.as_ref().and_then(|direct| direct.before(root));
        if let Some(direct) = &direct {
            direct.watch(&mut cmd, root)?;
        }
        let library = compile(&mut cmd, label, root, &self.package.borrow())?;
        if self.production {
            // Keep the resolved lockfile with this build before another
            // invocation can change the shared wrapper.
            fs::copy(&lock, self.dir.path().join("Cargo.lock"))?;
        }
        *self.library.borrow_mut() = library;
        if let Some(direct) = &direct {
            direct.built(root, before);
        }
        read(
            &self
                .cache
                .join(TARGET)
                .join("release")
                .join("rnkit_vm_guest.wasm"),
        )
    }

    /// The sources of the app, below its folder, that the screens were last
    /// compiled from. A source of the app that is not among them belongs to
    /// the app as it was built alone.
    fn sources(&self, root: &Path) -> Option<std::collections::BTreeSet<PathBuf>> {
        if self.production {
            return None;
        }
        let direct = Direct::new(&self.cache, self.settings(&self.cache.join("wrapper"))).ok()?;
        let root = root.canonicalize().ok()?;
        let found: std::collections::BTreeSet<PathBuf> = direct
            .sources()?
            .into_iter()
            .filter_map(|path| {
                Some(
                    path.canonicalize()
                        .ok()?
                        .strip_prefix(&root)
                        .ok()?
                        .to_owned(),
                )
            })
            .collect();
        (!found.is_empty()).then_some(found)
    }

    /// Settings known before Cargo resolves the lockfile.
    fn settings(&self, wrapper: &Path) -> String {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        for file in ["Cargo.toml", "Cargo.lock", "src/lib.rs", "src/project.txt"] {
            fs::read(wrapper.join(file))
                .unwrap_or_default()
                .hash(&mut hash);
        }
        self.output.hash(&mut hash);
        for name in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
            std::env::var_os(name).hash(&mut hash);
        }
        format!("{:016x}", hash.finish())
    }
}

fn read(wasm: &Path) -> Result<Vec<u8>> {
    ensure!(
        fs::metadata(wasm)?.len() <= MAX_WASM as u64,
        "guest exceeds 16 MiB"
    );
    let bytes = fs::read(wasm)?;
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_WASM,
        "invalid guest size"
    );
    Ok(bytes)
}

const GUEST: &str = "rnkit_vm_guest";

/// Why the screens of an app could not be compiled for the interpreter.
#[derive(Debug)]
pub(super) enum Unreloadable {
    /// A package cannot be built for it, such as one with sockets or a C
    /// library. `through` names the packages of the app's own Cargo.toml
    /// that bring it in, when it is not one of them itself.
    Package {
        failed: String,
        through: Vec<String>,
    },
    /// The compiler has printed what is wrong in the app itself. `kept_out`
    /// names the packages that it missed because the app's Cargo.toml keeps
    /// them out of the screens.
    App { kept_out: Vec<String> },
}
impl std::fmt::Display for Unreloadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Package { failed, through } if through.is_empty() => {
                write!(f, "`{failed}` cannot be compiled for hot reload")
            }
            Self::Package { failed, through } => write!(
                f,
                "`{failed}`, which {} brings in, cannot be compiled for hot reload",
                Self::listed(through)
            ),
            Self::App { .. } => f.write_str("the app does not compile"),
        }
    }
}
impl std::error::Error for Unreloadable {}
impl Unreloadable {
    /// `missing` are the crates that the compiler did not find. Those that
    /// the app's Cargo.toml names for some targets only are kept out of the
    /// screens on purpose.
    fn app(root: &Path, mut missing: Vec<String>) -> Self {
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
        missing.sort();
        missing.dedup();
        missing.retain(|name| for_some_targets(&manifest, name));
        Self::App { kept_out: missing }
    }
    /// What a screen did, when the cause is known: it used a package that
    /// the screens do not have.
    pub fn hint(&self) -> Option<String> {
        match self {
            Self::App { kept_out } if !kept_out.is_empty() => Some(format!(
                "{} {} not part of the screens that reload. Use {} only inside a function marked #[api].",
                Self::listed(kept_out),
                if kept_out.len() == 1 { "is" } else { "are" },
                if kept_out.len() == 1 { "it" } else { "them" },
            )),
            _ => None,
        }
    }
    fn listed(names: &[String]) -> String {
        names
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(" and ")
    }
    /// What to do about it.
    pub fn advice(&self) -> String {
        let start = "The screens that reload run in an interpreter. It has no sockets, no files \
                     and no C libraries.";
        let end = "Until then every save builds the whole app.";
        match self {
            Self::Package { failed, through } => {
                let names = if through.is_empty() {
                    Self::listed(std::slice::from_ref(failed))
                } else {
                    Self::listed(through)
                };
                format!(
                    "{start}\nKeep {names} out of them. In Cargo.toml, move it below\n    \
                     [target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]\n\
                     and use it only inside functions marked #[api]. {end}"
                )
            }
            Self::App { .. } => match self.hint() {
                Some(hint) => format!("{start}\n{hint} {end}"),
                None => format!(
                    "{start}\nThe app compiles, but not as such screens: the errors above say \
                     where. Code that reaches the platform goes into a function marked \
                     #[api]. {end}"
                ),
            },
        }
    }
}

/// The crate that the compiler looked for and did not find, from a line of
/// its messages.
fn missing_crate(line: &str) -> Option<String> {
    let rest = line
        .split_once("unlinked crate `")
        .or_else(|| line.split_once("undeclared crate or module `"))?
        .1;
    Some(rest.split('`').next()?.to_owned())
}

/// Whether the manifest names the crate in a table for some targets only,
/// such as `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`.
fn for_some_targets(manifest: &str, name: &str) -> bool {
    let same = |key: &str| {
        // `tokio = ..`, `"tokio" = ..` and `tokio.workspace = true`
        let key = key
            .trim()
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_matches('"');
        key.replace('-', "_") == name.replace('-', "_")
    };
    let mut inside = false;
    manifest.lines().any(|line| {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line.starts_with("[target.") && line.contains("dependencies");
            // `[target.'cfg(..)'.dependencies.tokio]`
            return inside
                && line
                    .rsplit_once("dependencies.")
                    .is_some_and(|(_, key)| same(key.trim_end_matches(']')));
        }
        inside && line.split_once('=').is_some_and(|(key, _)| same(key))
    })
}

/// The packages in the app's own Cargo.toml that bring `failed` into the
/// screens. Empty when `failed` is one of them, and when Cargo does not say.
fn brought_by(manifest: &Path, failed: &str) -> Vec<String> {
    let find = || -> Option<Vec<String>> {
        let output = Command::new("cargo")
            .args([
                "metadata",
                "--format-version=1",
                "--filter-platform",
                TARGET,
            ])
            .arg("--manifest-path")
            .arg(manifest)
            .stderr(Stdio::null())
            .output()
            .ok()?;
        let meta: Value = serde_json::from_slice(&output.stdout).ok()?;
        let packages = meta["packages"].as_array()?;
        let name = |id: &str| {
            packages
                .iter()
                .find(|package| package["id"] == id)
                .and_then(|package| package["name"].as_str())
        };
        let app = packages
            .iter()
            .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(manifest))?["id"]
            .as_str()?;
        let nodes = meta["resolve"]["nodes"].as_array()?;
        let uses = |id: &str| -> Vec<&str> {
            nodes
                .iter()
                .find(|node| node["id"] == id)
                .and_then(|node| node["dependencies"].as_array())
                .map(|all| all.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default()
        };
        let mut through = Vec::new();
        for direct in uses(app) {
            if name(direct) == Some(failed) {
                return Some(Vec::new());
            }
            let (mut seen, mut next) = (std::collections::BTreeSet::new(), vec![direct]);
            while let Some(id) = next.pop() {
                if !seen.insert(id) {
                    continue;
                }
                if name(id) == Some(failed) {
                    through.extend(name(direct).map(str::to_owned));
                    break;
                }
                next.extend(uses(id));
            }
        }
        Some(through)
    };
    find().unwrap_or_default()
}

/// The package that Cargo could not compile, from a line of its messages.
fn failed_package(line: &str) -> Option<String> {
    // Cargo colors its messages for a terminal.
    let mut plain = String::new();
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        if letter == '\u{1b}' {
            for code in letters.by_ref() {
                if code.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            plain.push(letter)
        }
    }
    let rest = plain
        .strip_prefix("error: could not compile `")
        .or_else(|| plain.strip_prefix("error: failed to run custom build command for `"))?;
    let name = rest.split('`').next()?;
    // `libsqlite3-sys v0.30.1`
    Some(name.split(' ').next()?.to_owned())
}

/// Run Cargo and print its messages. A label shows the crates as they finish.
/// Returns the library file of the package in `root`, whose name is `package`.
fn compile(
    cmd: &mut Command,
    label: Option<&str>,
    root: &Path,
    package: &str,
) -> Result<Option<String>> {
    use std::io::{BufRead, BufReader, IsTerminal};
    if std::io::stderr().is_terminal() && std::env::var_os("CARGO_TERM_COLOR").is_none() {
        cmd.env("CARGO_TERM_COLOR", "always");
    }
    let mut child = cmd
        .arg("--message-format=json-render-diagnostics")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("cannot run cargo")?;
    let errors = child.stderr.take().context("missing cargo messages")?;
    let messages = std::thread::spawn(move || {
        let (mut failed, mut missing) = (Vec::new(), Vec::new());
        for line in BufReader::new(errors).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            failed.extend(failed_package(&line));
            missing.extend(missing_crate(&line));
            crate::terminal::tool(&line);
        }
        (failed, missing)
    });
    let mut progress = label.map(crate::terminal::Progress::new);
    let mut done = 0;
    let mut library = None;
    let manifest = root.join("Cargo.toml").display().to_string();
    let artifacts = child.stdout.take().context("missing cargo output")?;
    for line in BufReader::new(artifacts).split(b'\n').map_while(Result::ok) {
        let Ok(message) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if message["reason"] != "compiler-artifact" {
            continue;
        }
        done += 1;
        if let Some(progress) = &mut progress {
            let name = message["target"]["name"].as_str().unwrap_or_default();
            progress.update(&format!("{done} crates  {name}"));
        }
        if message["manifest_path"]
            .as_str()
            .is_some_and(|path| direct::same_folder(path, &manifest))
            && let Some(files) = message["filenames"].as_array()
        {
            library = files
                .iter()
                .filter_map(|file| Path::new(file.as_str()?).file_name()?.to_str())
                .find(|name| name.ends_with(".rlib"))
                .map(str::to_owned);
        }
    }
    let status = child.wait()?;
    let (failed, missing) = messages.join().unwrap_or_default();
    if !status.success() {
        // Cargo names every package that it gave up. The first one that is
        // not the app is the cause, and the app only follows from it.
        let wrapper = GUEST.replace('_', "-");
        return Err(match failed
            .into_iter()
            .find(|name| name != package && *name != GUEST && *name != wrapper)
        {
            Some(failed) => Unreloadable::Package {
                through: brought_by(&root.join("Cargo.toml"), &failed),
                failed,
            },
            None => Unreloadable::app(root, missing),
        }
        .into());
    }
    Ok(library)
}

const CAPTURE: &str = include_str!("capture.rs");

/// Probe the compiler once. Keep the result for single-pass reloads, so
/// the app itself never needs an unstable feature or a bootstrap override.
fn captures_output(root: &Path, dir: &Path) -> bool {
    let probe = || -> Result<bool> {
        let file = dir.join("capture.rs");
        fs::write(&file, CAPTURE)?;
        Ok(Command::new("rustc")
            .current_dir(root)
            .env("RUSTC_BOOTSTRAP", GUEST)
            .args(["--crate-name", GUEST, "--crate-type", "rlib"])
            .args(["--target", TARGET, "--cfg", "feature=\"output\""])
            .args(["--edition", "2024", "--out-dir"])
            .arg(dir)
            .arg(&file)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?
            .success())
    };
    probe().unwrap_or(false)
}

/// The binary host is installed once. Only the app guest changes between
/// source saves. Keep all compiler work on the development machine.
pub(super) struct Embedded {
    guest: Guest,
    generation: u64,
}
impl Embedded {
    pub fn prepare(launch: &Launch, manifest: &Path, root: &Path) -> Result<Self> {
        let source = Source::read(manifest)?;
        let mut guest = Guest::new(root)?;
        guest.locked = launch.locked;
        guest.output = captures_output(root, guest.dir.path());
        guest.configure(root, &source, &launch.features)?;
        Ok(Self {
            guest,
            generation: 0,
        })
    }
    pub fn next_property_stamp(&self, stamp: &str) -> String {
        format!("{stamp}-{}", self.generation + 1)
    }
    /// See [`Guest::sources`].
    pub fn sources(&self, root: &Path) -> Option<std::collections::BTreeSet<PathBuf>> {
        self.guest.sources(root)
    }
    pub fn build(&self, root: &Path, edited: bool) -> Result<Vec<u8>> {
        let started = std::time::Instant::now();
        let wasm = self.guest.build(root, edited)?;
        let built = started.elapsed();
        let image = compile_guest(&wasm)?.image().map_err(anyhow::Error::msg)?;
        if std::env::var_os("RNKIT_TRACE_WATCH").is_some() {
            eprintln!(
                "VM guest {}ms, translation {}ms, {} bytes",
                built.as_millis(),
                (started.elapsed() - built).as_millis(),
                image.len()
            );
        }
        Ok(image)
    }
    pub fn send(
        &mut self,
        host: &super::host::Host,
        stamp: &str,
        image: Option<Vec<u8>>,
        target: Target,
    ) -> Result<()> {
        self.generation += 1;
        let build = stamp.to_string();
        let sequence = self.generation;
        let edit = image.map(|image| rnkit_live_protocol::module::ModuleEdit {
            build: build.clone(),
            sequence,
            image,
        });
        let start = std::time::Instant::now();
        let (result, size) = match (host, edit) {
            (super::host::Host::Phone(phone), Some(edit)) => {
                let (mounted, size) = phone.module(edit)?;
                (Some(mounted), size)
            }
            (_, edit) => {
                let json = match edit {
                    None => rnkit_live_protocol::module::Retry {
                        build: build.clone(),
                        sequence,
                        previous: sequence - 1,
                    }
                    .encode(),
                    Some(edit) => if target == Target::Android {
                        edit.encode_for_device()
                    } else {
                        edit.encode()
                    }
                    .context("VM module exceeds the local transport limit")?,
                };
                let size = json.len();
                (
                    host.apply(super::live::Edit {
                        build,
                        sequence,
                        json,
                    })?,
                    size,
                )
            }
        };
        if std::env::var_os("RNKIT_TRACE_WATCH").is_some() {
            eprintln!(
                "VM delivery {size} bytes in {}ms",
                start.elapsed().as_millis()
            );
        }
        let pid = host
            .pid()
            .map_or_else(String::new, |id| format!(", pid {id}"));
        println!(
            "VM {} #{} ({}{pid})",
            if result.is_some() {
                "ready"
            } else {
                "published"
            },
            sequence,
            target.name()
        );
        Ok(())
    }
}

/// The names of `rnkit_platform::api`, which this tool does not link.
const API_MODULE: &str = "rnkit_api";
const VIEW_MODULE: &str = "rnkit_view";
const API_TAKE: &str = "$take";

// Identify the mobile drawer host before mounting the guest tree.
const DRAWER: &str = r#"
#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_mobile_drawer(android: i32) {
    rust_native::__private::enable_mobile_drawer(android != 0);
}
"#;

/// What the wrapper adds for a kit that knows its format: the format, and a
/// clock. The standard library has no clock on this target, so the two
/// functions here ask the app for the time, and [`compile_guest`] sends the
/// `now` of the library to them.
const FORMAT: &str = "
#[unsafe(no_mangle)]
pub extern \"C\" fn __rnkit_bridge() -> u32 {
    guest::BRIDGE as u32
}

mod clock {
    use std::time::{Duration, Instant, SystemTime};
    #[link(wasm_import_module = \"rnkit_clock\")]
    unsafe extern \"C\" {
        /// Nanoseconds since 1970, and since the app started.
        safe fn system() -> u64;
        safe fn steady() -> u64;
    }
    #[unsafe(no_mangle)]
    pub fn __rnkit_system_now() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_nanos(system())
    }
    #[unsafe(no_mangle)]
    pub fn __rnkit_instant_now() -> Instant {
        // On this target an instant is a duration and nothing else. The
        // compiler refuses this line if that ever changes.
        unsafe { std::mem::transmute::<Duration, Instant>(Duration::from_nanos(steady())) }
    }
    // The library reads its clock inside these two as well.
    #[unsafe(no_mangle)]
    pub fn __rnkit_instant_elapsed(since: &Instant) -> Duration {
        __rnkit_instant_now().duration_since(*since)
    }
    #[unsafe(no_mangle)]
    pub fn __rnkit_system_elapsed(since: &SystemTime) -> Result<Duration, std::time::SystemTimeError> {
        __rnkit_system_now().duration_since(*since)
    }
}
";

/// `SystemTime::now()` and `Instant::now()` of the standard library stop a
/// program on this target. Send them to the clock of the wrapper, which asks
/// the app. A module without that clock, from an older kit, stays as it is.
fn compile_guest(wasm: &[u8]) -> Result<rnkit_vm_engine::Module> {
    let wasm = rnkit_vm_engine::redirect(
        wasm,
        &[
            ("4time10SystemTime3now17h", "__rnkit_system_now"),
            ("4time7Instant3now17h", "__rnkit_instant_now"),
            ("3std4time10SystemTime7elapsed17h", "__rnkit_system_elapsed"),
            ("3std4time7Instant7elapsed17h", "__rnkit_instant_elapsed"),
        ],
    )
    .map_err(anyhow::Error::msg)
    .context("connecting the screen clocks")?;
    let module = rnkit_vm_engine::Module::compile(&wasm).map_err(anyhow::Error::msg)?;
    check_imports(module.imports())?;
    Ok(module)
}

/// Report dependencies the app cannot supply before probing the bridge
/// version. Otherwise a link error looks like a missing format number.
fn check_imports<'a>(imports: impl Iterator<Item = (&'a str, &'a str)>) -> Result<()> {
    let mut missing = None;
    for (from, name) in imports {
        if matches!(from, API_MODULE | VIEW_MODULE)
            || (from == "rnkit_clock" && matches!(name, "system" | "steady"))
        {
            continue;
        }
        if name.contains("getTimezoneOffset") {
            anyhow::bail!(
                "screens cannot call {from}::{name}. Read the device time zone (for example, chrono::Local) inside an #[api] function and return the local time to the screen"
            );
        }
        missing.get_or_insert((from, name));
    }
    if let Some((from, name)) = missing {
        anyhow::bail!(
            "screens cannot call {from}::{name}. Move the code that needs it into an #[api] function"
        );
    }
    Ok(())
}

/// The screens of an app, ready to be signed as an update.
pub struct Update {
    pub image: Vec<u8>,
    /// The format that these screens speak with the app.
    pub bridge: u16,
    /// The `#[api]` functions of the app that these screens call, as
    /// `src/file.rs:name`. The app that takes the update must have each one
    /// exactly as it is in this source.
    pub apis: Vec<String>,
    /// Required platform factories, even on pages not yet mounted.
    pub views: Vec<String>,
}

/// Ask the screens which format they speak. They run nothing else here, so
/// the functions of the app that they would call are left empty.
fn format_of(module: &rnkit_vm_engine::Module) -> Option<u16> {
    use rnkit_vm_engine::{
        Host, Limits, Trap,
        ValType::{I32, I64},
    };
    let hosts = module
        .imports()
        .map(|(from, name)| {
            if from == "rnkit_clock" {
                Host::new(from, name, &[], Some(I64), |_, _| Err(Trap::Import))
            } else if from == VIEW_MODULE {
                Host::new(from, name, &[], None, |_, _| Err(Trap::Import))
            } else if name == API_TAKE {
                Host::new(from, name, &[I32], None, |_, _| Err(Trap::Import))
            } else {
                Host::new(from, name, &[I32, I32, I64], Some(I32), |_, _| {
                    Err(Trap::Import)
                })
            }
        })
        .collect();
    let mut screens = module.link(Limits::default(), hosts).ok()?;
    match screens.call("__rnkit_bridge", &[]).ok()?? {
        rnkit_vm_engine::Value::I32(format) => u16::try_from(format).ok(),
        _ => None,
    }
}

/// Build a signed-update candidate without the development channel or macros.
pub fn release_image(manifest: &Path, features: &[String]) -> Result<Update> {
    let manifest = manifest.canonicalize()?;
    let root = manifest.parent().context("missing app directory")?;
    let source = Source::read(&manifest)?;
    let mut guest = Guest::new(root)?;
    guest.production = true;
    guest.cache = root.join("target/rnkit/ota/build");
    guest.configure(root, &source, features)?;
    let module = compile_guest(&guest.build(root, false)?)?;
    let bridge = if source.kit.names_format() {
        format_of(&module).context("the screens do not say which format they speak")?
    } else {
        legacy_format(&fs::read_to_string(guest.dir.path().join("Cargo.lock"))?)?
    };
    let mut apis = Vec::new();
    let mut views = Vec::new();
    for (from, key) in module.imports() {
        let list = match from {
            API_MODULE if key != API_TAKE => &mut apis,
            VIEW_MODULE => &mut views,
            _ => continue,
        };
        let place = key.rsplit_once('#').map_or(key, |(place, _)| place);
        list.push(
            place
                .split_once('/')
                .map_or(place, |(_, file)| file)
                .to_owned(),
        );
    }
    Ok(Update {
        image: module.image().map_err(anyhow::Error::msg)?,
        bridge,
        apis,
        views,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_errors_identify_local_time_before_the_bridge_probe() {
        check_imports(
            [
                ("rnkit_clock", "system"),
                ("rnkit_clock", "steady"),
                (API_MODULE, API_TAKE),
                (API_MODULE, "app/src/lib.rs:label#123"),
            ]
            .into_iter(),
        )
        .unwrap();
        let error = check_imports(
            [
                (
                    "__wbindgen_externref_xform__",
                    "__wbindgen_externref_statics_end",
                ),
                ("__wbindgen_placeholder__", "__wbg_getTimezoneOffset_123"),
            ]
            .into_iter(),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("getTimezoneOffset_123")
                && error.contains("chrono::Local")
                && error.contains("#[api]")
        );
        for key in [("env", "other"), ("rnkit_clock", "unknown")] {
            let msg = check_imports(std::iter::once(key)).unwrap_err().to_string();
            assert!(msg.contains(&format!("{}::{}", key.0, key.1)));
        }
    }

    #[test]
    fn cargo_names_the_package_that_cannot_be_reloaded() {
        assert_eq!(
            failed_package("error: could not compile `tokio` (lib) due to 1 previous error")
                .as_deref(),
            Some("tokio")
        );
        assert_eq!(
            failed_package(
                "\u{1b}[1m\u{1b}[31merror\u{1b}[0m: failed to run custom build command for `libsqlite3-sys v0.30.1`"
            )
            .as_deref(),
            Some("libsqlite3-sys")
        );
        assert_eq!(
            failed_package("error[E0432]: unresolved import `tokio`"),
            None
        );
        assert_eq!(failed_package("warning: unused variable: `x`"), None);
        assert_eq!(
            missing_crate("error[E0433]: failed to resolve: use of unresolved module or unlinked crate `tokio`")
                .as_deref(),
            Some("tokio")
        );
        assert_eq!(
            missing_crate("error[E0425]: cannot find value `tokio` in this scope"),
            None
        );
        let manifest = "[dependencies]\nserde = \"1\"\n\n\
            [target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]\ntokio = { version = \"1\" }\naerang-core.workspace = true\n\n\
            [dev-dependencies]\nwat = \"1\"\n";
        assert!(for_some_targets(manifest, "tokio") && for_some_targets(manifest, "aerang_core"));
        assert!(!for_some_targets(manifest, "serde") && !for_some_targets(manifest, "wat"));
        let cause = Unreloadable::App {
            kept_out: vec!["tokio".into()],
        };
        assert_eq!(
            cause.hint().as_deref(),
            Some(
                "`tokio` is not part of the screens that reload. Use it only inside a function marked #[api]."
            )
        );
        assert_eq!(Unreloadable::App { kept_out: vec![] }.hint(), None);
        let direct = Unreloadable::Package {
            failed: "tokio".into(),
            through: vec![],
        };
        assert_eq!(
            direct.to_string(),
            "`tokio` cannot be compiled for hot reload"
        );
        assert!(direct.advice().contains("Keep `tokio` out") && direct.advice().contains("#[api]"));
        let inner = Unreloadable::Package {
            failed: "mio".into(),
            through: vec!["tokio".into(), "reqwest".into()],
        };
        assert_eq!(
            inner.to_string(),
            "`mio`, which `tokio` and `reqwest` brings in, cannot be compiled for hot reload"
        );
        assert!(inner.advice().contains("Keep `tokio` and `reqwest` out"));
    }

    #[test]
    fn an_old_facade_does_not_imply_an_old_ota_format() {
        let lock = |v: &str| {
            format!(
                "[[package]]\nname = \"rust-native-kit\"\nversion = \"0.1.3\"\n\n[[package]]\nname = \"rnkit-vm-bridge\"\nversion = \"{v}\"\n"
            )
        };
        assert_eq!(legacy_format(&lock("0.1.3")).unwrap(), 4);
        assert!(legacy_format(&lock("0.1.4")).is_err());
        assert!(legacy_format("").is_err());
    }

    #[test]
    fn registry_apps_pin_the_version_in_their_lockfile() {
        let lock = "version = 4\n\n[[package]]\nname = \"rust-native-kit-extra\"\nversion = \"9.0.0\"\n\n[[package]]\nname = \"rust-native-kit\"\nversion = \"0.1.0\"\n";
        assert_eq!(locked_version(lock, "rust-native-kit"), Some("0.1.0"));
        assert_eq!(locked_version(lock, "missing"), None);
        let kit = Kit::Registry("0.1.0".into());
        assert_eq!(kit.dependency("vm/bridge").unwrap(), "\"=0.1.0\"");
    }

    #[test]
    fn releases_fit_when_their_versions_start_with_the_same_numbers() {
        use rnkit_build::{release_line, same_line};
        assert_eq!(release_line("0.1.7").as_deref(), Some("0.1"));
        assert_eq!(release_line("1.4.2").as_deref(), Some("1"));
        assert_eq!(release_line("12.0.0-beta.1").as_deref(), Some("12"));
        assert_eq!(release_line("1.4"), None);
        assert!(same_line("0.1.2", "0.1.9") && same_line("2.0.0", "2.9.4"));
        assert!(!same_line("0.1.9", "0.2.0") && !same_line("1.9.0", "2.0.0"));
        assert!(!same_line("0.1.9", "1.1.9") && !same_line("", "0.1.0"));
    }

    // A CLI and an app of different releases work together while their
    // versions start with the same numbers. That holds only as long as what
    // the two exchange stays as it is. To change one of these, start the
    // next line of versions and change the line here.
    #[test]
    fn what_the_cli_and_an_app_exchange_is_fixed_within_a_line_of_versions() {
        let line = rnkit_build::release_line(env!("CARGO_PKG_VERSION"));
        assert_eq!(line.as_deref(), Some("0.4"));
        assert_eq!(rnkit_vm_engine::BYTECODE_VERSION, 3);
        assert_eq!(rnkit_live_protocol::VERSION, 1);
        assert_eq!(rnkit_live_protocol::tunnel::HELLO, b"RNK-live-1");
        assert_eq!(rnkit_inspect_protocol::VERSION, 3);
    }
}
