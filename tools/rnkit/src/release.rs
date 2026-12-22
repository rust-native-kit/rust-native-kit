//! What a store refuses or people notice, found before the upload.
use crate::doctor::Check;
use rnkit_build::{Project, STORE_PASSWORD, Target, WINDOWS_CERTIFICATE};
use std::{env, fs, process::Command};

fn host_file(app: &Project, target: Target) -> String {
    let file = match target {
        Target::Ios => "App.xcodeproj/project.pbxproj",
        Target::Android => "build.gradle",
        Target::Macos => "Info.plist",
        Target::Windows => "Package.template.xml",
        Target::Web => "index.html",
    };
    fs::read_to_string(app.host(target).join(file)).unwrap_or_default()
}

fn identities() -> String {
    Command::new("security")
        .args(["find-identity", "-v", "-p", "codesigning"])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default()
}

pub(crate) fn checks(app: &Project, target: Target) -> Vec<Check> {
    let config = app.config();
    let host = host_file(app, target);
    let mut all = Vec::new();
    if target != Target::Web {
        // The hosts start with an identifier of the kit, which no store takes.
        let own = match config.id(target) {
            Some(id) => !id.starts_with("dev.rnkit."),
            None if target == Target::Windows => !host.contains("Name=\"RNKit."),
            None if target == Target::Android => !host.contains("applicationId 'dev.rnkit."),
            None if target == Target::Ios => {
                !host.contains("PRODUCT_BUNDLE_IDENTIFIER = dev.rnkit.")
            }
            None => !host.contains("<string>dev.rnkit."),
        };
        all.push(Check::new(
            "APP_ID",
            format!("Identifier {}", config.id(target).unwrap_or("of the host")),
            own,
            "Set id under [package.metadata.rnkit.app], such as com.example.notes",
        ));
        all.push(match config.app.build {
            Some(build) => Check::new(
                "VERSION",
                format!("Version {} ({build})", app.version()),
                true,
                "",
            ),
            None => Check::new(
                "VERSION",
                "Version of the host",
                false,
                "Set build = 1 under [package.metadata.rnkit.app] and raise it with every upload. The version then comes from Cargo.toml",
            )
            .optional(),
        });
    }
    all.push(Check::new(
        "ICON",
        "Icon",
        app.has_icon(target),
        "Set icon under [package.metadata.rnkit.app]. Without it people see the icon of the kit",
    ));
    if target == Target::Android {
        all.push(
            Check::new(
                "ADAPTIVE_ICON",
                "Icon in layers",
                config.android.icon.is_some() || app.has_icon(target) && config.app.icon.is_none(),
                "Set foreground, background and monochrome under [package.metadata.rnkit.android.icon], so that a launcher can shape and tint it",
            )
            .optional(),
        );
    }
    if matches!(target, Target::Ios | Target::Android) {
        all.push(
            Check::new(
                "SPLASH",
                "Launch screen",
                config.splash.is_some(),
                "Set background and image under [package.metadata.rnkit.splash]",
            )
            .optional(),
        );
    }
    let local: Vec<_> = config
        .vars
        .iter()
        .filter(|(_, value)| {
            ["127.0.0.1", "localhost", "10.0.2.2", "http://"]
                .iter()
                .any(|part| value.contains(part))
        })
        .map(|(name, _)| name.as_str())
        .collect();
    if !config.vars.is_empty() {
        all.push(
            Check::new(
                "VARIABLES",
                match app.environment() {
                    Some(name) => format!("Variables of {name}"),
                    None => "Variables".into(),
                },
                local.is_empty(),
                &format!(
                    "{} names a local or unencrypted address. Choose the environment for the store with --env",
                    local.join(", ")
                ),
            )
            .optional(),
        );
    }
    all.extend(signing(app, target, &host));
    all
}

fn signing(app: &Project, target: Target, host: &str) -> Vec<Check> {
    let config = app.config();
    let mut all = Vec::new();
    match target {
        Target::Ios => {
            all.push(Check::new(
                "SIGNING",
                "Apple team",
                app.ios_team().is_some(),
                "Set team under [package.metadata.rnkit.ios]",
            ));
            all.push(
                Check::new(
                    "CERTIFICATE",
                    "Distribution certificate",
                    identities().contains("Distribution") || env::var_os("RNKIT_APPLE_KEY").is_some(),
                    "Xcode can sign with a certificate that Apple keeps. Otherwise add one in Xcode, Settings, Accounts",
                )
                .optional(),
            );
            all.push(
                Check::new(
                    "PRIVACY",
                    "Privacy manifest of the app",
                    !config.ios.privacy.is_empty() || host.contains("PrivacyInfo.xcprivacy"),
                    "The build declares what the kit uses. Name the data that the app collects under [package.metadata.rnkit.ios.privacy]",
                )
                .optional(),
            );
        }
        Target::Android => {
            let store = app.keystore();
            let ready = match &store {
                Some(file) => file.is_file(),
                None => host.contains("signingConfig"),
            };
            all.push(Check::new(
                "SIGNING",
                "Upload key",
                ready,
                "Set keystore and alias under [package.metadata.rnkit.android.signing]. keytool -genkeypair creates a keystore",
            ));
            if store.is_some() {
                all.push(
                    Check::new(
                        "PASSWORD",
                        "Password of the keystore",
                        env::var_os(STORE_PASSWORD).is_some(),
                        &format!("Set {STORE_PASSWORD} when you build with --signed"),
                    )
                    .optional(),
                );
            }
        }
        Target::Macos => {
            let identity = app.macos_identity();
            let known = identity
                .as_ref()
                .is_some_and(|name| identities().contains(name.as_str()));
            all.push(Check::new(
                "SIGNING",
                "Developer ID certificate",
                known,
                "Set identity under [package.metadata.rnkit.macos] to a certificate of security find-identity -v -p codesigning",
            ));
            all.push(
                Check::new(
                    "NOTARY",
                    "Notary profile",
                    env::var_os("RNKIT_NOTARY_PROFILE").is_some(),
                    "Save one with xcrun notarytool store-credentials and set RNKIT_NOTARY_PROFILE to its name",
                )
                .optional(),
            );
        }
        Target::Windows => {
            all.push(Check::new(
                "PUBLISHER",
                "Publisher",
                config.windows.publisher.is_some() || !host.contains("CN=RNKit Preview"),
                "Set publisher and publisher_name under [package.metadata.rnkit.windows], as Partner Center shows them",
            ));
            all.push(
                Check::new(
                    "SIGNING",
                    "Certificate",
                    env::var_os(WINDOWS_CERTIFICATE).is_some(),
                    "The Microsoft Store signs the package itself. For other downloads set RNKIT_WINDOWS_CERTIFICATE to a .pfx file",
                )
                .optional(),
            );
        }
        Target::Web => {}
    }
    all
}
