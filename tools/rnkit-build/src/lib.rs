//! Read only the application's package.metadata.rnkit. These helpers are
//! build tools, independent of the application runtime and target SDKs.
mod android;
mod assistant;
mod tools;
pub use android::{
    AndroidAbi, GRADLE_VERSION, NDK_VERSION, android_environment, android_home,
    gradle_distributions, gradle_executable, java_home,
};
pub use assistant::assistant_files;
mod build;
mod context;
mod diagnostics;
pub use build::{Artifact, Build};
pub use context::{context, sdk_lock};
pub use diagnostics::{CheckErrors, DevelopmentDependency};
mod emit;
mod extensions;
pub use extensions::{Extension, Plan};
mod fonts;
mod hosts;
mod icons;
mod identity;
pub use identity::{Environment, choose_environment};
mod images;
mod locks;
mod msix;
mod ota;
pub use ota::ota_store_path;
mod permissions;
pub use permissions::{Named, Permission, Table};
mod push;
mod release_flags;
mod scaffold;
mod signing;
pub use signing::{
    AndroidSigning, Distribution, KEY_PASSWORD, STORE_PASSWORD, WINDOWS_CERTIFICATE,
};
mod splash;
pub use splash::{AdaptiveIcon, Background, Splash};
mod web;
pub use scaffold::{Init, Starter, add_targets};
/// The entry of a Windows app, for a tool that builds its own host.
pub const WINDOWS_ENTRY: &str = include_str!("../templates/hosts/windows/entry.rs");
/// The files of its .NET project.
pub const WINDOWS_HOST: [(&str, &str); 3] = [
    (
        "App.xaml",
        include_str!("../templates/hosts/windows/App.xaml"),
    ),
    (
        "App.csproj",
        include_str!("../templates/hosts/windows/App.csproj"),
    ),
    (
        "Program.cs",
        include_str!("../templates/hosts/windows/Program.cs"),
    ),
];

/// The first numbers of a version, which decide whether two releases of the
/// kit work together: `0.1` of `0.1.7` and `1` of `1.4.2`. Cargo reads
/// versions the same way.
pub fn release_line(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    parts.next()?;
    Some(if major == 0 {
        format!("0.{minor}")
    } else {
        major.to_string()
    })
}

/// Whether the CLI of one release and an app on another release fit.
pub fn same_line(one: &str, other: &str) -> bool {
    release_line(one).is_some_and(|line| release_line(other) == Some(line))
}

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Ios,
    Android,
    Macos,
    Windows,
    Web,
}

impl Target {
    pub const ALL: [Self; 5] = [
        Self::Ios,
        Self::Android,
        Self::Macos,
        Self::Windows,
        Self::Web,
    ];

    fn required_host(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Ios | Self::Macos => Some(("macos", "a Mac with Xcode")),
            Self::Windows => Some(("windows", "Windows with MSVC and .NET")),
            Self::Web | Self::Android => None,
        }
    }

    /// The native build tools require a different host OS. Installed
    /// toolchains are checked separately by doctor.
    pub fn other_host(self) -> Option<&'static str> {
        self.required_host()
            .filter(|(os, _)| *os != std::env::consts::OS)
            .map(|(_, description)| description)
    }

    pub fn rust_triple(self, ios_device: bool) -> &'static str {
        match self {
            Target::Ios if ios_device => "aarch64-apple-ios",
            Target::Ios => "aarch64-apple-ios-sim",
            Target::Macos if cfg!(target_arch = "x86_64") => "x86_64-apple-darwin",
            Target::Macos => "aarch64-apple-darwin",
            Target::Android => AndroidAbi::Arm64.rust_triple(),
            Target::Windows => "x86_64-pc-windows-msvc",
            Target::Web => "wasm32-unknown-unknown",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ios => "ios",
            Self::Android => "android",
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Web => "web",
        }
    }
}
impl std::str::FromStr for Target {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        [
            Self::Ios,
            Self::Android,
            Self::Macos,
            Self::Windows,
            Self::Web,
        ]
        .into_iter()
        .find(|t| t.name() == s)
        .ok_or_else(|| format!("unknown target {s}. Expected ios, android, macos, windows or web"))
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub targets: Vec<Target>,
    pub app: App,
    /// Main window defaults for desktop hosts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<rnkit_layout::WindowOptions>,
    /// What the app may ask the person for, in one place for all platforms.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub permissions: std::collections::BTreeMap<String, Permission>,
    /// The screen while the app starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splash: Option<Splash>,
    /// Values that `rust_native::app::var` reads. They are part of the app
    /// that people download, so no secret belongs here.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub vars: std::collections::BTreeMap<String, String>,
    /// Other editions of the app, such as one for development.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub env: std::collections::BTreeMap<String, Environment>,
    #[serde(default)]
    pub macos: Macos,
    #[serde(default)]
    pub ios: Ios,
    #[serde(default)]
    pub android: Android,
    #[serde(default, skip_serializing_if = "Windows::is_empty")]
    pub windows: Windows,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web: Option<Web>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ota: Option<rnkit_ota::Config>,
}
/// Entries for a Mac app, by Apple's own names.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Macos {
    /// Replaces `app.id` on this platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The certificate for `rnkit build macos --signed`, such as
    /// `Developer ID Application: Example (ABCDE12345)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// The Developer ID profile that `--signed` puts into the app. Push and
    /// other restricted entitlements need one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<PathBuf>,
    #[serde(skip_serializing_if = "Table::is_empty")]
    pub plist: Table,
    #[serde(skip_serializing_if = "Table::is_empty")]
    pub entitlements: Table,
}

/// The identity of a Windows package, as Partner Center shows it.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Windows {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// The subject of the certificate, such as `CN=Example`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher_name: Option<String>,
}
impl Windows {
    fn is_empty(&self) -> bool {
        self.identity.is_none() && self.publisher.is_none() && self.publisher_name.is_none()
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Web {
    /// Root for the wasm bundle, manifest and other app assets on deep entry.
    pub base_path: String,
}
impl Web {
    fn valid_base_path(&self) -> bool {
        if self.base_path == "/" {
            return true;
        }
        let Some(directory) = self
            .base_path
            .strip_prefix('/')
            .and_then(|s| s.strip_suffix('/'))
        else {
            return false;
        };
        directory.split('/').all(|part| {
            !matches!(part, "" | "." | "..")
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'~'))
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct App {
    pub display_name: String,
    /// The identifier for the stores, such as `com.example.notes`. Without
    /// it each host keeps its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Counts the uploads to a store. With it, the version of the package is
    /// the version of the app on every platform.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<u32>,
    #[serde(default)]
    pub schemes: Vec<String>,
    /// Web hosts whose `https` links open the app.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    /// The languages of the app, such as `["en", "ko"]`. The settings of the
    /// phone then offer them for this app alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    pub icon: Option<PathBuf>,
    /// App-relative image files to include as resources on all selected hosts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
    /// App-relative .ttf and .otf files. Code names a font by its family.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fonts: Vec<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub usage: std::collections::BTreeMap<String, String>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ios {
    /// Replaces `app.id` on this platform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub supports_tablet: Option<bool>,
    /// Allow Core Animation to use the full ProMotion range on iPhone.
    pub high_refresh_rate: bool,
    /// The Apple development team that signs builds for a real device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    /// Where `rnkit build ios --signed` sends the app.
    pub distribution: Distribution,
    /// Entries of the privacy manifest, by Apple's own names. The kit adds
    /// what it uses itself.
    #[serde(skip_serializing_if = "Table::is_empty")]
    pub privacy: Table,
    /// Any entry of the Info.plist.
    #[serde(skip_serializing_if = "Table::is_empty")]
    pub plist: Table,
    /// Capabilities such as push, app groups or associated domains.
    #[serde(skip_serializing_if = "Table::is_empty")]
    pub entitlements: Table,
    /// Build settings of Xcode, such as `MARKETING_VERSION`.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub settings: std::collections::BTreeMap<String, String>,
}
impl Default for Ios {
    fn default() -> Self {
        Self {
            id: None,
            supports_tablet: None,
            high_refresh_rate: true,
            team: None,
            distribution: Distribution::default(),
            privacy: Table::new(),
            plist: Table::new(),
            entitlements: Table::new(),
            settings: Default::default(),
        }
    }
}
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Android {
    /// Replaces `app.id` on this platform.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The icon in layers. Without it, `app.icon` is the whole icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<AdaptiveIcon>,
    /// The `google-services.json` of the Firebase console. The build takes the
    /// values of the app with the same identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_services: Option<PathBuf>,
    /// The key for `rnkit build android --signed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signing: Option<AndroidSigning>,
    /// Package one library for each ABI in the same APK or app bundle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abis: Option<Vec<AndroidAbi>>,
    pub orientation: Option<Orientation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_sdk: Option<u16>,
    /// Configure R8 for release artifacts. Omission preserves the Gradle host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shrink: Option<bool>,
    /// `uses-permission`, by Android's own names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<Named>,
    /// `uses-feature`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<Named>,
    /// Attributes of `application` and of the activity that starts the app.
    #[serde(default, skip_serializing_if = "Table::is_empty")]
    pub application: Table,
    #[serde(default, skip_serializing_if = "Table::is_empty")]
    pub activity: Table,
    #[serde(default, skip_serializing_if = "Table::is_empty")]
    pub meta_data: Table,
    /// XML for anything else: services, receivers, providers or queries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_xml: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_xml: Option<String>,
}
#[derive(Debug, Copy, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Orientation {
    Unspecified,
    Landscape,
    Portrait,
    User,
    Behind,
    Sensor,
    Nosensor,
    SensorLandscape,
    SensorPortrait,
    ReverseLandscape,
    ReversePortrait,
    FullSensor,
    UserLandscape,
    UserPortrait,
    FullUser,
    Locked,
}

#[derive(Deserialize)]
struct Manifest {
    package: Package,
    #[serde(default)]
    profile: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
}
#[derive(Deserialize)]
struct Package {
    #[serde(default)]
    name: String,
    version: Option<toml::Value>,
    metadata: Metadata,
}
#[derive(Deserialize)]
struct Metadata {
    rnkit: Config,
}

pub struct Project {
    /// The Cargo package of the app.
    name: String,
    web_profile: bool,
    root: PathBuf,
    config: Config,
    icon: Option<image::DynamicImage>,
    images: images::Images,
    version: String,
    environment: Option<String>,
    pictures: splash::Pictures,
}
impl Project {
    /// A workspace or unrelated Cargo package can still run global diagnostics.
    /// Malformed application metadata must be reported by the normal reader.
    pub fn is_app(manifest: &Path) -> Result<bool> {
        if !manifest.try_exists()? {
            return Ok(false);
        }
        let config = toml::from_str::<toml::Value>(&fs::read_to_string(manifest)?)?;
        Ok(config
            .get("package")
            .and_then(|p| p.get("metadata"))
            .and_then(|p| p.get("rnkit"))
            .is_some())
    }
    pub fn read(manifest: &Path) -> Result<Self> {
        Self::read_as(manifest, identity::chosen_environment().as_deref())
    }
    /// Read the app as it is in one of its environments.
    pub fn read_as(manifest: &Path, environment: Option<&str>) -> Result<Self> {
        ensure!(
            manifest.is_file(),
            "No app found here. Run this in an app folder, or create one with rnkit init my-app"
        );
        let load = || -> Result<Self> {
            let text = fs::read_to_string(manifest)?;
            ensure!(
                Self::is_app(manifest)?,
                "{} is not an RNKit app. Run this in an app folder, or create one with rnkit init my-app",
                manifest.display()
            );
            let parsed = toml::from_str::<Manifest>(&text)?;
            let package = parsed.package.name.clone();
            let web_profile = parsed.profile.contains_key("rnkit-web");
            let version = identity::version(manifest, parsed.package.version.as_ref())?;
            let mut config = parsed.package.metadata.rnkit;
            config.apply(environment)?;
            ensure!(!config.targets.is_empty(), "targets cannot be empty");
            for (i, t) in config.targets.iter().enumerate() {
                ensure!(
                    !config.targets[..i].contains(t),
                    "duplicate target {}",
                    t.name()
                );
            }
            if let Some(web) = &config.web {
                ensure!(
                    web.valid_base_path(),
                    "web.base_path must be an absolute directory such as / or /notes/"
                );
            }
            if let Some(ota) = &config.ota {
                ota.validate()?;
                for target in ota.feeds.keys() {
                    ensure!(
                        config.targets.iter().any(|t| t.name() == target),
                        "ota.feeds.{target} needs a matching app target"
                    );
                }
            }
            if let Some(window) = config.window {
                window.validate().map_err(anyhow::Error::msg)?;
            }
            config.join_permissions()?;
            for (key, value) in &config.ios.settings {
                ensure!(
                    !key.is_empty()
                        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                        && !key.starts_with("RNKIT_")
                        && !value.chars().any(char::is_control),
                    "invalid ios.settings entry {key:?}"
                );
            }
            for (key, description) in &config.app.usage {
                ensure!(
                    (key.starts_with("NS") || key.starts_with("NFC"))
                        && key.ends_with("UsageDescription")
                        && key.bytes().all(|c| c.is_ascii_alphanumeric())
                        && !description.trim().is_empty()
                        && !description.chars().any(char::is_control),
                    "invalid Apple usage description {key}"
                );
            }
            ensure!(
                config
                    .android
                    .min_sdk
                    .is_none_or(|n| (28..=36).contains(&n)),
                "android.min_sdk must be between 28 and the template compile SDK 36"
            );
            config.android.validate_abis()?;
            let name = &config.app.display_name;
            ensure!(
                !name.trim().is_empty() && !name.chars().any(char::is_control),
                "invalid app.display_name"
            );
            for (i, s) in config.app.schemes.iter().enumerate() {
                ensure!(
                    s.starts_with(|c: char| c.is_ascii_lowercase())
                        && s.bytes().all(|b| b.is_ascii_lowercase()
                            || b.is_ascii_digit()
                            || b"+-.".contains(&b)),
                    "invalid app.schemes entry {s:?}. Use a lowercase scheme without ://"
                );
                ensure!(
                    !config.app.schemes[..i].contains(s),
                    "duplicate URL scheme {s}"
                );
            }
            let root = manifest
                .parent()
                .context("missing package directory")?
                .to_owned();
            let icon = config
                .app
                .icon
                .as_ref()
                .map(|p| icons::load(&root.join(p)))
                .transpose()?;
            let mut images = images::Images::read(&root, &config.app.images)?;
            for path in &config.app.fonts {
                images.fonts.add(&root, path, "app.fonts")?;
            }
            let pictures = splash::Pictures::read(&root, &config)?;
            Ok(Self {
                name: package,
                root,
                config,
                version,
                environment: environment.map(str::to_owned),
                pictures,
                images,
                icon,
                web_profile,
            })
        };
        load().with_context(|| format!("{} [package.metadata.rnkit]", manifest.display()))
    }

    /// Targets checked and built together for a single output.
    pub fn rust_targets(&self, target: Target, ios_device: bool) -> Vec<&'static str> {
        if target == Target::Android {
            self.config
                .android
                .abis()
                .iter()
                .map(|abi| abi.rust_triple())
                .collect()
        } else {
            vec![target.rust_triple(ios_device)]
        }
    }

    /// Use the same logical resource names in a local preview as in a packaged app.
    pub fn stage_images(&self, resources: &Path) -> Result<()> {
        self.images.stage(resources)
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The folder of a host, which belongs to the app.
    pub fn host(&self, target: Target) -> PathBuf {
        self.root.join("hosts").join(target.name())
    }

    /// Whether people see an icon of the app itself.
    pub fn has_icon(&self, target: Target) -> bool {
        self.icon.is_some()
            || (target == Target::Android && self.config.android.icon.is_some())
            || !self.adds_icon(target)
    }

    /// Whether the build gives the host an icon, either app.icon or the kit's own.
    fn adds_icon(&self, target: Target) -> bool {
        self.icon.is_some()
            || (target == Target::Android && self.config.android.icon.is_some())
            || !icons::host_has_own(&self.root.join("hosts").join(target.name()), target)
    }

    pub fn check(&self, target: Target) -> Result<()> {
        self.validate(target)?;
        match target {
            Target::Android => {
                android::manifest(self)?;
            }
            Target::Web => {
                emit::web_page(self)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self, target: Target) -> Result<()> {
        ensure!(
            self.config.targets.contains(&target),
            "target {} is not selected in package.metadata.rnkit.targets",
            target.name()
        );
        let folder = self.root.join("hosts").join(target.name());
        ensure!(
            folder.is_dir(),
            "missing host directory {}",
            folder.display()
        );
        if target == Target::Ios && !self.config.app.domains.is_empty() {
            let host = fs::read_to_string(folder.join("App.swift")).unwrap_or_default();
            ensure!(
                host.contains("NSUserActivity"),
                "app.domains needs a host that receives web links. Run rnkit upgrade, which updates hosts/ios/App.swift"
            );
        }
        if target == Target::Ios
            && let Some(icon) = &self.icon
        {
            ensure!(
                icon.width() >= 1024,
                "iOS app.icon needs at least 1024 × 1024 pixels"
            );
            ensure!(
                !icon.to_rgba8().pixels().any(|p| p[3] != 255),
                "iOS app.icon must be opaque"
            );
        }
        Ok(())
    }
}
