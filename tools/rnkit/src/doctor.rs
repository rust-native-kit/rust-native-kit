//! Report what a platform needs, in words, with the command that adds it.
//! Nothing is installed without an answer at the terminal or `--install`.
use crate::install::Fix;
use anyhow::{Context, Result, ensure};
use rnkit_build::{GRADLE_VERSION, NDK_VERSION, Project, Target};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    env, fs,
    io::IsTerminal,
    path::{Path, PathBuf},
    process::Command,
};

/// Every platform reloads its app through this target.
const RELOAD: &str = "wasm32-unknown-unknown";

pub(crate) struct Check {
    pub code: &'static str,
    name: String,
    pub ok: bool,
    /// Builds work without an optional part.
    required: bool,
    /// What a person has to do, when no command can do it.
    hint: String,
    fix: Option<Fix>,
}
impl Check {
    pub fn new(code: &'static str, name: impl Into<String>, ok: bool, hint: &str) -> Self {
        Self {
            code,
            name: name.into(),
            ok,
            required: true,
            hint: hint.to_owned(),
            fix: None,
        }
    }
    fn fix(mut self, fix: Option<Fix>) -> Self {
        self.fix = fix;
        self
    }
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }
    fn suggestion(&self) -> String {
        match &self.fix {
            Some(fix) => fix.to_string(),
            None => self.hint.clone(),
        }
    }
    fn json(&self) -> Value {
        json!({"code":self.code,"name":self.name,"available":self.ok,"required":self.required,
            "suggestion":(!self.ok).then(|| self.suggestion())})
    }
}

pub(crate) fn present(binary: &str) -> bool {
    let path = Path::new(binary);
    if path.components().count() > 1 {
        return path.is_file();
    }
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&paths).any(|directory| {
        let path = directory.join(binary);
        path.is_file()
            || (cfg!(windows)
                && ["exe", "cmd", "bat"]
                    .iter()
                    .any(|ext| path.with_extension(ext).is_file()))
    })
}

fn read_tool(
    directory: &Path,
    binary: impl AsRef<std::ffi::OsStr>,
    args: &[&str],
) -> Option<String> {
    let result = Command::new(binary)
        .current_dir(directory)
        .args(args)
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .output()
        .ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

fn installed(directory: &Path, triple: &str) -> bool {
    let Some(path) = read_tool(
        directory,
        "rustc",
        &["--print", "target-libdir", "--target", triple],
    ) else {
        return false;
    };
    fs::read_dir(path).is_ok_and(|mut items| {
        items.any(|item| {
            item.is_ok_and(|file| {
                let name = file.file_name();
                let name = name.to_string_lossy();
                name.starts_with("libcore-") && name.ends_with(".rlib")
            })
        })
    })
}

/// The Rust standard library for each of these targets.
fn rust_targets(directory: &Path, code: &'static str, label: &str, triples: &[&str]) -> Check {
    let missing = triples
        .iter()
        .copied()
        .filter(|triple| !installed(directory, triple))
        .collect::<Vec<_>>();
    let hint = if present("rustc") {
        "Install these targets with the toolchain that provides rustc"
    } else {
        "Install Rust first"
    };
    let shown = if missing.is_empty() {
        triples
    } else {
        &missing
    };
    Check::new(
        code,
        format!("{label} ({})", shown.join(", ")),
        missing.is_empty(),
        hint,
    )
    .fix(Fix::rust_targets(&missing))
}

fn android(directory: &Path, project: Option<&Project>) -> Vec<Check> {
    let home = rnkit_build::android_home();
    let studio =
        "Install Android Studio from https://developer.android.com/studio and open it once";
    let package = |name: &str| {
        home.as_deref()
            .and_then(|home| Fix::android_package(home, name))
    };
    let tools = "In Android Studio open Settings, Android SDK, SDK Tools and install Android SDK Command-line Tools";
    let hint = if home.is_some() { tools } else { studio };
    let ndk = env::var_os("ANDROID_NDK_HOME")
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|p| p.join("ndk").join(NDK_VERSION)));
    let abis = project.map_or(&[rnkit_build::AndroidAbi::Arm64][..], |app| {
        app.config().android.abis()
    });
    let gradle = rnkit_build::gradle_executable(&directory.join("hosts/android"));
    let java = rnkit_build::java_home().map_or_else(
        || PathBuf::from("javac"),
        |home| {
            home.join("bin")
                .join(if cfg!(windows) { "javac.exe" } else { "javac" })
        },
    );
    let version = read_tool(directory, java, &["-version"]).and_then(|text| {
        text.split_whitespace()
            .nth(1)?
            .split('.')
            .next()?
            .parse()
            .ok()
    });
    vec![
        Check::new(
            "ANDROID_SDK",
            "Android SDK 36",
            home.as_ref()
                .is_some_and(|p| p.join("platforms/android-36/android.jar").is_file()),
            hint,
        )
        .fix(package("platforms;android-36")),
        Check::new(
            "ANDROID_NDK",
            format!("Android NDK {NDK_VERSION}"),
            ndk.is_some_and(|p| abis.iter().all(|abi| abi.linker(&p).is_file())),
            hint,
        )
        .fix(package(&format!("ndk;{NDK_VERSION}"))),
        Check::new(
            "ADB",
            "Android platform tools (adb)",
            home.as_ref().is_some_and(|p| {
                p.join("platform-tools")
                    .join(if cfg!(windows) { "adb.exe" } else { "adb" })
                    .is_file()
            }) || present("adb"),
            hint,
        )
        .fix(package("platform-tools")),
        Check::new(
            "JDK",
            match version {
                Some(version) => format!("JDK {version}"),
                None => "JDK 17 or newer".to_owned(),
            },
            version.is_some_and(|version: u32| version >= 17),
            "Install JDK 17, or set JAVA_HOME to it",
        )
        .fix(Fix::jdk()),
        Check::new(
            "GRADLE",
            format!("Gradle {GRADLE_VERSION}"),
            gradle.to_str().is_some_and(present),
            "Put Gradle on PATH or set GRADLE",
        )
        .fix(Some(Fix::Gradle)),
    ]
}

fn xcode(directory: &Path, target: Target, device: bool) -> Check {
    let sdk = match (target, device) {
        (Target::Macos, _) => "macosx",
        (_, true) => "iphoneos",
        _ => "iphonesimulator",
    };
    let version = read_tool(directory, "xcodebuild", &["-version"])
        .and_then(|text| text.lines().next().map(str::to_owned));
    let ready = version.is_some()
        && read_tool(directory, "xcrun", &["--sdk", sdk, "--show-sdk-path"])
            .is_some_and(|path| Path::new(&path).is_dir());
    let hint = if Path::new("/Applications/Xcode.app").is_dir() {
        "Run sudo xcode-select -s /Applications/Xcode.app, then sudo xcodebuild -runFirstLaunch"
    } else {
        "Install Xcode from the App Store and open it once"
    };
    Check::new(
        "XCODE_SDK",
        version.unwrap_or_else(|| "Xcode".to_owned()),
        ready,
        hint,
    )
}

/// Simulators need none of this. A real iPhone needs all of it.
fn iphone(directory: &Path) -> Vec<Check> {
    let mut checks = vec![
        rust_targets(
            directory,
            "IPHONE_TARGET",
            "Rust target for a real iPhone",
            &["aarch64-apple-ios"],
        )
        .optional(),
    ];
    let signing = read_tool(
        directory,
        "security",
        &["find-identity", "-v", "-p", "codesigning"],
    )
    .is_some_and(|list| list.contains("Apple Development") || list.contains("iPhone Developer"));
    checks.push(
        Check::new(
            "IPHONE_SIGNING",
            "Certificate to sign for an iPhone",
            signing,
            "In Xcode open Settings, Accounts, add your Apple account, then Manage Certificates, +, Apple Development",
        )
        .optional(),
    );
    match rnkit_dev::paired_phones() {
        Ok(phones) if phones.is_empty() => checks.push(
            Check::new(
                "IPHONE_PAIRED",
                "Paired iPhone or iPad",
                false,
                "Connect it with a cable, unlock it and tap Trust. Simulators work without one",
            )
            .optional(),
        ),
        Ok(phones) => {
            for phone in phones {
                let name = format!("{} ({}, iOS {})", phone.name, phone.model, phone.version);
                // A phone that is out of reach does not report its mode.
                let off = phone.developer_mode == Some(false);
                checks.push(
                    Check::new(
                        "IPHONE_PAIRED",
                        if off {
                            format!("{name}: Developer Mode is off")
                        } else {
                            name
                        },
                        !off,
                        "On the phone open Settings, Privacy & Security, Developer Mode and turn it on",
                    )
                    .optional(),
                );
            }
        }
        // Older command line tools cannot list phones. Simulators still work.
        Err(_) => {}
    }
    checks
}

fn windows(directory: &Path) -> Vec<Check> {
    let vswhere = env::var_os("ProgramFiles(x86)")
        .map(|p| PathBuf::from(p).join("Microsoft Visual Studio/Installer/vswhere.exe"));
    let msvc = env::var_os("VCToolsInstallDir").is_some()
        || vswhere.is_some_and(|tool| {
            read_tool(
                directory,
                tool,
                &[
                    "-latest",
                    "-products",
                    "*",
                    "-requires",
                    "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                    "-property",
                    "installationPath",
                ],
            )
            .is_some_and(|path| !path.is_empty())
        });
    let dotnet = read_tool(directory, "dotnet", &["--list-sdks"]).is_some_and(|list| {
        list.lines().any(|s| {
            s.split('.')
                .next()
                .and_then(|v| v.parse::<u32>().ok())
                .is_some_and(|v| v >= 8)
        })
    });
    vec![
        Check::new(
            "WINDOWS_HOST",
            "Microsoft C++ build tools and Windows SDK",
            msvc,
            "Install Visual Studio Build Tools with Desktop development with C++",
        )
        .fix(Fix::msvc()),
        Check::new(
            "DOTNET_SDK",
            ".NET SDK 8 or newer",
            dotnet,
            "Install the .NET 8 SDK from https://dotnet.microsoft.com/download",
        )
        .fix(Fix::dotnet()),
    ]
}

fn checks(
    directory: &Path,
    project: Option<&Project>,
    target: Target,
    device: bool,
    triples: &[&str],
) -> Vec<Check> {
    let mut items = vec![
        Check::new(
            "CARGO",
            "Cargo",
            present("cargo"),
            "Install Rust from https://rustup.rs and open a new terminal",
        ),
        rust_targets(directory, "RUST_TARGET", "Rust target", triples),
    ];
    match target {
        Target::Android => items.extend(android(directory, project)),
        Target::Ios => {
            items.push(xcode(directory, target, device));
            items.extend(iphone(directory));
        }
        Target::Macos => items.push(xcode(directory, target, device)),
        Target::Windows => items.extend(windows(directory)),
        Target::Web => items.push(
            Check::new("WASM_PACK", "wasm-pack", present("wasm-pack"), "")
                .fix(Some(Fix::cargo("wasm-pack"))),
        ),
    }
    if target != Target::Web {
        items.push(rust_targets(directory, "HOT_RELOAD", "Hot reload", &[RELOAD]).optional());
    }
    items
}

struct Style(bool);
impl Style {
    fn paint(&self, code: &str, text: &str) -> String {
        if self.0 {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
    fn show(&self, check: &Check) {
        let mark = match (check.ok, check.required) {
            (true, _) => self.paint("32", "✓"),
            (false, true) => self.paint("31", "✗"),
            (false, false) => self.paint("33", "!"),
        };
        println!("  {mark} {}", check.name);
        if !check.ok {
            println!("      {}", self.paint("2", &check.suggestion()));
        }
    }
}

pub(crate) fn label(target: Target) -> &'static str {
    match target {
        Target::Ios => "iOS",
        Target::Android => "Android",
        Target::Macos => "macOS",
        Target::Windows => "Windows",
        Target::Web => "Web",
    }
}

pub(crate) struct Options {
    pub target: Option<Target>,
    pub require_tools: bool,
    pub json: bool,
    pub device: bool,
    pub install: bool,
    /// Look at the app as a store does.
    pub release: bool,
}

pub(crate) fn run(manifest: &Path, options: &Options) -> Result<()> {
    let &Options {
        target,
        require_tools,
        json,
        device,
        install,
        release,
    } = options;
    ensure!(
        !device || target == Some(Target::Ios),
        "--ios-device requires --target ios"
    );
    let global = manifest == Path::new("Cargo.toml") && !Project::is_app(manifest)?;
    let project = (!global).then(|| Project::read(manifest)).transpose()?;
    let all = Target::ALL;
    let selected = target
        .as_ref()
        .map(std::slice::from_ref)
        .unwrap_or_else(|| {
            project
                .as_ref()
                .map_or(&all[..], |app| &app.config().targets)
        });
    let directory = if global {
        env::current_dir()?
    } else {
        manifest
            .canonicalize()?
            .parent()
            .context("missing package directory")?
            .to_owned()
    };
    let style = Style(std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none());
    if !json {
        let rust = read_tool(&directory, "rustc", &["--version"]).unwrap_or_default();
        println!(
            "rnkit {}   {}",
            env!("CARGO_PKG_VERSION"),
            rust.split(" (").next().unwrap_or_default()
        );
    }
    let outdated = project
        .as_ref()
        .map(Project::outdated_hosts)
        .transpose()?
        .unwrap_or_default();
    if !json && !outdated.is_empty() {
        println!(
            "\nThe kit changed native files of this app since they were made. Run rnkit upgrade:"
        );
        for change in &outdated {
            println!("  ! {}", change.path.display());
        }
    }
    let mut rows = vec![];
    let mut ok = true;
    let mut ready_targets = vec![];
    let mut missing = vec![];
    for &t in selected {
        let ota = project
            .as_ref()
            .and_then(|app| app.config().ota.as_ref())
            .filter(|ota| ota.feeds.contains_key(t.name()));
        let settings = project.as_ref().map_or(Ok(()), |app| app.check(t));
        if !json {
            println!("\n{}", style.paint("1", label(t)));
            if let Err(e) = settings.as_ref() {
                anyhow::bail!("{e:#}")
            }
        }
        let elsewhere = t.other_host();
        if let (Some(host), false) = (elsewhere, json) {
            println!("  – Builds on {host}, not on this computer");
            // Only a person who asked for this platform expects it to work here.
            ok &= !(require_tools && target.is_some());
            continue;
        }
        let triples = project.as_ref().map_or_else(
            || vec![t.rust_triple(device)],
            |app| app.rust_targets(t, device),
        );
        let checks = checks(&directory, project.as_ref(), t, device, &triples);
        let ready = elsewhere.is_none() && checks.iter().all(|c| c.ok || !c.required);
        let counted = elsewhere.is_none() || target.is_some();
        ok &= settings.is_ok() && (!require_tools || ready || !counted);
        let store = project
            .as_ref()
            .filter(|_| release)
            .map(|app| crate::release::checks(app, t))
            .unwrap_or_default();
        ok &= store.iter().all(|check| check.ok || !check.required);
        if json {
            let diagnostic=settings.as_ref().err().map(|_|json!({"code":"HOST_INPUTS",
                "file":format!("hosts/{}",t.name()),"suggestion":format!("Run rnkit doctor --target {} for details",t.name())}));
            let mut list: Vec<_> = checks.iter().map(Check::json).collect();
            if let Some(host) = elsewhere {
                list.push(
                    json!({"code":"HOST_SYSTEM","name":"Operating system","available":false,
                    "required":true,"suggestion":format!("Build on {host}")}),
                );
            }
            rows.push(
                json!({"target":t,"rustTarget":triples[0],"rustTargets":triples,"settingsOK":(!global).then_some(settings.is_ok()),
                "diagnostic":diagnostic,"buildsHere":elsewhere.is_none(),"toolsAvailable":ready,"checks":list,
                "release":release.then(|| store.iter().map(Check::json).collect::<Vec<_>>()),
                "ota":ota.map(|c|json!({"appId":c.app_id,"hostApi":c.host_api,"codeVersion":c.code_version}))}),
            );
            continue;
        }
        if project.is_some() {
            println!("  {} App settings", style.paint("32", "✓"));
        }
        if let Some(ota) = ota {
            println!(
                "  {} Signed updates for {} (code {}, host API {})",
                style.paint("32", "✓"),
                ota.app_id,
                ota.code_version,
                ota.host_api
            );
        }
        checks.iter().for_each(|check| style.show(check));
        if release {
            println!("  Release");
            store.iter().for_each(|check| style.show(check));
        }
        if ready {
            ready_targets.push(label(t));
        }
        let fixes: Vec<_> = checks
            .into_iter()
            .filter(|check| !check.ok)
            .filter_map(|check| check.fix)
            .collect();
        if !fixes.is_empty() {
            missing.push((t, fixes));
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"schema":1,"ok":ok,
            "scope":if global {"environment"} else {"project"}, "requireTools":require_tools,"targets":rows}))?
        );
        if !ok {
            return Err(super::Reported.into());
        }
        return Ok(());
    }
    if ready_targets.is_empty() {
        println!("\nNo platform is ready yet.");
    } else {
        println!("\nReady to build: {}", ready_targets.join(", "));
    }
    if offer(&missing, install)? {
        println!("\nInstalled. Open a new terminal if a command is still missing.");
        return run(
            manifest,
            &Options {
                install: false,
                ..*options
            },
        );
    }
    ensure!(
        ok,
        if release {
            "the app is not ready for a release"
        } else {
            "required build tools are missing"
        }
    );
    Ok(())
}

/// Ask once for every platform. People often need only one of them.
fn offer(missing: &[(Target, Vec<Fix>)], install: bool) -> Result<bool> {
    if !install && !rnkit_dev::can_ask() {
        return Ok(false);
    }
    let mut done = BTreeSet::new();
    let mut changed = false;
    for (target, fixes) in missing {
        let fixes: Vec<_> = fixes
            .iter()
            .filter(|fix| !done.contains(&fix.to_string()))
            .collect();
        if fixes.is_empty() {
            continue;
        }
        println!("\nMissing for {}:", label(*target));
        for fix in &fixes {
            println!("  {fix}");
        }
        if !install && !rnkit_dev::confirm("Install now?")? {
            continue;
        }
        for fix in fixes {
            fix.run()?;
            done.insert(fix.to_string());
            changed = true;
        }
    }
    Ok(changed)
}

/// A launch fails late and unclearly without these. Offer them first.
pub(crate) fn prepare(manifest: &Path, target: Target, dev: bool) -> Result<()> {
    let app = Project::read(manifest)?;
    let manifest = manifest.canonicalize()?;
    let directory = manifest.parent().context("missing package directory")?;
    let mut triples = app.rust_targets(target, false);
    if dev && !triples.contains(&RELOAD) {
        triples.push(RELOAD);
    }
    let check = rust_targets(directory, "RUST_TARGET", "Rust target", &triples);
    if check.ok {
        return Ok(());
    }
    println!("{} is not installed.", check.name);
    if let Some(fix) = &check.fix {
        println!("  {fix}");
        if rnkit_dev::confirm("Install now?")? {
            fix.run()?;
        }
    }
    Ok(())
}
