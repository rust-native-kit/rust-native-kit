//! What an app may ask for, and every other entry of a plist or a manifest.
//! The common names cover several platforms at once. Everything else is written
//! under its own platform with the name that the platform uses, so an entry
//! that Apple or Google adds later needs no new version of the kit.
use crate::{Config, emit::escape};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Table = BTreeMap<String, toml::Value>;

/// `true` where no platform asks for a reason, and the reason otherwise.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Permission {
    Used(bool),
    Reason(String),
}

struct Known {
    name: &'static str,
    /// Keys of an Info.plist. Each holds the reason.
    apple: &'static [&'static str],
    /// Permissions of Android, and the last API level that needs one. Zero has no end.
    android: &'static [(&'static str, u16)],
    /// A part of the kit that only such an app contains.
    feature: Option<&'static str>,
}
macro_rules! known {
    ($($name:literal [$($apple:literal)*] [$($android:literal $last:literal)*] $feature:expr;)*) => {
        &[$(Known {
            name: $name,
            apple: &[$($apple),*],
            android: &[$(($android, $last)),*],
            feature: $feature,
        }),*]
    };
}
const KNOWN: &[Known] = known! {
    "camera" ["NSCameraUsageDescription"] ["CAMERA" 0] Some("rust-native-kit/camera");
    "microphone" ["NSMicrophoneUsageDescription"] ["RECORD_AUDIO" 0] Some("rust-native-kit/microphone");
    "speech" ["NSSpeechRecognitionUsageDescription"] ["RECORD_AUDIO" 0] None;
    "photos" ["NSPhotoLibraryUsageDescription"]
        ["READ_MEDIA_IMAGES" 0 "READ_MEDIA_VIDEO" 0 "READ_EXTERNAL_STORAGE" 32]
        Some("rust-native-kit/photos");
    "photos_add" ["NSPhotoLibraryAddUsageDescription"] ["WRITE_EXTERNAL_STORAGE" 28] None;
    "music" ["NSAppleMusicUsageDescription"]
        ["READ_MEDIA_AUDIO" 0 "READ_EXTERNAL_STORAGE" 32] None;
    "location" ["NSLocationWhenInUseUsageDescription" "NSLocationUsageDescription"]
        ["ACCESS_COARSE_LOCATION" 0 "ACCESS_FINE_LOCATION" 0] Some("rust-native-kit/location");
    "location_always"
        ["NSLocationAlwaysAndWhenInUseUsageDescription" "NSLocationWhenInUseUsageDescription"
            "NSLocationUsageDescription"]
        ["ACCESS_COARSE_LOCATION" 0 "ACCESS_FINE_LOCATION" 0 "ACCESS_BACKGROUND_LOCATION" 0]
        Some("rust-native-kit/location");
    "contacts" ["NSContactsUsageDescription"] ["READ_CONTACTS" 0] None;
    "calendar" ["NSCalendarsFullAccessUsageDescription" "NSCalendarsUsageDescription"]
        ["READ_CALENDAR" 0 "WRITE_CALENDAR" 0] None;
    "reminders" ["NSRemindersFullAccessUsageDescription" "NSRemindersUsageDescription"] [] None;
    "motion" ["NSMotionUsageDescription"] ["ACTIVITY_RECOGNITION" 0] None;
    "bluetooth" ["NSBluetoothAlwaysUsageDescription"]
        ["BLUETOOTH_SCAN" 0 "BLUETOOTH_CONNECT" 0 "BLUETOOTH" 30 "BLUETOOTH_ADMIN" 30] None;
    "nfc" ["NFCReaderUsageDescription"] ["NFC" 0] None;
    "local_network" ["NSLocalNetworkUsageDescription"] ["NEARBY_WIFI_DEVICES" 0] None;
    "tracking" ["NSUserTrackingUsageDescription"]
        ["com.google.android.gms.permission.AD_ID" 0] None;
    "biometrics" ["NSFaceIDUsageDescription"] ["USE_BIOMETRIC" 0]
        Some("rust-native-kit/biometrics");
    "notifications" [] ["POST_NOTIFICATIONS" 0] None;
    "scheduled_notifications" [] ["POST_NOTIFICATIONS" 0 "RECEIVE_BOOT_COMPLETED" 0] None;
    "connection" [] ["ACCESS_NETWORK_STATE" 0] None;
    "push" [] ["POST_NOTIFICATIONS" 0 "INTERNET" 0] None;
    "internet" [] ["INTERNET" 0] None;
    "vibration" [] ["VIBRATE" 0] None;
};

/// A permission or feature of Android by its own name.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Named {
    Name(String),
    /// Any further attributes of the element, such as `maxSdkVersion`.
    Full {
        name: String,
        #[serde(flatten)]
        attributes: Table,
    },
}
impl Named {
    pub fn name(&self) -> &str {
        match self {
            Self::Name(name) | Self::Full { name, .. } => name,
        }
    }
    fn element(&self, tag: &str) -> Result<String> {
        let mut extra = String::new();
        if let Self::Full { attributes, .. } = self {
            extra = attributes_of(attributes)?;
        }
        Ok(format!(
            r#"<{tag} android:name="{}"{extra}/>"#,
            escape(self.name())
        ))
    }
}

impl Config {
    fn used(&self) -> impl Iterator<Item = (&'static Known, &Permission)> {
        KNOWN
            .iter()
            .filter_map(|known| Some((known, self.permissions.get(known.name)?)))
            .filter(|(_, value)| !matches!(value, Permission::Used(false)))
    }
    /// Features of the kit that bring in the code for a permission.
    pub(crate) fn kit_features(&self) -> Vec<&'static str> {
        let mut all: Vec<_> = self.used().filter_map(|(known, _)| known.feature).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    /// Join the reasons with the plist, so that everything after this reads one table.
    pub(crate) fn join_permissions(&mut self) -> Result<()> {
        for name in self.permissions.keys() {
            ensure!(
                KNOWN.iter().any(|known| known.name == name),
                "unknown permission {name}. The common names are {}. Write any other under ios.plist or android.permissions with the platform's own name",
                KNOWN.iter().map(|k| k.name).collect::<Vec<_>>().join(", ")
            );
        }
        let mut reasons = BTreeMap::new();
        for (known, value) in self.used() {
            match value {
                Permission::Reason(text) => {
                    ensure!(
                        !text.trim().is_empty() && !text.chars().any(char::is_control),
                        "permissions.{} needs a readable reason",
                        known.name
                    );
                    for key in known.apple {
                        // A more specific permission may share a key.
                        reasons.entry(*key).or_insert_with(|| text.clone());
                    }
                }
                Permission::Used(_) => ensure!(
                    known.apple.is_empty(),
                    "permissions.{} needs the reason that the person reads, as a text",
                    known.name
                ),
            }
        }
        for (key, text) in reasons {
            ensure!(
                !self.app.usage.contains_key(key)
                    && !self.ios.plist.contains_key(key)
                    && !self.macos.plist.contains_key(key),
                "{key} is set twice. Keep the one in permissions"
            );
            self.app.usage.insert(key.into(), text);
        }
        Ok(())
    }
    /// Every permission for the manifest, without repetition.
    pub(crate) fn android_permissions(&self) -> Vec<Named> {
        let mut all: Vec<Named> = self.android.permissions.clone();
        for (known, _) in self.used() {
            for (name, last) in known.android {
                let name = if name.contains('.') {
                    (*name).to_owned()
                } else {
                    format!("android.permission.{name}")
                };
                if all.iter().any(|other| other.name() == name) {
                    continue;
                }
                all.push(if *last == 0 {
                    Named::Name(name)
                } else {
                    let last = toml::Value::Integer((*last).into());
                    Named::Full {
                        name,
                        attributes: [("maxSdkVersion".to_owned(), last)].into(),
                    }
                });
            }
        }
        all
    }
}

fn scalar(value: &toml::Value) -> Result<String> {
    Ok(match value {
        toml::Value::String(text) => text.clone(),
        toml::Value::Integer(n) => n.to_string(),
        toml::Value::Float(n) => n.to_string(),
        toml::Value::Boolean(on) => on.to_string(),
        _ => bail!("an attribute of a manifest is a text, a number or a boolean"),
    })
}
/// ` android:key="value"` for each entry. A key with a prefix keeps it.
pub(crate) fn attributes_of(table: &Table) -> Result<String> {
    let mut all = String::new();
    for (key, value) in table {
        ensure!(
            !key.is_empty()
                && key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b':' | b'-')),
            "invalid attribute {key:?}"
        );
        let prefix = if key.contains(':') { "" } else { "android:" };
        all.push_str(&format!(r#" {prefix}{key}="{}""#, escape(&scalar(value)?)));
    }
    Ok(all)
}
pub(crate) fn elements(tag: &str, all: &[Named]) -> Result<String> {
    all.iter().map(|one| one.element(tag)).collect()
}
pub(crate) fn meta_data(table: &Table) -> Result<String> {
    let mut all = String::new();
    for (name, value) in table {
        let name = escape(name);
        let value = scalar(value)?;
        // `@xml/paths` names a resource file instead of holding a value.
        let kind = if value.starts_with("@xml/") {
            "resource"
        } else {
            "value"
        };
        all.push_str(&format!(
            r#"<meta-data android:name="{name}" android:{kind}="{}"/>"#,
            escape(&value)
        ));
    }
    Ok(all)
}

/// One value of a property list.
fn value(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => format!("<string>{}</string>", escape(text)),
        toml::Value::Integer(n) => format!("<integer>{n}</integer>"),
        toml::Value::Float(n) => format!("<real>{n}</real>"),
        toml::Value::Boolean(on) => format!("<{on}/>"),
        toml::Value::Datetime(date) => format!("<date>{date}</date>"),
        toml::Value::Array(all) => {
            format!(
                "<array>{}</array>",
                all.iter().map(self::value).collect::<String>()
            )
        }
        toml::Value::Table(table) => format!(
            "<dict>{}</dict>",
            entries(table.iter().map(|(key, value)| (key.as_str(), value)))
        ),
    }
}
pub(crate) fn entries<'a>(all: impl IntoIterator<Item = (&'a str, &'a toml::Value)>) -> String {
    all.into_iter()
        .map(|(key, entry)| format!("<key>{}</key>{}", escape(key), value(entry)))
        .collect()
}
pub(crate) fn document(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>{body}</dict></plist>"#
    )
}
