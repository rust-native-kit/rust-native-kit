//! Native inputs accompanying normal Cargo dependencies. This module is only
//! used by the build tool. Rust-only crates need no metadata or registration.
mod graph;
mod native;
mod sdk;
mod stage;
#[cfg(test)]
mod tests;
use super::{Project, Target};
use anyhow::{Context, Result, bail, ensure};
pub(crate) use graph::{Built, Graph};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    schema: u32,
    id: String,
    #[serde(default)]
    optional: bool,
    #[serde(default)]
    when_any: Vec<String>,
    android: Option<Inputs>,
    ios: Option<Inputs>,
    macos: Option<Inputs>,
    windows: Option<Inputs>,
    web: Option<Inputs>,
}
fn packages(value: &serde_json::Value) -> Result<Vec<Spec>> {
    if value.is_array() {
        Ok(serde_json::from_value(value.clone())?)
    } else {
        Ok(vec![serde_json::from_value(value.clone())?])
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
struct Inputs {
    sources: Vec<String>,
    entry: Option<String>,
    artifacts: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    keep_classes: Vec<String>,
    /// Services for the Android manifest, which only the app itself can start.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    services: Vec<Service>,
    /// Content providers for the Android manifest. Another app reads from them
    /// only what this one lends it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    providers: Vec<Provider>,
    /// Plain values for the application in the Android manifest.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    meta_data: BTreeMap<String, String>,
    frameworks: Vec<String>,
    permissions: Vec<String>,
    minimum: Option<String>,
}

/// An Android service of the package and the message that it takes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Service {
    name: String,
    action: Option<String>,
}

/// A content provider of the package. Its authority stands behind the
/// identifier of the app, since no two apps may have the same one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Provider {
    name: String,
    authority: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Extension {
    pub id: String,
    pub via: String,
    #[serde(skip)]
    root: PathBuf,
    #[serde(skip)]
    local: bool,
    #[serde(flatten)]
    inputs: Inputs,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub target: Target,
    pub installed: Vec<Extension>,
    pub skipped: Vec<String>,
}
fn identifier(s: &str) -> bool {
    s.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn segment(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
}
fn validate_entry(target: Target, entry: &str, sources: &[String]) -> Result<()> {
    if target == Target::Web {
        ensure!(
            sources.iter().any(|s| s == entry),
            "web entry {entry} is missing from sources"
        );
    } else {
        ensure!(
            entry.split('.').all(identifier),
            "invalid {} entry {entry:?}",
            target.name()
        );
    }
    Ok(())
}
fn version(s: &str) -> Result<[u32; 4]> {
    let mut parts = [0; 4];
    for (i, text) in s.split('.').enumerate() {
        ensure!(
            i < 4 && !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()),
            "invalid minimum version {s}"
        );
        parts[i] = text.parse()?;
    }
    Ok(parts)
}
impl Plan {
    pub(crate) fn new(target: Target) -> Self {
        Self {
            target,
            installed: Vec::new(),
            skipped: Vec::new(),
        }
    }
    /// Files from local path dependencies only. Registry and git caches
    /// are immutable Cargo inputs and should never be watched recursively.
    pub fn local_inputs(&self) -> Result<BTreeSet<PathBuf>> {
        let mut paths = BTreeSet::new();
        for package in self.installed.iter().filter(|p| p.local) {
            let manifest = package.root.join("Cargo.toml");
            paths.insert(manifest.canonicalize()?);
            for source in &package.inputs.sources {
                paths.insert(package.source(source)?);
                paths.insert(package.root.join(source));
            }
        }
        Ok(paths)
    }

    fn add(
        &mut self,
        spec: Spec,
        dir: &Path,
        features: &BTreeSet<String>,
        via: &str,
        local: bool,
    ) -> Result<()> {
        let id = spec.id;
        ensure!(
            spec.schema == 1,
            "extension {id} needs schema {}, this CLI supports 1",
            spec.schema
        );
        ensure!(
            id.len() <= 120 && id.split('.').all(segment) && id == id.to_ascii_lowercase(),
            "invalid extension ID {id:?}"
        );
        for pattern in &spec.when_any {
            ensure!(
                !pattern.trim_end_matches('*').is_empty()
                    && !pattern.strip_suffix('*').unwrap_or(pattern).contains('*'),
                "invalid feature pattern {pattern}"
            );
        }
        if !spec.when_any.is_empty()
            && !spec
                .when_any
                .iter()
                .any(|pattern| match pattern.strip_suffix('*') {
                    Some(prefix) => features.iter().any(|f| f.starts_with(prefix)),
                    None => features.contains(pattern),
                })
        {
            return Ok(());
        }
        let options = match self.target {
            Target::Android => spec.android,
            Target::Ios => spec.ios,
            Target::Macos => spec.macos,
            Target::Windows => spec.windows,
            Target::Web => spec.web,
        };
        let Some(inputs) = options else {
            if spec.optional {
                self.skipped.push(id);
                return Ok(());
            }
            bail!(
                "required extension {id} does not support {}",
                self.target.name()
            )
        };
        if let Some(old) = self.installed.iter().find(|e| e.id == id) {
            bail!("duplicate extension {id} from {} and {via}", old.via)
        }
        let root = dir.canonicalize()?;
        let package = Extension {
            id,
            via: via.into(),
            root,
            local,
            inputs,
        };
        package
            .validate(self.target)
            .with_context(|| format!("extension {}", package.id))?;
        self.installed.push(package);
        Ok(())
    }
    fn validate(&self) -> Result<()> {
        let mut artifacts = BTreeMap::new();
        let mut entries = BTreeMap::new();
        for package in &self.installed {
            if let Some(entry) = &package.inputs.entry
                && self.target != Target::Web
                && let Some(old) = entries.insert(entry, &package.via)
            {
                bail!(
                    "conflicting native entry {entry} from {old} and {}",
                    package.via
                )
            }
            for artifact in &package.inputs.artifacts {
                let (key, value) = artifact.rsplit_once(':').context("missing version")?;
                let identity = if self.target == Target::Windows {
                    key.to_ascii_lowercase()
                } else {
                    key.to_owned()
                };
                if let Some((prior, version, path)) =
                    artifacts.insert(identity, (key, value, &package.via))
                {
                    ensure!(
                        value == version && key == prior,
                        "conflicting versions or spelling of {key} ({prior}:{version} via {path}, {value} via {})",
                        package.via
                    );
                }
            }
        }
        Ok(())
    }
    pub(crate) fn requirements(&self, project: &Project) -> Result<()> {
        let floor = match self.target {
            Target::Web => None,
            Target::Android => Some(project.config.android.min_sdk.unwrap_or(28).to_string()),
            Target::Ios => Some("16.0".into()),
            Target::Macos => Some(
                if cfg!(target_arch = "aarch64") {
                    "11.0"
                } else {
                    "10.15"
                }
                .into(),
            ),
            Target::Windows => Some("10.0.19041.0".into()),
        };
        for package in &self.installed {
            if let Some(min) = &package.inputs.minimum {
                let host = floor
                    .as_ref()
                    .context("web uses capability checks, omit minimum")?;
                ensure!(
                    version(min)? <= version(host)?,
                    "{} (via {}) requires {} {min}, configured minimum is {host}",
                    package.id,
                    package.via,
                    self.target.name()
                );
            }
            for permission in &package.inputs.permissions {
                let allowed = match self.target {
                    Target::Android => super::android::has_permission(project, permission)?,
                    Target::Macos | Target::Ios => {
                        project.config.app.usage.contains_key(permission)
                    }
                    _ => false,
                };
                ensure!(
                    allowed,
                    "{} (via {}) requires {permission}. Declare it in the app's {} before using the extension.",
                    package.id,
                    package.via,
                    if self.target == Target::Android {
                        "Cargo.toml under [package.metadata.rnkit.permissions] or android.permissions"
                    } else {
                        "Cargo.toml under [package.metadata.rnkit.permissions] or app.usage"
                    }
                );
            }
        }
        Ok(())
    }
}
impl Extension {
    fn source(&self, name: &str) -> Result<PathBuf> {
        ensure!(
            name.split('/').all(|part| part.split('.').all(segment)),
            "invalid relative source path {name:?}"
        );
        let path = self
            .root
            .join(name)
            .canonicalize()
            .with_context(|| format!("missing source {name}"))?;
        ensure!(
            path.starts_with(&self.root) && path.is_file(),
            "source {name} leaves the package or is not a file"
        );
        Ok(path)
    }
    fn validate(&self, target: Target) -> Result<()> {
        let input = &self.inputs;
        if let Some(entry) = &input.entry {
            validate_entry(target, entry, &input.sources)?;
        }
        let mut names = BTreeSet::new();
        for file in &input.sources {
            let source = self.source(file)?;
            let staged = Path::new(file);
            ensure!(
                staged.extension() == source.extension(),
                "source extension changes when resolved: {file}"
            );
            let suffix = staged.extension().and_then(|s| s.to_str()).unwrap_or("");
            ensure!(
                matches!(
                    (target, suffix),
                    (Target::Android, "kt" | "java")
                        | (Target::Ios | Target::Macos, "swift")
                        | (Target::Windows, "cs")
                        | (Target::Web, "js" | "mjs")
                ),
                "unexpected {} source {file}",
                target.name()
            );
            ensure!(
                names.insert(file.to_ascii_lowercase()),
                "duplicate source {file}"
            );
        }
        ensure!(
            !input.sources.is_empty()
                || !input.artifacts.is_empty()
                || !input.frameworks.is_empty(),
            "extension has no native inputs for {}",
            target.name()
        );
        ensure!(
            input.sources.is_empty() || input.entry.is_some() || target != Target::Web,
            "web sources need a module entry"
        );
        for artifact in &input.artifacts {
            let n = match target {
                Target::Windows => 2,
                Target::Android => 3,
                _ => bail!("artifacts are only supported on Android and Windows"),
            };
            ensure!(
                artifact.split(':').count() == n
                    && artifact.split([':', '.']).all(segment)
                    && artifact
                        .rsplit(':')
                        .next()
                        .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit())),
                "invalid dependency {artifact:?}, pin an exact version"
            );
        }
        // Only JVM binary names and package subtrees. The rule syntax is
        // owned by the build tool, never copied from package metadata.
        for class in &input.keep_classes {
            let path = class.strip_suffix(".**").unwrap_or(class);
            ensure!(
                target == Target::Android
                    && class.len() <= 512
                    && path.contains('.')
                    && path.split('.').all(|part| part.split('$').all(identifier)),
                "invalid Android keep_classes entry {class:?}"
            );
        }
        ensure!(
            target == Target::Android
                || (input.services.is_empty()
                    && input.providers.is_empty()
                    && input.meta_data.is_empty()),
            "services, providers and meta_data are only supported on Android"
        );
        let names = input
            .services
            .iter()
            .flat_map(|service| std::iter::once(&service.name).chain(&service.action))
            .chain(input.providers.iter().flat_map(|p| [&p.name, &p.authority]))
            .chain(input.meta_data.keys());
        for name in names {
            ensure!(
                name.split('.').all(identifier),
                "invalid name {name:?} for the Android manifest"
            );
        }
        for name in &input.frameworks {
            ensure!(
                matches!(target, Target::Ios | Target::Macos) && identifier(name),
                "invalid Apple framework {name:?}"
            );
        }
        for permission in &input.permissions {
            ensure!(
                matches!(target, Target::Android | Target::Ios | Target::Macos)
                    && permission.split('.').all(identifier),
                "invalid permission {permission:?}"
            );
        }
        Ok(())
    }
}
