//! Automatic hot reload. Keep one watcher and one dev session
//! across VM changes and native builds.
mod direct;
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
    /// The kits up to 0.1.3 cannot, and all of them speak format 4.
    fn names_format(&self) -> bool {
        match self {
            Self::Checkout(_) => true,
            Self::Registry(version) => {
                let mut parts = version
                    .split(['.', '-', '+'])
                    .map(|n| n.parse::<u32>().unwrap_or(0));
                let mut next = || parts.next().unwrap_or(0);
                (next(), next(), next()) > (0, 1, 3)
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
            let root = Path::new(path)
                .parent()
                .and_then(Path::parent)
                .context("missing SDK root")?
                .canonicalize()?;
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
                "this app uses rust-native-kit {theirs} and rnkit is {ours}. They work together when both start with the same numbers. Run rnkit upgrade in the app"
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
    /// The compiler can hand over what the application prints.
    output: bool,
    /// The first build compiles every dependency. Show how far it is.
    first: std::cell::Cell<bool>,
    /// The file that Cargo last reported for the app's library.
    library: std::cell::RefCell<Option<String>>,
}

impl Guest {
    fn new(root: &Path) -> Result<Self> {
        let base = root.join("target/rnkit/vm");
        fs::create_dir_all(&base)?;
        let dir = tempfile::Builder::new()
            .prefix("session-")
            .tempdir_in(&base)?;
        fs::create_dir(dir.path().join("src"))?;
        fs::write(dir.path().join("src/lib.rs"), include_str!("guest.rs"))?;
        Ok(Self {
            dir,
            cache: base.join("build"),
            production: false,
            output: false,
            first: std::cell::Cell::new(true),
            library: std::cell::RefCell::default(),
        })
    }

    fn configure(&self, root: &Path, source: &Source, features: &[String]) -> Result<()> {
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
        if source.kit.names_format() {
            fs::write(
                self.dir.path().join("src/lib.rs"),
                format!("{}{FORMAT}", include_str!("guest.rs")),
            )?;
        }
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
            let bytes = fs::read(seed)?;
            if !lock.is_file() || fs::read(&original).ok().as_ref() != Some(&bytes) {
                fs::write(&lock, &bytes)?;
                fs::write(original, bytes)?;
            }
        } else if original.is_file() {
            fs::remove_file(original)?;
            if lock.exists() {
                fs::remove_file(lock)?;
            }
        }
        let direct = if self.production {
            None
        } else {
            Some(Direct::new(&self.cache, self.key(&wrapper)?)?)
        };
        if edited && let Some(direct) = &direct {
            match direct.build(root, self.library.borrow().as_deref())? {
                Outcome::Built(path) => return read(&path),
                Outcome::Failed => anyhow::bail!("the app does not compile"),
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
        let library = compile(&mut cmd, label, root)?;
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
        let direct = Direct::new(&self.cache, self.key(&self.cache.join("wrapper")).ok()?).ok()?;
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

    /// Everything that selects the compiler's settings besides the sources.
    fn key(&self, wrapper: &Path) -> Result<String> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        // Cargo adds the wrapper itself to its lockfile. Use the app's own.
        let lock = if wrapper.join("application.lock").is_file() {
            "application.lock"
        } else {
            "Cargo.lock"
        };
        for file in ["Cargo.toml", lock, "src/lib.rs", "src/project.txt"] {
            fs::read(wrapper.join(file))
                .unwrap_or_default()
                .hash(&mut hash);
        }
        self.output.hash(&mut hash);
        for name in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"] {
            std::env::var_os(name).hash(&mut hash);
        }
        Ok(format!("{:016x}", hash.finish()))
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

/// Run Cargo and print its messages. A label shows the crates as they finish.
/// Returns the library file of the package in `root`.
fn compile(cmd: &mut Command, label: Option<&str>, root: &Path) -> Result<Option<String>> {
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
        for line in BufReader::new(errors).split(b'\n').map_while(Result::ok) {
            crate::terminal::tool(&String::from_utf8_lossy(&line));
        }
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
    let _ = messages.join();
    ensure!(status.success(), "the app does not compile");
    Ok(library)
}

/// Ask this compiler once per session. Without the capture an app still
/// reloads and reports panics. Only its prints stay silent.
fn captures_output(root: &Path) -> bool {
    let probe = || -> Result<bool> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("probe.rs");
        fs::write(
            &file,
            "#![feature(internal_output_capture)]\n\
             pub fn f(b: std::sync::Arc<std::sync::Mutex<Vec<u8>>>) { std::io::set_output_capture(Some(b)); }\n",
        )?;
        Ok(Command::new("rustc")
            .current_dir(root)
            .env("RUSTC_BOOTSTRAP", GUEST)
            .args(["--crate-name", GUEST, "--crate-type", "lib"])
            .args(["--edition", "2024", "--emit", "metadata", "--out-dir"])
            .arg(dir.path())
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
        guest.output = captures_output(root);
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
        let image = rnkit_vm_engine::Module::compile(&wasm)
            .and_then(|module| module.image())
            .map_err(anyhow::Error::msg)?;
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
        image: Vec<u8>,
        target: Target,
    ) -> Result<()> {
        self.generation += 1;
        let build = stamp.to_string();
        let sequence = self.generation;
        let edit = rnkit_live_protocol::module::ModuleEdit {
            build: build.clone(),
            sequence,
            image,
        };
        let start = std::time::Instant::now();
        let (result, size) = if let super::host::Host::Phone(phone) = host {
            let (mounted, size) = phone.module(edit)?;
            (Some(mounted), size)
        } else {
            let json = if target == Target::Android {
                edit.encode_for_device()
            } else {
                edit.encode()
            }
            .context("VM module exceeds the local transport limit")?;
            let size = json.len();
            (
                host.apply(super::live::Edit {
                    build,
                    sequence,
                    json,
                })?,
                size,
            )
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

/// The names of `rnkit_platform::native`, which this tool does not link.
const NATIVE_MODULE: &str = "rnkit_native";
const NATIVE_TAKE: &str = "$take";

/// What the wrapper adds for a kit that knows its format.
const FORMAT: &str = "
#[unsafe(no_mangle)]
pub extern \"C\" fn __rnkit_bridge() -> u32 {
    guest::BRIDGE as u32
}
";

/// The screens of an app, ready to be signed as an update.
pub struct Update {
    pub image: Vec<u8>,
    /// The format that these screens speak with the app.
    pub bridge: u16,
    /// The native functions of the app that these screens call, as
    /// `src/file.rs:name`. The app that takes the update must have each one
    /// exactly as it is in this source.
    pub natives: Vec<String>,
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
            if name == NATIVE_TAKE {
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
    let wasm = guest.build(root, false)?;
    let module = rnkit_vm_engine::Module::compile(&wasm).map_err(anyhow::Error::msg)?;
    let bridge = if source.kit.names_format() {
        format_of(&module).context("the screens do not say which format they speak")?
    } else {
        4
    };
    let natives = module
        .imports()
        .filter(|(from, name)| *from == NATIVE_MODULE && *name != NATIVE_TAKE)
        .map(|(_, key)| {
            let place = key.rsplit_once('#').map_or(key, |(place, _)| place);
            place
                .split_once('/')
                .map_or(place, |(_, file)| file)
                .to_owned()
        })
        .collect();
    Ok(Update {
        image: module.image().map_err(anyhow::Error::msg)?,
        bridge,
        natives,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
    // next line of versions (0.2.0 after 0.1) and change the line here.
    #[test]
    fn what_the_cli_and_an_app_exchange_is_fixed_within_a_line_of_versions() {
        let line = rnkit_build::release_line(env!("CARGO_PKG_VERSION"));
        assert_eq!(line.as_deref(), Some("0.1"));
        assert_eq!(rnkit_vm_engine::BYTECODE_VERSION, 3);
        assert_eq!(rnkit_live_protocol::VERSION, 1);
        assert_eq!(rnkit_live_protocol::tunnel::HELLO, b"RNK-live-1");
        assert_eq!(rnkit_inspect_protocol::VERSION, 2);
    }
}
