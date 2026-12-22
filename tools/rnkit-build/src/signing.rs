//! Artifacts that a store or another computer accepts. Keys stay where the
//! system keeps them, and passwords only come from the environment.
use crate::{Project, emit::escape, permissions};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Where a signed iOS app goes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Distribution {
    #[default]
    AppStore,
    AdHoc,
    Enterprise,
    Development,
}
impl Distribution {
    fn method(self) -> &'static str {
        match self {
            Self::AppStore => "app-store-connect",
            Self::AdHoc => "release-testing",
            Self::Enterprise => "enterprise",
            Self::Development => "debugging",
        }
    }
}

/// The key that signs Android uploads. Its password is in the environment.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AndroidSigning {
    /// Relative to Cargo.toml, or absolute.
    pub keystore: PathBuf,
    pub alias: String,
}
pub const STORE_PASSWORD: &str = "RNKIT_ANDROID_STORE_PASSWORD";
pub const KEY_PASSWORD: &str = "RNKIT_ANDROID_KEY_PASSWORD";
pub const WINDOWS_CERTIFICATE: &str = "RNKIT_WINDOWS_CERTIFICATE";
pub const WINDOWS_PASSWORD: &str = "RNKIT_WINDOWS_CERTIFICATE_PASSWORD";

fn set(name: &str) -> Option<String> {
    env::var(name).ok().filter(|text| !text.trim().is_empty())
}
fn plist(command: &str, file: &Path) -> Result<String> {
    let output = Command::new("/usr/libexec/PlistBuddy")
        .args(["-c", command])
        .arg(file)
        .output()?;
    ensure!(
        output.status.success(),
        "{} has no {command}",
        file.display()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

impl Project {
    /// The Apple team, from the environment or Cargo.toml.
    pub fn ios_team(&self) -> Option<String> {
        set("RNKIT_IOS_TEAM").or_else(|| self.config.ios.team.clone())
    }
    /// The certificate for a Mac app outside the App Store.
    pub fn macos_identity(&self) -> Option<String> {
        set("RNKIT_MACOS_IDENTITY").or_else(|| self.config.macos.identity.clone())
    }
    /// The keystore as an absolute path.
    pub fn keystore(&self) -> Option<PathBuf> {
        let signing = self.config.android.signing.as_ref()?;
        std::path::absolute(self.root.join(&signing.keystore)).ok()
    }
    /// What the App Store reads about the data of the app. The first part is
    /// what the kit and the standard library of Rust use themselves.
    pub(crate) fn privacy(&self) -> String {
        const OWN: &[(&str, &str)] = &[
            ("NSPrivacyAccessedAPICategoryUserDefaults", "CA92.1"),
            ("NSPrivacyAccessedAPICategoryFileTimestamp", "C617.1"),
            ("NSPrivacyAccessedAPICategorySystemBootTime", "35F9.1"),
        ];
        const USED: &str = "NSPrivacyAccessedAPITypes";
        let mut table = self.config.ios.privacy.clone();
        let mut used = match table.remove(USED) {
            Some(toml::Value::Array(all)) => all,
            _ => Vec::new(),
        };
        for (kind, reason) in OWN {
            let named = |entry: &toml::Value| {
                entry
                    .get("NSPrivacyAccessedAPIType")
                    .and_then(|t| t.as_str())
                    == Some(kind)
            };
            // The app can name further reasons for the same kind.
            if used.iter().any(named) {
                continue;
            }
            let mut entry = toml::map::Map::new();
            entry.insert("NSPrivacyAccessedAPIType".into(), (*kind).into());
            entry.insert(
                "NSPrivacyAccessedAPITypeReasons".into(),
                toml::Value::Array(vec![(*reason).into()]),
            );
            used.push(entry.into());
        }
        table.insert(USED.into(), toml::Value::Array(used));
        table
            .entry("NSPrivacyTracking".into())
            .or_insert(toml::Value::Boolean(false));
        for key in ["NSPrivacyTrackingDomains", "NSPrivacyCollectedDataTypes"] {
            table
                .entry(key.into())
                .or_insert(toml::Value::Array(Vec::new()));
        }
        permissions::document(&permissions::entries(
            table.iter().map(|(key, value)| (key.as_str(), value)),
        ))
    }
}

/// Put the unsigned app in an archive and let Xcode sign and pack it. Xcode
/// owns the Apple account, so it can also create a missing profile.
pub(crate) fn ipa(
    project: &Project,
    app: &Path,
    entitlements: &Path,
    out: &Path,
    run: fn(&mut Command) -> Result<()>,
) -> Result<PathBuf> {
    let team = project
        .ios_team()
        .context("--signed needs a team. Set team under [package.metadata.rnkit.ios]")?;
    let work = tempfile::Builder::new()
        .prefix("archive-")
        .tempdir_in(out)?;
    let archive = work.path().join("App.xcarchive");
    let inside = archive.join("Products/Applications/App.app");
    fs::create_dir_all(inside.parent().context("archive folder")?)?;
    run(Command::new("ditto").arg(app).arg(&inside))?;
    // The export takes the capabilities from the signature that it replaces.
    if let Ok(files) = fs::read_dir(inside.join("Frameworks")) {
        for file in files {
            run(Command::new("codesign")
                .args(["--force", "--sign", "-"])
                .arg(file?.path()))?;
        }
    }
    run(Command::new("codesign")
        .args(["--force", "--sign", "-", "--entitlements"])
        .arg(entitlements)
        .arg(&inside))?;
    let symbols = app.with_extension("app.dSYM");
    if symbols.is_dir() {
        fs::create_dir_all(archive.join("dSYMs"))?;
        run(Command::new("ditto")
            .arg(&symbols)
            .arg(archive.join("dSYMs/App.app.dSYM")))?;
    }
    let info = inside.join("Info.plist");
    let created = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()?;
    let text = |command: &str| plist(command, &info).map(|text| escape(&text));
    let body = format!(
        "<key>ArchiveVersion</key><integer>2</integer><key>CreationDate</key><date>{}</date><key>Name</key><string>App</string><key>SchemeName</key><string>App</string><key>ApplicationProperties</key><dict><key>ApplicationPath</key><string>Applications/App.app</string><key>Architectures</key><array><string>arm64</string></array><key>CFBundleIdentifier</key><string>{}</string><key>CFBundleShortVersionString</key><string>{}</string><key>CFBundleVersion</key><string>{}</string><key>SigningIdentity</key><string></string><key>Team</key><string>{}</string></dict>",
        String::from_utf8(created.stdout)?.trim(),
        text("Print :CFBundleIdentifier")?,
        text("Print :CFBundleShortVersionString")?,
        text("Print :CFBundleVersion")?,
        escape(&team),
    );
    fs::write(archive.join("Info.plist"), permissions::document(&body))?;
    let options = work.path().join("ExportOptions.plist");
    fs::write(
        &options,
        permissions::document(&format!(
            "<key>method</key><string>{}</string><key>teamID</key><string>{}</string><key>signingStyle</key><string>automatic</string><key>destination</key><string>export</string><key>manageAppVersionAndBuildNumber</key><false/>",
            project.config.ios.distribution.method(),
            escape(&team)
        )),
    )?;
    let export = work.path().join("export");
    let mut command = Command::new("xcodebuild");
    command
        .args(["-quiet", "-exportArchive", "-allowProvisioningUpdates"])
        .arg("-archivePath")
        .arg(&archive)
        .arg("-exportOptionsPlist")
        .arg(&options)
        .arg("-exportPath")
        .arg(&export);
    // A server has no Apple account in Xcode and signs in with a key instead.
    if let Some(key) = set("RNKIT_APPLE_KEY") {
        let need = |name: &str| set(name).with_context(|| format!("RNKIT_APPLE_KEY needs {name}"));
        command
            .arg("-authenticationKeyPath")
            .arg(std::path::absolute(key)?)
            .arg("-authenticationKeyID")
            .arg(need("RNKIT_APPLE_KEY_ID")?)
            .arg("-authenticationKeyIssuerID")
            .arg(need("RNKIT_APPLE_KEY_ISSUER")?);
    }
    run(&mut command).context(
        "Xcode could not sign the app. Sign in under Xcode, Settings, Accounts, and register the app identifier with its capabilities",
    )?;
    let made = fs::read_dir(&export)?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|ext| ext == "ipa"))
        .context("Xcode exported no .ipa")?;
    let ipa = out.join("App.ipa");
    fs::rename(made, &ipa)?;
    Ok(ipa)
}

/// Pack a signed Mac app. With a notary profile Apple checks it first, and
/// then it opens on every Mac without a warning.
pub(crate) fn mac_zip(
    app: &Path,
    out: &Path,
    run: fn(&mut Command) -> Result<()>,
) -> Result<(PathBuf, &'static str)> {
    let zip = out.join("App.zip");
    let pack = || {
        if zip.is_file() {
            fs::remove_file(&zip)?;
        }
        run(Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(app)
            .arg(&zip))
    };
    pack()?;
    let Some(profile) = set("RNKIT_NOTARY_PROFILE") else {
        return Ok((zip, "macOS, signed, not notarized"));
    };
    run(Command::new("xcrun")
        .args(["notarytool", "submit"])
        .arg(&zip)
        .args(["--keychain-profile", &profile, "--wait"]))?;
    run(Command::new("xcrun").args(["stapler", "staple"]).arg(app))?;
    pack()?;
    Ok((zip, "macOS, signed and notarized"))
}

/// Gradle can succeed without a key and leave the artifact unsigned.
pub(crate) fn check_android(file: &Path, bundle: bool) -> Result<()> {
    const HINT: &str = "Set keystore and alias under [package.metadata.rnkit.android.signing]";
    if bundle {
        let bytes = fs::read(file)?;
        let signed = bytes.windows(9).enumerate().any(|(at, part)| {
            part == b"META-INF/" && {
                let name = &bytes[at..bytes.len().min(at + 80)];
                [b".RSA".as_slice(), b".EC", b".DSA"]
                    .iter()
                    .any(|end| name.windows(end.len()).any(|part| part == *end))
            }
        });
        ensure!(signed, "the app bundle is not signed. {HINT}");
        return Ok(());
    }
    let tools = crate::android_home()
        .context("No Android SDK found")?
        .join("build-tools");
    let mut versions: Vec<_> = fs::read_dir(&tools)?
        .flatten()
        .map(|entry| entry.path())
        .collect();
    versions.sort();
    let tool = if cfg!(windows) {
        "apksigner.bat"
    } else {
        "apksigner"
    };
    let tool = versions
        .into_iter()
        .rev()
        .map(|dir| dir.join(tool))
        .find(|path| path.is_file())
        .context("Install the Android build tools to check the signature")?;
    let mut command = Command::new(tool);
    crate::android_environment(&mut command);
    let output = command
        .args(["verify", "--print-certs"])
        .arg(file)
        .output()?;
    ensure!(output.status.success(), "the APK is not signed. {HINT}");
    ensure!(
        !String::from_utf8_lossy(&output.stdout).contains("CN=Android Debug"),
        "the APK has the debug signature of this computer. {HINT}"
    );
    Ok(())
}
