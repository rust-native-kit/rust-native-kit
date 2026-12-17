//! What an Apple SDK declares: its frameworks, and in each one the classes,
//! protocols, methods, functions and constants that the headers give to
//! Objective-C and C. clang reads the headers and writes the declarations
//! out (`clang -extract-api`), which is how Apple builds its own
//! documentation. That needs Xcode, so this part runs on a Mac only.
use super::{
    ast::{self, Unit},
    stub::Stubs,
};
use crate::{Error, Result, err, json::Json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Macos,
    Ios,
}

impl Platform {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "macos" => Some(Self::Macos),
            "ios" => Some(Self::Ios),
            _ => None,
        }
    }

    /// The name that Rust (`target_os`) and the availability marks of the SDK
    /// both use.
    pub fn name(self) -> &'static str {
        match self {
            Self::Macos => "macos",
            Self::Ios => "ios",
        }
    }

    /// The start of the name an SDK of this platform calls itself by.
    pub(super) fn sdk(self) -> &'static str {
        match self {
            Self::Macos => "macosx",
            Self::Ios => "iphoneos",
        }
    }

    /// The same for the SDK of its simulator, if it has one.
    fn simulator(self) -> Option<&'static str> {
        match self {
            Self::Macos => None,
            Self::Ios => Some("iphonesimulator"),
        }
    }
}

/// The type that a member belongs to. A class and a protocol may share a
/// name, as `NSObject` does.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Owner {
    pub name: String,
    pub protocol: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Class,
    Protocol,
    Enum,
    Struct,
    Union,
    Typedef,
    Function,
    Variable,
    /// A case of an enum without a name, which C code uses as a constant.
    Constant,
    Macro,
    Method,
    ClassMethod,
    Property,
    Setter,
    ClassProperty,
    ClassSetter,
    Case,
    Field,
    Ivar,
}

impl Kind {
    pub fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Protocol | Self::Enum | Self::Struct | Self::Union | Self::Typedef
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// `None` for a type and for what stands on its own, such as a function.
    pub owner: Option<Owner>,
    pub kind: Kind,
    /// The name of a type, function, constant, property, case or field, or
    /// the selector of a method.
    pub name: String,
    /// The selector that reads or writes a property. Empty for the rest.
    pub selector: String,
    /// The version of the platform that has it first. Empty when the SDK
    /// does not say.
    pub introduced: String,
    /// The version that deprecates it, or `*` when every version does.
    pub deprecated: String,
    /// For a method, the type of each thing it takes as the header
    /// writes it. Only here is an array still an array: `float[2]`.
    pub takes: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Framework {
    pub name: String,
    /// Why nothing was read. `None` when the headers were read.
    pub unread: Option<Unread>,
    /// Headers left out because they do not compile, each with the error.
    pub dropped: Vec<(String, String)>,
    pub declarations: Vec<Declaration>,
    /// How many declarations the SDK marks as not usable on this platform.
    pub unavailable: usize,
    /// How many have no name, as a union inside a class has, or are inside
    /// one. Nothing outside can name them.
    pub unnamed: usize,
    /// The declarations in full, when they were asked for and clang could
    /// write them.
    pub unit: Option<Unit>,
    /// Why there is no `unit`, when it was asked for.
    pub unit_unread: Option<String>,
    /// Headers that were read for the list of declarations and do not
    /// compile as a part of the module, each with the error.
    pub unit_dropped: Vec<(String, String)>,
    /// The framework to link for what this one declares: itself when the
    /// SDK has a library by its name, or the framework that it is a part
    /// of when only that one may link it. `None` without a library.
    pub link: Option<String>,
    /// The path on a device of the library that the link brings.
    pub library: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// The framework is a Swift module without headers.
    Swift,
    /// There are neither headers nor a Swift module.
    Empty,
    /// The compiler could not read the headers.
    Failed(String),
}

#[derive(Debug)]
pub struct Sdk {
    pub version: String,
    pub frameworks: Vec<Framework>,
    /// What the headers outside the frameworks declare, when the types
    /// were asked for and clang could write them.
    pub outside: Option<Unit>,
    pub outside_unread: Option<String>,
    /// What the libraries of the SDK give out.
    pub stubs: Stubs,
}

/// More headers than this that do not compile mean that the framework is not
/// for Objective-C at all, as with the C++ of DriverKit.
pub(super) const MOST_DROPPED: usize = 40;

/// The names of the frameworks that an SDK has, in order.
pub fn frameworks(sdk: &Path) -> Result<Vec<String>> {
    let root = sdk.join("System/Library/Frameworks");
    let mut names = Vec::new();
    let entries =
        std::fs::read_dir(&root).map_err(|error| Error(format!("{}: {error}", root.display())))?;
    for entry in entries {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(name) = name.strip_suffix(".framework") {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// The version of an SDK whose name starts as given.
pub(super) fn version(sdk: &Path, start: &str, of: &str) -> Result<String> {
    let settings = std::fs::read_to_string(sdk.join("SDKSettings.json"))
        .map_err(|error| Error(format!("{}: not an SDK: {error}", sdk.display())))?;
    let settings = Json::read(&settings)?;
    let version = settings.text_of("Version").to_owned();
    if version.is_empty() || !settings.text_of("CanonicalName").starts_with(start) {
        return err(format!(
            "{}: not an SDK of {of} (it calls itself `{}`)",
            sdk.display(),
            settings.text_of("CanonicalName")
        ));
    }
    Ok(version)
}

/// The frameworks of the SDK of a platform that the SDK of its simulator
/// does not have: what is built for the simulator cannot link them.
pub fn device_only(platform: Platform, sdk: &Path, simulator: &Path) -> Result<Vec<String>> {
    let Some(start) = platform.simulator() else {
        return Ok(Vec::new());
    };
    let of = format!("the simulator of {}", platform.name());
    let (device, simulated) = (
        version(sdk, platform.sdk(), platform.name())?,
        version(simulator, start, &of)?,
    );
    if device != simulated {
        return err(format!(
            "{}: the SDK of {of} is {simulated}, and the SDK of {} is {device}",
            simulator.display(),
            platform.name()
        ));
    }
    let there = frameworks(simulator)?;
    Ok(frameworks(sdk)?
        .into_iter()
        .filter(|name| there.binary_search(name).is_err())
        .collect())
}

impl Sdk {
    /// Reads the frameworks of an SDK. With `full`, the types of every
    /// declaration are read as well, which the bindings are written from.
    pub fn read(platform: Platform, sdk: &Path, full: bool) -> Result<Self> {
        let version = version(sdk, platform.sdk(), platform.name())?;
        let target = format!("arm64-apple-{}{version}", platform.name());

        let root = sdk.join("System/Library/Frameworks");
        let names = frameworks(sdk)?;
        let stubs = Stubs::read(sdk, platform)?;

        // clang takes about a second for a framework, and one at a time.
        let next = AtomicUsize::new(0);
        let found = Mutex::new(Vec::new());
        let workers = std::thread::available_parallelism().map_or(4, usize::from);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(name) = names.get(index) else {
                            break;
                        };
                        let framework =
                            read_framework(platform, sdk, &root, &stubs, name, &target, full);
                        found
                            .lock()
                            .expect("no worker panics while it holds the list")
                            .push(framework);
                    }
                });
            }
        });
        let mut frameworks = found
            .into_inner()
            .expect("the workers are done")
            .into_iter()
            .collect::<Result<Vec<Framework>>>()?;
        frameworks.sort_by(|a, b| a.name.cmp(&b.name));
        let (mut outside, mut outside_unread) = (None, None);
        if full {
            match ast::outside(sdk, &target)? {
                Ok(unit) => outside = Some(unit),
                Err(error) => outside_unread = Some(error),
            }
        }
        Ok(Self {
            version,
            frameworks,
            outside,
            outside_unread,
            stubs,
        })
    }
}

/// The framework to link for what `name` declares, with the path of its
/// library on a device.
fn link(stubs: &Stubs, root: &Path, name: &str) -> Option<(String, String)> {
    let stub = |name: &str| root.join(format!("{name}.framework/{name}.tbd"));
    let library = stubs.of_file(&stub(name))?;
    match &library.clients {
        None => Some((name.to_owned(), library.path.clone())),
        // A part of another framework is linked through that one.
        Some(clients) => clients
            .iter()
            .filter(|client| *client != name)
            .find_map(|client| {
                let through = stubs.of_file(&stub(client))?;
                Some((client.clone(), through.path.clone()))
            }),
    }
}

fn read_framework(
    platform: Platform,
    sdk: &Path,
    root: &Path,
    stubs: &Stubs,
    name: &str,
    target: &str,
    full: bool,
) -> Result<Framework> {
    let directory = root.join(format!("{name}.framework"));
    let (link, library) = link(stubs, root, name).unzip();
    let mut framework = Framework {
        name: name.to_owned(),
        link,
        library,
        ..Framework::default()
    };
    let mut headers = headers(&directory, name)?;
    if headers.is_empty() {
        let swift = std::fs::read_dir(directory.join("Modules"))
            .map(|entries| {
                entries.flatten().any(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .ends_with(".swiftmodule")
                })
            })
            .unwrap_or(false);
        framework.unread = Some(if swift { Unread::Swift } else { Unread::Empty });
        return Ok(framework);
    }

    let out = std::env::temp_dir().join(format!("rnkit-apple-{}-{name}", std::process::id()));
    let result = extract(
        sdk,
        &directory,
        name,
        target,
        &mut headers,
        &out,
        &mut framework,
    );
    let _ = std::fs::remove_dir_all(&out);
    let graphs = result?;
    if framework.unread.is_none() {
        let read =
            declarations(&graphs, platform).map_err(|error| Error(format!("{name}: {error}")))?;
        framework.declarations = read.declarations;
        framework.unavailable = read.unavailable;
        framework.unnamed = read.unnamed;
        if full {
            let mut dropped = Vec::new();
            let macros: Vec<String> = framework
                .declarations
                .iter()
                .filter(|declaration| declaration.kind == Kind::Macro)
                .map(|declaration| declaration.name.clone())
                .collect();
            match ast::dump(
                sdk,
                &directory,
                Some(name),
                target,
                &mut headers,
                &mut dropped,
                &macros,
            )? {
                Ok(unit) => framework.unit = Some(unit),
                Err(error) => framework.unit_unread = Some(error),
            }
            framework.unit_dropped = dropped;
        }
    }
    Ok(framework)
}

/// The headers of a framework and of the frameworks inside it, with the
/// header that includes the others first: some headers only compile after it.
fn headers(directory: &Path, name: &str) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    collect(&directory.join("Headers"), &mut found, &mut seen)?;
    if let Ok(inner) = std::fs::read_dir(directory.join("Frameworks")) {
        for entry in inner.flatten() {
            // A link leads to a framework that the SDK also has on its own.
            let linked = entry
                .path()
                .symlink_metadata()
                .is_ok_and(|data| data.file_type().is_symlink());
            if !linked {
                collect(&entry.path().join("Headers"), &mut found, &mut seen)?;
            }
        }
    }
    found.sort();
    let umbrella = directory.join("Headers").join(format!("{name}.h"));
    if let Some(at) = found.iter().position(|header| *header == umbrella) {
        let umbrella = found.remove(at);
        found.insert(0, umbrella);
    }
    Ok(found)
}

/// The headers under a directory, each once: a link inside a framework may
/// lead back to a directory that holds it.
fn collect(directory: &Path, found: &mut Vec<PathBuf>, seen: &mut BTreeSet<PathBuf>) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Ok(());
    };
    if !seen.insert(std::fs::canonicalize(directory)?) {
        return Ok(());
    }
    let mut paths = Vec::new();
    for entry in entries {
        paths.push(entry?.path());
    }
    // In the order of the names, so that the shortest path to a header is
    // the one that stays.
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(&path, found, seen)?;
        } else if path.extension().is_some_and(|extension| extension == "h")
            && seen.insert(std::fs::canonicalize(&path)?)
        {
            found.push(path);
        }
    }
    Ok(())
}

/// Runs clang over the headers and reads what it wrote. A header that does
/// not compile is left out and the rest is tried again, so that one broken
/// header does not hide a framework.
fn extract(
    sdk: &Path,
    directory: &Path,
    name: &str,
    target: &str,
    headers: &mut Vec<PathBuf>,
    out: &Path,
    framework: &mut Framework,
) -> Result<Vec<Json>> {
    loop {
        let _ = std::fs::remove_dir_all(out);
        std::fs::create_dir_all(out)?;
        let mut command = Command::new("xcrun");
        command
            .arg("clang")
            .arg("-extract-api")
            .arg(format!("--product-name={name}"))
            .arg("--emit-extension-symbol-graphs")
            .arg(format!("--symbol-graph-dir={}", out.display()))
            .args(["-x", "objective-c-header", "-isysroot"])
            .arg(sdk)
            .args(["-target", target]);
        let inner = directory.join("Frameworks");
        if inner.is_dir() {
            command.arg(format!("-F{}", inner.display()));
        }
        let output = command
            .args(headers.iter())
            .output()
            .map_err(|error| Error(format!("xcrun clang, which comes with Xcode: {error}")))?;
        let errors = String::from_utf8_lossy(&output.stderr);

        let mut graphs = Vec::new();
        if output.status.success() {
            let mut files: Vec<PathBuf> = std::fs::read_dir(out)?
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == "json")
                })
                .collect();
            files.sort();
            for file in files {
                graphs.push(Json::read(&std::fs::read_to_string(&file)?)?);
            }
        }
        if !graphs.is_empty() {
            return Ok(graphs);
        }

        let Some((at, message)) = failing_header(&errors, headers, "<extract-api-includes>") else {
            let line = errors
                .lines()
                .find(|line| line.contains("error: "))
                .or_else(|| errors.lines().next())
                .unwrap_or("clang wrote nothing");
            framework.unread = Some(Unread::Failed(line.trim().to_owned()));
            return Ok(Vec::new());
        };
        let header = headers.remove(at);
        let header = header.strip_prefix(directory).unwrap_or(&header);
        framework
            .dropped
            .push((header.to_string_lossy().into_owned(), message));
        if headers.is_empty() || framework.dropped.len() > MOST_DROPPED {
            let (header, message) = framework.dropped.swap_remove(0);
            framework.dropped.clear();
            framework.unread = Some(Unread::Failed(format!("{header}: {message}")));
            return Ok(Vec::new());
        }
    }
}

/// The header of ours to leave out after the compiler failed: one that has
/// an error itself, or else the one that included the file with the first
/// error. `list` is the name of the file that includes the headers in their
/// order, one a line.
pub(super) fn failing_header(
    errors: &str,
    headers: &[PathBuf],
    list: &str,
) -> Option<(usize, String)> {
    let position = |path: &str, row: &str| {
        if path == list {
            row.parse::<usize>()
                .ok()
                .and_then(|row| row.checked_sub(1))
                .filter(|at| *at < headers.len())
        } else {
            headers.iter().position(|header| header == Path::new(path))
        }
    };
    let mut including = None;
    let mut through = None;
    for line in errors.lines() {
        if let Some(rest) = line.strip_prefix("In file included from ") {
            let place = rest.trim_end_matches(':').rsplit_once(':');
            if let Some(at) = place.and_then(|(path, row)| position(path, row)) {
                including = Some(at);
            }
            continue;
        }
        let Some((place, message)) = line
            .split_once(": fatal error: ")
            .or_else(|| line.split_once(": error: "))
        else {
            continue;
        };
        // The place is `path:line:column`.
        let mut parts = place.rsplitn(3, ':');
        let (Some(_column), Some(row), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if let Some(at) = position(path, row) {
            return Some((at, message.trim().to_owned()));
        }
        if through.is_none() {
            through = including.map(|at| (at, message.trim().to_owned()));
        }
        including = None;
    }
    through
}

/// The declarations in what clang wrote for one framework.
pub(crate) fn declarations(graphs: &[Json], platform: Platform) -> Result<Read> {
    // What kind of thing each symbol is, by the identifier clang gives it.
    let mut kinds: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut parents: HashMap<&str, (&str, &str)> = HashMap::new();
    for graph in graphs {
        for symbol in graph.get("symbols").map_or(&[][..], Json::items) {
            let usr = symbol
                .get("identifier")
                .map_or("", |id| id.text_of("precise"));
            kinds.insert(usr, (kind_of(symbol), name_of(symbol)));
        }
        for relation in graph.get("relationships").map_or(&[][..], Json::items) {
            if relation.text_of("kind") == "memberOf" {
                parents.insert(
                    relation.text_of("source"),
                    (
                        relation.text_of("target"),
                        relation.text_of("targetFallback"),
                    ),
                );
            }
        }
    }

    let mut found: BTreeMap<(Option<Owner>, Kind, String), Declaration> = BTreeMap::new();
    let (mut unavailable, mut unnamed) = (0, 0);
    for graph in graphs {
        for symbol in graph.get("symbols").map_or(&[][..], Json::items) {
            let usr = symbol
                .get("identifier")
                .map_or("", |id| id.text_of("precise"));
            let name = name_of(symbol);
            // A struct or union without a name, inside another declaration,
            // and what it holds: nothing outside can name them.
            let inside = parents.get(usr).is_some_and(|(target, fallback)| {
                kinds
                    .get(target)
                    .map_or(*fallback, |(_, name)| *name)
                    .is_empty()
            });
            if name.is_empty() || inside {
                unnamed += 1;
                continue;
            }
            let Some((introduced, deprecated)) = availability(symbol, platform) else {
                unavailable += 1;
                continue;
            };
            let parent = parents.get(usr).map(|(target, fallback)| {
                let known = kinds.get(target);
                let name = known.map_or(*fallback, |(_, name)| *name);
                let kind = known.map_or("", |(kind, _)| *kind);
                (name, kind, target.starts_with("c:objc(pl)"))
            });
            let owner = parent.map(|(name, kind, protocol)| Owner {
                name: name.to_owned(),
                protocol: kind == "protocol" || protocol,
            });
            let member = |kind: Kind| -> Result<(Option<Owner>, Kind)> {
                match &owner {
                    Some(owner) => Ok((Some(owner.clone()), kind)),
                    None => err(format!("a member without a type: {usr}")),
                }
            };
            // The field of a struct that is declared in place as the type
            // of a field of another one hangs under that field. Its owner
            // is the way to it from the outermost struct, `Outer.field`.
            let nested = || -> Option<Owner> {
                let mut names = Vec::new();
                let mut at = usr;
                loop {
                    let (target, fallback) = parents.get(at)?;
                    let (kind, name) = kinds.get(target).copied().unwrap_or(("", *fallback));
                    names.push(name);
                    match kind {
                        "struct" | "union" => break,
                        "property" if names.len() < 16 => at = *target,
                        _ => return None,
                    }
                }
                names.reverse();
                Some(Owner {
                    name: names.join("."),
                    protocol: false,
                })
            };
            let (owner, kind) = match kind_of(symbol) {
                "class" => (None, Kind::Class),
                "protocol" => (None, Kind::Protocol),
                "enum" => (None, Kind::Enum),
                "struct" => (None, Kind::Struct),
                "union" => (None, Kind::Union),
                "typealias" => (None, Kind::Typedef),
                "func" => (None, Kind::Function),
                "var" => (None, Kind::Variable),
                "macro" => (None, Kind::Macro),
                "method" => member(Kind::Method)?,
                "type.method" => member(Kind::ClassMethod)?,
                "type.property" => member(Kind::ClassProperty)?,
                "ivar" => member(Kind::Ivar)?,
                // clang calls the field of a struct a property too.
                "property" => match parent {
                    Some((_, "struct" | "union", _)) => member(Kind::Field)?,
                    Some((_, "property", _)) => match nested() {
                        Some(owner) => (Some(owner), Kind::Field),
                        None => member(Kind::Property)?,
                    },
                    _ => member(Kind::Property)?,
                },
                "enum.case" => match parent {
                    Some((_, "enum", _)) => member(Kind::Case)?,
                    _ => (None, Kind::Constant),
                },
                other => return err(format!("an unknown kind of declaration, `{other}`: {usr}")),
            };
            let mut declaration = Declaration {
                owner,
                kind,
                name: name.to_owned(),
                selector: String::new(),
                introduced,
                deprecated,
                takes: match kind {
                    Kind::Method | Kind::ClassMethod => takes(symbol),
                    _ => Vec::new(),
                },
            };
            let mut setter = None;
            if matches!(kind, Kind::Property | Kind::ClassProperty) {
                let accessors = Accessors::read(symbol, name);
                declaration.selector = accessors.getter;
                if let Some(selector) = accessors.setter {
                    setter = Some(Declaration {
                        kind: if kind == Kind::Property {
                            Kind::Setter
                        } else {
                            Kind::ClassSetter
                        },
                        selector,
                        ..declaration.clone()
                    });
                }
            }
            for declaration in std::iter::once(declaration).chain(setter) {
                let key = (
                    declaration.owner.clone(),
                    declaration.kind,
                    declaration.name.clone(),
                );
                // A header may declare the same thing again, as a category
                // does to make a property of its class writable.
                let kept = found.entry(key).or_insert_with(|| declaration.clone());
                if kept.introduced.is_empty() {
                    kept.introduced = declaration.introduced;
                }
                if kept.deprecated.is_empty() {
                    kept.deprecated = declaration.deprecated;
                }
            }
        }
    }

    // `typedef struct { .. } Name;` is one type, not two.
    let tagged: BTreeSet<String> = found
        .values()
        .filter(|declaration| {
            matches!(
                declaration.kind,
                Kind::Class | Kind::Enum | Kind::Struct | Kind::Union
            )
        })
        .map(|declaration| declaration.name.clone())
        .collect();
    found.retain(|_, declaration| {
        declaration.kind != Kind::Typedef || !tagged.contains(&declaration.name)
    });
    Ok(Read {
        declarations: found.into_values().collect(),
        unavailable,
        unnamed,
    })
}

/// What one framework declares.
pub(crate) struct Read {
    pub declarations: Vec<Declaration>,
    /// How many declarations the SDK marks as not usable on the platform.
    pub unavailable: usize,
    /// How many have no name, or are inside something without a name.
    pub unnamed: usize,
}

/// `objective-c.type.method` is the kind `type.method` of the language
/// `objective-c`.
fn kind_of(symbol: &Json) -> &str {
    let identifier = symbol
        .get("kind")
        .map_or("", |kind| kind.text_of("identifier"));
    identifier
        .split_once('.')
        .map_or(identifier, |(_, kind)| kind)
}

/// The type of each thing a method takes, as the header writes it:
/// `float[2]` out of `(float[2]) values`.
fn takes(symbol: &Json) -> Vec<String> {
    let parameters = symbol
        .get("functionSignature")
        .and_then(|signature| signature.get("parameters"))
        .map_or(&[][..], Json::items);
    parameters
        .iter()
        .map(|parameter| {
            let written: String = parameter
                .get("declarationFragments")
                .map_or(&[][..], Json::items)
                .iter()
                .map(|fragment| fragment.text_of("spelling"))
                .collect();
            // The type is in the parentheses in front of the name.
            let mut depth = 0usize;
            let mut end = None;
            for (at, mark) in written.char_indices() {
                match mark {
                    '(' => depth += 1,
                    ')' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            end = Some(at);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            match (written.starts_with('('), end) {
                (true, Some(end)) => written[1..end].trim().to_owned(),
                _ => String::new(),
            }
        })
        .collect()
}

fn name_of(symbol: &Json) -> &str {
    symbol
        .get("pathComponents")
        .and_then(|path| path.items().last())
        .and_then(Json::text)
        .unwrap_or_default()
}

/// When the platform got the declaration and when it deprecated it. `None`
/// when the SDK says that the platform does not have it.
pub(super) fn availability(symbol: &Json, platform: Platform) -> Option<(String, String)> {
    let version = |entry: &Json, key: &str| -> String {
        let Some(version) = entry.get(key) else {
            return String::new();
        };
        let part = |name: &str| version.get(name).and_then(Json::number).unwrap_or(0.0) as u64;
        match part("patch") {
            0 => format!("{}.{}", part("major"), part("minor")),
            patch => format!("{}.{}.{patch}", part("major"), part("minor")),
        }
    };
    let (mut introduced, mut deprecated) = (String::new(), String::new());
    for entry in symbol.get("availability").map_or(&[][..], Json::items) {
        let domain = entry.text_of("domain");
        if !domain.eq_ignore_ascii_case(platform.name()) && domain != "*" {
            continue;
        }
        let unconditionally = |key: &str| entry.get(key).is_some_and(Json::is_true);
        if unconditionally("isUnconditionallyUnavailable") || entry.get("obsoleted").is_some() {
            return None;
        }
        if introduced.is_empty() {
            introduced = version(entry, "introduced");
        }
        if deprecated.is_empty() {
            deprecated = version(entry, "deprecated");
            if deprecated.is_empty() && unconditionally("isUnconditionallyDeprecated") {
                deprecated = "*".to_owned();
            }
        }
    }
    Some((introduced, deprecated))
}

/// The selectors that a property is read and written with.
struct Accessors {
    getter: String,
    setter: Option<String>,
}

impl Accessors {
    /// From a declaration such as `@property (readonly, getter=isEnabled) BOOL enabled;`.
    fn read(symbol: &Json, name: &str) -> Self {
        let declaration: String = symbol
            .get("declarationFragments")
            .map_or(&[][..], Json::items)
            .iter()
            .map(|fragment| fragment.text_of("spelling"))
            .collect();
        let attributes = declaration
            .split_once("@property")
            .map(|(_, rest)| rest.trim_start())
            .and_then(|rest| rest.strip_prefix('('))
            .and_then(|rest| rest.split_once(')'))
            .map_or("", |(attributes, _)| attributes);
        let mut getter = name.to_owned();
        let mut setter = None;
        let mut readonly = false;
        for attribute in attributes.split(',') {
            let (key, value) = match attribute.split_once('=') {
                Some((key, value)) => (key.trim(), value.trim()),
                None => (attribute.trim(), ""),
            };
            match key {
                "readonly" => readonly = true,
                "getter" => getter = value.to_owned(),
                "setter" => setter = Some(value.to_owned()),
                _ => {}
            }
        }
        let setter = (!readonly).then(|| {
            setter.unwrap_or_else(|| {
                let mut letters = name.chars();
                let first = letters.next().map_or(String::new(), |first| {
                    first.to_ascii_uppercase().to_string()
                });
                format!("set{first}{}:", letters.as_str())
            })
        });
        Self { getter, setter }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_method_takes_is_read_as_the_header_writes_it() {
        let symbol = Json::read(
            r#"{"functionSignature": {"parameters": [
                {"name": "values", "declarationFragments": [
                    {"kind": "text", "spelling": "("},
                    {"kind": "typeIdentifier", "spelling": "float"},
                    {"kind": "text", "spelling": "[2]) "},
                    {"kind": "internalParam", "spelling": "values"}]},
                {"name": "block", "declarationFragments": [
                    {"kind": "text", "spelling": "(void (^)(int)) "},
                    {"kind": "internalParam", "spelling": "block"}]},
                {"name": "odd", "declarationFragments": [
                    {"kind": "text", "spelling": "int odd"}]}
            ]}}"#,
        )
        .unwrap();
        assert_eq!(takes(&symbol), ["float[2]", "void (^)(int)", ""]);
        assert!(takes(&Json::read("{}").unwrap()).is_empty());
    }

    fn symbol(kind: &str, usr: &str, path: &[&str], rest: &str) -> String {
        let path: Vec<String> = path.iter().map(|part| format!("\"{part}\"")).collect();
        format!(
            r#"{{"kind": {{"identifier": "objective-c.{kind}"}}, "identifier": {{"precise": "{usr}"}}, "pathComponents": [{}]{rest}}}"#,
            path.join(", ")
        )
    }

    fn member(source: &str, target: &str, fallback: &str) -> String {
        format!(
            r#"{{"kind": "memberOf", "source": "{source}", "target": "{target}", "targetFallback": "{fallback}"}}"#
        )
    }

    fn property(text: &str) -> String {
        format!(r#", "declarationFragments": [{{"spelling": "{text}"}}]"#)
    }

    fn graph(symbols: &[String], relations: &[String]) -> Json {
        Json::read(&format!(
            r#"{{"symbols": [{}], "relationships": [{}]}}"#,
            symbols.join(", "),
            relations.join(", ")
        ))
        .unwrap()
    }

    fn row(declaration: &Declaration) -> String {
        let owner = match &declaration.owner {
            Some(owner) if owner.protocol => format!("<{}>.", owner.name),
            Some(owner) => format!("{}.", owner.name),
            None => String::new(),
        };
        format!(
            "{owner}{} {:?} {} {} {}",
            declaration.name,
            declaration.kind,
            declaration.selector,
            declaration.introduced,
            declaration.deprecated
        )
    }

    #[test]
    fn a_framework_is_read_into_its_declarations() {
        let available = r#", "availability": [{"domain": "ios", "introduced": {"major": 9}}, {"domain": "macos", "introduced": {"major": 10, "minor": 15}, "deprecated": {"major": 12, "minor": 0, "patch": 1}}]"#;
        let symbols = [
            symbol("class", "c:objc(cs)NSSwitch", &["NSSwitch"], available),
            symbol(
                "property",
                "c:objc(cs)NSSwitch(py)enabled",
                &["NSSwitch", "enabled"],
                &property("@property (getter=isEnabled) BOOL enabled;"),
            ),
            symbol(
                "property",
                "c:objc(cs)NSSwitch(py)cell",
                &["NSSwitch", "cell"],
                &property("@property (readonly, strong) NSCell * cell;"),
            ),
            symbol(
                "type.property",
                "c:objc(cs)NSSwitch(cpy)URL",
                &["NSSwitch", "URL"],
                &property("@property (class, setter=useURL:) NSURL * URL;"),
            ),
            symbol(
                "method",
                "c:objc(cs)NSSwitch(im)sizeToFit",
                &["NSSwitch", "sizeToFit"],
                "",
            ),
            symbol(
                "type.method",
                "c:objc(cs)NSSwitch(cm)new",
                &["NSSwitch", "new"],
                "",
            ),
            symbol(
                "ivar",
                "c:objc(cs)NSSwitch@_state",
                &["NSSwitch", "_state"],
                "",
            ),
            // A category on a class of another framework.
            symbol(
                "method",
                "c:objc(cs)NSString(im)draw",
                &["NSString", "draw"],
                "",
            ),
            symbol("protocol", "c:objc(pl)NSSwitch", &["NSSwitch"], ""),
            symbol(
                "method",
                "c:objc(pl)NSSwitch(im)flip:",
                &["NSSwitch", "flip:"],
                "",
            ),
            symbol("struct", "c:@S@NSInsets", &["NSInsets"], ""),
            symbol("property", "c:@S@NSInsets@FI@top", &["NSInsets", "top"], ""),
            symbol("typealias", "c:@T@NSInsets", &["NSInsets"], ""),
            symbol("typealias", "c:@T@NSName", &["NSName"], ""),
            symbol("enum", "c:@E@NSMode", &["NSMode"], ""),
            symbol(
                "enum.case",
                "c:@E@NSMode@NSModeOn",
                &["NSMode", "NSModeOn"],
                "",
            ),
            symbol("enum.case", "c:@Ea@NSOne@NSOne", &["NSOne"], ""),
            symbol("func", "c:@F@NSBeep", &["NSBeep"], ""),
            symbol("var", "c:@NSKey", &["NSKey"], ""),
            symbol("macro", "c:@macro@NS_MARK", &["NS_MARK"], ""),
            // A union without a name inside the class, and its field.
            symbol("union", "c:objc(cs)NSSwitch@U@NSSwitch.h@99", &[""], ""),
            symbol(
                "property",
                "c:objc(cs)NSSwitch@U@NSSwitch.h@99@FI@bits",
                &["", "bits"],
                "",
            ),
            symbol(
                "func",
                "c:@F@NSGone",
                &["NSGone"],
                r#", "availability": [{"domain": "macos", "isUnconditionallyUnavailable": true}]"#,
            ),
            symbol(
                "func",
                "c:@F@NSOld",
                &["NSOld"],
                r#", "availability": [{"domain": "macos", "isUnconditionallyDeprecated": true}]"#,
            ),
        ];
        let relations = [
            member(
                "c:objc(cs)NSSwitch(py)enabled",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSSwitch(py)cell",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSSwitch(cpy)URL",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSSwitch(im)sizeToFit",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSSwitch(cm)new",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSSwitch@_state",
                "c:objc(cs)NSSwitch",
                "NSSwitch",
            ),
            member(
                "c:objc(cs)NSString(im)draw",
                "c:objc(cs)NSString",
                "NSString",
            ),
            member(
                "c:objc(pl)NSSwitch(im)flip:",
                "c:objc(pl)NSSwitch",
                "NSSwitch",
            ),
            member("c:@S@NSInsets@FI@top", "c:@S@NSInsets", "NSInsets"),
            member("c:@E@NSMode@NSModeOn", "c:@E@NSMode", "NSMode"),
            member(
                "c:objc(cs)NSSwitch@U@NSSwitch.h@99@FI@bits",
                "c:objc(cs)NSSwitch@U@NSSwitch.h@99",
                "",
            ),
        ];
        let read = declarations(&[graph(&symbols, &relations)], Platform::Macos).unwrap();
        let (found, unavailable) = (read.declarations, read.unavailable);
        assert_eq!(read.unnamed, 2);
        // The order is that of the table, which its own test covers.
        let mut rows: Vec<String> = found.iter().map(row).collect();
        rows.sort();
        let mut expected = [
            "NSBeep Function   ",
            "NSInsets Struct   ",
            "NSKey Variable   ",
            "NSMode Enum   ",
            "NSName Typedef   ",
            "NSOld Function   *",
            "NSOne Constant   ",
            "NSSwitch Class  10.15 12.0.1",
            "NSSwitch Protocol   ",
            "NS_MARK Macro   ",
            "NSInsets.top Field   ",
            "NSMode.NSModeOn Case   ",
            "NSString.draw Method   ",
            "NSSwitch.new ClassMethod   ",
            "NSSwitch.sizeToFit Method   ",
            "NSSwitch.cell Property cell  ",
            "NSSwitch.enabled Property isEnabled  ",
            "NSSwitch.enabled Setter setEnabled:  ",
            "NSSwitch.URL ClassProperty URL  ",
            "NSSwitch.URL ClassSetter useURL:  ",
            "NSSwitch._state Ivar   ",
            "<NSSwitch>.flip: Method   ",
        ];
        expected.sort_unstable();
        assert_eq!(rows, expected);
        assert_eq!(unavailable, 1);

        // The same headers say something else about another platform.
        let found = declarations(&[graph(&symbols, &relations)], Platform::Ios)
            .unwrap()
            .declarations;
        let class = found
            .iter()
            .find(|found| found.kind == Kind::Class)
            .unwrap();
        assert_eq!(
            (class.introduced.as_str(), class.deprecated.as_str()),
            ("9.0", "")
        );
        assert!(found.iter().any(|found| found.name == "NSGone"));
    }

    #[test]
    fn a_kind_that_is_not_known_is_an_error_and_not_a_missing_row() {
        let symbols = [symbol("namespace", "c:@N@std", &["std"], "")];
        let error = declarations(&[graph(&symbols, &[])], Platform::Macos)
            .err()
            .unwrap();
        assert!(error.to_string().contains("`namespace`"), "{error}");
    }

    #[test]
    fn the_header_to_leave_out_is_the_one_of_ours_behind_the_error() {
        let headers = [
            PathBuf::from("/sdk/A.framework/Headers/A.h"),
            PathBuf::from("/sdk/A.framework/Headers/B.h"),
            PathBuf::from("/sdk/A.framework/Headers/C.h"),
        ];
        const LIST: &str = "<extract-api-includes>";
        // The error is in the header itself.
        let own = "In file included from <extract-api-includes>:2:\n/sdk/A.framework/Headers/B.h:8:2: error: \"use A.h\"\n";
        assert_eq!(
            failing_header(own, &headers, LIST),
            Some((1, "\"use A.h\"".to_owned()))
        );
        // The error is in a file that the header includes.
        let included = "In file included from <extract-api-includes>:3:\nIn file included from /sdk/A.framework/Headers/C.h:4:\n/sdk/usr/include/x.h:1:10: fatal error: 'y.h' file not found\n";
        assert_eq!(
            failing_header(included, &headers, LIST),
            Some((2, "'y.h' file not found".to_owned()))
        );
        // The header itself is not found.
        let missing = "<extract-api-includes>:2:9: fatal error: 'A/B.h' file not found\n";
        assert_eq!(
            failing_header(missing, &headers, LIST),
            Some((1, "'A/B.h' file not found".to_owned()))
        );
        // An error in a header of ours counts before one that a header
        // only leads to.
        let both = format!("{included}/sdk/A.framework/Headers/B.h:1:2: error: \"old\"\n");
        assert_eq!(
            failing_header(&both, &headers, LIST),
            Some((1, "\"old\"".to_owned()))
        );
        assert_eq!(
            failing_header("clang: error: no input files\n", &headers, LIST),
            None
        );
        // The list may be a file with a name, and the error in a file that
        // a line of the list includes without a header of ours between.
        let direct = "In file included from /tmp/list.m:3:\n/sdk/usr/include/x.h:1:10: error: unknown type name 'X'\n";
        assert_eq!(
            failing_header(direct, &headers, "/tmp/list.m"),
            Some((2, "unknown type name 'X'".to_owned()))
        );
    }
}
