//! Select release defaults without discarding project flags. Cargo's
//! encoded environment takes precedence over per-target rustflags.
//! Rust source remapping does not cover native linkers or assets.
use std::{collections::BTreeSet, env, fs, io, path::Path, process::Command};

use crate::extensions::Graph;

fn custom_flags(dir: &Path) -> bool {
    ["config", "config.toml"]
        .iter()
        .any(|file| match fs::read_to_string(dir.join(file)) {
            Ok(s) => s.contains("rustflags") || s.contains("include"),
            Err(e) => e.kind() != io::ErrorKind::NotFound,
        })
}

fn configured(cwd: &Path, triple: &str) -> bool {
    let target = format!(
        "CARGO_TARGET_{}_RUSTFLAGS",
        triple.replace('-', "_").to_uppercase()
    );
    let home = env::var_os("CARGO_HOME")
        .map(|d| cwd.join(d))
        .or_else(|| env::home_dir().map(|d| d.join(".cargo")));
    env::var_os("CARGO_BUILD_RUSTFLAGS").is_some()
        || env::var_os(target).is_some()
        || home.is_some_and(|d| custom_flags(&d))
        || cwd.ancestors().any(|d| custom_flags(&d.join(".cargo")))
}

fn flags<'a>(
    root: &Path,
    manifests: impl Iterator<Item = &'a Path>,
    tools: impl Iterator<Item = &'a Path>,
) -> Option<String> {
    let mut prefixes = BTreeSet::new();
    // Rust can expand std call sites to absolute rust-src paths. These
    // are not packages in Cargo metadata.
    for dir in tools.filter(|p| p.is_absolute() && p.file_name().is_some()) {
        let s = dir.to_str()?;
        if s.contains(['\x1f', '\n', '\r']) {
            return None;
        }
        prefixes.insert((s.len(), s));
    }
    for file in manifests {
        let dir = file.parent()?;
        // Keep the package name in diagnostics. Share one mapping across
        // crates from a registry or an SDK directory.
        let source = if dir.starts_with(root) {
            root
        } else {
            dir.parent()
                .filter(|d| d.file_name().is_some())
                .unwrap_or(dir)
        };
        let from = source.to_str()?;
        if from.contains(['\x1f', '\n', '\r']) || !source.is_absolute() {
            return None;
        }
        // rustc uses the last matching prefix. Put the most specific last.
        prefixes.insert((from.len(), from));
    }
    Some(
        prefixes
            .into_iter()
            .map(|(_, p)| format!("--remap-path-prefix={p}=."))
            .collect::<Vec<_>>()
            .join("\x1f"),
    )
}

fn combine(triple: &str, mappings: &str, previous: &str) -> String {
    // Build all target crates with the same CRT setting. A machine with
    // Visual Studio installed can otherwise hide an undeclared dependency
    // on VCRUNTIME140.dll in the app's Rust DLL.
    let crt = if triple.ends_with("-windows-msvc") && !previous.contains("crt-static") {
        "-Ctarget-feature=+crt-static"
    } else {
        ""
    };
    [crt, mappings, previous]
        .into_iter()
        .filter(|flag| !flag.is_empty())
        .collect::<Vec<_>>()
        .join("\x1f")
}

pub(crate) fn apply(cmd: &mut Command, root: &Path, graph: &Graph, triple: &str) {
    let cwd = cmd.get_current_dir().unwrap_or(root);
    let tools = [
        env::home_dir(),
        env::var_os("RUSTUP_HOME").map(std::path::PathBuf::from),
    ];
    let Some(mappings) = flags(
        root,
        graph.manifests(),
        tools.iter().flatten().map(|p| p.as_path()),
    ) else {
        eprintln!("Skipping path remapping because a source directory cannot be encoded");
        return;
    };
    let previous = if let Some(value) = env::var_os("CARGO_ENCODED_RUSTFLAGS") {
        value.into_string().ok()
    } else if let Some(value) = env::var_os("RUSTFLAGS") {
        value.into_string().ok().map(|s| {
            s.split(' ')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\x1f")
        })
    } else if configured(cwd, triple) {
        None
    } else {
        Some(String::new())
    };
    let Some(previous) = previous else {
        eprintln!("Keeping custom Cargo flags. Check release paths and runtime dependencies.");
        return;
    };
    // Give explicit remappings supplied by the app precedence.
    let combined = combine(triple, &mappings, &previous);
    if cfg!(windows) && combined.encode_utf16().count() > 30_000 {
        eprintln!("Skipping automatic release flags because they exceed the environment limit");
        return;
    }
    cmd.env("CARGO_ENCODED_RUSTFLAGS", combined);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_release_links_the_crt_unless_the_application_chooses() {
        let pc = "x86_64-pc-windows-msvc";
        assert_eq!(
            combine(pc, "maps", "--cfg=app"),
            "-Ctarget-feature=+crt-static\x1fmaps\x1f--cfg=app"
        );
        assert_eq!(
            combine(pc, "", "-C\x1ftarget-feature=-crt-static"),
            "-C\x1ftarget-feature=-crt-static"
        );
        assert_eq!(combine("aarch64-apple-darwin", "maps", ""), "maps");
        assert_eq!(
            combine("aarch64-linux-android", "maps", "--cfg=app"),
            "maps\x1f--cfg=app"
        );
    }

    #[test]
    fn compresses_sibling_prefixes_without_splitting_spaces() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("SDK and app");
        let inputs = [
            temp.path().join("one/Cargo.toml"),
            temp.path().join("two/Cargo.toml"),
            root.join("hosts/android/Cargo.toml"),
            root.join("Cargo.toml"),
        ];
        let flags = flags(
            &root,
            inputs.iter().map(|p| p.as_path()),
            std::iter::empty(),
        )
        .unwrap();
        assert_eq!(
            flags,
            format!(
                "--remap-path-prefix={}=.\x1f--remap-path-prefix={}=.",
                temp.path().display(),
                root.display()
            )
        );
    }

    #[test]
    fn does_not_replace_configuration_from_an_app() {
        let temp = tempfile::tempdir().unwrap();
        let config = temp.path().join("config.toml");
        fs::write(&config, "[patch.crates-io]\n").unwrap();
        assert!(!custom_flags(temp.path()));
        fs::write(&config, "[build]\nrustflags = '--cfg my_app'").unwrap();
        assert!(custom_flags(temp.path()));
        fs::write(config, "include = ['target.toml']").unwrap();
        assert!(custom_flags(temp.path()));
    }

    #[test]
    fn cannot_inject_rustc_arguments_from_paths() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("x\x1f--cfg=hidden/p/Cargo.toml");
        assert!(
            flags(
                temp.path().join("app").as_path(),
                std::iter::once(path.as_path()),
                std::iter::empty()
            )
            .is_none()
        );
    }
}
