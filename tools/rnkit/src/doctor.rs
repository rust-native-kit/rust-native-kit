//! Project checks stay portable. Build-tool presence is reported separately
//! so one workstation can inspect all five hosts. No project build is run.
use anyhow::{Context, Result, ensure};
use rnkit_build::{Project, Target};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn present(binary: &str) -> bool {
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

fn read_tool(directory: &Path, binary: &str, args: &[&str]) -> Option<String> {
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

fn tools(
    directory: &Path,
    project: Option<&Project>,
    target: Target,
    device: bool,
    triples: &[&str],
) -> Vec<Value> {
    let mut items = Vec::new();
    let mut add = |code: &str, ok: bool, hint: &str| {
        items.push(json!({"code":code,"available":ok,"suggestion":if ok {None} else {Some(hint)}}));
    };
    add("CARGO", present("cargo"), "Put Cargo on PATH");
    let missing = triples
        .iter()
        .copied()
        .filter(|triple| !installed(directory, triple))
        .collect::<Vec<_>>();
    add(
        "RUST_TARGET",
        missing.is_empty(),
        &format!("rustup target add {}", missing.join(" ")),
    );
    match target {
        Target::Android => {
            let home = env::var_os("ANDROID_HOME")
                .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
                .map(PathBuf::from);
            let ndk = env::var_os("ANDROID_NDK_HOME")
                .map(PathBuf::from)
                .or_else(|| home.as_ref().map(|p| p.join("ndk/27.1.12297006")));
            add(
                "ANDROID_SDK",
                home.is_some_and(|p| p.join("platforms/android-36/android.jar").is_file()),
                "Set ANDROID_HOME and install the Android 36 platform",
            );
            add(
                "ANDROID_NDK",
                ndk.is_some_and(|p| {
                    project
                        .map_or(&[rnkit_build::AndroidAbi::Arm64][..], |app| {
                            app.config().android.abis()
                        })
                        .iter()
                        .all(|abi| abi.linker(&p).is_file())
                }),
                "Install Android NDK 27.1.12297006 or set ANDROID_NDK_HOME",
            );
            let executable = rnkit_build::gradle_executable(&directory.join("hosts/android"));
            let gradle = executable.to_str().is_some_and(present);
            add(
                "GRADLE",
                gradle,
                "Put Gradle 9.4.1 on PATH, set GRADLE or supply a wrapper",
            );
            let java = env::var_os("JAVA_HOME").map_or_else(
                || present("javac"),
                |p| {
                    Path::new(&p)
                        .join(if cfg!(windows) {
                            "bin/javac.exe"
                        } else {
                            "bin/javac"
                        })
                        .is_file()
                },
            );
            add("JDK", java, "Set JAVA_HOME to a JDK 17 installation");
        }
        Target::Ios | Target::Macos => {
            let sdk = match (target, device) {
                (Target::Macos, _) => "macosx",
                (_, true) => "iphoneos",
                _ => "iphonesimulator",
            };
            add(
                "XCODE_SDK",
                cfg!(target_os = "macos")
                    && present("xcodebuild")
                    && read_tool(directory, "xcrun", &["--sdk", sdk, "--show-sdk-path"])
                        .is_some_and(|path| Path::new(&path).is_dir()),
                "Use a Mac with Xcode and the selected SDK",
            );
        }
        Target::Windows => {
            add(
                "WINDOWS_HOST",
                cfg!(windows),
                "Build WinUI on Windows x64 with MSVC and the Windows SDK",
            );
            add(
                "DOTNET_SDK",
                cfg!(windows)
                    && read_tool(directory, "dotnet", &["--list-sdks"]).is_some_and(|list| {
                        list.lines().any(|s| {
                            s.split('.')
                                .next()
                                .and_then(|v| v.parse::<u32>().ok())
                                .is_some_and(|v| v >= 8)
                        })
                    }),
                "Install .NET 8 Desktop and the .NET SDK",
            );
        }
        Target::Web => add(
            "WASM_PACK",
            present("wasm-pack"),
            "Install wasm-pack and put it on PATH",
        ),
    }
    items
}

pub(crate) fn run(
    manifest: &Path,
    target: Option<Target>,
    require_tools: bool,
    json: bool,
    device: bool,
) -> Result<()> {
    ensure!(
        !device || target == Some(Target::Ios),
        "--ios-device requires --target ios"
    );
    let global = manifest == Path::new("Cargo.toml") && !Project::is_app(manifest)?;
    let project = (!global).then(|| Project::read(manifest)).transpose()?;
    let all = [
        Target::Ios,
        Target::Android,
        Target::Macos,
        Target::Windows,
        Target::Web,
    ];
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
    let mut rows = vec![];
    let mut ok = true;
    for &t in selected {
        let ota = project
            .as_ref()
            .and_then(|app| app.config().ota.as_ref())
            .filter(|ota| ota.feeds.contains_key(t.name()));
        let checked = project.as_ref().map_or(Ok(()), |app| app.check(t));
        if !json {
            if let Err(e) = checked.as_ref() {
                anyhow::bail!("{e:#}")
            }
            if global {
                println!("{}", t.name());
            } else {
                println!("{}: app settings and host inputs OK", t.name());
                if let Some(ota) = ota {
                    println!(
                        "  Signed release updates enabled for {} (code {}, host API {})",
                        ota.app_id, ota.code_version, ota.host_api
                    );
                }
            }
        }
        if !json && !require_tools && !global {
            continue;
        }
        let triples = project.as_ref().map_or_else(
            || vec![t.rust_triple(device)],
            |app| app.rust_targets(t, device),
        );
        let checks = tools(&directory, project.as_ref(), t, device, &triples);
        let ready = checks.iter().all(|c| c["available"] == true);
        let settings = checked.is_ok();
        ok &= settings && (!require_tools || ready);
        if json {
            let diagnostic=checked.err().map(|_|json!({"code":"HOST_INPUTS",
                "file":format!("hosts/{}",t.name()),"suggestion":format!("Run rnkit doctor --target {} for details",t.name())}));
            rows.push(
                json!({"target":t,"rustTarget":triples[0],"rustTargets":triples,"settingsOK":(!global).then_some(settings),
                "diagnostic":diagnostic,"toolsAvailable":ready,"checks":checks,
                "ota":ota.map(|c|json!({"appId":c.app_id,"hostApi":c.host_api,"codeVersion":c.code_version}))}),
            );
        } else {
            for row in checks {
                println!(
                    "  {}  {}",
                    row["code"].as_str().unwrap(),
                    row["suggestion"].as_str().unwrap_or("OK")
                );
            }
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
    }
    ensure!(ok, "required build tools are missing");
    Ok(())
}
