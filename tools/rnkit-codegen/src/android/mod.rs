//! The public surface of an Android platform, read from `android.jar` and
//! annotated with the API levels in `data/api-versions.xml`.
pub mod descriptor;
pub mod emit;
mod extend;
pub mod libraries;
pub mod names;

use crate::{Error, Result, classfile, zip::Archive};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    path::Path,
};

/// The crate for the platform in `platform`: its files by path below the
/// crate root, and its table. `table` is the table of an earlier run. The
/// names in it stay as they are.
pub fn generate(platform: &Path, table: Option<&str>) -> Result<emit::Output> {
    generate_with_baseline(platform, None, table)
}

/// Retain the bindings and overload names of an earlier SDK. The latest SDK
/// still owns the hierarchy, deprecations and removal levels. No lookup of an
/// old class is required until an application actually calls it.
pub fn generate_with_baseline(
    platform: &Path,
    baseline: Option<&Path>,
    table: Option<&str>,
) -> Result<emit::Output> {
    let mut api = Api::read_jar(&platform.join("android.jar"))?;
    let mut previous = table.map_or_else(names::Names::default, emit::names_from_table);
    if let Some(directory) = baseline {
        let old = Api::read_platform(directory)?;
        if table.is_none() {
            let old_names = names::Names::assign(&old, &previous);
            // Include the aliases assigned during emission, just as a previous table would.
            previous =
                emit::names_from_table(&emit::table_text(&emit::generate(&old, &old_names).table));
        }
        api.retain_baseline(old)?;
    }
    let versions = platform.join("data/api-versions.xml");
    if baseline.is_some() || versions.exists() {
        api.apply_versions(&std::fs::read_to_string(versions)?)?;
    }
    let names = names::Names::assign(&api, &previous);
    let mut output = emit::generate(&api, &names);
    let level = std::fs::read_to_string(platform.join("source.properties"))
        .ok()
        .and_then(|text| {
            let line = text
                .lines()
                .find_map(|line| line.strip_prefix("AndroidVersion.ApiLevel="))?;
            Some(line.trim().to_owned())
        })
        .unwrap_or_else(|| "unknown".into());
    emit::crate_files(
        &mut output,
        "rnkit-android-sdk",
        "Rust bindings for the public API of the Android platform",
        &level,
    );
    output.level = level;
    Ok(output)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Class,
    Interface,
    Enum,
    Annotation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberKind {
    Constructor,
    Method,
    Field,
}

/// Floating-point constants keep their bit pattern for exact comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constant {
    Int(i32),
    Long(i64),
    Float(u32),
    Double(u64),
    String(String),
}

/// What the SDK declares about null for a parameter, a result or a field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Nullability {
    #[default]
    Unknown,
    NonNull,
    Nullable,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parameter {
    /// Absent for abstract methods, whose class files carry no names.
    pub name: Option<String>,
    pub nullability: Nullability,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub kind: MemberKind,
    /// `<init>` for a constructor.
    pub name: String,
    /// JVM descriptor, such as `(Landroid/graphics/Rect;F)V` or `I`.
    pub descriptor: String,
    pub is_static: bool,
    pub is_final: bool,
    pub is_abstract: bool,
    pub is_protected: bool,
    pub is_varargs: bool,
    /// Generic signature, when it differs from the erased descriptor.
    pub signature: Option<String>,
    pub exceptions: Vec<String>,
    pub constant: Option<Constant>,
    /// Of the result of a method, or of a field.
    pub nullability: Nullability,
    /// One entry per parameter of the descriptor. Empty for a field.
    pub parameters: Vec<Parameter>,
    /// The class file marks the declaration as deprecated.
    pub deprecated: bool,
    pub since: Option<String>,
    pub deprecated_in: Option<String>,
    pub removed: Option<String>,
}

impl Member {
    /// Distinguishes overloads. Matches the member names of `api-versions.xml`.
    pub fn key(&self) -> String {
        match self.kind {
            MemberKind::Field => self.name.clone(),
            _ => format!("{}{}", self.name, self.descriptor),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    /// Internal name, such as `android/view/WindowMetrics`.
    pub name: String,
    pub kind: Kind,
    pub is_abstract: bool,
    pub is_final: bool,
    pub superclass: Option<String>,
    pub interfaces: Vec<String>,
    pub deprecated: bool,
    pub since: Option<String>,
    pub deprecated_in: Option<String>,
    pub removed: Option<String>,
    pub members: Vec<Member>,
    /// The name and the descriptor of every method that the compiler added
    /// to pass a call on to a method with a narrower type. Not part of the
    /// API, but a call with that descriptor finds a body in the class.
    pub bridges: Vec<(String, String)>,
}

impl Type {
    pub fn member(&self, key: &str) -> Option<&Member> {
        self.members.iter().find(|member| member.key() == key)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub types: usize,
    pub constructors: usize,
    pub methods: usize,
    pub fields: usize,
}

/// Declarations present in only one of two platforms, as (type, member key).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Diff {
    pub added_types: Vec<String>,
    pub removed_types: Vec<String>,
    pub added_members: Vec<(String, String)>,
    pub removed_members: Vec<(String, String)>,
    pub newly_deprecated: Vec<(String, String)>,
}

/// Types are ordered by name, so the same input always lists the same output.
#[derive(Debug, Default)]
pub struct Api {
    pub types: BTreeMap<String, Type>,
}

// Android 16 QPR2 and later can carry a minor API level, e.g. 36.1.
// Compare components numerically. 36.10 is newer than 36.2.
fn api_level(text: &str) -> Option<(u32, u32)> {
    let (major, minor) = text.split_once('.').unwrap_or((text, "0"));
    Some((major.parse().ok()?, minor.parse().ok()?))
}

impl Api {
    fn retain_baseline(&mut self, old: Self) -> Result<()> {
        for (name, ty) in old.types {
            let Some(current) = self.types.get_mut(&name) else {
                self.types.insert(name, ty);
                continue;
            };
            if current.kind != ty.kind {
                return Err(Error(format!("{name} changed kind between SDKs")));
            }
            let keys: HashMap<_, _> = current
                .members
                .iter()
                .map(|m| (m.key(), (&m.descriptor, m.is_static)))
                .collect();
            let mut missing = Vec::new();
            for member in ty.members {
                match keys.get(&member.key()) {
                    Some(&(descriptor, is_static))
                        if *descriptor != member.descriptor || is_static != member.is_static =>
                    {
                        return Err(Error(format!(
                            "{name}#{} changed descriptor or dispatch",
                            member.key()
                        )));
                    }
                    None => missing.push(member),
                    _ => {}
                }
            }
            current.members.extend(missing);
        }
        Ok(())
    }

    pub fn read_jar(path: &Path) -> Result<Self> {
        let data = std::fs::read(path).map_err(|e| Error(format!("{}: {e}", path.display())))?;
        Self::read_classes(&data, false)
    }
    fn read_classes(data: &[u8], library: bool) -> Result<Self> {
        let archive = Archive::open(data)?;
        let mut types = BTreeMap::new();
        for entry in archive.entries() {
            if !entry.name.ends_with(".class") {
                continue;
            }
            let parsed = classfile::parse(&archive.read(entry)?, library)
                .map_err(|error| Error(format!("{}: {error}", entry.name)))?;
            if let Some(found) = parsed {
                types.insert(found.name.clone(), found);
            }
        }
        Ok(Self { types })
    }

    /// Reads `android.jar` and, when the platform ships it, `data/api-versions.xml`.
    pub fn read_platform(directory: &Path) -> Result<Self> {
        let mut api = Self::read_jar(&directory.join("android.jar"))?;
        let versions = directory.join("data/api-versions.xml");
        if versions.exists() {
            api.apply_versions(&std::fs::read_to_string(versions)?)?;
        }
        Ok(api)
    }

    /// The file lists a member only where it was first declared. An override
    /// takes the level of that declaration, and anything else the level of its type.
    pub fn apply_versions(&mut self, xml: &str) -> Result<()> {
        // (class, member key) to (since, deprecated, removed), as listed.
        let mut listed: HashMap<(String, String), [Option<String>; 3]> = HashMap::new();
        let mut current: Option<String> = None;
        scan(xml, |tag, attributes| {
            let get = |key: &str| {
                attributes
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| value.clone())
            };
            match tag {
                "class" => {
                    current = get("name");
                    if let Some(found) = current.as_ref().and_then(|name| self.types.get_mut(name))
                    {
                        found.since = get("since");
                        found.deprecated_in = get("deprecated");
                        found.removed = get("removed");
                    }
                }
                "/class" => current = None,
                "method" | "field" => {
                    if let (Some(class), Some(key)) = (&current, get("name")) {
                        let key = if tag == "field" {
                            format!("field {key}")
                        } else {
                            key
                        };
                        listed.insert(
                            (class.clone(), key),
                            [get("since"), get("deprecated"), get("removed")],
                        );
                    }
                }
                _ => {}
            }
        })?;
        let lookup =
            |class: &str, key: &str| listed.get(&(class.to_owned(), key.to_owned())).cloned();
        let mut resolved = Vec::new();
        for found in self.types.values() {
            for (index, member) in found.members.iter().enumerate() {
                let key = match member.kind {
                    MemberKind::Field => format!("field {}", member.name),
                    _ => member.key(),
                };
                let mut entry = lookup(&found.name, &key);
                if entry.is_none() && member.kind == MemberKind::Method {
                    // Breadth first through the supertypes, the superclass before the interfaces.
                    let mut pending: VecDeque<&str> = found
                        .superclass
                        .iter()
                        .chain(&found.interfaces)
                        .map(String::as_str)
                        .collect();
                    let mut seen: HashSet<&str> = HashSet::new();
                    while let Some(parent) = pending.pop_front() {
                        if !seen.insert(parent) {
                            continue;
                        }
                        if let Some(hit) = lookup(parent, &key) {
                            // The deprecation of the first declaration does not pass to an override.
                            entry = Some([hit[0].clone(), None, None]);
                            break;
                        }
                        if let Some(above) = self.types.get(parent) {
                            pending.extend(
                                above
                                    .superclass
                                    .iter()
                                    .chain(&above.interfaces)
                                    .map(String::as_str),
                            );
                        }
                    }
                }
                let [since, deprecated, removed] = entry.unwrap_or_default();
                // A member cannot be older than its type.
                let level = |text: &Option<String>| text.as_deref().and_then(api_level);
                let since = match (level(&since), level(&found.since)) {
                    (Some(member), Some(class)) if member >= class => since,
                    (Some(_), None) => since,
                    _ => found.since.clone(),
                };
                resolved.push((
                    found.name.clone(),
                    index,
                    since,
                    deprecated,
                    removed.or_else(|| found.removed.clone()),
                ));
            }
        }
        for (class, index, since, deprecated, removed) in resolved {
            let member = &mut self.types.get_mut(&class).expect("listed above").members[index];
            member.since = since;
            member.deprecated_in = deprecated;
            member.removed = removed;
        }
        Ok(())
    }

    pub fn counts(&self) -> Counts {
        let mut counts = Counts {
            types: self.types.len(),
            ..Counts::default()
        };
        for member in self.types.values().flat_map(|found| &found.members) {
            match member.kind {
                MemberKind::Constructor => counts.constructors += 1,
                MemberKind::Method => counts.methods += 1,
                MemberKind::Field => counts.fields += 1,
            }
        }
        counts
    }

    /// Compares overloads by their full descriptors, never by name alone.
    pub fn diff(&self, newer: &Self) -> Diff {
        let mut diff = Diff::default();
        for (name, old) in &self.types {
            let Some(new) = newer.types.get(name) else {
                diff.removed_types.push(name.clone());
                continue;
            };
            for member in &old.members {
                let key = member.key();
                match new.member(&key) {
                    None => diff.removed_members.push((name.clone(), key)),
                    Some(found) if found.deprecated && !member.deprecated => {
                        diff.newly_deprecated.push((name.clone(), key));
                    }
                    Some(_) => {}
                }
            }
            for member in &new.members {
                let key = member.key();
                if old.member(&key).is_none() {
                    diff.added_members.push((name.clone(), key));
                }
            }
        }
        for name in newer.types.keys() {
            if !self.types.contains_key(name) {
                diff.added_types.push(name.clone());
            }
        }
        diff
    }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Visits every element as (name, attributes) and every end tag as `/name`.
/// Attribute values may contain `>`, so tags cannot be split on that byte.
fn scan(xml: &str, mut visit: impl FnMut(&str, &[(&str, String)])) -> Result<()> {
    let malformed = || Error("malformed api-versions.xml".into());
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        if rest.starts_with('?') || rest.starts_with('!') {
            rest = &rest[rest.find('>').ok_or_else(malformed)? + 1..];
            continue;
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '>' || (c == '/' && !rest.starts_with('/')))
            .ok_or_else(malformed)?;
        let tag = &rest[..end];
        rest = &rest[end..];
        let mut attributes = Vec::new();
        loop {
            rest = rest.trim_start();
            if let Some(after) = rest.strip_prefix("/>") {
                visit(tag, &attributes);
                visit(&format!("/{tag}"), &[]);
                rest = after;
                break;
            }
            if let Some(after) = rest.strip_prefix('>') {
                visit(tag, &attributes);
                rest = after;
                break;
            }
            let equals = rest.find("=\"").ok_or_else(malformed)?;
            let key = &rest[..equals];
            let value = &rest[equals + 2..];
            let close = value.find('"').ok_or_else(malformed)?;
            attributes.push((key, unescape(&value[..close])));
            rest = &value[close + 1..];
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minor_api_levels_are_numeric() {
        assert_eq!(api_level("37.0"), api_level("37"));
        assert!(api_level("36.10") > api_level("36.2"));
        assert!(api_level("36.1") > api_level("36"));
        assert_eq!(api_level("37.0.1"), None);
    }

    #[test]
    fn attribute_values_may_contain_a_closing_bracket() {
        let mut seen = Vec::new();
        scan(
            r#"<?xml version="1.0"?><api version="3"><class name="a/B" since="30">
            <method name="&lt;init>(F)V" deprecated="34"/></class></api>"#,
            |tag, attributes| {
                let owned: Vec<_> = attributes
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), value.clone()))
                    .collect();
                seen.push((tag.to_owned(), owned));
            },
        )
        .unwrap();
        let tags: Vec<_> = seen.iter().map(|(tag, _)| tag.as_str()).collect();
        assert_eq!(
            tags,
            ["api", "class", "method", "/method", "/class", "/api"]
        );
        assert_eq!(
            seen[2].1,
            [
                ("name".to_owned(), "<init>(F)V".to_owned()),
                ("deprecated".to_owned(), "34".to_owned())
            ]
        );
    }
}
