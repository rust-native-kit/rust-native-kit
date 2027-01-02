//! Say what a computer lacks before a build fails with the words of a tool.
use crate::Target;
use anyhow::{Result, ensure};
use std::{
    collections::HashSet,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{LazyLock, Mutex},
};

/// Ask only once in a session: `rnkit dev` builds after each edit.
pub(crate) fn require(root: &Path, target: Target, triples: &[&'static str]) -> Result<()> {
    static FOUND: LazyLock<Mutex<HashSet<(PathBuf, Target)>>> = LazyLock::new(Mutex::default);
    let key = (root.to_owned(), target);
    if FOUND.lock().unwrap().contains(&key) {
        return Ok(());
    }
    let mut missing = triples
        .iter()
        .filter(|triple| !has_target(root, triple))
        .map(|triple| format!("the Rust target {triple}"))
        .collect::<Vec<_>>();
    if target == Target::Web && !starts("wasm-pack") {
        missing.push("wasm-pack".into());
    }
    ensure!(missing.is_empty(), "{}", message(target, &missing));
    FOUND.lock().unwrap().insert(key);
    Ok(())
}

fn message(target: Target, missing: &[String]) -> String {
    let name = target.name();
    format!(
        "this computer lacks {} for {name}. Run `rnkit doctor {name} --install` and try again",
        missing.join(" and ")
    )
}

fn starts(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_or_else(|error| error.kind() != ErrorKind::NotFound, |_| true)
}

/// True also when rustc gives no answer. Cargo then has the better words.
fn has_target(root: &Path, triple: &str) -> bool {
    let output = Command::new("rustc")
        .current_dir(root)
        .args(["--print", "target-libdir", "--target", triple])
        .output();
    match output {
        Ok(found) if found.status.success() => {
            Path::new(String::from_utf8_lossy(&found.stdout).trim()).is_dir()
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_tool_comes_with_the_command_that_installs_it() {
        assert!(!starts("rnkit-has-no-tool-of-this-name"));
        assert!(starts("cargo"));
        assert_eq!(
            message(Target::Web, &["wasm-pack".into()]),
            "this computer lacks wasm-pack for web. Run `rnkit doctor web --install` and try again"
        );
    }

    #[test]
    fn a_target_without_a_standard_library_is_missing() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(!has_target(root, "sparcv9-sun-solaris"));
    }
}
