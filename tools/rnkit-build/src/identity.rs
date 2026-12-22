//! Who the app is on each platform: its identifier, version, environment and
//! web domains. An app that sets none of these keeps the values of its hosts.
use crate::{Config, Project, Target};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path, path::PathBuf, sync::OnceLock};

/// Settings that replace those of the app while this environment is chosen.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Environment {
    /// Follows every identifier, so that both apps fit on one device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_suffix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schemes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub vars: BTreeMap<String, String>,
}

static CHOSEN: OnceLock<String> = OnceLock::new();

/// Choose the environment for every project that this process reads. Without
/// a choice the variable `RNKIT_ENV` decides, for Xcode and other callers.
pub fn choose_environment(name: String) {
    let _ = CHOSEN.set(name);
}
pub(crate) fn chosen_environment() -> Option<String> {
    CHOSEN
        .get()
        .cloned()
        .or_else(|| std::env::var("RNKIT_ENV").ok())
        .filter(|name| !name.is_empty())
}

fn variable(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Letters and digits in at least two parts fit every platform. Apple also
/// takes a hyphen and Android an underscore, each only under its own table.
fn valid_id(id: &str, extra: &[u8]) -> bool {
    id.len() <= 155
        && id.split('.').count() > 1
        && id.split('.').all(|part| {
            part.starts_with(|c: char| c.is_ascii_alphabetic())
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || extra.contains(&b))
        })
}

pub(crate) fn check_id(id: &str) -> Result<()> {
    ensure!(
        valid_id(id, b""),
        "invalid identifier {id:?}. Use parts of letters and digits such as com.example.notes"
    );
    Ok(())
}

fn valid_domain(domain: &str) -> bool {
    let host = domain.strip_prefix("*.").unwrap_or(domain);
    host.len() <= 253
        && host.contains('.')
        && host.split('.').all(|part| {
            !part.is_empty()
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

impl Config {
    /// Put the chosen environment over the settings of the app.
    pub(crate) fn apply(&mut self, name: Option<&str>) -> Result<()> {
        for (name, env) in &self.env {
            ensure!(
                variable(name) && name.bytes().all(|b| !b.is_ascii_uppercase()),
                "invalid environment name {name:?}. Use lowercase letters, digits and _"
            );
            if let Some(suffix) = &env.id_suffix {
                ensure!(
                    suffix.starts_with('.') && valid_id(&format!("a{suffix}"), b""),
                    "env.{name}.id_suffix must look like \".dev\""
                );
            }
        }
        for key in self
            .vars
            .keys()
            .chain(self.env.values().flat_map(|env| env.vars.keys()))
        {
            ensure!(
                variable(key),
                "invalid variable {key:?}. Use letters, digits and _"
            );
        }
        let Some(name) = name else {
            return self.valid_ids();
        };
        let env = self.env.get(name).cloned().with_context(|| {
            let all: Vec<_> = self.env.keys().map(String::as_str).collect();
            if all.is_empty() {
                format!(
                    "this app has no environment {name}. Add [package.metadata.rnkit.env.{name}]"
                )
            } else {
                format!(
                    "this app has no environment {name}. It has {}",
                    all.join(", ")
                )
            }
        })?;
        if let Some(suffix) = &env.id_suffix {
            let ids = [
                &mut self.app.id,
                &mut self.ios.id,
                &mut self.macos.id,
                &mut self.android.id,
            ];
            let mut any = false;
            for id in ids.into_iter().flatten() {
                id.push_str(suffix);
                any = true;
            }
            ensure!(any, "env.{name}.id_suffix needs an id under app");
        }
        if let Some(name) = env.display_name {
            self.app.display_name = name;
        }
        if let Some(icon) = env.icon {
            self.app.icon = Some(icon);
            // The layers of the Android icon show the app, not this environment.
            self.android.icon = None;
        }
        if let Some(schemes) = env.schemes {
            self.app.schemes = schemes;
        }
        self.vars.extend(env.vars);
        self.valid_ids()
    }

    fn valid_ids(&self) -> Result<()> {
        for (name, id, extra) in [
            ("app", &self.app.id, b"".as_slice()),
            ("ios", &self.ios.id, b"-"),
            ("macos", &self.macos.id, b"-"),
            ("android", &self.android.id, b"_"),
        ] {
            if let Some(id) = id {
                ensure!(
                    valid_id(id, extra),
                    "invalid {name}.id {id:?}. Use parts of letters and digits such as com.example.notes"
                );
            }
        }
        ensure!(
            self.app
                .build
                .is_none_or(|n| (1..=2_100_000_000).contains(&n)),
            "app.build must be a whole number from 1"
        );
        for (i, domain) in self.app.domains.iter().enumerate() {
            ensure!(
                valid_domain(domain),
                "invalid app.domains entry {domain:?}. Use a lowercase host such as example.com, without https://"
            );
            ensure!(
                !self.app.domains[..i].contains(domain),
                "duplicate domain {domain}"
            );
        }
        // One place decides each value. Two would drift apart.
        for (key, other) in [
            ("PRODUCT_BUNDLE_IDENTIFIER", self.id(Target::Ios).is_some()),
            ("MARKETING_VERSION", self.app.build.is_some()),
            ("CURRENT_PROJECT_VERSION", self.app.build.is_some()),
        ] {
            ensure!(
                !(other && self.ios.settings.contains_key(key)),
                "ios.settings.{key} is also set by app.id or app.build. Keep one"
            );
        }
        ensure!(
            self.app.domains.is_empty()
                || !self
                    .ios
                    .entitlements
                    .contains_key("com.apple.developer.associated-domains"),
            "ios.entitlements lists associated domains that app.domains also sets. Keep one"
        );
        if let Some(name) = &self.windows.identity {
            ensure!(
                (3..=50).contains(&name.len())
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-'),
                "windows.identity needs 3 to 50 letters, digits, dots or hyphens"
            );
        }
        Ok(())
    }

    /// The identifier that Cargo.toml gives this platform, if any.
    pub fn id(&self, target: Target) -> Option<&str> {
        match target {
            Target::Ios => self.ios.id.as_ref(),
            Target::Macos => self.macos.id.as_ref(),
            Target::Android => self.android.id.as_ref(),
            Target::Windows => self.windows.identity.as_ref(),
            Target::Web => None,
        }
        .or(self.app.id.as_ref())
        .map(String::as_str)
    }
}

/// The version of the package, also when the workspace sets it.
pub(crate) fn version(manifest: &Path, own: Option<&toml::Value>) -> Result<String> {
    let text = match own {
        None => "0.0.0".to_owned(),
        Some(toml::Value::String(text)) => text.clone(),
        Some(_) => {
            let folder = std::path::absolute(manifest)?;
            folder
                .ancestors()
                .skip(1)
                .filter_map(|dir| std::fs::read_to_string(dir.join("Cargo.toml")).ok())
                .filter_map(|text| toml::from_str::<toml::Value>(&text).ok())
                .find_map(|file| {
                    let version = file.get("workspace")?.get("package")?.get("version")?;
                    version.as_str().map(str::to_owned)
                })
                .context("version.workspace needs a version under [workspace.package]")?
        }
    };
    ensure!(
        numbers(&text).is_some(),
        "version {text:?} needs three numbers such as 1.4.0"
    );
    Ok(text)
}
fn numbers(version: &str) -> Option<[u32; 3]> {
    let plain = version.split(['-', '+']).next()?;
    let mut parts = plain.split('.').map(|part| part.parse().ok());
    let all = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(all)
}

impl Project {
    pub fn version(&self) -> &str {
        &self.version
    }
    /// The environment that this project was read with.
    pub fn environment(&self) -> Option<&str> {
        self.environment.as_deref()
    }
    /// Apple and Windows take only the numbers of a version.
    pub(crate) fn plain_version(&self) -> String {
        let [a, b, c] = numbers(&self.version).unwrap_or_default();
        format!("{a}.{b}.{c}")
    }

    /// What `rust_native::app` answers. Compiled into the kit, because no
    /// platform keeps the environment and its variables.
    pub(crate) fn facts(&self, target: Target) -> String {
        let build = self.config.app.build.map(|n| n.to_string());
        let mut all = vec![
            ("id", self.config.id(target).unwrap_or_default()),
            ("version", &self.version),
            ("build", build.as_deref().unwrap_or_default()),
            ("env", self.environment.as_deref().unwrap_or_default()),
        ];
        // Names of variables follow a marker and cannot meet those above.
        let vars: Vec<_> = self
            .config
            .vars
            .iter()
            .map(|(key, value)| (format!("${key}"), value))
            .collect();
        all.extend(
            vars.iter()
                .map(|(key, value)| (key.as_str(), value.as_str())),
        );
        all.iter()
            .map(|(key, value)| format!("{key}\u{1f}{value}"))
            .collect::<Vec<_>>()
            .join("\u{1e}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_fit_both_stores() {
        assert!(valid_id("org.example.notes2", b""));
        for bad in [
            "notes",
            "org..notes",
            "org.2notes",
            "org.my-notes",
            "org.my_notes",
        ] {
            assert!(!valid_id(bad, b""), "{bad}");
        }
        assert!(valid_id("org.my-notes", b"-") && valid_id("org.my_notes", b"_"));
    }

    #[test]
    fn versions_without_three_numbers_are_refused() {
        assert_eq!(numbers("1.4.2-beta.1+7"), Some([1, 4, 2]));
        assert!(numbers("1.4").is_none() && numbers("1.4.2.1").is_none());
    }

    #[test]
    fn domains_are_plain_hosts() {
        assert!(valid_domain("example.com") && valid_domain("*.example.com"));
        for bad in [
            "https://example.com",
            "Example.com",
            "localhost",
            "a.com/x",
            "-a.com",
        ] {
            assert!(!valid_domain(bad), "{bad}");
        }
    }
}
