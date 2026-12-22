//! What a push service needs in the build: the Firebase project of an Android
//! app, and the capability of an Apple app.
use crate::{Permission, Project, Table, Target, permissions};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{fs, path::Path, process::Command};

pub(crate) const IOS: &str = "aps-environment";
const MACOS: &str = "com.apple.developer.aps-environment";

impl Project {
    pub(crate) fn uses_push(&self) -> bool {
        self.config
            .permissions
            .get("push")
            .is_some_and(|value| !matches!(value, Permission::Used(false)))
    }

    /// The string resources that Firebase starts from, which are the ones that
    /// Google's own Gradle plugin writes from the same file.
    pub(crate) fn google_strings(&self) -> Result<String> {
        let Some(file) = &self.config.android.google_services else {
            return Ok(String::new());
        };
        let path = self.root.join(file);
        let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        google_strings(&text, self.config.id(Target::Android))
            .with_context(|| path.display().to_string())
    }
}

fn google_strings(text: &str, id: Option<&str>) -> Result<String> {
    let all: Value = serde_json::from_str(text)?;
    let clients = all["client"].as_array().context("no client")?;
    let package = |client: &Value| {
        client["client_info"]["android_client_info"]["package_name"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let client = match id {
        Some(id) => clients
            .iter()
            .find(|one| package(one) == id)
            .with_context(|| {
                format!(
                    "it has no app {id}, only {}. Add the app in the Firebase console and download the file again",
                    clients.iter().map(package).collect::<Vec<_>>().join(", ")
                )
            })?,
        None => {
            ensure!(
                clients.len() == 1,
                "it has several apps. Set id under [package.metadata.rnkit.app] to choose one"
            );
            &clients[0]
        }
    };
    let project = &all["project_info"];
    let key = &client["api_key"][0]["current_key"];
    let mut out = String::new();
    for (name, value, needed) in [
        (
            "google_app_id",
            &client["client_info"]["mobilesdk_app_id"],
            true,
        ),
        ("gcm_defaultSenderId", &project["project_number"], true),
        ("project_id", &project["project_id"], true),
        ("google_api_key", key, true),
        ("google_crash_reporting_api_key", key, false),
        ("google_storage_bucket", &project["storage_bucket"], false),
        ("firebase_database_url", &project["firebase_url"], false),
    ] {
        let Some(value) = value.as_str() else {
            ensure!(!needed, "it has no value for {name}");
            continue;
        };
        out.push_str(&format!(
            r#"<string name="{name}" translatable="false">{}</string>"#,
            crate::emit::escape(value)
        ));
    }
    Ok(out)
}

/// The capability of a Mac app only works together with the profile that
/// allows it. macOS does not start an app that claims it without one.
pub(crate) fn macos_profile(project: &Project, contents: &Path) -> Result<Option<Table>> {
    let mut all = project.config.macos.entitlements.clone();
    let Some(file) = &project.config.macos.profile else {
        if project.uses_push() && !all.contains_key(MACOS) {
            eprintln!(
                "Push stays off in this Mac app. Set profile under [package.metadata.rnkit.macos] to a Developer ID profile with push notifications"
            );
        }
        return Ok(None);
    };
    let path = project.root.join(file);
    let decoded = Command::new("security")
        .args(["cms", "-D", "-i"])
        .arg(&path)
        .output()?;
    ensure!(
        decoded.status.success(),
        "cannot read the profile {}",
        path.display()
    );
    let plist = tempfile::NamedTempFile::new()?;
    fs::write(plist.path(), &decoded.stdout)?;
    // An entitlement counts only as far as the profile grants it.
    let mut keys = vec![
        "com.apple.application-identifier",
        "com.apple.developer.team-identifier",
    ];
    if project.uses_push() {
        keys.push(MACOS);
    }
    for key in keys {
        if all.contains_key(key) {
            continue;
        }
        let output = Command::new("/usr/libexec/PlistBuddy")
            .args(["-c", &format!("Print :Entitlements:{key}")])
            .arg(plist.path())
            .output()?;
        ensure!(
            output.status.success(),
            "the profile {} does not allow {key}",
            path.display()
        );
        let mut value = String::from_utf8(output.stdout)?.trim().to_owned();
        // A profile for every app of the team ends in a star.
        if let (Some(team), Some(id)) = (value.strip_suffix(".*"), project.config.id(Target::Macos))
        {
            value = format!("{team}.{id}");
        }
        all.insert(key.into(), value.into());
    }
    fs::copy(&path, contents.join("embedded.provisionprofile"))?;
    Ok(Some(all))
}

/// The entitlements of an app for the App Store name the real service. Every
/// other build talks to the one for development.
pub(crate) fn for_distribution(project: &Project, entitlements: &Path) -> Result<()> {
    let mut all = project.capabilities(Target::Ios);
    if project.config.ios.entitlements.contains_key(IOS) || !all.contains_key(IOS) {
        return Ok(());
    }
    all.insert(IOS.into(), "production".into());
    let body = permissions::entries(all.iter().map(|(key, value)| (key.as_str(), value)));
    fs::write(entitlements, permissions::document(&body))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"project_info":{"project_number":"12","project_id":"notes"},"client":[
        {"client_info":{"mobilesdk_app_id":"1:12:android:a","android_client_info":{"package_name":"com.example.notes"}},"api_key":[{"current_key":"k"}]},
        {"client_info":{"mobilesdk_app_id":"1:12:android:b","android_client_info":{"package_name":"com.example.notes.dev"}},"api_key":[{"current_key":"k"}]}]}"#;

    #[test]
    fn firebase_values_belong_to_the_identifier_of_the_build() {
        let text = google_strings(FILE, Some("com.example.notes.dev")).unwrap();
        assert!(
            text.contains(r#"<string name="google_app_id" translatable="false">1:12:android:b<"#)
        );
        assert!(text.contains(r#"<string name="gcm_defaultSenderId" translatable="false">12<"#));
        let error = google_strings(FILE, Some("com.example.other")).unwrap_err();
        assert!(error.to_string().contains("com.example.notes.dev"));
        assert!(google_strings(FILE, None).is_err());
    }
}
