//! The finished Studio and tools. They are downloaded once for each version, so
//! nobody has to compile an editor to draw a level. Studio also gets an icon
//! among the applications.
use super::*;
use sha2::{Digest, Sha256};
use std::{io::Read, process::Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES: &str = "https://github.com/rust-native-kit/rust-native-kit/releases/download";
const PROGRAM: &str = if cfg!(windows) {
    "RNKit Studio/RNKit.Studio.exe"
} else {
    "RNKit Studio.app/Contents/MacOS/RNKit Studio"
};

/// The name of a download for this computer. None when nothing is made for it.
fn archive(what: &str) -> Option<String> {
    let system = match std::env::consts::OS {
        system @ ("macos" | "windows") => system,
        _ => return None,
    };
    let arch = std::env::consts::ARCH;
    Some(format!("rnkit-{what}-{VERSION}-{system}-{arch}.tar.gz"))
}

/// Studio of this version, or the reason why it cannot be had as a download.
pub(super) fn find(home: &Path) -> Result<PathBuf> {
    let name = archive("studio").context("Studio runs on macOS and Windows")?;
    download(&home.join("studio"), &name, PROGRAM)
}

/// A tool of this version such as `rnkit-game-build`.
pub(super) fn tool(home: &Path, name: &str) -> Result<PathBuf> {
    let file = archive("tools").context("there are no finished tools for this system")?;
    let program = format!("bin/{name}{}", std::env::consts::EXE_SUFFIX);
    download(&home.join("finished"), &file, &program)
}

fn download(parent: &Path, name: &str, program: &str) -> Result<PathBuf> {
    unpacked(parent, name, program, |name, to| {
        fetch(&format!("{RELEASES}/v{VERSION}/{name}"), to)
    })
}

fn unpacked(
    parent: &Path,
    name: &str,
    program: &str,
    fetch: impl Fn(&str, &Path) -> Result<()>,
) -> Result<PathBuf> {
    let place = parent.join(VERSION);
    let found = place.join(program);
    if found.is_file() {
        return Ok(found);
    }
    fs::create_dir_all(parent)?;
    // Two commands at once must not write into the same folder.
    let lock = fs::File::create(parent.join("download.lock"))?;
    lock.lock()?;
    if found.is_file() {
        return Ok(found);
    }
    let work = tempfile::Builder::new()
        .prefix("download-")
        .tempdir_in(parent)?;
    let (sum, file) = (work.path().join("sum"), work.path().join("files.tar.gz"));
    // The small file comes first. Without it there is no such release.
    fetch(&format!("{name}.sha256"), &sum)?;
    fetch(name, &file)?;
    let wanted = fs::read_to_string(sum)?;
    ensure!(
        wanted.split_whitespace().next() == Some(checksum(&file)?.as_str()),
        "the download does not match its checksum"
    );
    let out = work.path().join("unpacked");
    fs::create_dir(&out)?;
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(&file)
        .arg("-C")
        .arg(&out)
        .stdin(Stdio::null())
        .status()
        .context("run tar")?;
    ensure!(
        status.success() && out.join(program).is_file(),
        "the download is not complete"
    );
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    fs::rename(out, &place)?;
    Ok(found)
}

fn fetch(url: &str, to: &Path) -> Result<()> {
    let output = Command::new("curl")
        .args(["--fail", "--location", "--proto", "=https"])
        .args(if url.ends_with(".sha256") {
            ["--silent", "--show-error"].as_slice()
        } else {
            ["--progress-bar"].as_slice()
        })
        .args(["--connect-timeout", "15", "--output"])
        .arg(to)
        .arg(url)
        .stderr(if url.ends_with(".sha256") {
            Stdio::piped()
        } else {
            Stdio::inherit()
        })
        .output()
        .context("run curl")?;
    let why = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "{} ({url})", why.trim());
    Ok(())
}

fn checksum(file: &Path) -> Result<String> {
    let mut file = fs::File::open(file)?;
    let (mut hash, mut bytes) = (Sha256::new(), vec![0; 64 * 1024]);
    loop {
        match file.read(&mut bytes)? {
            0 => return Ok(hex::encode(hash.finalize())),
            n => hash.update(&bytes[..n]),
        }
    }
}

/// Put Studio among the applications. A newer version takes the place of the
/// one before, and an app of somebody else with the same name stays.
pub(super) fn register(home: &Path, program: &Path) -> Result<()> {
    let mark = home.join("studio/registered");
    if fs::read_to_string(&mark).is_ok_and(|v| v == VERSION) {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        let app = program
            .ancestors()
            .nth(3)
            .context("Studio outside of an app")?;
        let user = std::env::home_dir().context("no home folder")?;
        place(app, &user.join("Applications"))?;
    }
    #[cfg(windows)]
    {
        // The paths are in the environment, so no character in them can end the text.
        let script = "$ErrorActionPreference='Stop'; \
            $f = Join-Path ([Environment]::GetFolderPath('Programs')) 'RNKit Studio.lnk'; \
            $s = (New-Object -ComObject WScript.Shell).CreateShortcut($f); \
            $s.TargetPath = $env:RNKIT_STUDIO_PROGRAM; \
            $s.WorkingDirectory = [Environment]::GetFolderPath('UserProfile'); $s.Save()";
        let status = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("RNKIT_STUDIO_PROGRAM", program)
            .stdin(Stdio::null())
            .status()
            .context("run PowerShell")?;
        ensure!(status.success(), "the Start menu refused the shortcut");
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = program;
    fs::write(mark, VERSION)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn place(app: &Path, applications: &Path) -> Result<()> {
    let target = applications.join("RNKit Studio.app");
    if target.exists() {
        let info = fs::read_to_string(target.join("Contents/Info.plist")).unwrap_or_default();
        ensure!(
            info.contains("<string>dev.rnkit.studio</string>"),
            "{} belongs to something else",
            target.display()
        );
    }
    fs::create_dir_all(applications)?;
    let work = tempfile::Builder::new()
        .prefix(".rnkit-studio-")
        .tempdir_in(applications)?;
    let copy = work.path().join("new.app");
    let status = Command::new("/usr/bin/ditto")
        .arg(app)
        .arg(&copy)
        .status()
        .context("copy Studio")?;
    ensure!(status.success(), "copying Studio failed ({status})");
    if target.exists() {
        fs::rename(&target, work.path().join("old.app"))?;
    }
    fs::rename(copy, target)?;
    Ok(())
}

/// Open it as a program of its own. It stays when the terminal closes.
pub(super) fn open(program: &Path, args: &[std::ffi::OsString]) -> Result<()> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("RNKIT_CLI", std::env::current_exe()?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut studio = command.spawn().context("open Studio")?;
    // A Studio that cannot start ends at once. Say so here.
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if let Some(status) = studio.try_wait()? {
            ensure!(status.success(), "Studio did not start ({status})");
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use super::*;

    fn release(at: &Path, name: &str) -> Result<()> {
        let program = at.join("files").join(PROGRAM);
        fs::create_dir_all(program.parent().unwrap())?;
        fs::write(program, "studio")?;
        let top = PROGRAM.split('/').next().unwrap();
        let status = Command::new("tar")
            .arg("-czf")
            .arg(at.join(name))
            .arg("-C")
            .arg(at.join("files"))
            .arg(top)
            .status()?;
        ensure!(status.success());
        let sum = checksum(&at.join(name))?;
        fs::write(
            at.join(format!("{name}.sha256")),
            format!("{sum}  {name}\n"),
        )?;
        Ok(())
    }
    #[test]
    fn a_download_is_checked_and_used_once() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let (server, home) = (temp.path().join("server"), temp.path().join("home"));
        fs::create_dir(&server)?;
        let name = archive("studio").unwrap();
        let studio = home.join("studio");
        let fetch = |name: &str, to: &Path| {
            fs::copy(server.join(name), to)?;
            Ok(())
        };
        // No release yet, then a damaged one.
        assert!(unpacked(&studio, &name, PROGRAM, fetch).is_err());
        release(&server, &name)?;
        let good = fs::read(server.join(format!("{name}.sha256")))?;
        fs::write(server.join(format!("{name}.sha256")), "0000")?;
        let error = unpacked(&studio, &name, PROGRAM, fetch).unwrap_err();
        assert!(error.to_string().contains("checksum"), "{error}");
        assert!(!home.join("studio").join(VERSION).exists());

        fs::write(server.join(format!("{name}.sha256")), good)?;
        let program = unpacked(&studio, &name, PROGRAM, fetch)?;
        assert_eq!(fs::read_to_string(&program)?, "studio");
        let again = unpacked(&studio, &name, PROGRAM, |_, _| {
            anyhow::bail!("must not download again")
        })?;
        assert_eq!(again, program);
        // Nothing is left of the attempts.
        assert!(!fs::read_dir(home.join("studio"))?.any(|f| {
            f.is_ok_and(|f| f.file_name().to_string_lossy().starts_with("download-"))
        }));
        Ok(())
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_of_somebody_else_stays() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let make = |dir: PathBuf, id: &str, text: &str| -> Result<PathBuf> {
            fs::create_dir_all(dir.join("Contents"))?;
            let id = format!("<string>{id}</string>");
            fs::write(dir.join("Contents/Info.plist"), id)?;
            fs::write(dir.join("text"), text)?;
            Ok(dir)
        };
        let all = temp.path().join("Applications");
        let there = all.join("RNKit Studio.app");
        let one = make(temp.path().join("one.app"), "dev.rnkit.studio", "one")?;
        let two = make(temp.path().join("two.app"), "dev.rnkit.studio", "two")?;
        place(&one, &all)?;
        place(&two, &all)?;
        assert_eq!(fs::read_to_string(there.join("text"))?, "two");
        assert_eq!(fs::read_dir(&all)?.count(), 1);
        make(there.clone(), "com.example.other", "other")?;
        assert!(place(&one, &all).is_err());
        assert_eq!(fs::read_to_string(there.join("text"))?, "other");
        Ok(())
    }
}
