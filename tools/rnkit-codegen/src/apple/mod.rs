//! Sets what an Apple SDK declares next to what the objc2 crates bind, and
//! writes the table of both: every declaration of every framework with the
//! Rust path that reaches it, or the reason why nothing does.
pub mod ast;
pub mod bind;
pub mod crates;
pub mod ctype;
pub mod emit;
pub mod lower;
pub mod macros;
pub mod names;
pub mod sdk;
mod signatures;
pub mod stub;
pub mod swift;

use self::{
    crates::{Crate, Item, Lists, Manifest, Sources},
    sdk::{Declaration, Kind, Platform, Sdk, Unread},
};
use crate::{Error, Result, err};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

pub struct Table {
    /// SDK and Rust declarations that were paired by selector.
    pub signatures: String,
    pub text: String,
    pub report: Report,
}

/// The counts of a table.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub platform: &'static str,
    /// The version of the SDK and of the `objc2` crate whose lists were read.
    pub sdk: String,
    pub objc2: String,
    pub frameworks: usize,
    /// Frameworks whose headers were read, and those that have a crate.
    pub read: usize,
    pub with_crate: usize,
    /// Frameworks that are a Swift module without headers, and those with
    /// neither.
    pub swift: usize,
    pub empty: usize,
    /// Frameworks that the compiler could not read, each with the error.
    pub unread: Vec<(String, String)>,
    /// Headers left out of frameworks that were read.
    pub dropped: usize,
    pub declarations: usize,
    pub bound: usize,
    /// Declarations that the generated crate binds.
    pub written: usize,
    /// Why the rest is not bound, by reason.
    pub reasons: BTreeMap<&'static str, usize>,
    /// Why the generator wrote nothing for a row that it tried, by reason,
    /// without the names in it.
    pub unwritten: BTreeMap<String, usize>,
    /// Declarations that the SDK marks as not usable on the platform, and
    /// those without a name. Neither are rows of the table.
    pub unavailable: usize,
    pub unnamed: usize,
}

const NO_CRATE: &str = "no crate";
const LEFT_OUT: &str = "left out by the crate";
const NULLABLE_RESULT: &str = "the crate requires a value for a nullable result";
const NOT_IN: &str = "not in the crate";
const MACRO: &str = "a macro";
const IVAR: &str = "an instance variable";

/// A reason without the names in it, so that the same reason counts as
/// one.
fn plain(reason: &str) -> String {
    let mut plain = String::new();
    for (at, part) in reason.split('`').enumerate() {
        plain.push_str(if at % 2 == 0 { part } else { "`..`" });
    }
    plain
}

/// What one platform gave to the generated crate.
pub struct Generated {
    pub table: Table,
    /// The crates that cannot be linked on the platform, each with why.
    pub unusable: BTreeMap<String, String>,
    /// What a build for the simulator of the platform leaves out: the
    /// frameworks that its SDK lacks, the crates that cannot be linked
    /// there, each with why, and the modules of the generated crate.
    pub lacks: Vec<String>,
    pub apart: BTreeMap<String, String>,
    pub apart_modules: Vec<String>,
    /// Frameworks whose tree clang could not write, each with the error,
    /// and how many headers were left out of the trees that it wrote.
    pub without_tree: Vec<(String, String)>,
    pub left_out: usize,
    pub modules: usize,
    pub items: usize,
}

/// Reads the SDKs and the crates, writes the crate of what the crates
/// leave out into `directory`, and gives the table of each platform with
/// the paths of that crate in it. `simulator` is the SDK of the simulator
/// of iOS: what it lacks is left out of a build for the simulator.
pub fn sdk(
    sdks: &[(Platform, &Path)],
    simulator: &Path,
    crates: &Path,
    directory: &Path,
) -> Result<Vec<Generated>> {
    let sources = Sources::find(crates)?;
    let versions: BTreeMap<String, String> = sources
        .crates
        .iter()
        .map(|(name, (version, _))| (name.clone(), version.clone()))
        .collect();
    let mut generated = Vec::new();
    let mut bounds = Vec::new();
    let mut about = Vec::new();
    let mut objc2 = String::new();
    let mut limited = Vec::new();
    let mut apart = BTreeSet::new();
    for (platform, path) in sdks {
        let lacks = sdk::device_only(*platform, path, simulator)?;
        let Read {
            lists,
            crates: found,
            unusable,
            apart: apart_crates,
        } = read_crates(*platform, crates, &sdk::frameworks(path)?, &lacks)?;
        limited.push(
            found
                .iter()
                .filter_map(|(name, read)| Some((name.clone(), read.limited.clone()?)))
                .collect::<BTreeMap<String, Vec<String>>>(),
        );
        // The trees of one SDK take a few gigabytes while they are read,
        // so one platform is done with before the next starts.
        let sdk = Sdk::read(*platform, path, true)?;
        let bound = bind::bind(&sdk, &lists, &found);
        let table = write_with(*platform, &sdk, &lists, &found, Some(&bound));
        // By name, a framework and a crate are never the same.
        let gone: BTreeSet<String> = lacks.iter().chain(apart_crates.keys()).cloned().collect();
        let apart_modules = emit::device_only(&bound, &gone);
        apart.extend(gone);
        generated.push(Generated {
            table,
            unusable,
            lacks,
            apart: apart_crates,
            apart_modules: apart_modules.into_iter().collect(),
            without_tree: sdk
                .frameworks
                .iter()
                .filter_map(|framework| {
                    Some((framework.name.clone(), framework.unit_unread.clone()?))
                })
                .chain(
                    sdk.outside_unread
                        .iter()
                        .map(|error| ("outside the frameworks".to_owned(), error.clone())),
                )
                .collect(),
            left_out: sdk
                .frameworks
                .iter()
                .map(|framework| framework.unit_dropped.len())
                .sum(),
            modules: bound.modules.len(),
            items: bound
                .modules
                .values()
                .map(|module| module.items.len())
                .sum(),
        });
        about.push((*platform, sdk.version.clone()));
        objc2.clone_from(&lists.version);
        bounds.push((*platform, bound));
    }
    let borrowed: Vec<(Platform, &bind::Bound)> = bounds
        .iter()
        .map(|(platform, bound)| (*platform, bound))
        .collect();
    let files = emit::files(
        &borrowed,
        &versions,
        &emit::About {
            sdks: &about,
            objc2: &objc2,
            limited: &limited,
            apart: &apart,
        },
    )?;
    emit::write(directory, &files)?;
    Ok(generated)
}

/// What [`read_crates`] gives.
pub struct Read {
    pub lists: Lists,
    pub crates: BTreeMap<String, Crate>,
    /// The crates that cannot be linked on the platform, each with why.
    /// They are not read.
    pub unusable: BTreeMap<String, String>,
    /// The crates that can be linked on a device and not in the simulator,
    /// each with why.
    pub apart: BTreeMap<String, String>,
}

/// The crates that cannot be linked where only the frameworks that `has`
/// holds for are there: the crate of another framework links against
/// nothing, and so does every crate that always depends on such a crate.
/// With `asked`, the crates that cannot be linked where the crates are
/// asked for, a crate is one of them too when what it is asked for there
/// brings one of them here.
fn unlinkable(
    platform: Platform,
    lists: &Lists,
    manifests: &BTreeMap<&str, Manifest>,
    place: &str,
    has: impl Fn(&String) -> bool,
    asked: Option<&BTreeSet<String>>,
) -> BTreeMap<String, String> {
    let mut unusable: BTreeMap<String, String> = BTreeMap::new();
    for (framework, name) in &lists.supported {
        if !has(framework) {
            unusable.insert(name.clone(), format!("{place} has no `{framework}`"));
        }
    }
    loop {
        let before = unusable.len();
        let cannot: BTreeSet<String> = unusable.keys().cloned().collect();
        for (name, manifest) in manifests {
            if unusable.contains_key(*name) {
                continue;
            }
            let needs = manifest.dependencies.iter().find(|dependency| {
                !dependency.optional
                    && dependency.applies(platform)
                    && unusable.contains_key(&dependency.name)
            });
            if let Some(needs) = needs {
                unusable.insert((*name).to_owned(), format!("it needs `{}`", needs.name));
                continue;
            }
            let Some(asked) = asked else {
                continue;
            };
            // A crate is asked for with what it turns on by itself, less
            // what cannot be turned on.
            let (wanted, usable) = (
                manifest.usable(asked, platform),
                manifest.usable(&cannot, platform),
            );
            let brings = manifest
                .features
                .get("default")
                .into_iter()
                .flatten()
                .find(|feature| wanted.contains(*feature) && !usable.contains(*feature));
            if let Some(feature) = brings {
                unusable.insert(
                    (*name).to_owned(),
                    format!("its feature `{feature}` brings a crate that cannot be linked"),
                );
            }
        }
        if unusable.len() == before {
            return unusable;
        }
    }
}

/// Reads the lists of `objc2` and every crate that they name, as the crates
/// are on one platform whose SDK has the frameworks given. A crate that
/// cannot be linked there is not read: its names come back apart, each
/// with the crate that keeps it out. `lacks` names the frameworks that the
/// simulator of the platform does not have.
pub fn read_crates(
    platform: Platform,
    crates: &Path,
    frameworks: &[String],
    lacks: &[String],
) -> Result<Read> {
    let sources = Sources::find(crates)?;
    let lists = sources.lists()?;
    // `objc2` itself has the root class and its protocol.
    let mut wanted: Vec<&str> = lists.supported.values().map(String::as_str).collect();
    wanted.push("objc2");
    wanted.sort_unstable();
    wanted.dedup();
    let missing: Vec<&str> = wanted
        .iter()
        .copied()
        .filter(|name| !sources.crates.contains_key(*name))
        .collect();
    if !missing.is_empty() {
        return err(format!(
            "{}: the source of {} crates is missing: {}",
            crates.display(),
            missing.len(),
            missing.join(", ")
        ));
    }

    let manifests: BTreeMap<&str, Manifest> = wanted
        .iter()
        .map(|name| {
            let text = std::fs::read_to_string(sources.crates[*name].1.join("Cargo.toml"));
            (*name, Manifest::read(&text.unwrap_or_default()))
        })
        .collect();
    let unusable = unlinkable(
        platform,
        &lists,
        &manifests,
        "the SDK",
        |framework| frameworks.contains(framework),
        None,
    );
    let cannot: BTreeSet<String> = unusable.keys().cloned().collect();
    // On a device a crate that brings one of them is asked for without
    // what brings it. The simulator gets the crate as the device has it,
    // or not at all.
    let apart: BTreeMap<String, String> = if lacks.is_empty() {
        BTreeMap::new()
    } else {
        unlinkable(
            platform,
            &lists,
            &manifests,
            "the SDK of the simulator",
            |framework| frameworks.contains(framework) && !lacks.contains(framework),
            Some(&cannot),
        )
        .into_iter()
        .filter(|(name, _)| !unusable.contains_key(name))
        .collect()
    };
    wanted.retain(|name| !unusable.contains_key(*name));

    let next = AtomicUsize::new(0);
    let read = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(name) = wanted.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (version, directory) = &sources.crates[*name];
                    let found = Crate::read(directory, name, version, platform, &cannot)
                        .map_err(|error| Error(format!("{name}: {error}")));
                    read.lock()
                        .expect("no worker panics while it holds the list")
                        .push(found);
                }
            });
        }
    });
    let mut found = BTreeMap::new();
    for one in read.into_inner().expect("the workers are done") {
        let one = one?;
        found.insert(one.name.clone(), one);
    }
    Ok(Read {
        lists,
        crates: found,
        unusable,
        apart,
    })
}

/// Writes the table of an SDK that was read, against crates that were read.
pub fn write(
    platform: Platform,
    sdk: &Sdk,
    lists: &Lists,
    crates: &BTreeMap<String, Crate>,
) -> Table {
    write_with(platform, sdk, lists, crates, None)
}

/// Writes the table, with what the generated crate has for the rows that
/// no crate of `objc2` binds.
pub fn write_with(
    platform: Platform,
    sdk: &Sdk,
    lists: &Lists,
    crates: &BTreeMap<String, Crate>,
    generated: Option<&bind::Bound>,
) -> Table {
    let mut text = String::from("type\tkind\tkey\trust\tfeatures\tintroduced\tdeprecated\n");
    let mut signatures = String::from(signatures::HEADER);
    // What the table was written from.
    let _ = writeln!(
        text,
        "{}\tplatform\t{}\tobjc2 {}\t\t\t",
        platform.name(),
        sdk.version,
        lists.version
    );
    let mut report = Report {
        platform: platform.name(),
        sdk: sdk.version.clone(),
        objc2: lists.version.clone(),
        frameworks: sdk.frameworks.len(),
        ..Report::default()
    };
    for framework in &sdk.frameworks {
        let name = &framework.name;
        let own = lists.supported.get(name).and_then(|name| crates.get(name));
        report.with_crate += usize::from(own.is_some());
        report.unavailable += framework.unavailable;
        report.unnamed += framework.unnamed;
        report.dropped += framework.dropped.len();
        let state = match &framework.unread {
            None => {
                report.read += 1;
                "headers"
            }
            Some(Unread::Swift) => {
                report.swift += 1;
                "swift"
            }
            Some(Unread::Empty) => {
                report.empty += 1;
                "empty"
            }
            Some(Unread::Failed(error)) => {
                report.unread.push((name.clone(), error.clone()));
                "unread"
            }
        };
        let bound = match (own, lists.unsupported.get(name)) {
            (Some(own), _) => format!("{} {}", own.name, own.version),
            (None, Some(reason)) => format!("- {NO_CRATE}: {reason}"),
            (None, None) => format!("- {NO_CRATE}"),
        };
        let _ = writeln!(text, "{name}\tframework\t{state}\t{bound}\t\t\t");
        if let Some(Unread::Failed(error)) = &framework.unread {
            let _ = writeln!(text, "{name}\theader\t*\t- not read: {error}\t\t\t");
        }
        for (header, error) in &framework.dropped {
            let _ = writeln!(text, "{name}\theader\t{header}\t- not read: {error}\t\t\t");
        }

        let methods = signatures::Signatures::read(framework.unit.as_ref());
        let mut rows: Vec<(Order<'_>, String)> = Vec::new();
        for declaration in &framework.declarations {
            let (rust, features) = match resolve(declaration, own, crates, &methods) {
                Ok((rust, features)) => {
                    report.bound += 1;
                    (rust, features)
                }
                Err((reason, rust)) => {
                    let key = (
                        name.clone(),
                        declaration.owner.clone(),
                        declaration.kind,
                        declaration.name.clone(),
                    );
                    match generated.and_then(|generated| generated.outcomes.get(&key)) {
                        // The feature of the module turns the binding on.
                        Some(Ok(path)) => {
                            report.written += 1;
                            (path.clone(), name.clone())
                        }
                        Some(Err(why)) => {
                            *report.reasons.entry(reason).or_default() += 1;
                            *report.unwritten.entry(plain(why)).or_default() += 1;
                            (format!("{rust}: {why}"), String::new())
                        }
                        None => {
                            *report.reasons.entry(reason).or_default() += 1;
                            (rust, String::new())
                        }
                    }
                }
            };
            report.declarations += 1;
            let (group, protocol) = match &declaration.owner {
                Some(owner) => (owner.name.as_str(), owner.protocol),
                None => (
                    declaration.name.as_str(),
                    declaration.kind == Kind::Protocol,
                ),
            };
            let (kind, key) = columns(declaration);
            let owner = if protocol {
                format!("{name}.<{group}>")
            } else {
                format!("{name}.{group}")
            };
            if let Some(row) = methods.row(declaration, own, crates) {
                let _ = write!(
                    signatures,
                    "{owner}\t{kind}\t{}\t{row}",
                    selector(declaration)
                );
            }
            rows.push((
                Order {
                    group,
                    protocol,
                    member: declaration.owner.is_some(),
                    kind: declaration.kind,
                    name: &declaration.name,
                },
                format!(
                    "{owner}\t{kind}\t{key}\t{rust}\t{features}\t{}\t{}\n",
                    declaration.introduced, declaration.deprecated
                ),
            ));
        }
        rows.sort();
        for (_, row) in rows {
            text.push_str(&row);
        }
    }
    Table {
        text,
        report,
        signatures,
    }
}

/// Where a row stands among the rows of its framework: a type, then what it
/// holds.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Order<'a> {
    group: &'a str,
    protocol: bool,
    member: bool,
    kind: Kind,
    name: &'a str,
}

/// The `kind` and `key` of a row.
fn columns(declaration: &Declaration) -> (&'static str, &str) {
    let name = declaration.name.as_str();
    match declaration.kind {
        Kind::Class => ("type", "class"),
        Kind::Protocol => ("type", "protocol"),
        Kind::Enum => ("type", "enum"),
        Kind::Struct => ("type", "struct"),
        Kind::Union => ("type", "union"),
        Kind::Typedef => ("type", "typedef"),
        Kind::Function => ("function", ""),
        Kind::Variable => ("variable", ""),
        Kind::Constant => ("constant", ""),
        Kind::Macro => ("macro", ""),
        Kind::Method => ("method", name),
        Kind::ClassMethod => ("class method", name),
        Kind::Property => ("property", name),
        Kind::Setter => ("setter", name),
        Kind::ClassProperty => ("class property", name),
        Kind::ClassSetter => ("class setter", name),
        Kind::Case => ("case", name),
        Kind::Field => ("field", name),
        Kind::Ivar => ("ivar", name),
    }
}

/// The Rust path of a declaration and the features it needs, or the reason
/// why there is none with the text of the row.
fn resolve(
    declaration: &Declaration,
    own: Option<&Crate>,
    crates: &BTreeMap<String, Crate>,
    signatures: &signatures::Signatures,
) -> std::result::Result<(String, String), (&'static str, String)> {
    let name = &declaration.name;
    let found: Option<(String, &Item)> = match declaration.kind {
        Kind::Class | Kind::Enum | Kind::Struct | Kind::Union | Kind::Typedef => {
            anywhere(own, crates, |found| found.types.get(name)).map(full)
        }
        Kind::Protocol => anywhere(own, crates, |found| found.protocols.get(name)).map(full),
        Kind::Function | Kind::Variable | Kind::Constant | Kind::Macro => {
            anywhere(own, crates, |found| found.names.get(name)).map(full)
        }
        Kind::Case => {
            let owner = declaration.owner.as_ref().map_or("", |owner| &owner.name);
            let key = (owner.to_owned(), name.clone());
            // A case is read from its enum, whose row has the path.
            anywhere(own, crates, |found| found.names.get(name))
                .map(|(found, item)| {
                    let inside = item
                        .rust
                        .strip_prefix(owner)
                        .and_then(|rest| rest.strip_prefix("::"));
                    match inside {
                        Some(case) if own.is_some_and(|own| found.name == own.name) => {
                            (case.to_owned(), item)
                        }
                        _ => full((found, item)),
                    }
                })
                .or_else(|| {
                    anywhere(own, crates, |found| found.constants.get(&key))
                        .map(|(_, item)| (item.rust.clone(), item))
                })
        }
        Kind::Field => declaration.owner.as_ref().and_then(|owner| {
            // A crate names a struct declared inside another one by the
            // way to it: `Outer_field`.
            let key = (owner.name.replace('.', "_"), name.clone());
            anywhere(own, crates, |found| found.fields.get(&key))
                .map(|(_, item)| (item.rust.clone(), item))
        }),
        Kind::Method
        | Kind::ClassMethod
        | Kind::Property
        | Kind::Setter
        | Kind::ClassProperty
        | Kind::ClassSetter => {
            if let Some(owner) = &declaration.owner {
                let class = matches!(
                    declaration.kind,
                    Kind::ClassMethod | Kind::ClassProperty | Kind::ClassSetter
                );
                let key = (owner.clone(), class, selector(declaration).to_owned());
                if let Some((krate, item)) = anywhere(own, crates, |found| found.methods.get(&key))
                {
                    if signatures.needs_optional_result(&key, krate) {
                        return Err((NULLABLE_RESULT, format!("- {NULLABLE_RESULT}")));
                    }
                    // Trait methods need their trait in scope.
                    Some(if item.rust.contains("::") {
                        full((krate, item))
                    } else {
                        (item.rust.clone(), item)
                    })
                } else {
                    None
                }
            } else {
                None
            }
        }
        Kind::Ivar => None,
    };
    if let Some((rust, item)) = found {
        return Ok((rust, item.features.join("+")));
    }
    let Some(own) = own else {
        return Err((NO_CRATE, format!("- {NO_CRATE}")));
    };

    let left_out = match &declaration.owner {
        Some(owner) => {
            own.skipped_names.contains(&owner.name)
                || own
                    .skipped_methods
                    .contains(&(owner.name.clone(), selector(declaration).to_owned()))
        }
        None => own.skipped_names.contains(name),
    };
    Err(match declaration.kind {
        Kind::Ivar => (IVAR, format!("- {IVAR}")),
        _ if left_out => (LEFT_OUT, format!("- left out by {}", own.name)),
        // A macro is counted apart: the crates have few of them.
        Kind::Macro => (MACRO, format!("- not in {} {}", own.name, own.version)),
        _ => (NOT_IN, format!("- not in {} {}", own.name, own.version)),
    })
}

/// What C and Objective-C name is one thing whichever framework declares
/// it, so another crate may have it: `CGFloat` is in the crate of
/// CoreFoundation, and a class that moved to a framework without a crate
/// is still in the crate of the framework that it left.
fn anywhere<'a>(
    own: Option<&'a Crate>,
    crates: &'a BTreeMap<String, Crate>,
    find: impl Fn(&'a Crate) -> Option<&'a Item>,
) -> Option<(&'a Crate, &'a Item)> {
    own.and_then(|own| find(own).map(|item| (own, item)))
        .or_else(|| {
            crates
                .values()
                .find_map(|other| find(other).map(|item| (other, item)))
        })
}

/// The path from outside the crate.
fn full<'a>((found, item): (&Crate, &'a Item)) -> (String, &'a Item) {
    (format!("{}::{}", found.ident(), item.rust), item)
}

/// The selector that calls a method or reads or writes a property.
fn selector(declaration: &Declaration) -> &str {
    if declaration.selector.is_empty() {
        &declaration.name
    } else {
        &declaration.selector
    }
}

/// Writes a package that depends on every framework crate of objc2, so that
/// `cargo fetch` brings the source of all of them.
pub fn manifest(objc2: &Path, version: &str, directory: &Path) -> Result<usize> {
    let about = objc2.join("src/topics/about_generated");
    let read = |file: &str| {
        std::fs::read_to_string(about.join(file))
            .map_err(|error| Error(format!("{}: {file}: {error}", objc2.display())))
    };
    let lists = Lists::read("", &read("list_data.md")?, &read("list_unsupported.md")?);
    if lists.supported.is_empty() {
        return err(format!("{}: its list of crates is empty", objc2.display()));
    }
    let Some(own) = objc2
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("objc2-"))
    else {
        return err(format!(
            "{}: not the source of a release of `objc2`",
            objc2.display()
        ));
    };
    let mut names: Vec<&str> = lists.supported.values().map(String::as_str).collect();
    names.sort_unstable();
    names.dedup();
    let mut text = String::from(
        "# Written by `rnkit-codegen apple crates`. `cargo fetch` on it brings the source\n\
         # of every framework crate of objc2.\n\
         [package]\nname = \"apple-crates\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n\
         [workspace]\n\n[dependencies]\n",
    );
    let _ = writeln!(text, "objc2 = \"={own}\"");
    for name in &names {
        let _ = writeln!(text, "{name} = \"={version}\"");
    }
    std::fs::create_dir_all(directory.join("src"))?;
    std::fs::write(directory.join("Cargo.toml"), text)?;
    std::fs::write(directory.join("src/lib.rs"), "")?;
    Ok(names.len())
}

#[cfg(test)]
mod tests {
    use super::{
        sdk::{Framework, Owner},
        *,
    };

    fn declaration(
        owner: Option<(&str, bool)>,
        kind: Kind,
        name: &str,
        selector: &str,
    ) -> Declaration {
        Declaration {
            owner: owner.map(|(name, protocol)| Owner {
                name: name.to_owned(),
                protocol,
            }),
            kind,
            name: name.to_owned(),
            selector: selector.to_owned(),
            introduced: String::new(),
            deprecated: String::new(),
            takes: Vec::new(),
        }
    }

    const KIT: &str = r#"
extern_class!(
    #[cfg(feature = "NSView")]
    pub struct NSSwitch;
);
#[cfg(feature = "NSView")]
impl NSSwitch {
    extern_methods!(
        #[unsafe(method(isEnabled))]
        pub fn isEnabled(&self) -> bool;
        #[unsafe(method(new))]
        pub fn new(mtm: MainThreadMarker) -> Retained<Self>;
    );
}
extern_protocol!(
    #[name = "NSSwitch"]
    pub unsafe trait NSSwitchProtocol {
        #[unsafe(method(flip:))]
        fn flip(&self, sender: Option<&AnyObject>);
    }
);
pub unsafe trait NSStringDrawing: ClassType {
    extern_methods!(
        #[unsafe(method(draw))]
        fn draw(&self);
    );
}
unsafe impl NSStringDrawing for NSString {}
pub struct NSMode(pub NSInteger);
impl NSMode {
    #[doc(alias = "NSModeOn")]
    pub const On: Self = Self(1);
    pub const NSModeKept: Self = Self(2);
}
pub struct NSInsets { pub top: CGFloat }
extern "C-unwind" { pub fn NSBeep(); }
"#;

    const FOUNDATION: &str = "pub type CGFloat = f64;";

    fn crates() -> BTreeMap<String, Crate> {
        let mut kit = Crate::scan(&[("src/lib.rs", KIT)], Platform::Macos);
        kit.name = "objc2-app-kit".to_owned();
        kit.version = "0.3.2".to_owned();
        kit.skipped_names.insert("NSDrawBitmap".to_owned());
        kit.skipped_methods
            .insert(("NSSwitch".to_owned(), "releaseGState".to_owned()));
        let mut foundation = Crate::scan(&[("src/lib.rs", FOUNDATION)], Platform::Macos);
        foundation.name = "objc2-core-foundation".to_owned();
        foundation.version = "0.3.2".to_owned();
        BTreeMap::from([
            (kit.name.clone(), kit),
            (foundation.name.clone(), foundation),
        ])
    }

    fn sdk() -> Sdk {
        let class = Some(("NSSwitch", false));
        let mut available = declaration(None, Kind::Class, "NSSwitch", "");
        available.introduced = "10.15".to_owned();
        available.deprecated = "*".to_owned();
        Sdk {
            version: "27.2".to_owned(),
            frameworks: vec![
                Framework {
                    name: "AGL".to_owned(),
                    declarations: vec![declaration(None, Kind::Function, "aglBegin", "")],
                    ..Framework::default()
                },
                Framework {
                    name: "AppKit".to_owned(),
                    dropped: vec![(
                        "Headers/Old.h".to_owned(),
                        "'X.h' file not found".to_owned(),
                    )],
                    declarations: vec![
                        declaration(None, Kind::Function, "NSDrawBitmap", ""),
                        declaration(None, Kind::Function, "NSBeep", ""),
                        declaration(None, Kind::Function, "NSNewer", ""),
                        declaration(None, Kind::Macro, "NS_MARK", ""),
                        declaration(None, Kind::Typedef, "CGFloat", ""),
                        available,
                        declaration(class, Kind::Property, "enabled", "isEnabled"),
                        declaration(class, Kind::Setter, "enabled", "setEnabled:"),
                        declaration(class, Kind::ClassMethod, "new", ""),
                        declaration(class, Kind::Method, "new", ""),
                        declaration(class, Kind::Method, "releaseGState", ""),
                        declaration(class, Kind::Ivar, "_state", ""),
                        declaration(None, Kind::Protocol, "NSSwitch", ""),
                        declaration(Some(("NSSwitch", true)), Kind::Method, "flip:", ""),
                        declaration(Some(("NSString", false)), Kind::Method, "draw", ""),
                        declaration(None, Kind::Enum, "NSMode", ""),
                        declaration(Some(("NSMode", false)), Kind::Case, "NSModeOn", ""),
                        declaration(Some(("NSMode", false)), Kind::Case, "NSModeOff", ""),
                        declaration(Some(("NSMode", false)), Kind::Case, "NSModeKept", ""),
                        declaration(None, Kind::Struct, "NSInsets", ""),
                        declaration(Some(("NSInsets", false)), Kind::Field, "top", ""),
                    ],
                    unavailable: 3,
                    unnamed: 2,
                    ..Framework::default()
                },
                Framework {
                    name: "Charts".to_owned(),
                    unread: Some(Unread::Swift),
                    ..Framework::default()
                },
                Framework {
                    name: "DriverKit".to_owned(),
                    unread: Some(Unread::Failed(
                        "Headers/OSObject.h: unknown type name 'class'".to_owned(),
                    )),
                    ..Framework::default()
                },
            ],
            outside: None,
            outside_unread: None,
            stubs: stub::Stubs::default(),
        }
    }

    fn lists() -> Lists {
        Lists {
            version: "0.6.5".to_owned(),
            supported: BTreeMap::from([("AppKit".to_owned(), "objc2-app-kit".to_owned())]),
            unsupported: BTreeMap::from([("AGL".to_owned(), "OpenGL-specific.".to_owned())]),
        }
    }

    #[test]
    fn a_crate_cannot_be_linked_without_what_it_always_needs() {
        let lists = Lists {
            version: "0.6.5".to_owned(),
            supported: BTreeMap::from(
                [
                    ("AppKit", "objc2-app-kit"),
                    ("Cinematic", "objc2-cinematic"),
                    ("Foundation", "objc2-foundation"),
                    ("Photos", "objc2-photos"),
                    ("UIKit", "objc2-ui-kit"),
                    ("Vision", "objc2-vision"),
                ]
                .map(|(framework, name)| (framework.to_owned(), name.to_owned())),
            ),
            unsupported: BTreeMap::new(),
        };
        let needs = |list: &str, tables: &str| {
            Manifest::read(&format!(
                "[features]\ndefault = [\n{list}]\nPlain = []\n\
                 Movie = [\"objc2-cinematic/CNScript\"]\nWindow = [\"objc2-app-kit\"]\n\n{tables}"
            ))
        };
        let optional = "[dependencies.objc2-cinematic]\nversion = \"0.3.2\"\noptional = true\n\n";
        let mac_only = "[target.'cfg(target_os = \"macos\")'.dependencies.objc2-app-kit]\n\
                        version = \"0.3.2\"\noptional = true\n\n";
        let manifests = BTreeMap::from([
            ("objc2-app-kit", needs("", "")),
            ("objc2-cinematic", needs("", "")),
            ("objc2-foundation", needs("", "")),
            // It always needs the crate of the phone.
            (
                "objc2-photos",
                needs("", "[dependencies.objc2-ui-kit]\nversion = \"0.3.2\"\n\n"),
            ),
            ("objc2-ui-kit", needs("", "")),
            // What it turns on by itself brings the crate of a framework
            // that the simulator lacks, and one that only the Mac has.
            (
                "objc2-vision",
                needs(
                    "    \"Plain\",\n    \"Movie\",\n    \"Window\",\n",
                    &format!("{optional}{mac_only}"),
                ),
            ),
        ]);
        let named = |found: BTreeMap<String, String>| -> Vec<String> {
            found
                .into_iter()
                .map(|(name, why)| format!("{name}: {why}"))
                .collect()
        };

        // The SDK of iOS has no AppKit. Naming its crate brings nothing
        // there, so the rest can be linked.
        let has = |framework: &String| framework != "AppKit";
        let on_ios = unlinkable(Platform::Ios, &lists, &manifests, "the SDK", has, None);
        assert_eq!(
            named(on_ios.clone()),
            ["objc2-app-kit: the SDK has no `AppKit`"]
        );
        // The simulator has no Cinematic either, and the crates are asked
        // for there as they are on a device.
        let cannot: BTreeSet<String> = on_ios.into_keys().collect();
        let has = |framework: &String| framework != "AppKit" && framework != "Cinematic";
        let place = "the SDK of the simulator";
        let simulated = unlinkable(Platform::Ios, &lists, &manifests, place, has, Some(&cannot));
        assert_eq!(
            named(simulated),
            [
                "objc2-app-kit: the SDK of the simulator has no `AppKit`",
                "objc2-cinematic: the SDK of the simulator has no `Cinematic`",
                "objc2-vision: its feature `Movie` brings a crate that cannot be linked",
            ]
        );

        // The SDK of the Mac has no UIKit, and so nothing for a crate that
        // always needs it.
        let has = |framework: &String| framework != "UIKit";
        assert_eq!(
            named(unlinkable(
                Platform::Macos,
                &lists,
                &manifests,
                "the SDK",
                has,
                None
            )),
            [
                "objc2-photos: it needs `objc2-ui-kit`",
                "objc2-ui-kit: the SDK has no `UIKit`",
            ]
        );
    }

    #[test]
    fn selector_evidence_distinguishes_sdk_and_rust_signatures() {
        let mut sdk = sdk();
        let framework = sdk
            .frameworks
            .iter_mut()
            .find(|f| f.name == "AppKit")
            .unwrap();
        let mut unit = ast::Unit::default();
        unit.classes.insert(
            "NSSwitch".into(),
            ast::Class {
                name: "NSSwitch".into(),
                members: vec![ast::Member::Property(ast::Property {
                    name: "enabled".into(),
                    getter: "isEnabled".into(),
                    readonly: true,
                    ty: ast::Typed {
                        text: "BOOL".into(),
                        ..Default::default()
                    },
                    ..Default::default()
                })],
                ..Default::default()
            },
        );
        framework.unit = Some(unit);
        let table = write(Platform::Macos, &sdk, &lists(), &crates());
        let row = table
            .signatures
            .lines()
            .find(|row| row.starts_with("AppKit.NSSwitch\tproperty\tisEnabled\t"))
            .unwrap();
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 11);
        assert_eq!(fields[3], "() -> BOOL");
        assert_eq!(fields[6], "(&self)->bool");
        assert_eq!(fields[10], "source types");
        assert!(
            table
                .signatures
                .lines()
                .any(|row| row.starts_with("AppKit.<NSSwitch>\tmethod\tflip:")
                    && row.ends_with("missing SDK signature"))
        );
    }

    #[test]
    fn every_declaration_is_a_row_with_its_path_or_the_reason() {
        let table = write(Platform::Macos, &sdk(), &lists(), &crates());
        let expected = "\
type\tkind\tkey\trust\tfeatures\tintroduced\tdeprecated
macos\tplatform\t27.2\tobjc2 0.6.5\t\t\t
AGL\tframework\theaders\t- no crate: OpenGL-specific.\t\t\t
AGL.aglBegin\tfunction\t\t- no crate\t\t\t
AppKit\tframework\theaders\tobjc2-app-kit 0.3.2\t\t\t
AppKit\theader\tHeaders/Old.h\t- not read: 'X.h' file not found\t\t\t
AppKit.CGFloat\ttype\ttypedef\tobjc2_core_foundation::CGFloat\t\t\t
AppKit.NSBeep\tfunction\t\tobjc2_app_kit::NSBeep\t\t\t
AppKit.NSDrawBitmap\tfunction\t\t- left out by objc2-app-kit\t\t\t
AppKit.NSInsets\ttype\tstruct\tobjc2_app_kit::NSInsets\t\t\t
AppKit.NSInsets\tfield\ttop\ttop\t\t\t
AppKit.NSMode\ttype\tenum\tobjc2_app_kit::NSMode\t\t\t
AppKit.NSMode\tcase\tNSModeKept\tNSModeKept\t\t\t
AppKit.NSMode\tcase\tNSModeOff\t- not in objc2-app-kit 0.3.2\t\t\t
AppKit.NSMode\tcase\tNSModeOn\tOn\t\t\t
AppKit.NSNewer\tfunction\t\t- not in objc2-app-kit 0.3.2\t\t\t
AppKit.NSString\tmethod\tdraw\tobjc2_app_kit::NSStringDrawing::draw\t\t\t
AppKit.NSSwitch\ttype\tclass\tobjc2_app_kit::NSSwitch\tNSView\t10.15\t*
AppKit.NSSwitch\tmethod\tnew\t- not in objc2-app-kit 0.3.2\t\t\t
AppKit.NSSwitch\tmethod\treleaseGState\t- left out by objc2-app-kit\t\t\t
AppKit.NSSwitch\tclass method\tnew\tnew\tNSView\t\t
AppKit.NSSwitch\tproperty\tenabled\tisEnabled\tNSView\t\t
AppKit.NSSwitch\tsetter\tenabled\t- not in objc2-app-kit 0.3.2\t\t\t
AppKit.NSSwitch\tivar\t_state\t- an instance variable\t\t\t
AppKit.<NSSwitch>\ttype\tprotocol\tobjc2_app_kit::NSSwitchProtocol\t\t\t
AppKit.<NSSwitch>\tmethod\tflip:\tflip\t\t\t
AppKit.NS_MARK\tmacro\t\t- not in objc2-app-kit 0.3.2\t\t\t
Charts\tframework\tswift\t- no crate\t\t\t
DriverKit\tframework\tunread\t- no crate\t\t\t
DriverKit\theader\t*\t- not read: Headers/OSObject.h: unknown type name 'class'\t\t\t
";
        assert_eq!(table.text, expected);
        assert_eq!(
            table.report,
            Report {
                platform: "macos",
                sdk: "27.2".to_owned(),
                objc2: "0.6.5".to_owned(),
                frameworks: 4,
                read: 2,
                with_crate: 1,
                swift: 1,
                empty: 0,
                unread: vec![(
                    "DriverKit".to_owned(),
                    "Headers/OSObject.h: unknown type name 'class'".to_owned()
                )],
                dropped: 1,
                declarations: 22,
                bound: 13,
                written: 0,
                unwritten: BTreeMap::new(),
                reasons: BTreeMap::from([
                    (NO_CRATE, 1),
                    (LEFT_OUT, 2),
                    (NOT_IN, 4),
                    (MACRO, 1),
                    (IVAR, 1)
                ]),
                unavailable: 3,
                unnamed: 2,
            }
        );
    }
}
