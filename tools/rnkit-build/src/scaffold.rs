//! Create editable app sources exactly once. Building never calls this module.
use super::Target;
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

pub struct Init<'a> {
    pub directory: &'a Path,
    pub name: Option<&'a str>,
    /// The identifier for the stores.
    pub id: Option<&'a str>,
    pub targets: &'a [Target],
    /// None selects packages from Cargo at this tool's exact version.
    pub kit: Option<&'a Path>,
    pub ai: bool,
}

macro_rules! templates {
    ($($file:literal),+ $(,)?) => {
        &[$(($file, include_str!(concat!("../templates/", $file)))),+]
    };
}

pub(crate) fn host(target: Target) -> &'static [(&'static str, &'static str)] {
    match target {
        Target::Macos => templates!("hosts/macos/entry.rs", "hosts/macos/Info.plist"),
        Target::Web => templates!("hosts/web/entry.rs", "hosts/web/index.html"),
        Target::Windows => templates!(
            "hosts/windows/entry.rs",
            "hosts/windows/App.csproj",
            "hosts/windows/App.xaml",
            "hosts/windows/Package.template.xml",
            "hosts/windows/Program.cs"
        ),
        Target::Ios => templates!(
            "hosts/ios/entry.rs",
            "hosts/ios/App.swift",
            "hosts/ios/App.h",
            "hosts/ios/App.xcodeproj/project.pbxproj"
        ),
        Target::Android => templates!(
            "hosts/android/entry.rs",
            "hosts/android/settings.gradle",
            "hosts/android/build.gradle",
            "hosts/android/src/main/AndroidManifest.xml",
            "hosts/android/src/main/res/values/styles.xml",
            "hosts/android/src/main/res/values-night/styles.xml"
        ),
    }
}

fn host_manifest(t: Target, name: &str) -> String {
    let platform = t.name();
    let os = match t {
        Target::Web => r#"all(target_arch = "wasm32", target_os = "unknown")"#.to_owned(),
        _ => format!(r#"target_os = "{platform}""#),
    };
    let kind = match t {
        Target::Macos => "[[bin]]\nname = \"rnkit-host-macos\"",
        Target::Ios => "[lib]\ncrate-type = [\"staticlib\"]",
        _ => "[lib]\ncrate-type = [\"cdylib\"]",
    };
    let extra = match t {
        Target::Web => {
            "wasm-bindgen = \"0.2.130\"\n\n[package.metadata.wasm-pack.profile.release]\nwasm-opt = false\n\n[package.metadata.wasm-pack.profile.custom]\nwasm-opt = false\n"
        }
        Target::Ios => "rnkit-platform.workspace = true\n",
        _ => "",
    };
    format!(
        r#"[package]
name = "rnkit-host-{platform}"
version = "0.1.0"
edition = "2024"
publish = false

{kind}
path = "entry.rs"

[features]
rnkit-dev = ["rust-native-kit/live"]

[target.'cfg({os})'.dependencies]
app = {{ path = "../..", package = "{name}" }}
rust-native-kit.workspace = true
{extra}"#
    )
}

// Keep sibling checkouts portable. An SDK on another Windows drive needs an absolute path.
fn relative_path(root: &Path, kit: &Path) -> PathBuf {
    for (depth, base) in root.ancestors().enumerate() {
        if let Ok(rest) = kit.strip_prefix(base) {
            let mut path = PathBuf::new();
            for _ in 0..depth {
                path.push("..");
            }
            return path.join(rest);
        }
    }
    crate::build::normal_path(kit).into()
}

fn check_name(name: &str) -> Result<()> {
    let reserved = "as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final gen macro override priv try typeof unsized virtual yield test deps examples build incremental rust-native-kit";
    let upper = name.to_ascii_uppercase();
    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name.len() <= 64
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
            && !reserved.split_whitespace().any(|v| v == name)
            && !name.starts_with("rnkit-host-")
            && !matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            && !(upper.len() == 4
                && (upper.starts_with("COM") || upper.starts_with("LPT"))
                && upper.as_bytes()[3].is_ascii_digit()),
        "invalid or reserved package name {name:?}. Start with a letter and use ASCII letters, digits, - or _"
    );
    Ok(())
}

mod add;
pub use add::add_targets;

mod starter;
pub use starter::Starter;

type Sources = Vec<(String, Vec<u8>)>;

/// A template of a host as the app called `name` gets it.
pub(crate) fn render(text: &str, name: &str) -> String {
    text.replace("__MSIX_ID__", &crate::msix::preview_identity(name))
        .replace("__SLUG__", &name.replace('_', "-").to_ascii_lowercase())
        .replace(
            "__PACKAGE__",
            &format!("app_{}", name.replace('-', "_").to_ascii_lowercase()),
        )
        .replace("__NAME__", name)
}

fn host_files(requested: &[Target], name: &str) -> Sources {
    let mut files = Vec::new();
    for &target in requested {
        files.push((
            format!("hosts/{}/Cargo.toml", target.name()),
            host_manifest(target, name).into_bytes(),
        ));
        for &(file, text) in host(target) {
            files.push((file.into(), render(text, name).into_bytes()));
        }
    }
    files
}

fn profile_settings(requested: &[Target]) -> String {
    let mut profiles = String::new();
    // An app takes `rnkit-web-sdk` from git only when it wants it, and Cargo
    // warns about a profile for a package that is not there.
    for t in [Target::Android, Target::Windows] {
        if requested.contains(&t) {
            profiles.push_str(&format!(
                "\n[profile.dev.package.rnkit-{}-sdk]\nincremental = false\ndebug = false\n",
                t.name()
            ));
        }
    }
    if requested.contains(&Target::Web) {
        profiles.push_str(
            "\n[profile.rnkit-web]\ninherits = \"release\"\nlto = \"fat\"\ncodegen-units = 1\n",
        );
    }
    profiles
}

fn check_conflicts(directory: &Path, files: &Sources, extra: &[&str]) -> Result<()> {
    // Detect conflicts before creating even the first source file. Do not follow
    // symlinks inside an existing project, including dangling links.
    let mut conflicts = Vec::new();
    for file in files
        .iter()
        .map(|(path, _)| path.as_str())
        .chain(extra.iter().copied())
    {
        let path = directory.join(file);
        // Rust rejects both a module file and a module directory with
        // the same name. Report the conflict before writing the project.
        if let Some(module) = file.strip_suffix("/mod.rs") {
            let other = directory.join(format!("{module}.rs"));
            match other.symlink_metadata() {
                Ok(_) => conflicts.push(other.display().to_string()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e).with_context(|| other.display().to_string()),
            }
        }
        for p in path.ancestors().take_while(|p| *p != directory) {
            match p.symlink_metadata() {
                Ok(meta) if p == path || !meta.is_dir() => {
                    conflicts.push(p.display().to_string());
                    break;
                }
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(e).with_context(|| p.display().to_string());
                }
                _ => {}
            }
        }
    }
    conflicts.sort();
    conflicts.dedup();
    ensure!(
        conflicts.is_empty(),
        "existing project files would conflict:\n{}",
        conflicts.join("\n")
    );
    Ok(())
}

fn write_files(
    directory: &Path,
    files: Sources,
    finalize: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let mut created = Vec::new();
    let write = || -> Result<()> {
        for (file, contents) in files {
            let path = directory.join(file);
            fs::create_dir_all(path.parent().unwrap())?;
            let mut out = File::create_new(&path).with_context(|| path.display().to_string())?;
            created.push(path);
            out.write_all(&contents)?;
        }
        finalize()
    };
    if let Err(e) = write() {
        for path in created {
            let _ = fs::remove_file(path);
        }
        return Err(e);
    }
    Ok(())
}

fn suggested_target(targets: &[Target], host: &str) -> Option<Target> {
    let first = targets.first().copied()?;
    let local = |target: &Target| target.required_host().is_none_or(|(os, _)| os == host);
    // Preserve an explicit first choice if the OS supports it. Otherwise
    // try the local desktop, then the first usable host in the given order.
    if local(&first) {
        return Some(first);
    }
    targets
        .iter()
        .copied()
        .find(|t| t.name() == host)
        .or_else(|| targets.iter().copied().find(local))
        .or(Some(first))
}

impl super::Project {
    /// Use the same configured target for setup, refreshed guides and CLI hints.
    pub fn first_build(&self) -> Target {
        suggested_target(&self.config().targets, std::env::consts::OS)
            .expect("Project::read requires at least one target")
    }
}

impl Init<'_> {
    /// Target used in starter instructions. Keeps manifest order intact.
    pub fn first_build(&self) -> Result<Target> {
        suggested_target(self.targets, std::env::consts::OS).context("select at least one target")
    }

    pub fn create(&self) -> Result<PathBuf> {
        self.create_with(Starter::default())
    }

    /// Write the selected example and native hosts in one checked operation.
    pub fn create_with(&self, starter: Starter) -> Result<PathBuf> {
        let directory = std::path::absolute(self.directory)?;
        let name = self
            .name
            .or_else(|| directory.file_name()?.to_str())
            .context("specify --name")?;
        check_name(name)?;
        if let Some(id) = self.id {
            crate::identity::check_id(id)?;
        }
        let first = self.first_build()?;
        for (i, t) in self.targets.iter().enumerate() {
            ensure!(
                !self.targets[..i].contains(t),
                "duplicate target {}",
                t.name()
            );
        }
        let kit = self
            .kit
            .map(|source| {
                let path = source
                    .canonicalize()
                    .context("cannot find the SDK checkout. Specify --kit-path")?;
                ensure!(
                    path.join("crates/rust-native-kit/Cargo.toml").is_file(),
                    "expected a Rust Native Kit checkout at {}",
                    path.display()
                );
                Ok::<_, anyhow::Error>(path)
            })
            .transpose()?;
        let mut files = starter.files();
        // Expand placeholders only in the Rust sources, never in bundled assets.
        for (path, bytes) in &mut files {
            if path.ends_with(".rs")
                && let Ok(text) = std::str::from_utf8(bytes)
                && (text.contains("__NAME__") || text.contains("__FIRST__"))
            {
                *bytes = text
                    .replace("__FIRST__", first.name())
                    .replace("__NAME__", name)
                    .into_bytes();
            }
        }
        let settings = starter.manifest(&files)?;
        files.push((
            ".gitignore".into(),
            include_str!("../templates/ignore.txt").into(),
        ));
        let platform_notes = if self.targets.contains(&Target::Ios) {
            " A real iPhone needs Developer Mode and an Apple Development certificate."
        } else {
            ""
        };
        let requirement = first.other_host().map_or_else(String::new, |host| {
            format!("\nBuild the {} target on {host}.\n", first.name())
        });
        files.push((
            "README.md".into(),
            starter
                .guide(include_str!("../templates/guide.md"))
                .replace("__NAME__", name)
                .replace("__FIRST__", first.name())
                .replace("__HOST__", &requirement)
                .replace("__TOOLS__", platform_notes)
                .into_bytes(),
        ));
        if self.ai {
            let guide = crate::assistant::guide(
                &starter
                    .guide(include_str!("../templates/ai.md"))
                    .replace("__NAME__", name),
                first,
            );
            let all = std::iter::once(("AGENTS.md", guide)).chain(crate::assistant::new_files());
            for (path, text) in all {
                // Someone can have such a file before the app exists.
                if !directory.join(path).exists() {
                    files.push((path.into(), text.into_bytes()));
                }
            }
        }
        files.extend(host_files(self.targets, name));
        check_conflicts(&directory, &files, &["Cargo.toml", "Cargo.lock"])?;
        fs::create_dir_all(&directory)?;
        let absolute = directory.canonicalize()?;
        let sdk = kit.as_ref().map(|dir| relative_path(&absolute, dir));
        let dependency = |name: &str| -> Result<String> {
            let Some(sdk) = &sdk else {
                return Ok(format!("{name} = \"={}\"\n", env!("CARGO_PKG_VERSION")));
            };
            let path = sdk.join("crates").join(name);
            let path = path.to_str().context("SDK path must be UTF-8")?;
            // Emit paths that work from a Windows checkout on Unix as well.
            #[cfg(windows)]
            let portable = path.replace('\\', "/");
            #[cfg(windows)]
            let path = portable.as_str();
            Ok(format!(
                "{name} = {{ path = {} }}\n",
                serde_json::to_string(path)?
            ))
        };
        let mut deps = dependency("rust-native-kit")?;
        deps.push_str(&dependency("rnkit-test")?);
        if self.targets.contains(&Target::Ios) {
            deps.push_str(&dependency("rnkit-platform")?);
        }
        let members = self
            .targets
            .iter()
            .map(|t| format!("hosts/{}", t.name()))
            .collect::<Vec<_>>();
        let members = serde_json::to_string(&members)?;
        let profiles = profile_settings(self.targets);
        let mut optimization = String::new();
        // Without a size a Mac window is only as large as its content asks
        // for, which a page that fills the window does not say.
        if starter == Starter::ListTabs {
            optimization.push_str("\n[package.metadata.rnkit.window]\nsize = [440, 520]\n");
        } else if self.targets.contains(&Target::Macos) || self.targets.contains(&Target::Windows) {
            optimization.push_str(
                "\n[package.metadata.rnkit.window]\nsize = [960, 640]\nmin_size = [360, 480]\n",
            );
        }
        if self.targets.contains(&Target::Android) {
            // Android refuses the network to an app that does not ask for
            // it, and almost every app shows a picture or calls a server.
            optimization.push_str("\n[package.metadata.rnkit.permissions]\ninternet = true\n");
            optimization.push_str("\n[package.metadata.rnkit.android]\nshrink = true\n");
        }
        let targets = serde_json::to_string(self.targets)?;
        let id = match self.id {
            Some(id) => format!("id = {}\n", serde_json::to_string(id)?),
            None => "# The identifier for the stores. It cannot change after the first upload.\n# id = \"com.example.app\"\n".into(),
        };
        let manifest = format!(
            r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
publish = false

[package.metadata.rnkit]
targets = {targets}

[package.metadata.rnkit.app]
display_name = "{name}"
{id}build = 1
{settings}{optimization}
[lints.rust]
unexpected_cfgs = {{ level = "warn", check-cfg = ['cfg(rnkit_vm_guest)'] }}

[dependencies]
rust-native-kit.workspace = true

[dev-dependencies]
rnkit-test.workspace = true

[workspace]
members = {members}
default-members = ["."]
resolver = "3"

[workspace.dependencies]
{deps}{profiles}"#
        );
        files.push(("Cargo.toml".into(), manifest.into_bytes()));
        write_files(&directory, files, || Ok(()))?;
        Ok(directory)
    }
}

#[cfg(test)]
mod tests {
    use super::{Target::*, suggested_target};

    #[test]
    fn guide_uses_a_local_build_without_reordering_the_app() {
        let selected = [Macos, Ios, Android, Windows, Web];
        assert_eq!(suggested_target(&selected, "windows"), Some(Windows));
        assert_eq!(suggested_target(&selected, "macos"), Some(Macos));
        assert_eq!(suggested_target(&selected, "linux"), Some(Android));
        assert_eq!(suggested_target(&[Windows, Ios, Web], "macos"), Some(Ios));
        assert_eq!(suggested_target(&[Web, Windows], "windows"), Some(Web));
        assert_eq!(suggested_target(&[Ios], "windows"), Some(Ios));
        assert_eq!(suggested_target(&[], "macos"), None);
    }
}
