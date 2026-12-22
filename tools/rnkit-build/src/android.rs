use super::{Project, Target, emit::escape, permissions};
use anyhow::{Context, Result, ensure};

/// Android package directory names, distinct from the Rust and NDK targets.
#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AndroidAbi {
    #[serde(rename = "arm64-v8a")]
    Arm64,
    #[serde(rename = "armeabi-v7a")]
    Armv7,
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "x86")]
    X86,
}

impl AndroidAbi {
    pub const ALL: [Self; 4] = [Self::Arm64, Self::Armv7, Self::X86_64, Self::X86];

    pub fn name(self) -> &'static str {
        match self {
            Self::Arm64 => "arm64-v8a",
            Self::Armv7 => "armeabi-v7a",
            Self::X86_64 => "x86_64",
            Self::X86 => "x86",
        }
    }

    pub fn rust_triple(self) -> &'static str {
        match self {
            Self::Arm64 => "aarch64-linux-android",
            Self::Armv7 => "armv7-linux-androideabi",
            Self::X86_64 => "x86_64-linux-android",
            Self::X86 => "i686-linux-android",
        }
    }

    /// Link against the host's API 28 baseline even when its manifest
    /// restricts installation to newer devices.
    pub fn linker(self, ndk: &std::path::Path) -> std::path::PathBuf {
        let tools = if cfg!(target_os = "macos") {
            "darwin-x86_64"
        } else if cfg!(windows) {
            "windows-x86_64"
        } else {
            "linux-x86_64"
        };
        let compiler = if self == Self::Armv7 {
            "armv7a-linux-androideabi"
        } else {
            self.rust_triple()
        };
        let suffix = if cfg!(windows) { ".cmd" } else { "" };
        ndk.join("toolchains/llvm/prebuilt")
            .join(tools)
            .join("bin")
            .join(format!("{compiler}28-clang{suffix}"))
    }
    pub(crate) fn configure_native_tools(
        self,
        cmd: &mut std::process::Command,
        ndk: &std::path::Path,
    ) {
        let cc = self.linker(ndk);
        let compiler = cc.file_stem().unwrap().to_string_lossy();
        let cxx = cc.with_file_name(format!(
            "{compiler}++{}",
            if cfg!(windows) { ".cmd" } else { "" }
        ));
        let llvm =
            |name: &str| cc.with_file_name(format!("llvm-{name}{}", std::env::consts::EXE_SUFFIX));
        let tools = [
            ("CXX", cxx),
            ("AR", llvm("ar")),
            ("RANLIB", llvm("ranlib")),
            ("CC", cc),
        ];
        for (tool, path) in tools {
            let target = self.rust_triple();
            let key = format!("{}_{}", tool, target.replace('-', "_"));
            let explicit = |name: &str| {
                std::env::var_os(name).is_some()
                    || cmd.get_envs().any(|(k, _)| k == std::ffi::OsStr::new(name))
            };
            if !explicit(&key)
                && !explicit(&format!("{tool}_{target}"))
                && !explicit(&format!("TARGET_{tool}"))
            {
                cmd.env(key, path);
            }
        }
    }
}

impl Project {
    /// Choose a device-compatible ABI without rewriting the project file.
    /// Interactive runs only need one library. Tests preserve an explicitly
    /// configured set, including all ABIs of a release APK.
    pub fn select_android_abi(
        &mut self,
        supported: &[AndroidAbi],
        single: bool,
    ) -> Result<AndroidAbi> {
        let configured = self.config.android.abis.as_ref();
        let list = |values: &[AndroidAbi]| {
            values
                .iter()
                .map(|abi| abi.name())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let chosen = supported.iter().copied()
            .find(|abi| configured.is_none_or(|set| set.contains(abi)))
            .with_context(|| format!(
                "Android device supports [{}], app selects [{}]. Update abis under [package.metadata.rnkit.android] or select a different device",
                list(supported),list(self.config.android.abis())
            ))?;
        if (single && configured.is_some_and(|set| set.len() > 1))
            || (configured.is_none() && chosen != AndroidAbi::Arm64)
        {
            self.config.android.abis = Some(vec![chosen]);
        }
        Ok(chosen)
    }
}

impl super::Android {
    /// A project without an ABI list keeps a single ARM64 build.
    pub fn abis(&self) -> &[AndroidAbi] {
        self.abis.as_deref().unwrap_or(&[AndroidAbi::Arm64])
    }

    pub(crate) fn configure_gradle(&self) -> bool {
        self.abis.is_some() || self.min_sdk.is_some() || self.shrink.is_some()
    }
}
impl Project {
    /// Whether Gradle has to read settings of Cargo.toml.
    pub(crate) fn configure_gradle(&self) -> bool {
        self.config.android.configure_gradle()
            || self.config.id(Target::Android).is_some()
            || self.config.app.build.is_some()
            || self.config.android.signing.is_some()
    }
}
impl super::Android {
    pub(crate) fn validate_abis(&self) -> Result<()> {
        let abis = self.abis();
        ensure!(
            !abis.is_empty(),
            "android.abis must include at least one ABI"
        );
        for (i, abi) in abis.iter().enumerate() {
            ensure!(
                !abis[..i].contains(abi),
                "duplicate android.abis entry {}",
                abi.name()
            );
        }
        Ok(())
    }
}

const NS: &str = "http://schemas.android.com/apk/res/android";

pub(super) fn has_permission(project: &Project, permission: &str) -> Result<bool> {
    if project
        .config
        .android_permissions()
        .iter()
        .any(|one| one.name() == permission)
    {
        return Ok(true);
    }
    in_manifest(project, permission)
}
fn in_manifest(project: &Project, permission: &str) -> Result<bool> {
    let path = project
        .root
        .join("hosts/android/src/main/AndroidManifest.xml");
    let source = std::fs::read_to_string(&path)?;
    let xml = roxmltree::Document::parse(&source)?;
    Ok(xml.root_element().children().any(|n| {
        n.has_tag_name("uses-permission")
            && n.attribute((NS, "name")) == Some(permission)
            && n.attribute((NS, "maxSdkVersion")).is_none()
    }))
}

pub(super) fn names_icon(host: &std::path::Path) -> bool {
    let Ok(source) = std::fs::read_to_string(host.join("src/main/AndroidManifest.xml")) else {
        return false;
    };
    roxmltree::Document::parse(&source).is_ok_and(|xml| {
        xml.root_element()
            .children()
            .any(|n| n.has_tag_name("application") && n.attribute((NS, "icon")).is_some())
    })
}

pub(super) fn manifest(project: &Project) -> Result<String> {
    let path = project
        .root
        .join("hosts/android/src/main/AndroidManifest.xml");
    let source = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let xml = roxmltree::Document::parse(&source).with_context(|| path.display().to_string())?;
    let app = xml
        .root_element()
        .children()
        .find(|n| n.has_tag_name("application"))
        .context("AndroidManifest.xml has no application")?;
    let cfg = &project.config;
    ensure!(
        app.attribute((NS, "label")).is_none(),
        "AndroidManifest.xml application label conflicts with app.display_name"
    );
    let mut attrs = String::from(r#"android:label="@string/rnkit_display_name""#);
    if !project.config.app.languages.is_empty() {
        attrs.push_str(r#" android:localeConfig="@xml/rnkit_languages""#);
    }
    ensure!(
        (project.icon.is_none() && cfg.android.icon.is_none())
            || app.attribute((NS, "icon")).is_none(),
        "AndroidManifest.xml application icon conflicts with the icon in Cargo.toml"
    );
    if project.adds_icon(Target::Android) {
        attrs.push_str(r#" android:icon="@mipmap/rnkit_icon""#);
    }
    let mut activity = String::new();
    if !cfg.app.schemes.is_empty()
        || !cfg.app.domains.is_empty()
        || cfg.splash.is_some()
        || cfg.android.orientation.is_some()
        || !cfg.android.activity.is_empty()
    {
        let launcher = launcher(app)?;
        let name = escape(
            launcher
                .attribute((NS, "name"))
                .context("launcher activity needs android:name")?,
        );
        let mut options = String::new();
        if let Some(orientation) = cfg.android.orientation {
            ensure!(
                launcher.attribute((NS, "screenOrientation")).is_none(),
                "AndroidManifest.xml screenOrientation conflicts with android.orientation"
            );
            options = format!(
                " android:screenOrientation={}",
                serde_json::to_string(&orientation)?
            );
        }
        let mut attributes = cfg.android.activity.clone();
        let mut own = String::new();
        if cfg.splash.is_some() {
            // The activity goes back to the theme of the app when it starts.
            attributes.insert("theme".into(), "@style/RnkitSplashTheme".into());
            own = format!(
                r#"<meta-data android:name="dev.rnkit.theme" android:resource="{}"/>"#,
                escape(&theme_of(project, app, launcher))
            );
        }
        options.push_str(&settings(launcher, &attributes)?);
        if !cfg.app.schemes.is_empty() || !cfg.app.domains.is_empty() {
            ensure!(
                launcher.attribute((NS, "exported")) == Some("true"),
                "the launcher must be exported for app.schemes and app.domains"
            );
        }
        activity = format!(r#"<activity android:name="{name}"{options}>{own}"#);
        // Android opens a verified link without asking which app to use.
        for domain in &cfg.app.domains {
            ensure!(
                !app.descendants()
                    .any(|n| n.has_tag_name("data") && n.attribute((NS, "host")) == Some(domain)),
                "AndroidManifest.xml already declares app.domains entry {domain}"
            );
            activity.push_str(&format!(
                r#"
            <intent-filter android:autoVerify="true">
                <action android:name="android.intent.action.VIEW"/>
                <category android:name="android.intent.category.DEFAULT"/>
                <category android:name="android.intent.category.BROWSABLE"/>
                <data android:scheme="https" android:host="{domain}"/>
            </intent-filter>"#
            ));
        }
        for scheme in &cfg.app.schemes {
            ensure!(
                !app.descendants()
                    .any(|n| n.has_tag_name("data") && n.attribute((NS, "scheme")) == Some(scheme)),
                "AndroidManifest.xml already declares app.schemes entry {scheme}"
            );
            activity.push_str(&format!(
                r#"
            <intent-filter>
                <action android:name="android.intent.action.VIEW"/>
                <category android:name="android.intent.category.DEFAULT"/>
                <category android:name="android.intent.category.BROWSABLE"/>
                <data android:scheme="{scheme}"/>
            </intent-filter>"#
            ));
        }
        activity.push_str("</activity>");
    }
    let internet = if cfg
        .ota
        .as_ref()
        .is_some_and(|ota| ota.feeds.contains_key("android"))
        && !has_permission(project, "android.permission.INTERNET")?
    {
        r#"<uses-permission android:name="android.permission.INTERNET"/>"#
    } else {
        ""
    };
    let mut asked = cfg.android_permissions();
    let mut declared = Vec::new();
    for one in &asked {
        if in_manifest(project, one.name())? {
            declared.push(one.name().to_owned());
        }
    }
    asked.retain(|one| !declared.iter().any(|name| name == one.name()));
    let before = permissions::elements("uses-permission", &asked)?
        + &permissions::elements("uses-feature", &cfg.android.features)?
        + cfg.android.manifest_xml.as_deref().unwrap_or_default();
    attrs.push_str(&settings(app, &cfg.android.application)?);
    let small = cfg
        .android
        .icon
        .as_ref()
        .filter(|icon| icon.monochrome.is_some())
        .map_or("", |_| {
            r#"<meta-data android:name="dev.rnkit.notification_icon" android:resource="@drawable/rnkit_notification"/>"#
        });
    let notices = if cfg
        .android_permissions()
        .iter()
        .any(|one| one.name() == "android.permission.RECEIVE_BOOT_COMPLETED")
        && cfg.permissions.contains_key("scheduled_notifications")
    {
        r#"<receiver android:name="dev.rnkit.RnkitNotices" android:exported="false"><intent-filter><action android:name="android.intent.action.BOOT_COMPLETED"/><action android:name="android.intent.action.MY_PACKAGE_REPLACED"/></intent-filter></receiver>"#
    } else {
        ""
    };
    let inside = small.to_owned()
        + notices
        + &permissions::meta_data(&cfg.android.meta_data)?
        + cfg.android.application_xml.as_deref().unwrap_or_default();
    let text = format!(
        r#"<manifest xmlns:android="{NS}" xmlns:tools="http://schemas.android.com/tools">
    {internet}{before}<application {attrs}>{activity}{inside}</application>
</manifest>"#
    );
    roxmltree::Document::parse(&text)
        .context("android.manifest_xml or android.application_xml is not valid XML")?;
    Ok(text)
}

/// The one activity that a launcher starts.
fn launcher<'a, 'input>(app: roxmltree::Node<'a, 'input>) -> Result<roxmltree::Node<'a, 'input>> {
    let mut matches = app.children().filter(|a| {
        a.has_tag_name("activity")
            && a.children()
                .filter(|f| f.has_tag_name("intent-filter"))
                .any(|f| {
                    let has = |tag: &str, name: &str| {
                        f.children()
                            .any(|n| n.has_tag_name(tag) && n.attribute((NS, "name")) == Some(name))
                    };
                    has("action", "android.intent.action.MAIN")
                        && has("category", "android.intent.category.LAUNCHER")
                })
    });
    let launcher = matches
        .next()
        .context("AndroidManifest.xml needs a MAIN/LAUNCHER activity for these app settings")?;
    ensure!(
        matches.next().is_none(),
        "AndroidManifest.xml has multiple launcher activities"
    );
    Ok(launcher)
}

/// The theme that the first activity has without a start screen.
fn theme_of(
    project: &Project,
    app: roxmltree::Node<'_, '_>,
    launcher: roxmltree::Node<'_, '_>,
) -> String {
    let android = &project.config.android;
    let set = |table: &crate::Table| Some(table.get("theme")?.as_str()?.to_owned());
    let named = |node: roxmltree::Node<'_, '_>| node.attribute((NS, "theme")).map(str::to_owned);
    set(&android.activity)
        .or_else(|| named(launcher))
        .or_else(|| set(&android.application))
        .or_else(|| named(app))
        .unwrap_or_else(|| "@android:style/Theme.Material.Light.NoActionBar".into())
}
pub(super) fn theme(project: &Project) -> Result<String> {
    let path = project
        .root
        .join("hosts/android/src/main/AndroidManifest.xml");
    let source = std::fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let xml = roxmltree::Document::parse(&source)?;
    let app = xml
        .root_element()
        .children()
        .find(|n| n.has_tag_name("application"))
        .context("AndroidManifest.xml has no application")?;
    Ok(theme_of(project, app, launcher(app)?))
}

/// Cargo.toml wins over an attribute that the host's own manifest sets.
fn settings(node: roxmltree::Node<'_, '_>, table: &crate::Table) -> Result<String> {
    let mut all = permissions::attributes_of(table)?;
    let twice: Vec<String> = table
        .keys()
        .filter(|key| node.attribute((NS, key.as_str())).is_some())
        .map(|key| format!("android:{key}"))
        .collect();
    if !twice.is_empty() {
        all.push_str(&format!(r#" tools:replace="{}""#, twice.join(",")));
    }
    Ok(all)
}

pub(super) fn strings(name: &str) -> String {
    // Android's resource compiler parses escapes after the XML parser.
    let quoted = escape(&name.replace('\\', "\\\\").replace('"', "\\\""));
    format!(
        r#"<resources><string name="rnkit_display_name" formatted="false" translatable="false">"{quoted}"</string></resources>"#
    )
}

/// Both the app and its separate UI test runner use the host's Gradle toolchain.
pub fn gradle_executable(host: &std::path::Path) -> std::path::PathBuf {
    use std::{env, path::PathBuf};
    env::var_os("GRADLE").map(PathBuf::from).unwrap_or_else(|| {
        let wrapper = host.join(if cfg!(windows) {
            "gradlew.bat"
        } else {
            "gradlew"
        });
        if wrapper.is_file() {
            return wrapper;
        }
        let binary = if cfg!(windows) {
            "gradle.bat"
        } else {
            "gradle"
        };
        // Respect explicit installations before looking for a previously
        // installed wrapper distribution of this exact version.
        if env::var_os("PATH")
            .is_some_and(|paths| env::split_paths(&paths).any(|p| p.join(binary).is_file()))
        {
            return binary.into();
        }
        let home = env::var_os("GRADLE_USER_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|p| p.join(".gradle")));
        if let Some(home) = home {
            for dist in ["gradle-9.4.1-bin", "gradle-9.4.1-all"] {
                let dir = home.join("wrapper/dists").join(dist);
                if let Ok(entries) = dir.read_dir() {
                    for entry in entries.flatten() {
                        let path = entry.path().join("gradle-9.4.1/bin").join(binary);
                        if path.is_file() && entry.path().join(format!("{dist}.zip.ok")).is_file() {
                            return path;
                        }
                    }
                }
            }
        }
        binary.into()
    })
}

/// The NDK that the kit builds with.
pub const NDK_VERSION: &str = "27.1.12297006";
pub const GRADLE_VERSION: &str = "9.4.1";

fn first_folder(
    paths: impl IntoIterator<Item = Option<std::path::PathBuf>>,
) -> Option<std::path::PathBuf> {
    paths.into_iter().flatten().find(|path| path.is_dir())
}

/// The Android SDK from the environment, or from the folder where Android
/// Studio installs it.
pub fn android_home() -> Option<std::path::PathBuf> {
    use std::{env, path::PathBuf};
    if let Some(path) = env::var_os("ANDROID_HOME").or_else(|| env::var_os("ANDROID_SDK_ROOT")) {
        return Some(path.into());
    }
    let home = env::home_dir();
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    first_folder([
        home.as_ref().map(|p| p.join("Library/Android/sdk")),
        home.as_ref().map(|p| p.join("Android/Sdk")),
        local.map(|p| p.join("Android").join("Sdk")),
    ])
}

/// The JDK for Gradle. None means that the one on PATH works.
pub fn java_home() -> Option<std::path::PathBuf> {
    use std::{env, path::PathBuf, process::Command};
    if let Some(path) = env::var_os("JAVA_HOME") {
        return Some(path.into());
    }
    // macOS has a javac that only asks to install Java. Run it to find out.
    if Command::new("javac")
        .arg("-version")
        .output()
        .is_ok_and(|result| result.status.success())
    {
        return None;
    }
    let programs = env::var_os("ProgramFiles").map(PathBuf::from);
    first_folder([
        Some("/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home".into()),
        Some("/usr/local/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home".into()),
        Some("/Applications/Android Studio.app/Contents/jbr/Contents/Home".into()),
        Some("/opt/android-studio/jbr".into()),
        env::home_dir().map(|p| p.join("android-studio/jbr")),
        programs.map(|p| p.join("Android").join("Android Studio").join("jbr")),
    ])
}

/// Give a build tool the SDK and JDK that this command found.
pub fn android_environment(command: &mut std::process::Command) {
    if let Some(path) = android_home() {
        command.env("ANDROID_HOME", path);
    }
    if let Some(path) = java_home() {
        command.env("JAVA_HOME", path);
    }
}

/// Where a Gradle distribution belongs when no project wrapper supplies it.
pub fn gradle_distributions() -> Option<std::path::PathBuf> {
    std::env::var_os("GRADLE_USER_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".gradle")))
        .map(|home| home.join(format!("wrapper/dists/gradle-{GRADLE_VERSION}-bin")))
}

#[cfg(test)]
mod tests {
    use super::AndroidAbi;
    use std::{path::Path, process::Command};

    #[test]
    fn ndk_tools_are_scoped_to_each_rust_target() {
        for abi in AndroidAbi::ALL {
            let root = Path::new("android sdk/ndk");
            let mut cmd = Command::new("cargo");
            let triple = abi.rust_triple().replace('-', "_");
            cmd.env(format!("AR_{triple}"), "external-archiver");
            abi.configure_native_tools(&mut cmd, root);
            let get = |tool: &str| {
                let key = format!("{tool}_{triple}");
                cmd.get_envs()
                    .find(|(k, _)| k == &std::ffi::OsStr::new(&key))
                    .and_then(|(_, v)| v)
                    .map(Path::new)
            };
            if std::env::var_os("TARGET_CC").is_none()
                && std::env::var_os(format!("CC_{}", abi.rust_triple())).is_none()
                && std::env::var_os(format!("CC_{triple}")).is_none()
            {
                assert_eq!(get("CC"), Some(abi.linker(root).as_path()));
            }
            if let Some(cxx) = get("CXX") {
                let suffix = if cfg!(windows) {
                    "28-clang++.cmd"
                } else {
                    "28-clang++"
                };
                assert!(cxx.to_string_lossy().ends_with(suffix));
                assert_eq!(cxx.parent(), abi.linker(root).parent());
            }
            assert_eq!(get("AR"), Some(Path::new("external-archiver")));
            if let Some(ranlib) = get("RANLIB") {
                assert_eq!(ranlib.file_stem().unwrap(), "llvm-ranlib");
            }
            assert!(
                cmd.get_envs()
                    .all(|(key, _)| key.to_string_lossy().ends_with(&triple))
            );
        }
    }
}
