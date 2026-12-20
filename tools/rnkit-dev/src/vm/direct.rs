//! Cargo makes the first build through this command, which records the app
//! and wrapper compiler calls. On a save, compile both as a single cdylib
//! when possible, otherwise replay the original calls.
//!
//! Only edits below `src/` come here. Everything else, and every surprise,
//! goes back through Cargo.
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{BufRead, BufReader, IsTerminal},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    time::UNIX_EPOCH,
};

const FOLDER: &str = "RNKIT_RECORD_FOLDER";
const APP: &str = "RNKIT_RECORD_APP";
const SETTINGS: &str = "RNKIT_RECORD_SETTINGS";
const NEXT: &str = "RNKIT_RECORD_WRAPPER";

#[derive(Serialize, Deserialize)]
struct Call {
    /// The dependencies, features and settings that Cargo resolved.
    key: String,
    program: String,
    args: Vec<String>,
    folder: PathBuf,
    env: BTreeMap<String, String>,
}

/// Cargo describes the package to its macros and build tools here. Registry
/// tokens use the same prefix. Never write one to disk.
fn wanted(name: &str) -> bool {
    let cargo = name.starts_with("CARGO_")
        && !name.contains("TOKEN")
        && !name.starts_with("CARGO_REGISTR")
        && name != "CARGO_MAKEFLAGS";
    // The kit's macros read the last two. They decide what can change later
    // without a compiler.
    cargo
        || matches!(
            name,
            "CARGO"
                | "OUT_DIR"
                | "LD_LIBRARY_PATH"
                | "DYLD_FALLBACK_LIBRARY_PATH"
                | "RUSTC_BOOTSTRAP"
                | "RNKIT_LIVE_ROOT"
                | "RNKIT_LIVE_BUILD"
        )
}

/// The value after `flag`, such as `--crate-name app`.
fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let at = args.iter().position(|arg| arg == flag)?;
    args.get(at + 1).map(String::as_str)
}
/// The value of `-C name=value`.
fn codegen<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .filter(|pair| pair[0] == "-C")
        .find_map(|pair| pair[1].strip_prefix(name)?.strip_prefix('='))
}

/// Cargo drops the prefix that Windows adds to a resolved path.
pub(super) fn same_folder(a: &str, b: &str) -> bool {
    crate::terminal::shown(Path::new(a)) == crate::terminal::shown(Path::new(b))
}

/// Run as `RUSTC_WRAPPER`. Returns None for an ordinary start of the CLI.
pub fn intercept() -> Option<ExitCode> {
    let folder = PathBuf::from(std::env::var_os(FOLDER)?);
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let (program, rest) = args.split_first()?;
    record(&folder, program.to_str(), rest);
    let mut command = match std::env::var_os(NEXT) {
        Some(wrapper) => {
            let mut command = Command::new(wrapper);
            command.arg(program);
            command
        }
        None => Command::new(program),
    };
    for name in [FOLDER, APP, SETTINGS, NEXT, "RUSTC_WRAPPER"] {
        command.env_remove(name);
    }
    Some(match command.args(rest).status() {
        Ok(status) => ExitCode::from(status.code().map_or(1, |code| code.clamp(0, 255) as u8)),
        Err(error) => {
            eprintln!("cannot run rustc: {error}");
            ExitCode::FAILURE
        }
    })
}

/// Cargo can create the first lockfile between starting the build and
/// invoking rustc. Record the lock actually in effect at that invocation.
fn resolved_key(cache: &Path, settings: &str) -> Option<String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let wrapper = cache.join("wrapper");
    // Cargo adds the wrapper to its lockfile. Prefer the app's original.
    let original = wrapper.join("application.lock");
    let lock = if original.is_file() {
        original
    } else {
        wrapper.join("Cargo.lock")
    };
    let mut hash = DefaultHasher::new();
    fs::read(lock).ok()?.hash(&mut hash);
    Some(format!("{settings}-{:016x}", hash.finish()))
}

fn record(folder: &Path, program: Option<&str>, args: &[OsString]) -> Option<()> {
    let args: Vec<String> = args
        .iter()
        .map(|arg| arg.to_str().map(str::to_owned))
        .collect::<Option<_>>()?;
    let name = value(&args, "--crate-name")?;
    let role = if name == super::GUEST {
        "guest"
    } else if same_folder(
        &std::env::var("CARGO_MANIFEST_DIR").ok()?,
        &std::env::var(APP).ok()?,
    ) && value(&args, "--crate-type") == Some("lib")
    {
        "app"
    } else {
        return None;
    };
    // A response file belongs to one call. Cargo uses it for very long ones.
    if args.iter().any(|arg| arg.starts_with('@')) {
        return None;
    }
    let call = Call {
        key: resolved_key(folder.parent()?, &std::env::var(SETTINGS).ok()?)?,
        program: program?.to_owned(),
        args,
        folder: std::env::current_dir().ok()?,
        env: std::env::vars().filter(|(name, _)| wanted(name)).collect(),
    };
    fs::write(
        folder.join(format!("{role}.json")),
        serde_json::to_vec(&call).ok()?,
    )
    .ok()
}

/// Every file that can change the result, with its time and size.
type Inputs = BTreeMap<PathBuf, (u128, u64)>;
fn inputs(folder: &Path, found: &mut Inputs) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let meta = fs::metadata(entry.path())?;
        if meta.is_dir() {
            inputs(&entry.path(), found)?;
        } else {
            let time = meta
                .modified()?
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            found.insert(entry.path(), (time.as_nanos(), meta.len()));
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize, PartialEq)]
pub(super) struct Last {
    key: String,
    inputs: Inputs,
}

pub(super) enum Outcome {
    Built(PathBuf),
    /// The compiler has printed what is wrong with the source. These are
    /// the crates that it looked for and did not find.
    Failed(Vec<String>),
    /// Let Cargo decide.
    Unsure,
}

pub(super) struct Direct {
    folder: PathBuf,
    settings: String,
    key: Option<String>,
}
impl Direct {
    pub fn new(cache: &Path, settings: String) -> Result<Self> {
        let folder = cache.join("calls");
        fs::create_dir_all(&folder)?;
        Ok(Self {
            folder,
            key: resolved_key(cache, &settings),
            settings,
        })
    }
    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
    fn call(&self, role: &str) -> Option<Call> {
        let call: Call =
            serde_json::from_slice(&fs::read(self.file(&format!("{role}.json"))).ok()?).ok()?;
        (call.key == *self.key.as_ref()?).then_some(call)
    }

    /// Let Cargo call rustc through this program.
    pub fn watch(&self, cargo: &mut Command, root: &Path) -> Result<()> {
        // A direct build replaced the output that Cargo remembers. Files with
        // an older time, as after a restored backup, would look unchanged.
        let stale = self.file("direct");
        if stale.exists() {
            if let Some(call) = self.call("app") {
                let _ = fs::remove_dir_all(fingerprint(&call).context("no build folder")?);
            }
            fs::remove_file(stale)?;
        }
        let _ = fs::remove_file(self.file("last.json"));
        if let Some(wrapper) = std::env::var_os("RUSTC_WRAPPER") {
            cargo.env(NEXT, wrapper);
        }
        cargo
            .env("RUSTC_WRAPPER", std::env::current_exe()?)
            .env(FOLDER, &self.folder)
            .env(APP, root)
            .env(SETTINGS, &self.settings);
        Ok(())
    }

    /// The sources that the library of the app was last compiled from, as
    /// the compiler wrote them down beside its output.
    pub fn sources(&self) -> Option<Vec<PathBuf>> {
        let app = self.call("app")?;
        let list = Path::new(value(&app.args, "--out-dir")?).join(format!(
            "{}{}.d",
            value(&app.args, "--crate-name")?,
            codegen(&app.args, "extra-filename")?
        ));
        // After the rule itself, each source stands alone as `path:`.
        Some(
            fs::read_to_string(list)
                .ok()?
                .lines()
                .filter_map(|line| line.strip_suffix(':'))
                .map(|path| app.folder.join(path.replace("\\ ", " ")))
                .collect(),
        )
    }

    fn inputs(&self, root: &Path) -> Option<Last> {
        let key = self.key.clone()?;
        let mut found = Inputs::new();
        inputs(&root.join("src"), &mut found).ok()?;
        Some(Last { key, inputs: found })
    }
    /// Remember which sources the current output came from.
    pub fn built(&self, root: &Path, before: Option<Last>) {
        if let Some(last) = before
            && self.inputs(root).as_ref() == Some(&last)
            && let Ok(text) = serde_json::to_vec(&last)
        {
            let _ = fs::write(self.file("last.json"), text);
        }
    }
    pub fn before(&self, root: &Path) -> Option<Last> {
        self.inputs(root)
    }

    /// `library` is the file that Cargo reported for the app. A different
    /// name means that the written call belongs to other settings.
    pub fn build(&self, root: &Path, library: Option<&str>, session: &Path) -> Result<Outcome> {
        let (Some(app), Some(guest)) = (self.call("app"), self.call("guest")) else {
            return Ok(Outcome::Unsure);
        };
        let (Some(name), Some(output)) = (library_name(&app), output(&guest)) else {
            return Ok(Outcome::Unsure);
        };
        // A build script can read sources that rustc does not know about.
        if library != Some(name.as_str()) || app.env.contains_key("OUT_DIR") {
            return Ok(Outcome::Unsure);
        }
        let before = self.before(root);
        let last = fs::read(self.file("last.json"))
            .ok()
            .and_then(|text| serde_json::from_slice::<Last>(&text).ok());
        // Another session of this app has already compiled this save.
        if before.is_some() && last == before && output.is_file() {
            return Ok(Outcome::Built(output));
        }
        let _ = fs::remove_file(self.file("last.json"));
        fs::write(self.file("direct"), "")?;
        // Keep the same output and dep-info paths as the two original
        // commands. A failed optimization must never diagnose generated code
        // to the user or hide an error in the app.
        if let Some(combined) = app.combined(root, session, &output)
            && matches!(run(&combined, true), Ok(Outcome::Built(_)))
            && output.is_file()
        {
            self.built(root, before);
            return Ok(Outcome::Built(output));
        }
        for call in [app, guest] {
            match run(&call, false)? {
                Outcome::Built(_) => {}
                other => return Ok(other),
            }
        }
        self.built(root, before);
        Ok(Outcome::Built(output))
    }
}

impl Call {
    /// Use the app's crate identity and all Cargo-resolved features. Linking
    /// needs the libraries behind Cargo's metadata-only externs. Restrict the
    /// shortcut to the usual library root and known argument shapes.
    fn combined(&self, root: &Path, session: &Path, output: &Path) -> Option<Self> {
        let input = root.join("src/lib.rs");
        let source = session.join("src/combined.rs");
        let capture = session.join("librnkit_vm_guest.rlib");
        if !source.is_file()
            || !capture.is_file()
            || value(&self.args, "--crate-type")? != "lib"
            || value(&self.args, "--target")? != super::TARGET
            || value(&self.args, "--crate-name")? == super::GUEST
            || output.to_str()?.contains(',')
        {
            return None;
        }
        // Inner attributes and inner doc comments must stay at a crate root.
        let text = fs::read_to_string(&input).ok()?;
        if text.contains("#!") || text.contains("//!") {
            return None;
        }
        let mut args = self.args.clone();
        let input = input.to_str()?;
        let pos = args.iter().position(|arg| arg == input)?;
        args[pos] = source.to_str()?.to_owned();
        let kind = args.iter().position(|a| a == "--crate-type")?;
        args[kind + 1] = "cdylib".into();
        let emit = args
            .iter()
            .position(|a| a == "--emit=dep-info,metadata,link")?;
        args[emit] = format!("--emit=dep-info,link={}", output.to_str()?);
        let mut kit = false;
        for i in 1..args.len() {
            if args[i - 1] != "--extern" {
                continue;
            }
            let (name, path) = args[i].split_once('=')?;
            kit |= name == "rust_native";
            if name == super::GUEST {
                return None;
            }
            if let Some(base) = path.strip_suffix(".rmeta") {
                let lib = format!("{base}.rlib");
                if !Path::new(&lib).is_file() {
                    return None;
                }
                args[i] = format!("{name}={lib}");
            }
        }
        if !kit {
            return None;
        }
        args.extend([
            "--extern".into(),
            format!("{}={}", super::GUEST, capture.to_str()?),
        ]);
        Some(Self {
            key: self.key.clone(),
            program: self.program.clone(),
            args,
            folder: self.folder.clone(),
            env: self.env.clone(),
        })
    }
}

/// `libapp-0123456789abcdef.rlib`
fn library_name(call: &Call) -> Option<String> {
    Some(format!(
        "lib{}{}.rlib",
        value(&call.args, "--crate-name")?,
        codegen(&call.args, "extra-filename")?
    ))
}
fn output(call: &Call) -> Option<PathBuf> {
    let name = format!(
        "{}{}.wasm",
        value(&call.args, "--crate-name")?,
        codegen(&call.args, "extra-filename").unwrap_or_default()
    );
    Some(Path::new(value(&call.args, "--out-dir")?).join(name))
}
/// What Cargo knows about the last build of this package.
fn fingerprint(call: &Call) -> Option<PathBuf> {
    let profile = Path::new(value(&call.args, "--out-dir")?).parent()?;
    let package = call.env.get("CARGO_PKG_NAME")?;
    let hash = codegen(&call.args, "extra-filename")?;
    Some(
        profile
            .join(".fingerprint")
            .join(format!("{package}{hash}")),
    )
}

/// The screens are compiled without the bodies of `#[api]` functions, so what
/// only those bodies use looks unused: an import, a helper. The build of the
/// app itself tells the truth about them. Leave such a warning out for a
/// file that has `#[api]` functions.
fn only_the_app_uses(message: &serde_json::Value, folder: &Path) -> bool {
    let unused = matches!(
        message["code"]["code"].as_str(),
        Some("dead_code" | "unused_imports")
    );
    unused
        && message["spans"].as_array().is_some_and(|spans| {
            spans
                .iter()
                .filter(|span| span["is_primary"] == true)
                .filter_map(|span| span["file_name"].as_str())
                .any(|file| {
                    fs::read_to_string(folder.join(file)).is_ok_and(|text| text.contains("#[api]"))
                })
        })
}

/// Errors about the files of other crates, not about the edited source.
const OUTDATED: [&str; 8] = [
    "E0460", "E0461", "E0462", "E0463", "E0464", "E0514", "E0519", "E0786",
];

fn run(call: &Call, combined: bool) -> Result<Outcome> {
    let started = std::time::Instant::now();
    // Cargo asks for colored messages and removes the color itself.
    let color = std::io::stderr().is_terminal();
    let args = call.args.iter().map(|arg| {
        if color {
            arg.clone()
        } else {
            arg.replace("diagnostic-rendered-ansi,", "")
        }
    });
    let mut child = Command::new(&call.program)
        .args(args)
        .current_dir(&call.folder)
        .envs(&call.env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("cannot run {}", call.program))?;
    let mut messages = Vec::new();
    let mut outdated = false;
    let mut hidden = 0;
    let errors = child.stderr.take().context("missing compiler messages")?;
    for line in BufReader::new(errors).split(b'\n').map_while(Result::ok) {
        let Ok(message) = serde_json::from_slice::<serde_json::Value>(&line) else {
            // Not a diagnostic, such as a crash of the compiler itself.
            messages.push(String::from_utf8_lossy(&line).into_owned());
            continue;
        };
        if let Some(code) = message["code"]["code"].as_str() {
            outdated |= OUTDATED.contains(&code);
        }
        if only_the_app_uses(&message, &call.folder) {
            hidden += 1;
            continue;
        }
        // The count would name warnings that nobody sees.
        if hidden > 0
            && message["code"].is_null()
            && message["message"]
                .as_str()
                .is_some_and(|text| text.ends_with("emitted"))
        {
            continue;
        }
        if let Some(text) = message["rendered"].as_str() {
            messages.push(text.trim_end().to_owned());
        }
    }
    let ok = child.wait()?.success();
    if std::env::var_os("RNKIT_TRACE_WATCH").is_some() {
        eprintln!(
            "Compiled {} in {}ms{}",
            value(&call.args, "--crate-name").unwrap_or_default(),
            started.elapsed().as_millis(),
            if combined && ok {
                " (app and guest)"
            } else if combined {
                " (retry separately)"
            } else {
                ""
            }
        );
    }
    if outdated || (!ok && (combined || messages.is_empty())) {
        return Ok(Outcome::Unsure);
    }
    let mut missing = Vec::new();
    for text in messages {
        missing.extend(text.lines().filter_map(super::missing_crate));
        crate::terminal::tool(&format!("{text}\n"));
    }
    Ok(if ok {
        Outcome::Built(PathBuf::new())
    } else {
        Outcome::Failed(missing)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn args(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }
    #[test]
    fn first_save_matches_the_lock_created_by_cargo_and_rejects_changed_inputs() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path();
        let wrapper = cache.join("wrapper");
        fs::create_dir(&wrapper).unwrap();
        let build = Direct::new(cache, "settings".into()).unwrap();
        assert!(build.key.is_none());
        fs::write(wrapper.join("Cargo.lock"), "first").unwrap();
        let recorded = resolved_key(cache, &build.settings).unwrap();
        let save = Direct::new(cache, "settings".into()).unwrap();
        assert_eq!(save.key.as_ref(), Some(&recorded));
        assert_ne!(resolved_key(cache, "other"), save.key);
        fs::write(wrapper.join("Cargo.lock"), "second").unwrap();
        assert_ne!(resolved_key(cache, "settings"), save.key);
        fs::write(wrapper.join("application.lock"), "first").unwrap();
        assert_eq!(resolved_key(cache, "settings"), save.key);
    }

    #[test]
    fn combined_call_keeps_the_app_identity_and_links_the_actual_libraries() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("example app");
        let session = root.join("target/session");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(session.join("src")).unwrap();
        let input = root.join("src/lib.rs");
        let output = root.join("target/rnkit_vm_guest.wasm");
        fs::write(&input, "mod app; pub use app::app;").unwrap();
        fs::write(session.join("src/combined.rs"), "").unwrap();
        fs::write(session.join("librnkit_vm_guest.rlib"), "").unwrap();
        let library = root.join("target/libkit.rlib");
        let mut args = args(
            "--crate-name example --target wasm32-unknown-unknown --crate-type lib --emit=dep-info,metadata,link --cfg rnkit_vm_guest",
        );
        args.extend([
            input.display().to_string(),
            "--extern".into(),
            format!("rust_native={}", library.with_extension("rmeta").display()),
        ]);
        let call = Call {
            key: "my-settings".into(),
            program: "rustc".into(),
            args,
            folder: root.clone(),
            env: [("CARGO_PKG_NAME".into(), "example".into())].into(),
        };
        let combine = || call.combined(&root, &session, &output);
        assert!(combine().is_none());
        fs::write(&library, "").unwrap();
        let both = combine().unwrap();
        assert_eq!(both.env, call.env);
        assert_eq!(both.folder, call.folder);
        assert_eq!(value(&both.args, "--crate-name"), Some("example"));
        assert_eq!(value(&both.args, "--crate-type"), Some("cdylib"));
        assert_eq!(value(&both.args, "--cfg"), Some("rnkit_vm_guest"));
        assert!(
            both.args
                .contains(&format!("rust_native={}", library.display()))
        );
        assert!(
            both.args
                .contains(&format!("--emit=dep-info,link={}", output.display()))
        );
        assert_eq!(value(&call.args, "--crate-type"), Some("lib"));
        for header in ["#![forbid(unsafe_code)]", "//! My library"] {
            fs::write(&input, header).unwrap();
            assert!(combine().is_none());
        }
    }

    #[test]
    fn a_warning_about_what_only_api_functions_use_is_left_out() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("src")).unwrap();
        fs::write(
            tmp.path().join("src/api.rs"),
            "use std::fs;\n#[api]\nfn read() {}\n",
        )
        .unwrap();
        fs::write(tmp.path().join("src/home.rs"), "use std::fs;\n").unwrap();
        let warning = |code: &str, file: &str| {
            serde_json::json!({
                "code": { "code": code },
                "spans": [{ "is_primary": true, "file_name": file }],
            })
        };
        let hidden = |code, file| only_the_app_uses(&warning(code, file), tmp.path());
        assert!(hidden("unused_imports", "src/api.rs") && hidden("dead_code", "src/api.rs"));
        // A screen file keeps its warnings, and so does every other kind.
        assert!(!hidden("unused_imports", "src/home.rs"));
        assert!(!hidden("unused_variables", "src/api.rs"));
        assert!(!hidden("dead_code", "src/gone.rs"));
    }

    #[test]
    fn recorded_calls_name_their_files_and_never_hold_tokens() {
        let call = Call {
            key: "k".into(),
            program: "rustc".into(),
            args: args(
                "--crate-name app --crate-type lib -C metadata=1 -C extra-filename=-12ab --out-dir /t/release/deps",
            ),
            folder: "/t".into(),
            env: [("CARGO_PKG_NAME".to_owned(), "my-app".to_owned())].into(),
        };
        assert_eq!(library_name(&call).unwrap(), "libapp-12ab.rlib");
        assert_eq!(
            fingerprint(&call).unwrap(),
            Path::new("/t/release/.fingerprint/my-app-12ab")
        );
        let guest = args("--crate-name rnkit_vm_guest --out-dir /t/release/deps");
        assert_eq!(value(&guest, "--crate-name"), Some("rnkit_vm_guest"));
        assert_eq!(codegen(&guest, "extra-filename"), None);
        for name in [
            "CARGO_REGISTRY_TOKEN",
            "CARGO_REGISTRIES_PRIVATE_TOKEN",
            "CARGO_MAKEFLAGS",
            "HOME",
        ] {
            assert!(!wanted(name), "{name}");
        }
        assert!(wanted("CARGO_PKG_VERSION") && wanted("RNKIT_LIVE_BUILD"));
    }
}
