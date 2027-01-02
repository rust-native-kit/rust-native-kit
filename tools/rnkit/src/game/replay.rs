//! One bounded snapshot per test. No renderer or game dependencies in
//! the CLI. The SDK in the game validates and replays the exact bytes.
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Expected {
    name: String,
    value: u64,
}

pub(super) fn expectation(arg: &str) -> Result<Expected, String> {
    let usage = || {
        String::from("Use a counter and a whole number, for example --expect \"Player grounded=1\"")
    };
    let (name, value) = arg.rsplit_once('=').ok_or_else(usage)?;
    let name = name.trim();
    if name.is_empty() || name.len() > 64 || name.chars().any(char::is_control) {
        return Err(usage());
    }
    Ok(Expected {
        name: name.into(),
        value: value.trim().parse().map_err(|_| usage())?,
    })
}

pub(super) struct Options<'a> {
    pub path: &'a Path,
    pub expect: &'a [Expected],
    pub install: bool,
}

pub(super) struct Recording<'a> {
    pub path: PathBuf,
    dir: tempfile::TempDir,
    hz: u64,
    expect: &'a [Expected],
}

fn bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    ensure!(path.is_file(), "{} is not a file", path.display());
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= limit,
        "{} exceeds {limit} bytes",
        path.display()
    );
    Ok(bytes)
}

pub(super) fn source(library: &str) -> String {
    include_str!("project-replay.rs.in").replace("__LIB__", library)
}

fn install(root: &Path, config: &Value) -> Result<()> {
    let name = config["library"]
        .as_str()
        .context("Set library in game.json to your Cargo library name")?;
    let manifest =
        fs::read_to_string(root.join("Cargo.toml"))?.parse::<toml_edit::DocumentMut>()?;
    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name != "_"
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && manifest
                .get("lib")
                .and_then(|v| v.get("name"))
                .and_then(toml_edit::Item::as_str)
                == Some(name),
        "Match game.json library with the [lib] name in Cargo.toml before installing the input check."
    );
    let dir = root.join("tests");
    match fs::create_dir(&dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    ensure!(
        fs::symlink_metadata(&dir)?.is_dir() && dir.canonicalize()? == dir,
        "Choose a tests directory inside the project, without a link."
    );
    let mut file = tempfile::Builder::new()
        .prefix(".rnkit-test-")
        .tempfile_in(&dir)?;
    std::io::Write::write_all(&mut file, source(name).as_bytes())?;
    file.as_file().sync_all()?;
    file.persist_noclobber(dir.join("replay.rs"))
        .map_err(|e| e.error)
        .context("Create tests/replay.rs without overwriting any test")?;
    println!("Added tests/replay.rs for {name}::ProjectScene");
    Ok(())
}

impl<'a> Options<'a> {
    pub fn prepare(self, root: &Path) -> Result<Recording<'a>> {
        let path = root.join(self.path);
        let bytes = bounded(&path, 24 * 1024).with_context(|| {
            format!("Read input script {} from the game folder", path.display())
        })?;
        let doc: Value = serde_json::from_slice(&bytes)
            .with_context(|| format!("Read JSON from {}", path.display()))?;
        let config: Value =
            serde_json::from_slice(&fs::read(root.join("game.json")).context("Read game.json")?)
                .context("Read JSON from game.json")?;
        let hz = config["simulation_hz"]
            .as_u64()
            .filter(|v| matches!(v, 60 | 120))
            .context("Set game.json simulation_hz to 60 or 120")?;
        ensure!(
            doc["hz"].as_u64() == Some(hz),
            "{} has hz {}. Record input at {hz} Hz to match game.json simulation_hz.",
            path.display(),
            doc["hz"]
        );
        let mut unique = BTreeMap::new();
        for e in self.expect {
            ensure!(
                unique.insert(&e.name, e.value).is_none(),
                "Specify only one --expect value for {}",
                e.name
            );
        }
        if !root.join("tests/replay.rs").is_file() {
            ensure!(
                self.install,
                "No tests/replay.rs in {}. If {}::ProjectScene::load() opens your saved scene, add --install-replay to this command to create the missing test.",
                root.display(),
                config["library"].as_str().unwrap_or("your_game")
            );
            install(root, &config)?;
        }
        let dir = tempfile::Builder::new().prefix("rnkit-replay-").tempdir()?;
        fs::write(dir.path().join("input.json"), bytes)?;
        println!("Replaying {} on the saved scene", path.display());
        Ok(Recording {
            path,
            dir,
            hz,
            expect: self.expect,
        })
    }
}

impl Recording<'_> {
    pub fn configure(&self, test: &mut Command) {
        test.env("RNKIT_TEST_REPLAY", self.dir.path()).args([
            "--test",
            "replay",
            "--",
            "--exact",
            "rnkit_input_replay",
            "--include-ignored",
            "--nocapture",
        ]);
    }

    pub fn finish(self) -> Result<()> {
        let bytes=bounded(&self.dir.path().join("result.json"),16*1024)
            .context("No replay result. Check that tests/replay.rs defines rnkit_input_replay and writes the completed run.")?;
        let doc: Value = serde_json::from_slice(&bytes).context("Read game replay result")?;
        let input = &doc["input"];
        let ticks = input["ticks"].as_u64().unwrap_or(0);
        ensure!(
            doc["version"] == 1
                && input["hz"].as_u64() == Some(self.hz)
                && ticks > 0
                && input["error"].is_null(),
            "Invalid replay result. Update tests/replay.rs from the current template."
        );
        let counters: BTreeMap<String, u64> =
            serde_json::from_value(doc["counters"].clone()).context("Read final game counters")?;
        println!(
            "Replayed {ticks} ticks at {} Hz · movement {} · actions {} · secondary {} · resets {} · pointers {}",
            self.hz,
            input["movement_ticks"],
            input["actions"],
            input["secondary"],
            input["resets"],
            input["pointers"]
        );
        for (name, value) in &counters {
            println!("  {name} = {value}");
        }
        let mut failures = Vec::new();
        for e in self.expect {
            match counters.get(&e.name) {
                Some(&value) if value == e.value => {}
                Some(value) => {
                    failures.push(format!("{} expected {}, got {value}", e.name, e.value))
                }
                None => failures.push(format!(
                    "Missing counter {}. Check the spelling or add it in GameScene::counters.",
                    e.name
                )),
            }
        }
        ensure!(
            failures.is_empty(),
            "{} at tick {ticks} in {}",
            failures.join(" · "),
            self.path.display()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_is_independent_of_source_and_an_empty_test_run_fails() -> Result<()> {
        let p = tempfile::tempdir()?;
        let root = p.path();
        let input = Path::new("saved input.json");
        fs::write(
            root.join("game.json"),
            r#"{"simulation_hz":60,"library":"space_game"}"#,
        )?;
        let options = || Options {
            path: input,
            expect: &[],
            install: false,
        };
        fs::write(root.join(input), vec![b' '; 24 * 1024 + 1])?;
        assert!(
            options()
                .prepare(root)
                .err()
                .unwrap()
                .to_string()
                .contains("saved input")
        );
        fs::write(root.join(input), r#"{"hz":120}"#)?;
        assert!(
            options()
                .prepare(root)
                .err()
                .unwrap()
                .to_string()
                .contains("simulation_hz")
        );
        let source = br#"{"version":1,"hz":60,"steps":[{"ticks":1}]}"#;
        fs::write(root.join(input), source)?;
        assert!(
            options()
                .prepare(root)
                .err()
                .unwrap()
                .to_string()
                .contains("space_game")
        );
        fs::create_dir(root.join("tests"))?;
        fs::write(root.join("tests/replay.rs"), "")?;
        let run = options().prepare(root)?;
        fs::write(root.join(input), b"changed")?;
        assert_eq!(fs::read(run.dir.path().join("input.json"))?, source);
        assert!(
            run.finish()
                .unwrap_err()
                .to_string()
                .contains("rnkit_input_replay")
        );
        Ok(())
    }

    #[test]
    fn install_is_confined_to_the_project_and_preserves_the_first_copy() -> Result<()> {
        let p = tempfile::tempdir()?;
        let root = p.path().canonicalize()?;
        let config = serde_json::json!({"library":"my_game"});
        fs::write(root.join("Cargo.toml"), "[lib]\nname=\"my_game\"")?;
        assert!(install(&root, &serde_json::json!({"library":"x; y"})).is_err());
        #[cfg(unix)]
        {
            let other = tempfile::tempdir()?;
            std::os::unix::fs::symlink(other.path(), root.join("tests"))?;
            assert!(install(&root, &config).is_err());
            assert!(!other.path().join("replay.rs").exists());
            fs::remove_file(root.join("tests"))?;
        }
        install(&root, &config)?;
        let target = root.join("tests/replay.rs");
        assert_eq!(fs::read_to_string(&target)?, source("my_game"));
        fs::write(&target, b"edited")?;
        assert!(install(&root, &config).is_err());
        assert_eq!(fs::read(&target)?, b"edited");
        Ok(())
    }
    #[test]
    fn comparisons_use_the_full_counter_and_value() {
        let e = expectation("A=B = 18446744073709551615").unwrap();
        assert_eq!(e.name, "A=B");
        assert_eq!(e.value, u64::MAX);
        for arg in ["=1", "name", "bad=0.5", "bad=-1", "bad\nkey=1"] {
            assert!(expectation(arg).is_err());
        }
    }
}
