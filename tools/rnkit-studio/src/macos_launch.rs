//! Starting a bare Cargo executable can leave the AppKit window without a
//! key window. Copy it into a local .app and run it from there, including in
//! the opt-in keyboard workflow. Never re-sign the Cargo executable.
use anyhow::{Context, Result, ensure};
use std::{
    env,
    ffi::OsString,
    fs,
    io::Write,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

fn packaged(exe: &Path) -> bool {
    exe.parent().is_some_and(|parent| {
        parent.ends_with("Contents/MacOS")
            && parent
                .parent()
                .and_then(Path::parent)
                .is_some_and(|bundle| bundle.extension().is_some_and(|ext| ext == "app"))
    })
}

/// Whether this is the program of an app, and not the one that Cargo built.
#[allow(dead_code)]
pub(super) fn in_app() -> bool {
    env::current_exe().is_ok_and(|exe| packaged(&exe))
}

fn bundle(exe: &Path, check: bool) -> Result<PathBuf> {
    let output = exe
        .parent()
        .context("Missing Studio output directory")?
        .join(match exe.file_stem().and_then(|s| s.to_str()) {
            Some(stem) if stem.starts_with("rnkit_studio_link_") => format!("{stem}-macos"),
            _ => "rnkit-studio-macos".to_owned(),
        });
    fs::create_dir_all(&output)?;
    let (name, id) = if check {
        ("RNKit Studio Check", "dev.rnkit.studio.check")
    } else {
        ("RNKit Studio", "dev.rnkit.studio")
    };
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(output.join("build.lock"))?;
    lock.lock()?;
    let application = output.join(format!("{name}.app"));
    let contents = application.join("Contents");
    let target = contents.join("MacOS").join(name);
    let info = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>{name}</string>
  <key>CFBundleIdentifier</key><string>{id}</string>
  <key>CFBundleName</key><string>{name}</string>
  <key>CFBundleVersion</key><string>{}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>studio</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
"#,
        env!("CARGO_PKG_VERSION")
    );
    // The stamp is written only after successful signing. Never update an
    // executable in place while another process has it mapped.
    let metadata = exe.metadata()?;
    let identity = format!(
        "{} {:?} {}",
        exe.display(),
        metadata.modified()?,
        metadata.len()
    );
    let stamp = output.join(format!("{id}.source"));
    let plist = contents.join("Info.plist");
    if target.is_file()
        && fs::read_to_string(&stamp).as_deref().ok() == Some(identity.as_str())
        && fs::read_to_string(&plist).as_deref().ok() == Some(info.as_str())
    {
        return Ok(application);
    }
    let scratch = tempfile::tempdir_in(&output)?;
    let built = scratch.path().join(format!("{name}.app"));
    let sub = built.join("Contents/MacOS");
    fs::create_dir_all(&sub)?;
    fs::copy(exe, sub.join(name))?;
    fs::write(built.join("Contents/Info.plist"), info)?;
    let resources = built.join("Contents/Resources");
    fs::create_dir(&resources)?;
    let icon = include_bytes!("../icons/studio.icns");
    fs::write(resources.join("studio.icns"), icon)?;
    let status = Command::new("/usr/bin/codesign")
        .args(["--force", "--sign", "-"])
        .arg(&built)
        .status()
        .context("sign the local Studio bundle")?;
    ensure!(status.success(), "Local Studio signing failed ({status})");
    let previous = scratch.path().join("previous.app");
    if application.exists() {
        ensure!(
            stamp.is_file() && !application.is_symlink(),
            "Refusing to replace an unrelated application in {}",
            application.display()
        );
        fs::rename(&application, &previous)?;
    }
    if let Err(err) = fs::rename(&built, &application) {
        if previous.exists() {
            fs::rename(&previous, &application)?;
        }
        return Err(err.into());
    }
    fs::write(stamp, identity)?;
    Ok(application)
}

/// Studio writes to a file and this process copies it to the terminal. If the
/// terminal closes, a pipe or tty would fail and `eprintln!` in a project would
/// panic inside an editor that still holds unsaved work.
struct Relay {
    writer: fs::File,
    reader: fs::File,
    path: PathBuf,
}
impl Relay {
    fn new(path: PathBuf) -> Result<Self> {
        Ok(Self {
            writer: fs::File::create(&path)?,
            reader: fs::File::open(&path)?,
            path,
        })
    }
    fn forward(&mut self, to: &mut impl Write) -> Result<()> {
        std::io::copy(&mut self.reader, to)?;
        Ok(to.flush()?)
    }
    fn text(&self) -> Result<String> {
        Ok(String::from_utf8_lossy(&fs::read(&self.path)?).into_owned())
    }
}

/// The parent waits for its own child and reports how it ended. Project changes are made only inside the final app process.
pub(super) fn run(
    check: bool,
    build_only: bool,
    args: Vec<OsString>,
    start: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let exe = env::current_exe()?;
    if packaged(&exe) {
        if build_only {
            println!("{}", exe.ancestors().nth(3).unwrap().display());
            return Ok(());
        }
        start()?;
        if check {
            println!("RNKIT_WINDOW_CHECK_COMPLETED");
        }
        return Ok(());
    }
    let application = bundle(&exe, check)?;
    if build_only {
        println!("{}", application.display());
        return Ok(());
    }
    // Run the program inside the bundle instead of asking Launch Services. A
    // child keeps the terminal's file access. As a separate application every
    // rebuild would wait for a new permission before it can read a project in
    // Desktop or Documents, without showing a window. Its own process group
    // keeps Ctrl+C in the terminal from ending an editor with unsaved work.
    let name = application.file_stem().context("Studio bundle name")?;
    let logs = tempfile::tempdir()?;
    let mut out = Relay::new(logs.path().join("stdout"))?;
    let mut err = Relay::new(logs.path().join("stderr"))?;
    let mut studio = Command::new(application.join("Contents/MacOS").join(name))
        .args(args)
        .stdin(Stdio::null())
        .stdout(out.writer.try_clone()?)
        .stderr(err.writer.try_clone()?)
        .process_group(0)
        .spawn()
        .context("open Studio")?;
    let status = loop {
        let status = studio.try_wait()?;
        out.forward(&mut std::io::stdout())?;
        err.forward(&mut std::io::stderr())?;
        if let Some(status) = status {
            break status;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    ensure!(status.success(), "Studio exited with {status}");
    if check {
        let (out, err) = (out.text()?, err.text()?);
        ensure!(
            !err.lines()
                .any(|s| s.starts_with("Error: ") || s.contains(" panicked at ")),
            "Studio reported an error"
        );
        ensure!(
            out.lines().any(|s| s == "RNKIT_WINDOW_CHECK_COMPLETED"),
            "Studio window check did not finish"
        );
    }
    Ok(())
}

#[test]
fn recognize_only_a_native_app_executable() {
    assert!(packaged(Path::new("/t/Studio.app/Contents/MacOS/Studio")));
    assert!(!packaged(Path::new("/t/debug/rnkit-studio")));
    assert!(!packaged(Path::new("/t/other/Contents/MacOS/Studio")));
}

#[test]
fn output_arrives_once_and_in_pieces_even_after_the_file_is_gone() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut relay = Relay::new(dir.path().join("log"))?;
    let mut child = relay.writer.try_clone()?;
    let mut seen = Vec::new();
    child.write_all(b"one ")?;
    relay.forward(&mut seen)?;
    relay.forward(&mut seen)?;
    child.write_all(b"two")?;
    relay.forward(&mut seen)?;
    assert_eq!(seen, b"one two");
    assert_eq!(relay.text()?, "one two");
    drop((relay, dir));
    child.write_all(b"still open")?;
    Ok(())
}
