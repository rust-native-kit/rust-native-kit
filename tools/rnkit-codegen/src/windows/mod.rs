//! Bindings for the Windows App SDK. `windows-bindgen` writes one module for
//! every namespace under `Microsoft`. This module makes a crate of them: the
//! `windows` crate stands for the namespaces under `Windows`, every namespace
//! has a feature, and a table sets what the metadata declares next to what
//! Rust reaches.
mod adapter;
pub mod metadata;
pub mod scan;

use crate::{Error, Result, err};
use metadata::{Api, Declared, Kind, Role};
use scan::Module;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// The generator whose modules this code was written against.
pub const BINDGEN: &str = "0.104.0";

/// The metadata of the SDK packages in a NuGet package directory.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sources {
    pub files: Vec<PathBuf>,
    /// Every package that carries metadata, with its version.
    pub packages: Vec<(String, String)>,
    /// The version of the SDK as a whole.
    pub version: String,
}

const SDK: &str = "microsoft.windowsappsdk";
const WEB_VIEW: &str = "microsoft.web.webview2";

fn sorted(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(directory)
        .map_err(|error| Error(format!("{}: {error}", directory.display())))?
    {
        entries.push(entry?.path());
    }
    entries.sort();
    Ok(entries)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn metadata_files(directory: &Path) -> Result<Vec<PathBuf>> {
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let entries = sorted(directory)?;
    let mut files: Vec<PathBuf> = entries
        .iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "winmd")
        })
        .cloned()
        .collect();
    // A package may hold one set for each system version it supports. The
    // newest set declares the most.
    let numbers = |path: &PathBuf| -> Vec<u32> {
        file_name(path)
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    if let Some(newest) = entries
        .iter()
        .filter(|path| {
            path.is_dir() && file_name(path).starts_with(|first: char| first.is_ascii_digit())
        })
        .max_by_key(|path| numbers(path))
    {
        files.extend(metadata_files(newest)?);
    }
    Ok(files)
}

/// Finds the metadata of the Windows App SDK and of WebView2, which its
/// controls refer to, among restored NuGet packages.
pub fn discover(packages: &Path) -> Result<Sources> {
    let mut sources = Sources::default();
    for package in sorted(packages)? {
        let id = file_name(&package).to_lowercase();
        if !(id == WEB_VIEW || id == SDK || id.starts_with(&format!("{SDK}."))) || !package.is_dir()
        {
            continue;
        }
        let versions: Vec<PathBuf> = sorted(&package)?
            .into_iter()
            .filter(|path| path.is_dir())
            .collect();
        let [version] = versions.as_slice() else {
            let found: Vec<String> = versions.iter().map(|path| file_name(path)).collect();
            return err(format!(
                "{id} needs exactly one version in {}, found {}",
                packages.display(),
                if found.is_empty() {
                    "none".into()
                } else {
                    found.join(", ")
                }
            ));
        };
        let files = if id == WEB_VIEW {
            metadata_files(&version.join("lib"))?
        } else {
            metadata_files(&version.join("metadata"))?
        };
        if id == SDK {
            sources.version = file_name(version);
        }
        if !files.is_empty() {
            sources.packages.push((id, file_name(version)));
            sources.files.extend(files);
        }
    }
    if sources.version.is_empty() || sources.files.is_empty() {
        return err(format!(
            "{} holds no Windows App SDK. Restore a project that uses Microsoft.WindowsAppSDK first",
            packages.display()
        ));
    }
    Ok(sources)
}

/// What the `windows` crate has of the namespaces that the SDK refers to.
#[derive(Debug, Default)]
pub struct Provided {
    pub version: String,
    pub features: BTreeSet<String>,
    /// The module of every namespace asked for that the crate has, by its
    /// path under `Windows`.
    pub modules: BTreeMap<Vec<String>, Module>,
}

impl Provided {
    /// Reads the manifest of the crate in `directory` and the modules of
    /// the namespaces in `wanted`.
    pub fn read<'a>(
        directory: &Path,
        wanted: impl Iterator<Item = &'a Vec<String>>,
    ) -> Result<Self> {
        let manifest = directory.join("Cargo.toml");
        let text = fs::read_to_string(&manifest)
            .map_err(|error| Error(format!("{}: {error}", manifest.display())))?;
        let mut provided = Self::default();
        let (mut section, mut name) = (String::new(), String::new());
        for line in text.lines() {
            if let Some(header) = line.strip_prefix('[') {
                section = header.trim_end_matches(']').to_owned();
            } else if let Some((key, value)) = line.split_once(" = ") {
                let value = value.trim_matches('"');
                match (section.as_str(), key) {
                    ("package", "name") => name = value.to_owned(),
                    ("package", "version") => provided.version = value.to_owned(),
                    ("features", key) if !key.starts_with([' ', '"']) => {
                        provided.features.insert(key.to_owned());
                    }
                    _ => {}
                }
            }
        }
        if name != "windows" {
            return err(format!("{} is not the windows crate", directory.display()));
        }
        for path in wanted {
            let file = path
                .iter()
                .fold(directory.join("src/Windows"), |file, part| file.join(part))
                .join("mod.rs");
            if file.exists() {
                provided
                    .modules
                    .insert(path.clone(), Module::read(&fs::read_to_string(file)?));
            }
        }
        Ok(provided)
    }
}

/// How the namespaces under `Windows` that the SDK refers to are supplied.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct System {
    /// The features of the `windows` crate that a feature here turns on.
    pub needs: BTreeMap<String, BTreeSet<String>>,
    /// The features of the `windows` crate that are always on.
    pub base: BTreeSet<String>,
    /// The namespaces that the `windows` crate leaves out. They stay as
    /// `windows-bindgen` wrote them.
    pub kept: BTreeSet<Vec<String>>,
    /// How many types come from the `windows` crate.
    pub shared: usize,
}

/// `Windows.Foundation` is not behind a feature in generated code.
const ALWAYS: &str = "Foundation";

impl System {
    /// `stubs` are the modules that `windows-bindgen` wrote for the
    /// namespaces under `Windows`: the types that signatures name, without
    /// their methods.
    pub fn plan(stubs: &BTreeMap<Vec<String>, Module>, provided: &Provided) -> Result<Self> {
        let mut system = Self::default();
        for (path, stub) in stubs {
            let Some(module) = provided.modules.get(path) else {
                system.kept.insert(path.clone());
                continue;
            };
            if stub.types.is_empty() {
                continue;
            }
            let feature = path.join("_");
            if !provided.features.contains(&feature) {
                return err(format!("the windows crate has no feature {feature}"));
            }
            let mut needs = BTreeSet::from([feature.clone()]);
            for name in stub.types.keys() {
                let Some(condition) = module.types.get(name) else {
                    return err(format!(
                        "the windows crate has Windows.{} without {name}. Only a namespace it leaves out whole can be kept as generated",
                        path.join(".")
                    ));
                };
                if condition.contains(['|', '!', '(', ':']) {
                    return err(format!(
                        "Windows.{}.{name} needs `{condition}` in the windows crate, which is not a list of features",
                        path.join(".")
                    ));
                }
                needs.extend(
                    condition
                        .split('+')
                        .filter(|part| !part.is_empty())
                        .map(str::to_owned),
                );
                system.shared += 1;
            }
            if feature == ALWAYS {
                system.base.extend(needs);
            } else {
                system.needs.insert(feature, needs);
            }
        }
        for path in &system.kept {
            let parent = &path[..path.len() - 1];
            if !parent.is_empty()
                && !system.kept.contains(parent)
                && !provided.modules.contains_key(parent)
            {
                return err(format!("Windows.{} has no parent module", path.join(".")));
            }
        }
        Ok(system)
    }

    /// The `Windows` module of the crate: the `windows` crate, with the
    /// kept namespaces added where they belong.
    fn module(&self) -> String {
        let mut text = String::from("pub mod Windows {\n    pub use ::windows::*;\n");
        self.children(&mut text, &mut Vec::new());
        text.push_str("}\n");
        text
    }

    fn children(&self, text: &mut String, path: &mut Vec<String>) {
        let below: BTreeSet<&String> = self
            .kept
            .iter()
            .filter(|kept| kept.len() > path.len() && kept.starts_with(path))
            .map(|kept| &kept[path.len()])
            .collect();
        for child in below {
            path.push(child.clone());
            let pad = "    ".repeat(path.len());
            let _ = writeln!(text, "{pad}#[cfg(feature = \"{}\")]", path.join("_"));
            if self.kept.contains(path) {
                let _ = writeln!(text, "{pad}#[rustfmt::skip]\n{pad}pub mod {child};");
            } else {
                let _ = writeln!(
                    text,
                    "{pad}pub mod {child} {{\n{pad}    pub use ::windows::{}::*;",
                    path.join("::")
                );
                self.children(text, path);
                let _ = writeln!(text, "{pad}}}");
            }
            path.pop();
        }
    }
}

/// The feature of a namespace: its path below the first name, as the
/// generated code spells it.
pub fn feature(namespace: &str) -> String {
    namespace
        .split_once('.')
        .map_or_else(String::new, |(_, rest)| rest.replace('.', "_"))
}

/// For the feature of each namespace, the other features that its types are
/// generated behind: those of a class it derives from or an interface it
/// requires. Without them the type is not there at all.
pub fn type_needs(
    api: &Api,
    modules: &BTreeMap<String, Module>,
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let mut needs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for found in &api.types {
        let condition = modules
            .get(&found.namespace)
            .and_then(|module| module.types.get(&found.name));
        let Some(condition) = condition.filter(|condition| !condition.is_empty()) else {
            continue;
        };
        if condition.contains(['|', '!', '(', ':']) {
            return err(format!(
                "{}.{} is generated on a condition that is not a list of features: {condition}",
                found.namespace, found.name
            ));
        }
        needs
            .entry(feature(&found.namespace))
            .or_default()
            .extend(condition.split('+').map(str::to_owned));
    }
    Ok(needs)
}

/// Every feature of the crate with what it turns on: the namespace above
/// it, the features of the `windows` crate that its signatures name, and
/// what `types` lists for it, so that every type of a namespace that is
/// turned on exists. `namespaces` are the paths below `Microsoft` and `used`
/// the features that generated code names.
pub fn features(
    namespaces: &BTreeSet<Vec<String>>,
    used: &BTreeSet<String>,
    system: &System,
    types: &BTreeMap<String, BTreeSet<String>>,
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let mut features: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let names = namespaces
        .iter()
        .chain(&system.kept)
        .map(|path| path.join("_"))
        .chain(system.needs.keys().cloned());
    for name in names.filter(|name| !name.is_empty()) {
        // A namespace is a module inside its parent.
        let mut name = name.as_str();
        features.entry(name.to_owned()).or_default();
        while let Some((parent, _)) = name.rsplit_once('_') {
            features
                .entry(name.to_owned())
                .or_default()
                .insert(parent.to_owned());
            features.entry(parent.to_owned()).or_default();
            name = parent;
        }
    }
    for (name, needs) in &system.needs {
        features
            .entry(name.clone())
            .or_default()
            .extend(needs.iter().map(|need| format!("windows/{need}")));
    }
    let named = used
        .iter()
        .chain(types.keys())
        .chain(types.values().flatten());
    if let Some(unknown) = named.clone().find(|name| !features.contains_key(*name)) {
        return err(format!(
            "generated code names the feature {unknown}, which no namespace has"
        ));
    }
    for (name, needs) in types {
        let feature = features.get_mut(name).expect("checked above");
        feature.extend(needs.iter().filter(|need| *need != name).cloned());
    }
    Ok(features)
}

/// One line of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The full name of the type.
    pub owner: String,
    /// `type`, `constructor`, `method` or `field` for a declaration.
    /// `implement` and `compose` for what Rust code can supply.
    pub kind: &'static str,
    pub key: String,
    /// The path or name in Rust, or why there is none.
    pub rust: std::result::Result<String, String>,
    pub features: String,
    pub deprecated: bool,
}

fn joined(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("+")
}

/// Sets every declaration next to its name in the generated modules.
/// `modules` are the generated modules by namespace.
pub fn table(api: &Api, modules: &BTreeMap<String, Module>) -> Vec<Row> {
    let mut rows = Vec::new();
    for found in &api.types {
        let module = modules.get(&found.namespace);
        let name = windows_metadata::trim_tick(&found.name);
        let owner = found.full_name();
        let feature = feature(&found.namespace);
        let condition = module.and_then(|module| module.types.get(name));
        rows.push(Row {
            owner: owner.clone(),
            kind: "type",
            key: found.kind.text().to_owned(),
            rust: match (condition, found.kind) {
                (Some(_), _) => Ok(format!(
                    "crate::{}::{name}",
                    found.namespace.replace('.', "::")
                )),
                (None, Kind::Attribute) => Err("an annotation, with nothing to call".into()),
                (None, Kind::Contract) => Err("a version marker, with nothing to call".into()),
                (None, _) => Err("not generated".into()),
            },
            features: joined(&[&feature, condition.map_or("", String::as_str)]),
            deprecated: found.deprecated,
        });
        let Some(module) = module.filter(|_| condition.is_some()) else {
            continue;
        };
        members(&mut rows, found, module, name, &feature);
        for interface in &found.implement {
            let (namespace, interface) = interface
                .rsplit_once('.')
                .unwrap_or((found.namespace.as_str(), interface.as_str()));
            let implementation = format!("{interface}_Impl");
            let exists = modules
                .get(namespace)
                .and_then(|module| module.types.get(&implementation));
            rows.push(Row {
                owner: owner.clone(),
                kind: "implement",
                key: if found.kind == Kind::Class {
                    interface.to_owned()
                } else {
                    String::new()
                },
                rust: match exists {
                    Some(_) => Ok(format!(
                        "crate::{}::{implementation}",
                        namespace.replace('.', "::")
                    )),
                    None => Err("no trait to implement".into()),
                },
                features: joined(&[&feature, exists.map_or("", String::as_str)]),
                deprecated: false,
            });
        }
        if found.kind == Kind::Delegate {
            let closure = module
                .members
                .get(name)
                .and_then(|members| members.get("new"));
            rows.push(Row {
                owner: owner.clone(),
                kind: "implement",
                key: String::new(),
                rust: match closure {
                    Some(_) => Ok("new".into()),
                    None => Err("no constructor from a closure".into()),
                },
                features: feature.clone(),
                deprecated: false,
            });
        }
    }
    rows
}

fn members(rows: &mut Vec<Row>, found: &Declared, module: &Module, name: &str, feature: &str) {
    let own = module.members.get(name);
    let mut taken: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for member in &found.members {
        let mut group = module.group(name, &member.rust);
        let method = member.key.split('(').next().unwrap_or_default();
        let interface = method
            .split_once('.')
            .map_or("", |(interface, _)| interface);
        let position = taken.entry((interface, &member.rust)).or_default();
        if !member.remover {
            *position += 1;
        }
        let mut identified = interface.is_empty();
        if member.role == Role::Field {
            group.retain(|n| *n == member.rust);
        } else if group.len() > 1 && !interface.is_empty() {
            let matches: Vec<_> = group
                .iter()
                .copied()
                .filter(|candidate| {
                    match module
                        .origins
                        .get(name)
                        .and_then(|origins| origins.get(*candidate))
                        .map(String::as_str)
                    {
                        Some("self") => found.default_interface.as_deref() == Some(interface),
                        origin => origin == Some(interface),
                    }
                })
                .collect();
            if !matches.is_empty() {
                group = matches;
                identified = true;
            }
        }
        let rust = if group.is_empty() {
            Err("not generated".to_owned())
        } else if group.len() > 1 && (!identified || member.remover) {
            Err(format!("unresolved overload of {}", member.rust))
        } else if member.remover {
            Ok(format!("{} -> EventRevoker", group[0]))
        } else if *position > group.len() {
            Err(format!(
                "no function for overload {position} of {}",
                member.rust
            ))
        } else if group.len() == 1 {
            Ok(group[0].to_owned())
        } else {
            Ok(group[*position - 1].to_owned())
        };
        let chosen = match &rust {
            Ok(_) if member.remover => group.first().copied(),
            Ok(name) => Some(name.as_str()),
            Err(_) => None,
        };
        let condition = chosen
            .and_then(|name| own?.get(name))
            .map_or("", String::as_str);
        rows.push(Row {
            owner: found.full_name(),
            kind: match member.role {
                Role::Constructor | Role::Composable => "constructor",
                Role::Method => "method",
                Role::Field => "field",
            },
            key: member.key.clone(),
            rust,
            features: joined(&[feature, condition]),
            deprecated: member.deprecated,
        });
        if member.role == Role::Composable {
            let compose = if member.rust == "new" {
                "compose".to_owned()
            } else {
                format!("{}_compose", member.rust)
            };
            let exists = own.and_then(|own| own.get(&compose));
            rows.push(Row {
                owner: found.full_name(),
                kind: "compose",
                key: member.key.clone(),
                rust: match exists {
                    Some(_) => Ok(compose),
                    None => Err("no function to derive with".into()),
                },
                features: joined(&[feature, exists.map_or("", String::as_str)]),
                deprecated: member.deprecated,
            });
        }
    }
}

/// The table as tab-separated text: type, kind, key, the name in Rust or `-`
/// and the reason, the features to turn on, and `deprecated`.
pub fn table_text(rows: &[Row]) -> String {
    let mut text = String::from("type\tkind\tkey\trust\tfeatures\tdeprecated\n");
    for row in rows {
        let rust = match &row.rust {
            Ok(name) => name.clone(),
            Err(reason) => format!("- {reason}"),
        };
        let _ = writeln!(
            text,
            "{}\t{}\t{}\t{rust}\t{}\t{}",
            row.owner,
            row.kind,
            row.key,
            row.features,
            if row.deprecated { "deprecated" } else { "" }
        );
    }
    text
}

fn manifest(features: &BTreeMap<String, BTreeSet<String>>, base: &BTreeSet<String>) -> String {
    let mut text = String::from(
        r#"# Generated by rnkit-codegen. Do not edit.
[package]
name = "rnkit-windows-sdk"
description = "Rust bindings for WinUI 3 and the Windows App SDK"
version.workspace = true
edition.workspace = true
repository.workspace = true
publish.workspace = true
license.workspace = true
homepage.workspace = true
keywords = ["bindings", "sdk", "windows", "winui"]
categories = ["api-bindings", "external-ffi-bindings"]

[package.metadata.docs.rs]
targets = ["x86_64-pc-windows-msvc"]

[lints.rust]
unused_must_use = "deny"

[target.'cfg(windows)'.dependencies]
"#,
    );
    let base: Vec<String> = base
        .iter()
        .map(|feature| format!("\"{feature}\""))
        .collect();
    let _ = writeln!(
        text,
        "windows = {{ workspace = true, features = [{}] }}",
        base.join(", ")
    );
    for name in [
        "collections",
        "core",
        "future",
        "numerics",
        "reference",
        "time",
    ] {
        let _ = writeln!(text, "windows-{name}.workspace = true");
    }
    // Written by hand next to the generated code, like the table is not.
    text.push_str("\n[[test]]\nname = \"supplied\"\nrequired-features = [\"UI_Xaml_Input\"]\n");
    text.push_str("\n[features]\ndefault = []\n# Every namespace.\nall = [\n");
    for name in features.keys().filter(|name| !name.starts_with('_')) {
        let _ = writeln!(text, "    \"{name}\",");
    }
    text.push_str("]\n");
    for (name, needs) in features {
        let needs: Vec<String> = needs.iter().map(|need| format!("\"{need}\"")).collect();
        let _ = writeln!(text, "{name} = [{}]", needs.join(", "));
    }
    text
}

fn library(sources: &Sources, provided: &Provided, system: &System) -> String {
    let mut text = format!(
        r#"// Generated by rnkit-codegen. Do not edit.
//! Rust bindings for the Windows App SDK, WinUI 3 included.
//!
//! Generated from Windows App SDK {} by windows-bindgen {BINDGEN}. Every
//! namespace under `Microsoft` is a module here at the same path, and is
//! compiled when its feature is on: `UI_Xaml_Controls` for
//! `Microsoft.UI.Xaml.Controls`.
//!
//! A feature turns on the namespaces above it and the ones that the types of
//! its namespace derive from, so every type of a namespace that is on
//! exists. A method is there when the namespaces of the types in its
//! signature are on as well. `api.tsv`, next to the manifest of this crate,
//! lists every declaration of the SDK with its name here and its features.
//! Features starting with an underscore support the kit's own adapter.
//! Enable the public namespace features when using the SDK directly.
//!
//! The system itself, every namespace under `Windows`, is the `windows` crate
//! {}. It is [`Windows`] here, so a type in a signature of this crate and the
//! same type in a program that uses the `windows` crate are one type. A
//! feature here turns on the features of that crate that its signatures need.
//!
//! An event is a method that takes the handler and returns the value that
//! takes it away again when dropped. A class that others derive from has
//! `compose`, which takes a Rust type that implements the overridable
//! interfaces of the class.
#![cfg(windows)]
#![allow(
    clippy::all,
    dead_code,
    deprecated,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_unsafe
)]
#![allow(rustdoc::all)]

/// What every binding here is made of: strings, errors, the conversions
/// between interfaces, and `implement` for a type that Windows calls. That
/// macro writes paths that start at `windows_core`, so a crate that uses it
/// has `windows-core` in its own manifest as well.
pub use windows_core;

#[rustfmt::skip]
pub mod Microsoft;

/// The system: the `windows` crate"#,
        sources.version, provided.version
    );
    if system.kept.is_empty() {
        text.push_str(".\n");
    } else {
        text.push_str(", and the namespaces that it leaves out.\n");
    }
    text.push_str(&system.module());
    text
}

/// What one run of the generator did.
#[derive(Debug, Default)]
pub struct Report {
    pub version: String,
    pub packages: Vec<(String, String)>,
    pub files: usize,
    pub namespaces: usize,
    pub features: usize,
    pub rows: Vec<Row>,
    /// Types that come from the `windows` crate, and its version.
    pub shared: usize,
    pub system: String,
    /// The namespaces under `Windows` that stay as generated.
    pub kept: Vec<String>,
}

impl Report {
    fn declared(row: &&Row) -> bool {
        matches!(row.kind, "type" | "constructor" | "method" | "field")
    }

    /// Declarations in the metadata, and how many of them Rust reaches.
    pub fn declarations(&self) -> (usize, usize) {
        let declared = self.rows.iter().filter(Self::declared);
        (
            declared.clone().count(),
            declared.filter(|row| row.rust.is_ok()).count(),
        )
    }

    /// Rows of `kind`, and how many of them have a name in Rust.
    pub fn count(&self, kind: &str) -> (usize, usize) {
        let rows = self.rows.iter().filter(|row| row.kind == kind);
        (
            rows.clone().count(),
            rows.filter(|row| row.rust.is_ok()).count(),
        )
    }

    /// Why declarations have no name in Rust, with how many each.
    pub fn reasons(&self) -> BTreeMap<String, usize> {
        let mut reasons = BTreeMap::new();
        for row in self.rows.iter().filter(Self::declared) {
            if let Err(reason) = &row.rust {
                let reason = if reason.starts_with("no function for overload") {
                    "no function for an overload"
                } else {
                    reason
                };
                *reasons.entry(reason.to_owned()).or_insert(0) += 1;
            }
        }
        reasons
    }
}

/// Runs `windows-bindgen` over `files` into `directory`.
fn write_modules(
    files: &[PathBuf],
    implement: &BTreeSet<String>,
    directory: &Path,
) -> Result<String> {
    fs::create_dir_all(directory.join("src"))?;
    fs::write(
        directory.join("Cargo.toml"),
        "[features]\n# generated features\n",
    )?;
    let mut bindgen = windows_bindgen::builder();
    bindgen
        .inputs(files)
        .input_default()
        .output(directory)
        .filter("Microsoft")
        .package()
        .full()
        .implements(implement);
    // windows-bindgen 0.104 writes every module and then fails on the feature
    // list of a namespace that is not under `Windows`. The features of this
    // crate are written here, so that failure is expected. The caller checks
    // that no module is missing.
    let message = Arc::new(Mutex::new(String::new()));
    let seen = message.clone();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut message) = seen.lock() {
            *message = info.to_string();
        }
    }));
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| bindgen.write()));
    std::panic::set_hook(hook);
    let message = message
        .lock()
        .map(|message| message.clone())
        .unwrap_or_default();
    Ok(message)
}

/// Reads every `mod.rs` below `root` by the path of its directory.
fn read_tree(root: &Path) -> Result<BTreeMap<Vec<String>, String>> {
    fn walk(
        directory: &Path,
        path: &mut Vec<String>,
        tree: &mut BTreeMap<Vec<String>, String>,
    ) -> Result<()> {
        for entry in sorted(directory)? {
            if entry.is_dir() {
                path.push(file_name(&entry));
                walk(&entry, path, tree)?;
                path.pop();
            } else if file_name(&entry) == "mod.rs" {
                tree.insert(path.clone(), fs::read_to_string(&entry)?);
            }
        }
        Ok(())
    }
    let mut tree = BTreeMap::new();
    if root.is_dir() {
        walk(root, &mut Vec::new(), &mut tree)?;
    }
    Ok(tree)
}

fn named_features(source: &str, used: &mut BTreeSet<String>) {
    const MARK: &str = "feature = \"";
    let mut rest = source;
    while let Some(start) = rest.find(MARK) {
        rest = &rest[start + MARK.len()..];
        if let Some(end) = rest.find('"') {
            used.insert(rest[..end].to_owned());
        }
    }
}

/// Gives a function that derives from a class the features of the function
/// that constructs it. windows-bindgen 0.104 writes the two as a pair, `Name`
/// and `Name_compose`, and puts the condition on the first only, so a crate
/// with some features off does not compile.
fn gate_compose(source: &str) -> String {
    let mut gated = String::with_capacity(source.len());
    // The condition above each function of the block being read.
    let mut conditions: BTreeMap<String, String> = BTreeMap::new();
    let mut above: Option<String> = None;
    let mut unfinished = false;
    for line in source.split_inclusive('\n') {
        if unfinished {
            unfinished = !line.trim_end().ends_with(")]");
            if let Some(condition) = &mut above {
                condition.push_str(line);
            }
        } else if line.starts_with("    #[cfg(") {
            unfinished = !line.trim_end().ends_with(")]");
            above = Some(line.to_owned());
        } else if let Some(rest) = line.strip_prefix("    pub fn ") {
            let end = rest
                .find(|next: char| next != '_' && !next.is_ascii_alphanumeric())
                .unwrap_or(rest.len());
            let name = &rest[..end];
            match above.take() {
                Some(condition) => {
                    conditions.insert(name.to_owned(), condition);
                }
                None => {
                    if let Some(condition) = name
                        .strip_suffix("_compose")
                        .and_then(|constructor| conditions.get(constructor))
                    {
                        gated.push_str(condition);
                    }
                }
            }
        } else {
            above = None;
            if line.starts_with("impl") {
                conditions.clear();
            }
        }
        gated.push_str(line);
    }
    gated
}

/// The first function that derives and does not ask for the features of
/// its constructor.
fn ungated_compose(module: &Module) -> Option<String> {
    module.members.iter().find_map(|(owner, members)| {
        members.iter().find_map(|(name, features)| {
            let constructor = members.get(name.strip_suffix("_compose")?)?;
            (constructor != features).then(|| format!("{owner}::{name}"))
        })
    })
}

fn write_tree(root: &Path, tree: &BTreeMap<Vec<String>, String>) -> Result<()> {
    for (path, source) in tree {
        let directory = path
            .iter()
            .fold(root.to_path_buf(), |directory, part| directory.join(part));
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("mod.rs"), source)?;
    }
    Ok(())
}

/// Generates the crate in `out` from the SDK packages in `packages`, next
/// to the `windows` crate whose source is in `windows`.
pub fn generate(packages: &Path, windows: &Path, out: &Path) -> Result<Report> {
    let sources = discover(packages)?;
    let api = Api::read(&sources.files)?;

    let scratch =
        std::env::temp_dir().join(format!("rnkit-codegen-windows-{}", std::process::id()));
    if scratch.exists() {
        fs::remove_dir_all(&scratch)?;
    }
    let failure = write_modules(&sources.files, &api.implementable(), &scratch)?;
    let mut microsoft = read_tree(&scratch.join("src/Microsoft"))?;
    let stubs = read_tree(&scratch.join("src/Windows"))?;
    fs::remove_dir_all(&scratch)?;
    for source in microsoft.values_mut() {
        *source = gate_compose(source);
    }

    let modules: BTreeMap<String, Module> = microsoft
        .iter()
        .map(|(path, source)| {
            let namespace: Vec<&str> = std::iter::once("Microsoft")
                .chain(path.iter().map(String::as_str))
                .collect();
            (namespace.join("."), Module::read(source))
        })
        .collect();
    if let Some(function) = modules.values().find_map(ungated_compose) {
        return err(format!(
            "{function} does not ask for the features of its constructor. The fix for that reads formatted code: is rustfmt installed?"
        ));
    }
    if let Some(missing) = api.types.iter().find(|found| {
        !matches!(found.kind, Kind::Attribute | Kind::Contract)
            && !modules.contains_key(&found.namespace)
    }) {
        return err(format!(
            "windows-bindgen {BINDGEN} wrote no module for {}: {failure}",
            missing.namespace
        ));
    }

    let stub_modules: BTreeMap<Vec<String>, Module> = stubs
        .iter()
        .filter(|(path, _)| !path.is_empty())
        .map(|(path, source)| (path.clone(), Module::read(source)))
        .collect();
    let provided = Provided::read(windows, stub_modules.keys())?;
    let system = System::plan(&stub_modules, &provided)?;
    let kept: BTreeMap<Vec<String>, String> = stubs
        .into_iter()
        .filter(|(path, _)| system.kept.contains(path))
        .collect();

    let mut used = BTreeSet::new();
    for source in microsoft.values().chain(kept.values()) {
        named_features(source, &mut used);
    }
    let namespaces: BTreeSet<Vec<String>> = microsoft.keys().cloned().collect();
    let mut features = features(&namespaces, &used, &system, &type_needs(&api, &modules)?)?;
    let rows = table(&api, &modules);
    let public_features = features.len();
    adapter::split(&mut features, &mut microsoft)?;

    for generated in ["src/Microsoft", "src/Windows"] {
        let stale = out.join(generated);
        if stale.exists() {
            fs::remove_dir_all(stale)?;
        }
    }
    write_tree(&out.join("src/Microsoft"), &microsoft)?;
    write_tree(&out.join("src/Windows"), &kept)?;
    fs::write(
        out.join("src/lib.rs"),
        library(&sources, &provided, &system),
    )?;
    fs::write(out.join("Cargo.toml"), manifest(&features, &system.base))?;
    fs::write(out.join("api.tsv"), table_text(&rows))?;

    Ok(Report {
        version: sources.version,
        packages: sources.packages,
        files: microsoft.len() + kept.len(),
        namespaces: microsoft.len(),
        features: public_features,
        rows,
        shared: system.shared,
        system: provided.version,
        kept: system
            .kept
            .iter()
            .map(|path| format!("Windows.{}", path.join(".")))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use metadata::Member;

    fn path(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    fn stubs(modules: &[(&[&str], &str)]) -> BTreeMap<Vec<String>, Module> {
        modules
            .iter()
            .map(|(names, source)| (path(names), Module::read(source)))
            .collect()
    }

    fn provided() -> Provided {
        Provided {
            version: "0.101.0".into(),
            features: set(&[
                "Foundation",
                "Storage",
                "Storage_Search",
                "Storage_Streams",
                "UI",
            ]),
            modules: stubs(&[
                (
                    &["Foundation"],
                    "pub struct Uri(u8); pub struct Deferral(u8);",
                ),
                (
                    &["Storage"],
                    "#[cfg(feature = \"Storage_Search\")] pub struct StorageFolder(u8); pub struct StorageFile(u8);",
                ),
                (&["Storage", "Streams"], "pub struct Buffer(u8);"),
                (&["UI"], "pub struct Color { pub A: u8 }"),
            ]),
        }
    }

    #[test]
    fn the_windows_crate_stands_for_the_system_and_the_rest_is_kept() {
        let wanted = stubs(&[
            (&["Foundation"], "pub struct Uri(u8);"),
            (&["Storage"], "pub struct StorageFolder(u8);"),
            (&["Storage", "Streams"], ""),
            (&["UI"], "pub struct Color { pub A: u8 }"),
            (&["UI", "Xaml"], ""),
            (
                &["UI", "Xaml", "Interop"],
                "pub struct TypeName { pub Kind: i32 }",
            ),
        ]);
        let system = System::plan(&wanted, &provided()).unwrap();
        // A type behind another feature of that crate turns that feature on.
        assert_eq!(system.needs["Storage"], set(&["Storage", "Storage_Search"]));
        assert_eq!(system.needs["UI"], set(&["UI"]));
        assert!(!system.needs.contains_key("Storage_Streams"));
        assert_eq!(system.base, set(&["Foundation"]));
        assert_eq!(system.shared, 3);
        assert_eq!(
            system.kept,
            BTreeSet::from([path(&["UI", "Xaml"]), path(&["UI", "Xaml", "Interop"])])
        );
        assert_eq!(
            system.module(),
            "pub mod Windows {\n    pub use ::windows::*;\n    #[cfg(feature = \"UI\")]\n    pub mod UI {\n        pub use ::windows::UI::*;\n        #[cfg(feature = \"UI_Xaml\")]\n        #[rustfmt::skip]\n        pub mod Xaml;\n    }\n}\n"
        );
    }

    #[test]
    fn a_type_missing_from_a_namespace_of_the_windows_crate_is_an_error() {
        let wanted = stubs(&[(
            &["UI"],
            "pub struct Color { pub A: u8 } pub struct Shade(u8);",
        )]);
        let error = System::plan(&wanted, &provided()).unwrap_err();
        assert!(
            error.to_string().contains("Windows.UI without Shade"),
            "{error}"
        );
    }

    #[test]
    fn a_feature_turns_on_its_parents_and_the_features_of_the_windows_crate() {
        let system = System {
            needs: BTreeMap::from([("Storage".to_owned(), set(&["Storage", "Storage_Search"]))]),
            kept: BTreeSet::from([path(&["UI", "Xaml"]), path(&["UI", "Xaml", "Interop"])]),
            ..System::default()
        };
        let namespaces =
            BTreeSet::from([path(&[]), path(&["UI"]), path(&["UI", "Xaml", "Controls"])]);
        let types = BTreeMap::from([(
            "UI_Xaml_Controls".to_owned(),
            set(&["UI", "UI_Xaml_Controls", "UI_Xaml_Interop"]),
        )]);
        let used = set(&["UI_Xaml", "Storage"]);
        let found = features(&namespaces, &used, &system, &types).unwrap();
        let listed: Vec<(&str, Vec<&str>)> = found
            .iter()
            .map(|(name, needs)| (name.as_str(), needs.iter().map(String::as_str).collect()))
            .collect();
        assert_eq!(
            listed,
            [
                ("Storage", vec!["windows/Storage", "windows/Storage_Search"]),
                ("UI", vec![]),
                ("UI_Xaml", vec!["UI"]),
                // The types of the namespace exist with its feature alone.
                ("UI_Xaml_Controls", vec!["UI", "UI_Xaml", "UI_Xaml_Interop"]),
                ("UI_Xaml_Interop", vec!["UI_Xaml"]),
            ]
        );
        let error = features(&namespaces, &set(&["Media"]), &system, &types).unwrap_err();
        assert!(error.to_string().contains("feature Media"), "{error}");
        let types = BTreeMap::from([("UI".to_owned(), set(&["Graphics"]))]);
        let error = features(&namespaces, &used, &system, &types).unwrap_err();
        assert!(error.to_string().contains("feature Graphics"), "{error}");
    }

    fn member(role: Role, key: &str, rust: &str) -> Member {
        Member {
            role,
            key: key.into(),
            rust: rust.into(),
            deprecated: false,
            remover: false,
        }
    }

    fn declared(name: &str, kind: Kind, members: Vec<Member>) -> Declared {
        Declared {
            namespace: "Microsoft.UI.Xaml".into(),
            name: name.into(),
            kind,
            deprecated: false,
            private: false,
            default_interface: None,
            members,
            implement: Vec::new(),
        }
    }

    #[test]
    fn every_declaration_is_set_next_to_what_was_generated() {
        let mut class = declared(
            "Window",
            Kind::Class,
            vec![
                member(Role::Composable, "IWindowFactory.CreateInstance", "new"),
                member(Role::Method, "IWindow.get_Title", "Title"),
                member(Role::Method, "IWindow.Load", "Load"),
                member(Role::Method, "IWindow.Load", "Load"),
                member(Role::Method, "IWindow.Show", "Show"),
                member(Role::Method, "IWindow2.Show", "Show"),
                member(Role::Method, "IWindow.add_Closed", "Closed"),
                Member {
                    remover: true,
                    ..member(Role::Method, "IWindow.remove_Closed", "Closed")
                },
                member(Role::Method, "IWindow.Hidden", "Hidden"),
            ],
        );
        class.implement.push("IWindowOverrides".into());
        let mut open = declared(
            "ICommand",
            Kind::Interface,
            vec![member(Role::Method, "Run", "Run")],
        );
        open.implement.push("ICommand".into());
        let api = Api {
            types: vec![
                class,
                open,
                declared(
                    "Handler",
                    Kind::Delegate,
                    vec![member(Role::Method, "Invoke", "Invoke")],
                ),
                declared(
                    "Mode",
                    Kind::Enum,
                    vec![member(Role::Field, "Self", "Self_")],
                ),
                declared("Marker", Kind::Attribute, vec![]),
                declared("Lost", Kind::Struct, vec![member(Role::Field, "X", "X")]),
            ],
        };
        let source = r#"
            pub struct Window(u8);
            impl Window {
                pub fn new() -> Self { todo!() }
                pub fn compose<T>(compose: T) -> Self { todo!() }
                #[cfg(feature = "UI_Text")]
                pub fn Title(&self) {}
                pub fn Load(&self) { windows_core::Interface::cast::<IWindow>(self); }
                pub fn Load2(&self) { windows_core::Interface::cast::<IWindow>(self); }
                pub fn Show(&self) { windows_core::Interface::cast::<IWindow2>(self); }
                pub fn Show2(&self) { windows_core::Interface::cast::<IWindow>(self); }
                pub fn Closed<F>(&self, handler: F) {}
            }
            pub trait IWindowOverrides_Impl { fn OnShow(&self); }
            windows_core::imp::define_winrt_interface!(ICommand, ICommand_Vtbl, 0);
            impl ICommand { pub fn Run(&self) {} }
            pub trait ICommand_Impl { fn Run(&self); }
            windows_core::imp::define_interface!(Handler, Handler_Vtbl, 0);
            impl Handler { pub fn new<F>(invoke: F) -> Self { todo!() } pub fn Invoke(&self) {} }
            pub struct Mode(pub i32);
            impl Mode { pub const Self_: Self = Self(2); }
        "#;
        let modules = BTreeMap::from([("Microsoft.UI.Xaml".to_owned(), Module::read(source))]);
        let rows = table(&api, &modules);
        let lines: Vec<String> = table_text(&rows)
            .lines()
            .skip(1)
            .map(|line| line.replace("Microsoft.UI.Xaml.", "").replace('\t', " "))
            .collect();
        assert_eq!(
            lines,
            [
                "Window type class crate::Microsoft::UI::Xaml::Window UI_Xaml ",
                "Window constructor IWindowFactory.CreateInstance new UI_Xaml ",
                "Window compose IWindowFactory.CreateInstance compose UI_Xaml ",
                "Window method IWindow.get_Title Title UI_Xaml+UI_Text ",
                // Overloads of one interface take numbers in its order.
                "Window method IWindow.Load Load UI_Xaml ",
                "Window method IWindow.Load Load2 UI_Xaml ",
                // The order of two interfaces is not in the metadata.
                "Window method IWindow.Show Show2 UI_Xaml ",
                "Window method IWindow2.Show Show UI_Xaml ",
                "Window method IWindow.add_Closed Closed UI_Xaml ",
                "Window method IWindow.remove_Closed Closed -> EventRevoker UI_Xaml ",
                "Window method IWindow.Hidden - not generated UI_Xaml ",
                "Window implement IWindowOverrides crate::Microsoft::UI::Xaml::IWindowOverrides_Impl UI_Xaml ",
                "ICommand type interface crate::Microsoft::UI::Xaml::ICommand UI_Xaml ",
                "ICommand method Run Run UI_Xaml ",
                "ICommand implement  crate::Microsoft::UI::Xaml::ICommand_Impl UI_Xaml ",
                "Handler type delegate crate::Microsoft::UI::Xaml::Handler UI_Xaml ",
                "Handler method Invoke Invoke UI_Xaml ",
                "Handler implement  new UI_Xaml ",
                "Mode type enum crate::Microsoft::UI::Xaml::Mode UI_Xaml ",
                "Mode field Self Self_ UI_Xaml ",
                "Marker type attribute - an annotation, with nothing to call UI_Xaml ",
                "Lost type struct - not generated UI_Xaml ",
            ]
        );
        assert_eq!(
            type_needs(&api, &modules).unwrap(),
            BTreeMap::new(),
            "no type of the namespace is behind a feature"
        );
        let gated = Module::read(
            "#[cfg(all(feature = \"UI_Composition\", feature = \"UI_Xaml_Data\"))] pub struct Window(u8);
             #[cfg(feature = \"UI_Text\")] pub trait IWindowOverrides_Impl {}
             #[cfg(feature = \"UI_Composition\")] pub struct Mode(pub i32);",
        );
        let gated = BTreeMap::from([("Microsoft.UI.Xaml".to_owned(), gated)]);
        // What a trait to implement asks for is not what its type asks for.
        assert_eq!(
            type_needs(&api, &gated).unwrap(),
            BTreeMap::from([(
                "UI_Xaml".to_owned(),
                set(&["UI_Composition", "UI_Xaml_Data"])
            )])
        );
        let either = Module::read(
            "#[cfg(any(feature = \"UI_Composition\", feature = \"UI_Text\"))] pub struct Window(u8);",
        );
        let either = BTreeMap::from([("Microsoft.UI.Xaml".to_owned(), either)]);
        let error = type_needs(&api, &either).unwrap_err();
        assert!(
            error.to_string().contains("Microsoft.UI.Xaml.Window"),
            "{error}"
        );
        let report = Report {
            rows,
            ..Report::default()
        };
        assert_eq!(report.declarations(), (18, 15));
        assert_eq!(report.count("implement"), (3, 3));
        assert_eq!(report.count("compose"), (1, 1));
        assert_eq!(
            report.reasons(),
            BTreeMap::from([
                ("an annotation, with nothing to call".to_owned(), 1),
                ("not generated".to_owned(), 2)
            ])
        );
    }

    #[test]
    fn a_function_that_derives_asks_for_the_features_of_its_constructor() {
        let source = r#"impl Peer {
    #[cfg(all(
        feature = "UI_Composition",
        feature = "UI_Xaml_Controls"
    ))]
    pub fn CreateInstance<P0>(owner: P0) -> Self {
        todo!()
    }
    pub fn CreateInstance_compose<P0, T>(owner: P0, compose: T) -> Self {
        todo!()
    }
    #[cfg(feature = "UI")]
    fn IPeerFactory() {}
    pub fn new() -> Self {
        todo!()
    }
    pub fn compose<T>(compose: T) -> Self {
        todo!()
    }
}
impl Other {
    pub fn CreateInstance_compose<T>(compose: T) -> Self {
        todo!()
    }
}
"#;
        assert_eq!(
            ungated_compose(&Module::read(source)).as_deref(),
            Some("Peer::CreateInstance_compose")
        );
        let gated = gate_compose(source);
        let module = Module::read(&gated);
        assert_eq!(ungated_compose(&module), None);
        assert_eq!(
            module.members["Peer"]["CreateInstance_compose"],
            "UI_Composition+UI_Xaml_Controls"
        );
        // A condition belongs to the block it was read in, and to the
        // function right below it.
        assert_eq!(module.members["Other"]["CreateInstance_compose"], "");
        assert_eq!(module.members["Peer"]["new"], "");
        assert_eq!(module.members["Peer"]["compose"], "");
        assert_eq!(gate_compose(&gated), gated);
    }

    #[test]
    fn the_newest_metadata_of_each_package_is_found() {
        let root =
            std::env::temp_dir().join(format!("rnkit-codegen-discover-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let touch = |file: &str| {
            let file = root.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"").unwrap();
        };
        touch("microsoft.windowsappsdk/1.8.5/readme.txt");
        touch("microsoft.windowsappsdk.winui/1.8.2/metadata/Microsoft.UI.Xaml.winmd");
        touch("microsoft.windowsappsdk.winui/1.8.2/metadata/Microsoft.UI.Xaml.xml");
        touch("microsoft.windowsappsdk.ui/1.8.1/metadata/10.0.17763.0/Microsoft.UI.winmd");
        touch("microsoft.windowsappsdk.ui/1.8.1/metadata/10.0.18362.0/Microsoft.UI.winmd");
        touch("microsoft.windowsappsdk.ui/1.8.1/runtimes/win-x64/native/Private.winmd");
        touch("microsoft.web.webview2/1.0.3/lib/Microsoft.Web.WebView2.Core.winmd");
        touch("newtonsoft.json/13.0.1/lib/other.winmd");
        let sources = discover(&root).unwrap();
        assert_eq!(sources.version, "1.8.5");
        assert_eq!(
            sources.packages,
            [
                ("microsoft.web.webview2".to_owned(), "1.0.3".to_owned()),
                ("microsoft.windowsappsdk.ui".to_owned(), "1.8.1".to_owned()),
                (
                    "microsoft.windowsappsdk.winui".to_owned(),
                    "1.8.2".to_owned()
                ),
            ]
        );
        let files: Vec<String> = sources
            .files
            .iter()
            .map(|file| {
                file.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        assert_eq!(
            files,
            [
                "microsoft.web.webview2/1.0.3/lib/Microsoft.Web.WebView2.Core.winmd",
                "microsoft.windowsappsdk.ui/1.8.1/metadata/10.0.18362.0/Microsoft.UI.winmd",
                "microsoft.windowsappsdk.winui/1.8.2/metadata/Microsoft.UI.Xaml.winmd",
            ]
        );
        // Two versions of one package are a choice that this code does not make.
        touch("microsoft.windowsappsdk.winui/1.9.0/metadata/Microsoft.UI.Xaml.winmd");
        let error = discover(&root).unwrap_err();
        assert!(error.to_string().contains("exactly one version"), "{error}");
        fs::remove_dir_all(&root).unwrap();
    }
}
