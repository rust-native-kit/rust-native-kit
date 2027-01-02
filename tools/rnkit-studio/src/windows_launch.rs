//! Build the standard RNKit host next to the Cargo artifacts. Keeping all
//! generated WinUI files there leaves both the SDK and game project clean.
use anyhow::{Context, Result, ensure};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn library(project: &Path, probe: bool) -> Result<PathBuf> {
    let mut build = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    build.current_dir(project).args([
        "build",
        "--locked",
        "--lib",
        "-p",
        "rnkit-studio-host-windows",
        "--message-format=json-render-diagnostics",
    ]);
    if probe {
        build.args(["--features", "rnkit-studio-host-windows/window-check"]);
    }
    if !cfg!(debug_assertions) {
        build.args(["--profile", "play"]);
    }
    let result = build
        .stderr(Stdio::inherit())
        .output()
        .context("build the Studio host with Cargo")?;
    ensure!(
        result.status.success(),
        "Studio host build failed ({})",
        result.status
    );
    // Respect custom target directories, profile directories, and explicit
    // host triples. Never fall back to a DLL from a previous build.
    for line in result.stdout.split(|b| *b == b'\n') {
        let Ok(v) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        if v["reason"] == "compiler-artifact" && v["target"]["name"] == "rnkit_studio_host_windows"
        {
            for file in v["filenames"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str())
            {
                let path = PathBuf::from(file);
                if path.extension().is_some_and(|e| e == "dll") && path.is_file() {
                    return Ok(path);
                }
            }
        }
    }
    anyhow::bail!("Cargo produced no Studio DLL for Windows")
}

/// The .NET build looks at dates, so a file that stays the same is left alone.
fn stage(output: &Path, bytes: &[u8]) -> Result<()> {
    if fs::read(output).ok().as_deref() != Some(bytes) {
        if let Some(dir) = output.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(output, bytes).with_context(|| format!("write {}", output.display()))?;
    }
    Ok(())
}
/// The C# part of the WinUI host. Its package has it in a checkout and in the
/// downloads of Cargo alike.
fn platform(kit: &Path) -> Result<()> {
    let from = Path::new(rnkit_windows::SOURCES);
    let to = kit.join("platforms/windows/rnkit-windows");
    for dir in ["", "src"] {
        let found = fs::read_dir(from.join(dir))
            .with_context(|| format!("read the WinUI host in {}", from.display()))?;
        for file in found {
            let path = file?.path();
            let wanted = path.extension().is_some_and(|e| e == "cs" || e == "xaml");
            if wanted && let Some(name) = path.file_name() {
                stage(&to.join(dir).join(name), &fs::read(&path)?)?;
            }
        }
    }
    Ok(())
}

pub(super) fn build(probe: bool) -> Result<PathBuf> {
    let studio = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = library(studio, probe)?;
    let directory = if probe {
        "rnkit-studio-winui-check"
    } else {
        "rnkit-studio-winui"
    };
    stage_host(&library, probe, directory)
}

fn stage_host(library: &Path, probe: bool, directory: &str) -> Result<PathBuf> {
    let staging = library
        .parent()
        .context("missing host directory")?
        .join(directory);
    let app = staging.join("output");
    let host = staging.join("host");
    fs::create_dir_all(&host)?;
    let lock = fs::File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(staging.join("build.lock"))?;
    lock.lock()?;
    for (name, text) in rnkit_build::WINDOWS_HOST {
        stage(&host.join(name), text.as_bytes())?;
    }
    let (kit, generated) = (staging.join("kit"), staging.join("generated"));
    platform(&kit)?;
    let app_options = include_str!("windows_launch/RnkitApp.g.cs");
    stage(&generated.join("RnkitApp.g.cs"), app_options.as_bytes())?;
    let icon = include_bytes!("../icons/studio.ico");
    stage(&generated.join("rnkit.ico"), icon)?;
    if probe {
        // Only in a checkout, for the check of the window.
        let check = Path::new(env!("CARGO_MANIFEST_DIR")).join("hosts/windows/WindowCheck.cs");
        stage(&host.join("WindowCheck.cs"), &fs::read(check)?)?;
    }
    let status = Command::new("dotnet")
        .current_dir(&host)
        .args([
            "build",
            "App.csproj",
            "--nologo",
            "-c",
            if cfg!(debug_assertions) {
                "Debug"
            } else {
                "Release"
            },
        ])
        .arg(format!("-p:RnkitKit={}", kit.display()))
        .arg(format!("-p:RnkitGenerated={}", generated.display()))
        .arg(format!("-p:RnkitLibrary={}", library.display()))
        .arg("-p:RnkitDirectX=true")
        .arg("-p:AssemblyName=RNKit.Studio")
        .arg("-p:SelfContained=true")
        .arg("-o")
        .arg(&app)
        .status()
        .context("build WinUI with the .NET 8 SDK (dotnet)")?;
    ensure!(status.success(), "WinUI build failed ({status})");
    let exe = app.join("RNKit.Studio.exe");
    ensure!(
        exe.is_file() && app.join("rnkit_host_windows.dll").is_file(),
        "Missing WinUI host files"
    );
    Ok(exe)
}

pub(super) fn check_exit(status: std::process::ExitStatus) -> Result<()> {
    // StudioDesktop checks the window station before WinUI startup.
    ensure!(
        status.code() != Some(77),
        "WinUI requires a signed-in Windows desktop. Run the window there, use --check to verify a project without a window, or use --build-host to build only."
    );
    ensure!(status.success(), "RNKit Studio exited with {status}");
    Ok(())
}

pub(super) fn run(build_only: bool) -> Result<()> {
    launch(build(false)?, build_only)
}

// Only the companion library calls this. The standalone binary compiles
// this module as well when both launch modes share the feature set.
#[cfg(feature = "project-runtime")]
#[allow(dead_code)]
pub(super) fn run_linked(build_only: bool) -> Result<()> {
    let launcher = env::current_exe()?;
    let stem = launcher
        .file_stem()
        .and_then(|s| s.to_str())
        .context("Expected Studio game launcher")?;
    let dll = launcher.with_file_name(format!("{stem}_host.dll"));
    ensure!(dll.is_file(), "Missing linked game host {}", dll.display());
    let exe = stage_host(&dll, false, &format!("{stem}-winui"))?;
    launch(exe, build_only)
}

fn launch(exe: PathBuf, build_only: bool) -> Result<()> {
    if build_only {
        println!("{}", exe.display());
        return Ok(());
    }
    // Keep the caller's working directory and each original argument,
    // including spaces and non-ASCII project paths.
    let status = Command::new(&exe)
        .args(env::args_os().skip(1))
        .status()
        .context("open RNKit Studio")?;
    check_exit(status)
}
