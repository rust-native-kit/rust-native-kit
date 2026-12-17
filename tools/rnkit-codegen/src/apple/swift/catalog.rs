//! Public source-level Swift inventory. Mixed Clang/Swift frameworks and
//! SDK overlays can both contribute members to a single module. A Swift
//! symbol ID is the identity of a declaration, never a callable C symbol.
use super::super::sdk::{Platform, availability, version};
use crate::{
    Error, Result, err,
    json::{Json, Without},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub use rnkit_swift_bindgen::HEADER;
#[derive(Default)]
pub struct Inventory {
    pub table: String,
    pub modules: usize,
    pub empty: usize,
    pub swift: usize,
    pub imported: usize,
}

pub(super) fn valid(module: &str) -> bool {
    !module.is_empty()
        && !module.ends_with("Private")
        && !module.starts_with(|c: char| c.is_ascii_digit())
        && module
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn modules(sdk: &Path) -> Result<BTreeMap<String, &'static str>> {
    let mut all = BTreeMap::new();
    let dirs = fs::read_dir(sdk.join("System/Library/Frameworks"))?;
    let mut add = |path: &Path, origin: &'static str| -> Result<()> {
        if !path.is_dir() {
            return Ok(());
        }
        for entry in fs::read_dir(path)? {
            let entry = entry?.path();
            let Some(name) = entry
                .file_name()
                .and_then(|v| v.to_str())
                .and_then(|s| s.strip_suffix(".swiftmodule"))
            else {
                continue;
            };
            if valid(name) && entry.is_dir() {
                all.entry(name.to_owned())
                    .and_modify(|old| {
                        if *old != origin {
                            *old = "both"
                        }
                    })
                    .or_insert(origin);
            }
        }
        Ok(())
    };
    for dir in dirs {
        let dir = dir?.path();
        if dir.extension().is_some_and(|x| x == "framework") {
            add(&dir.join("Modules"), "framework")?;
        }
    }
    add(&sdk.join("usr/lib/swift"), "overlay")?;
    if all.is_empty() {
        return err("no public Swift modules in SDK");
    }
    Ok(all)
}
fn spelling(value: Option<&Json>) -> String {
    value
        .map_or(&[][..], Json::items)
        .iter()
        .map(|t| t.text_of("spelling"))
        .collect()
}
fn clean(s: &str) -> String {
    s.replace(['\n', '\r', '\t'], " ")
}
/// SDK triples are compared before merging cached graphs. A device
/// deployment and its simulator can share a version but expose different
/// APIs, including individual members of an otherwise common framework.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Macos,
    Ios,
    Simulator,
}
impl From<Platform> for Target {
    fn from(p: Platform) -> Self {
        match p {
            Platform::Macos => Self::Macos,
            Platform::Ios => Self::Ios,
        }
    }
}
impl Target {
    pub fn named(os: &str) -> Option<Self> {
        if os == "ios-sim" {
            Some(Self::Simulator)
        } else {
            Platform::named(os).map(Self::from)
        }
    }
    fn platform(self) -> Platform {
        match self {
            Self::Macos => Platform::Macos,
            Self::Ios | Self::Simulator => Platform::Ios,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Simulator => "ios-sim",
            _ => self.platform().name(),
        }
    }
    fn sdk(self) -> &'static str {
        match self {
            Self::Simulator => "iphonesimulator",
            _ => self.platform().sdk(),
        }
    }
    fn environment(self) -> &'static str {
        if self == Self::Simulator {
            "simulator"
        } else {
            ""
        }
    }
    fn os(self) -> &'static str {
        match self {
            Self::Macos => "macosx",
            Self::Ios | Self::Simulator => "ios",
        }
    }
}
type Rows = BTreeMap<String, String>;

fn read(
    source: &str,
    p: Target,
    ver: &str,
    module: &str,
    origin: &str,
    rows: &mut Rows,
) -> Result<()> {
    let top = Json::read_without(
        source,
        Without {
            keys: &["symbols", "relationships"],
            ..Default::default()
        },
    )?;
    let header = top
        .get("module")
        .ok_or_else(|| Error("missing graph module".into()))?;
    let platform = header
        .get("platform")
        .ok_or_else(|| Error("missing graph platform".into()))?;
    let system = platform
        .get("operatingSystem")
        .ok_or_else(|| Error("missing graph OS".into()))?;
    let num = system
        .get("minimumVersion")
        .ok_or_else(|| Error("missing graph version".into()))?;
    let mut target_version = [0u64; 3];
    for (i, key) in ["major", "minor", "patch"].into_iter().enumerate() {
        match num.get(key) {
            None if i > 0 => (),
            Some(Json::Number(n)) if (0.0..=65535.0).contains(n) && n.fract() == 0. => {
                target_version[i] = *n as u64
            }
            _ => return err("invalid graph version"),
        }
    }
    let version_parts = ver
        .split('.')
        .map(str::parse::<u64>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| Error("invalid SDK version".into()))?;
    // A cross-import overlay such as _ARKit_SwiftUI names ARKit as
    // its module and SwiftUI as its bystander. Swift's own two overlays
    // use the Swift module with an explicit empty bystander list.
    let owner = header.text_of("name");
    let overlay = match header.get("bystanders") {
        Some(Json::List(items)) if items.is_empty() => {
            owner == "Swift" && matches!(module, "_Concurrency" | "_StringProcessing")
        }
        Some(Json::List(items)) => {
            valid(owner)
                && items.iter().all(|v| v.text().is_some_and(valid))
                && module
                    == format!(
                        "_{owner}_{}",
                        items
                            .iter()
                            .filter_map(Json::text)
                            .collect::<Vec<_>>()
                            .join("_")
                    )
        }
        _ => false,
    };
    if (owner != module && !overlay)
        || system.text_of("name") != p.os()
        || !matches!(platform.text_of("architecture"), "aarch64" | "arm64")
        || platform.text_of("vendor") != "apple"
        || platform.text_of("environment") != p.environment()
        || version_parts.is_empty()
        || version_parts.len() > 3
        || target_version
            .iter()
            .enumerate()
            .any(|(i, &part)| version_parts.get(i).copied().unwrap_or(0) != part)
    {
        return err(format!(
            "graph belongs to a different module, architecture or SDK, expected {module} arm64 {} {ver}",
            p.os()
        ));
    }
    let skip = Without {
        keys: &["docComment", "location", "names"],
        ..Default::default()
    };
    Json::each_required(source, "symbols", skip, &mut |s| {
        let path = s
            .get("pathComponents")
            .map_or(&[][..], Json::items)
            .iter()
            .filter_map(Json::text)
            .collect::<Vec<_>>()
            .join(".");
        let kind = s.get("kind").map_or("", |v| v.text_of("identifier"));
        let usr = s.get("identifier").map_or("", |v| v.text_of("precise"));
        if [usr, kind, &path]
            .iter()
            .any(|t| t.is_empty() || t.chars().any(char::is_control))
        {
            return err(format!("{module}: invalid declaration identity"));
        }
        let decl = spelling(s.get("declarationFragments"));
        let (since, deprecated, status) = match availability(&s, p.platform()) {
            None => (String::new(), String::new(), "- unavailable"),
            Some((a, b)) => {
                let why = if !usr.starts_with("s:") {
                    "- foreign identifier"
                } else if !matches!(s.text_of("accessLevel"), "public" | "open") {
                    "- access not public"
                } else if decl.is_empty() {
                    "- missing declaration"
                } else {
                    "- Swift declaration"
                };
                (a, b, why)
            }
        };
        let (params, result) = if let Some(f) = s.get("functionSignature") {
            let params = f
                .get("parameters")
                .map_or(&[][..], Json::items)
                .iter()
                .map(|v| {
                    let item = spelling(v.get("declarationFragments"));
                    match item.split_once(": ") {
                        Some((_, ty)) if !ty.contains('|') => ty.trim().to_owned(),
                        _ => "<unknown>".to_owned(),
                    }
                })
                .collect::<Vec<_>>()
                .join("|");
            (params, spelling(f.get("returns")))
        } else {
            (String::new(), String::new())
        };
        // Swift imports an Objective-C completion-handler selector twice,
        // once with a callback and once with async. Both have the exact
        // same Clang USR. Preserve each projection without counting either
        // as a new Swift implementation. Anonymous C union fields can even
        // share the imported path.
        let key = if usr.starts_with("s:") {
            format!("{kind}\t{usr}")
        } else if usr.starts_with("::SYNTHESIZED::") {
            format!("{kind}\t{usr}#{path}#{}", clean(&decl))
        } else {
            format!("{kind}\t{usr}#{path}")
        };
        let tail = [
            status,
            &path,
            &decl,
            &since,
            &deprecated,
            origin,
            &params,
            &result,
        ]
        .map(clean)
        .join("\t");
        if let Some(old) = rows.insert(key, tail.clone())
            && old != tail
        {
            return err(format!(
                "{module}: conflicting declaration for {usr} ({path})"
            ));
        }
        Ok(())
    })
}

fn read_files(
    dir: &Path,
    platform: Target,
    sdk_version: &str,
    module: &str,
    origin: &str,
) -> Result<Rows> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(name) = path
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|name| name.strip_suffix(".symbols.json"))
        else {
            continue;
        };
        if name == module
            || name
                .strip_prefix(module)
                .is_some_and(|x| x.starts_with('@'))
        {
            names.insert(path);
        }
    }
    if names.is_empty() {
        return err(format!("{module}: no symbol graph"));
    }
    let mut rows = Rows::new();
    for path in names {
        read(
            &fs::read_to_string(&path)?,
            platform,
            sdk_version,
            module,
            origin,
            &mut rows,
        )
        .map_err(|e| Error(format!("{}: {e}", path.display())))?;
    }
    Ok(rows)
}

pub(super) struct OwnedDir(pub(super) PathBuf);
impl Drop for OwnedDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn extract(sdk: &Path, p: Target, ver: &str, module: &str) -> Result<OwnedDir> {
    let path = std::env::temp_dir().join(format!("rnkit-graph-{}-{module}", std::process::id()));
    fs::create_dir(&path)?;
    let dir = OwnedDir(path);
    let suffix = if p == Target::Simulator {
        "-simulator"
    } else {
        ""
    };
    let target = format!("arm64-apple-{}{ver}{suffix}", p.os());
    let result = Command::new("xcrun")
        .args([
            "--sdk",
            p.sdk(),
            "swift-symbolgraph-extract",
            "-module-name",
            module,
            "-target",
            &target,
            "-sdk",
        ])
        .arg(sdk)
        .args([
            "-minimum-access-level",
            "public",
            "-skip-synthesized-members",
            "-active-platform-availability-only",
            "-output-dir",
        ])
        .arg(&dir.0)
        .output()?;
    if !result.status.success() {
        return err(format!(
            "{module}: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    Ok(dir)
}

/// With a graph directory, validate and consume a pre-extracted graph for
/// each discovered module. Otherwise let the installed Swift compiler emit
/// one module at a time and remove its temporary files on return.
pub fn inventory(p: Target, sdk: &Path, graphs: Option<&Path>) -> Result<Inventory> {
    let ver = version(sdk, p.sdk(), p.name())?;
    let modules = modules(sdk)?;
    let mut out = Inventory {
        table: format!(
            "{HEADER}\n{}\tplatform\t{ver}\tswift\t\t\t\t\t\t\t\n",
            p.name()
        ),
        modules: modules.len(),
        ..Default::default()
    };
    for (module, origin) in modules {
        let rows = if let Some(cached) = graphs {
            read_files(&cached.join(&module), p, &ver, &module, origin)?
        } else {
            let dir = extract(sdk, p, &ver, &module)?;
            read_files(&dir.0, p, &ver, &module, origin)?
        };
        if rows.is_empty() {
            out.empty += 1;
            let _ = writeln!(
                out.table,
                "{module}\tframework\tempty\t- no public declarations\t\t\t\t\t{origin}\t\t"
            );
        }
        for (key, tail) in rows {
            if key
                .split_once('\t')
                .is_some_and(|(_, usr)| usr.starts_with("s:"))
            {
                out.swift += 1;
            } else {
                out.imported += 1;
            }
            let _ = writeln!(out.table, "{module}\t{key}\t{tail}");
        }
    }
    if out.swift == 0 {
        return err("no Swift symbols read");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn graph(symbols: &str) -> String {
        r#"{"module":{"name":"Kit","platform":{"architecture":"aarch64","vendor":"apple","operatingSystem":{"name":"ios","minimumVersion":{"major":27,"minor":2}}}},"symbols":[ITEMS],"relationships":[]}"#.replace("ITEMS",symbols)
    }
    const VALUE: &str = r#"{"accessLevel":"public","identifier":{"precise":"s:one"},"kind":{"identifier":"swift.method"},"pathComponents":["Pen","load(_:)"],"availability":[{"domain":"iOS","introduced":{"major":17,"minor":1}}],"declarationFragments":[{"spelling":"func load(_ x: Int) throws -> String"}],"functionSignature":{"parameters":[{"declarationFragments":[{"spelling":"_ x: "},{"spelling":"Int"}]}],"returns":[{"spelling":"String"}]}}"#;
    fn load(source: &str, rows: &mut Rows) -> Result<()> {
        read(source, Target::Ios, "27.2", "Kit", "overlay", rows)
    }
    #[test]
    fn overloads_foreign_symbols_and_conflicts() {
        let mut rows = Rows::new();
        let source = graph(&format!(
            "{VALUE},{},{}",
            VALUE.replace("s:one", "s:two").replace("Int", "Double"),
            VALUE.replace("s:one", "c:foreign")
        ));
        load(&source, &mut rows).unwrap();
        load(&source, &mut rows).unwrap();
        assert_eq!(rows.len(), 3);
        load(
            &graph(
                &VALUE
                    .replace("s:one", "c:foreign")
                    .replace("load(_:)", "load()"),
            ),
            &mut rows,
        )
        .unwrap();
        assert_eq!(rows.len(), 4);
        let value = &rows["swift.method\ts:one"];
        assert!(value.starts_with("- Swift declaration\tPen.load(_:)"));
        assert!(value.ends_with("\t17.1\t\toverlay\tInt\tString"));
        assert!(rows["swift.method\tc:foreign#Pen.load(_:)"].starts_with("- foreign identifier"));
        assert!(load(&graph(&VALUE.replace("Int", "Float")), &mut rows).is_err());
    }
    #[test]
    fn empty_symbols_is_distinct_from_missing_or_corrupt() {
        let valid = graph("");
        load(&valid, &mut Rows::new()).unwrap();
        for invalid in [
            valid.replace("symbols", "missing"),
            valid.replace("\"symbols\":[]", "\"symbols\":{}"),
            valid.replace("\"relationships\"", "\"symbols\""),
            valid.replace("ios", "macosx"),
            valid.replace("Kit", "Sibling"),
            valid.replace("aarch64", "x86_64"),
            valid.replace("27", "26"),
            valid.replace("27", "27.5"),
            valid.replace("apple", "other"),
            format!("{valid}[]"),
            graph("{}"),
        ] {
            assert!(load(&invalid, &mut Rows::new()).is_err(), "{invalid}");
        }
    }
    #[test]
    fn validates_cross_import_overlays() {
        let source = graph(VALUE).replace(r#""name":"Kit""#, r#""name":"Kit","bystanders":["UI"]"#);
        read(
            &source,
            Target::Ios,
            "27.2",
            "_Kit_UI",
            "overlay",
            &mut Rows::new(),
        )
        .unwrap();
        assert!(
            read(
                &source,
                Target::Ios,
                "27.2",
                "_Kit_Other",
                "overlay",
                &mut Rows::new()
            )
            .is_err()
        );
    }
    #[test]
    fn simulator_is_not_a_device_cache() {
        let source = graph(VALUE).replace(
            "\"platform\":{",
            "\"platform\":{\"environment\":\"simulator\",",
        );
        read(
            &source,
            Target::Simulator,
            "27.2",
            "Kit",
            "overlay",
            &mut Rows::new(),
        )
        .unwrap();
        assert!(load(&source, &mut Rows::new()).is_err());
        assert!(
            read(
                &graph(VALUE),
                Target::Simulator,
                "27.2",
                "Kit",
                "overlay",
                &mut Rows::new()
            )
            .is_err()
        );
    }
    #[test]
    fn sdk_drift_detects_signature_even_when_name_is_stable() {
        let mut rows = Rows::new();
        load(&graph(VALUE), &mut rows).unwrap();
        let table = format!(
            "{HEADER}\nios\tplatform\t27.2\tswift\t\t\t\t\t\t\t\nKit\tswift.method\ts:one\t{}\n",
            rows["swift.method\ts:one"]
        );
        let report =
            crate::changes::compare(&table, &table.replace("\tInt\t", "\tDouble\t")).unwrap();
        assert_eq!(report.reviews, 1);
        assert!(report.tsv.contains("\tparameters\tInt\tDouble"));
        assert!(crate::changes::compare(&table, &table.replace("ios\t", "macos\t")).is_err());
    }
}
