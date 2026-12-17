//! Commands that add a missing build tool. Each one is shown in full before
//! a person agrees to it.
use anyhow::{Context, Result, bail, ensure};
use rnkit_build::GRADLE_VERSION;
use sha2::{Digest, Sha256};
use std::{
    fmt, fs,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

/// Published by Gradle at the address below with `.sha256` added.
const GRADLE_SHA256: &str = "2ab2958f2a1e51120c326cad6f385153bb11ee93b3c216c5fccebfdfbb7ec6cb";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fix {
    Run(Vec<String>),
    Gradle,
}
impl fmt::Display for Fix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(words) => {
                for (i, word) in words.iter().enumerate() {
                    if i > 0 {
                        f.write_str(" ")?;
                    }
                    if word.contains([' ', ';']) {
                        write!(f, "\"{word}\"")?;
                    } else {
                        f.write_str(word)?;
                    }
                }
                Ok(())
            }
            Self::Gradle => write!(f, "Download Gradle {GRADLE_VERSION} from {}", gradle_url()),
        }
    }
}

fn gradle_url() -> String {
    format!("https://services.gradle.org/distributions/gradle-{GRADLE_VERSION}-bin.zip")
}

fn words(list: &[&str]) -> Fix {
    Fix::Run(list.iter().map(|&word| word.to_owned()).collect())
}

impl Fix {
    pub fn rust_targets(missing: &[&str]) -> Option<Self> {
        if missing.is_empty() || !crate::doctor::present("rustup") {
            return None;
        }
        Some(words(&[&["rustup", "target", "add"], missing].concat()))
    }
    pub fn cargo(package: &str) -> Self {
        words(&["cargo", "install", "--locked", package])
    }
    pub fn android_package(home: &Path, name: &str) -> Option<Self> {
        let tool = home
            .join("cmdline-tools/latest/bin")
            .join(if cfg!(windows) {
                "sdkmanager.bat"
            } else {
                "sdkmanager"
            });
        tool.is_file()
            .then(|| words(&[&tool.to_string_lossy(), "--install", name]))
    }
    pub fn jdk() -> Option<Self> {
        if cfg!(windows) {
            winget("Microsoft.OpenJDK.17")
        } else {
            (cfg!(target_os = "macos") && crate::doctor::present("brew"))
                .then(|| words(&["brew", "install", "openjdk@17"]))
        }
    }
    pub fn dotnet() -> Option<Self> {
        winget("Microsoft.DotNet.SDK.8")
    }
    pub fn msvc() -> Option<Self> {
        let Some(Self::Run(mut command)) = winget("Microsoft.VisualStudio.2022.BuildTools") else {
            return None;
        };
        command.push("--override".into());
        command.push(
            "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
                .into(),
        );
        Some(Self::Run(command))
    }

    pub fn run(&self) -> Result<()> {
        println!("\n{self}");
        match self {
            Self::Run(words) => {
                let (tool, args) = words.split_first().context("empty command")?;
                let mut command = Command::new(tool);
                command.args(args);
                // sdkmanager is a Java program.
                rnkit_build::android_environment(&mut command);
                let status = command
                    .status()
                    .with_context(|| format!("cannot run {tool}"))?;
                ensure!(status.success(), "{tool} failed ({status})");
                Ok(())
            }
            Self::Gradle => gradle(),
        }
    }
}

fn winget(id: &str) -> Option<Fix> {
    (cfg!(windows) && crate::doctor::present("winget"))
        .then(|| words(&["winget", "install", "--exact", "--id", id]))
}

/// Unpack next to the distributions of project wrappers, where the build
/// already looks for this exact version.
fn gradle() -> Result<()> {
    let parent = rnkit_build::gradle_distributions().context("no home folder")?;
    fs::create_dir_all(&parent)?;
    let work = tempfile::Builder::new()
        .prefix("download-")
        .tempdir_in(&parent)?;
    let archive = work.path().join("gradle.zip");
    let status = Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--progress-bar",
        ])
        .arg("--output")
        .arg(&archive)
        .arg(gradle_url())
        .status()
        .context("cannot run curl")?;
    ensure!(status.success(), "downloading Gradle failed ({status})");
    let mut hash = Sha256::new();
    let mut file = fs::File::open(&archive)?;
    let mut bytes = [0; 64 * 1024];
    loop {
        let n = file.read(&mut bytes)?;
        if n == 0 {
            break;
        }
        hash.update(&bytes[..n]);
    }
    ensure!(
        hex::encode(hash.finalize()) == GRADLE_SHA256,
        "the download does not match the checksum of Gradle {GRADLE_VERSION}"
    );
    let unpacked = work.path().join("unpacked");
    fs::create_dir(&unpacked)?;
    // The tar of macOS and Windows also reads zip files.
    let mut unpack = if cfg!(target_os = "linux") {
        let mut command = Command::new("unzip");
        command.arg("-q").arg(&archive).arg("-d").arg(&unpacked);
        command
    } else {
        let mut command = Command::new("tar");
        command.arg("-xf").arg(&archive).arg("-C").arg(&unpacked);
        command
    };
    let status = unpack
        .stdin(Stdio::null())
        .status()
        .context("cannot unpack Gradle")?;
    ensure!(status.success(), "unpacking Gradle failed ({status})");
    let destination = parent.join("rnkit");
    if destination.exists() {
        bail!(
            "{} already exists. Remove it and try again",
            destination.display()
        );
    }
    // The build ignores a folder without this mark of a complete download.
    fs::write(
        unpacked.join(format!("gradle-{GRADLE_VERSION}-bin.zip.ok")),
        "",
    )?;
    fs::rename(unpacked, &destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shown_command_can_be_pasted_into_a_shell() {
        assert_eq!(
            words(&["sdkmanager", "--install", "ndk;27.1"]).to_string(),
            "sdkmanager --install \"ndk;27.1\""
        );
        assert_eq!(
            Fix::cargo("wasm-pack").to_string(),
            "cargo install --locked wasm-pack"
        );
    }
}
