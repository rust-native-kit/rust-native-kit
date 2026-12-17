//! Automatic hot reload. Keep one watcher and one dev session
//! across VM changes and native builds.
use super::{Launch, Target};
use anyhow::{Context, Result, ensure};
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
            let ours = env!("CARGO_PKG_VERSION");
            let text = fs::read_to_string(&lock).unwrap_or_default();
            let theirs = locked_version(&text, "rust-native-kit").unwrap_or(ours);
            ensure!(
                theirs == ours,
                "this app uses rust-native-kit {theirs} and rnkit is {ours}. Use the same version of both"
            );
            Kit::Registry(ours.to_owned())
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
rnkit-vm-bridge = {}
[profile.release]
opt-level = 1
incremental = true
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
            source.kit.dependency("vm/bridge")?,
            serde_json::to_string(&source.package)?,
        );
        let config = if self.production {
            let (head, _) = config.split_once("[profile.release]").unwrap();
            format!("{head}[profile.release]\nopt-level = 3\ncodegen-units = 1\n")
        } else {
            config
        };
        fs::write(self.dir.path().join("Cargo.toml"), config)?;
        if source.lock.is_file() {
            fs::copy(&source.lock, self.dir.path().join("Cargo.lock"))?;
        }
        Ok(())
    }

    fn build(&self, root: &Path) -> Result<Vec<u8>> {
        // Share one artifact across sessions instead of accumulating one
        // cdylib per process. Hold the lock through the final read.
        fs::create_dir_all(&self.cache)?;
        let guard = fs::File::create(self.cache.join(".rnkit-guest.lock"))?;
        guard.lock()?;
        // Give Cargo a stable source path. Concurrent phone and browser
        // previews now reuse the same guest when their inputs match.
        let wrapper = self.cache.join("wrapper");
        fs::create_dir_all(wrapper.join("src"))?;
        for file in ["Cargo.toml", "src/lib.rs"] {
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
        ensure!(compile(&mut cmd, label)?, "guest build failed");
        let wasm = self
            .cache
            .join(TARGET)
            .join("release")
            .join("rnkit_vm_guest.wasm");
        ensure!(
            fs::metadata(&wasm)?.len() <= MAX_WASM as u64,
            "guest exceeds 16 MiB"
        );
        let bytes = fs::read(wasm)?;
        ensure!(
            !bytes.is_empty() && bytes.len() <= MAX_WASM,
            "invalid guest size"
        );
        Ok(bytes)
    }
}

const GUEST: &str = "rnkit_vm_guest";

/// Run Cargo and print its messages. A label shows the crates as they finish.
fn compile(cmd: &mut Command, label: Option<&str>) -> Result<bool> {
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
    let artifacts = child.stdout.take().context("missing cargo output")?;
    for line in BufReader::new(artifacts).split(b'\n').map_while(Result::ok) {
        let Some(progress) = &mut progress else {
            continue;
        };
        let Ok(message) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if message["reason"] == "compiler-artifact" {
            done += 1;
            let name = message["target"]["name"].as_str().unwrap_or_default();
            progress.update(&format!("{done} crates  {name}"));
        }
    }
    let status = child.wait()?;
    let _ = messages.join();
    Ok(status.success())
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
    pub fn build(&self, root: &Path) -> Result<Vec<u8>> {
        let started = std::time::Instant::now();
        let wasm = self.guest.build(root)?;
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

/// Build a signed-update candidate without the development channel or macros.
pub fn release_image(manifest: &Path, features: &[String]) -> Result<Vec<u8>> {
    let manifest = manifest.canonicalize()?;
    let root = manifest.parent().context("missing app directory")?;
    let source = Source::read(&manifest)?;
    let mut guest = Guest::new(root)?;
    guest.production = true;
    guest.cache = root.join("target/rnkit/ota/build");
    guest.configure(root, &source, features)?;
    let wasm = guest.build(root)?;
    rnkit_vm_engine::Module::compile(&wasm)
        .and_then(|m| m.image())
        .map_err(anyhow::Error::msg)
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
}
