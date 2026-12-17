//! Writes the crate of the bindings: what [`bind`](super::bind) made of
//! each SDK, set side by side. What macOS and iOS both declare the same way
//! is written once. What only one has, or what they declare differently,
//! is there under `#[cfg(target_os = "..")]`.
use super::{
    bind::{Bound, DOC, Item, Key, Member, Module, Part, Since},
    lower::Need,
    sdk::Platform,
};
use crate::{Error, Result};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt::Write as _,
    path::Path,
};

/// The name of the generated crate.
pub const CRATE: &str = "rnkit-apple-sdk";

/// What a run of the generator read: the SDK of each platform by its
/// version, and the release of `objc2` whose crates it stands next to.
pub struct About<'a> {
    pub sdks: &'a [(Platform, String)],
    pub objc2: &'a str,
    /// For each platform, the crates that cannot turn on all that they
    /// turn on by themselves there, with the features to ask for.
    pub limited: &'a [BTreeMap<String, Vec<String>>],
    /// What a build for the simulator of iOS cannot link, by name: the
    /// frameworks that its SDK lacks, and the crates that need them.
    pub apart: &'a BTreeSet<String>,
}

/// What `cfg` holds outside the simulator, the only place with this ABI.
const DEVICE: &str = "not(target_abi = \"sim\")";

/// The modules of iOS that a build for the simulator leaves out: those of
/// a framework that the simulator lacks, and those that need one of them
/// or a crate that cannot be linked there.
pub fn device_only(bound: &Bound, apart: &BTreeSet<String>) -> BTreeSet<String> {
    let mut gone: BTreeSet<String> = BTreeSet::new();
    loop {
        let before = gone.len();
        for (name, module) in &bound.modules {
            let lacks = apart.contains(name)
                || module.needs.iter().any(|need| match need {
                    Need::Crate(needed) => apart.contains(needed),
                    Need::Module(needed) => gone.contains(needed),
                });
            if lacks {
                gone.insert(name.clone());
            }
        }
        if gone.len() == before {
            return gone;
        }
    }
}

/// How people write the name of a platform.
fn title(platform: Platform) -> &'static str {
    match platform {
        Platform::Macos => "macOS",
        Platform::Ios => "iOS",
    }
}

/// What `cfg` holds for something that only some of the platforms have.
/// `None` when all of them have it.
fn condition(platforms: &[Platform], have: &[bool]) -> Option<String> {
    if have.iter().all(|have| *have) {
        return None;
    }
    let named: Vec<String> = platforms
        .iter()
        .zip(have)
        .filter(|(_, have)| **have)
        .map(|(platform, _)| format!("target_os = \"{}\"", platform.name()))
        .collect();
    Some(match named.as_slice() {
        [one] => one.clone(),
        many => format!("any({})", many.join(", ")),
    })
}

/// The lines that go in front of a declaration: since when each platform
/// has it, and that it is deprecated.
fn words(platforms: &[Platform], since: &[Option<&Since>]) -> Vec<String> {
    let mut lines = Vec::new();
    let known = || {
        platforms
            .iter()
            .zip(since)
            .filter_map(|(platform, since)| Some((title(*platform), (*since)?)))
    };
    let introduced: Vec<String> = known()
        .filter(|(_, since)| !since.introduced.is_empty())
        .map(|(title, since)| format!("{title} {}", since.introduced))
        .collect();
    if !introduced.is_empty() {
        lines.push(format!("/// {}", introduced.join(" · ")));
    }
    let deprecated: Vec<String> = known()
        .filter(|(_, since)| !since.deprecated.is_empty())
        .map(|(title, since)| match since.deprecated.as_str() {
            // Every version deprecates it.
            "*" => title.to_owned(),
            version => format!("{title} {version}"),
        })
        .collect();
    if deprecated.is_empty() {
        return lines;
    }
    let text = deprecated.join(" · ");
    if deprecated.len() == known().count() {
        lines.push(format!("#[deprecated = \"{text}\"]"));
    } else {
        if !lines.is_empty() {
            lines.push("///".to_owned());
        }
        lines.push(format!("/// Deprecated: {text}"));
    }
    lines
}

/// Puts the lines where the mark for them stands, indented as the mark is.
fn fill(text: &str, lines: &[String]) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    // An availability helper and its unsafe method need identical cfg gates.
    for line in text.split_inclusive('\n') {
        let marked = line.trim() == DOC.to_string();
        if !marked {
            out.push_str(line);
            continue;
        }
        let indent = &line[..line.len() - line.trim_start().len()];
        for one in lines {
            out.push_str(indent);
            out.push_str(one);
            out.push('\n');
        }
    }
    out
}

/// One declaration, as the platforms that have it with the same frame
/// declare it.
fn one(out: &mut String, platforms: &[Platform], versions: &[Option<&Part>]) {
    let Some(first) = versions.iter().flatten().next() else {
        return;
    };
    let have: Vec<bool> = versions.iter().map(Option::is_some).collect();
    if let Some(condition) = condition(platforms, &have) {
        let _ = writeln!(out, "#[cfg({condition})]");
    }
    let since: Vec<Option<&Since>> = versions
        .iter()
        .map(|part| part.map(|part| &part.since))
        .collect();
    out.push_str(&fill(&first.open, &words(platforms, &since)));

    // The members in the order of the first platform, then what only the
    // others have.
    let by_key: Vec<HashMap<&str, &Member>> = versions
        .iter()
        .map(|part| {
            part.map(|part| {
                part.members
                    .iter()
                    .map(|member| (member.key.as_str(), member))
                    .collect()
            })
            .unwrap_or_default()
        })
        .collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for part in versions.iter().flatten() {
        for member in &part.members {
            if !seen.insert(&member.key) {
                continue;
            }
            let found: Vec<Option<&Member>> = by_key
                .iter()
                .map(|members| members.get(member.key.as_str()).copied())
                .collect();
            let same = found
                .iter()
                .flatten()
                .all(|other| other.text == member.text);
            // One text for all that have it, or each its own.
            let groups: Vec<Vec<Option<&Member>>> = if same {
                vec![found]
            } else {
                (0..found.len())
                    .filter(|at| found[*at].is_some())
                    .map(|at| {
                        let mut only = vec![None; found.len()];
                        only[at] = found[at];
                        only
                    })
                    .collect()
            };
            for group in groups {
                let Some(shown) = group.iter().flatten().next() else {
                    continue;
                };
                let since: Vec<Option<&Since>> = group
                    .iter()
                    .map(|member| member.map(|member| &member.since))
                    .collect();
                let mut lines = words(platforms, &since);
                // Only what a platform with the declaration lacks needs
                // to be said.
                let lacks = have
                    .iter()
                    .zip(&group)
                    .any(|(have, member)| *have && member.is_none());
                if lacks {
                    let has: Vec<bool> = group.iter().map(Option::is_some).collect();
                    if let Some(condition) = condition(platforms, &has) {
                        lines.push(format!("#[cfg({condition})]"));
                    }
                }
                out.push_str(&fill(&shown.text, &lines));
            }
        }
    }
    out.push_str(&first.close);
}

/// One declaration of each platform, by its place in the item.
fn part(out: &mut String, platforms: &[Platform], versions: &[Option<&Part>]) {
    let mut frames = versions.iter().flatten();
    let Some(first) = frames.next() else {
        return;
    };
    if frames.all(|other| other.open == first.open && other.close == first.close) {
        one(out, platforms, versions);
        return;
    }
    for at in 0..versions.len() {
        if versions[at].is_some() {
            let mut only = vec![None; versions.len()];
            only[at] = versions[at];
            one(out, platforms, &only);
        }
    }
}

fn item(out: &mut String, platforms: &[Platform], versions: &[Option<&Item>]) {
    let mut counts = versions.iter().flatten().map(|item| item.parts.len());
    let Some(count) = counts.next() else {
        return;
    };
    if counts.all(|other| other == count) {
        for at in 0..count {
            let parts: Vec<Option<&Part>> = versions
                .iter()
                .map(|item| item.map(|item| &item.parts[at]))
                .collect();
            part(out, platforms, &parts);
        }
    } else {
        for at in 0..versions.len() {
            let Some(found) = versions[at] else {
                continue;
            };
            for one_part in &found.parts {
                let mut only = vec![None; versions.len()];
                only[at] = Some(one_part);
                one(out, platforms, &only);
            }
        }
    }
    out.push('\n');
}

/// The file of one module.
fn module(platforms: &[Platform], versions: &[Option<&Module>]) -> String {
    let mut out = String::from("// Generated by rnkit-codegen. Do not edit.\n");
    // Each framework to link, with the platforms that link it.
    let mut links: BTreeMap<&str, Vec<bool>> = BTreeMap::new();
    for (at, found) in versions.iter().enumerate() {
        if let Some(link) = found.and_then(|module| module.link.as_deref()) {
            links
                .entry(link)
                .or_insert_with(|| vec![false; versions.len()])[at] = true;
        }
    }
    let present: Vec<bool> = versions.iter().map(Option::is_some).collect();
    for (link, have) in &links {
        if *have != present
            && let Some(condition) = condition(platforms, have)
        {
            let _ = writeln!(out, "#[cfg({condition})]");
        }
        let _ = writeln!(
            out,
            "#[link(name = \"{link}\", kind = \"framework\")]\nunsafe extern \"C\" {{}}\n"
        );
    }

    // The traits that a macro needs under one name.
    let mut imports: BTreeMap<&str, (&str, Vec<bool>)> = BTreeMap::new();
    for (at, found) in versions.iter().enumerate() {
        for item in found.iter().flat_map(|module| module.items.values()) {
            for (alias, path) in &item.imports {
                let known = imports
                    .entry(alias)
                    .or_insert_with(|| (path, vec![false; versions.len()]));
                known.1[at] = true;
            }
        }
    }
    for (alias, (path, have)) in &imports {
        if let Some(condition) = condition(platforms, have) {
            let _ = writeln!(out, "#[cfg({condition})]");
        }
        let _ = writeln!(out, "use {path} as {alias};");
    }
    if !imports.is_empty() {
        out.push('\n');
    }

    let keys: BTreeSet<&Key> = versions
        .iter()
        .flatten()
        .flat_map(|module| module.items.keys())
        .collect();
    for key in keys {
        let items: Vec<Option<&Item>> = versions
            .iter()
            .map(|module| module.and_then(|module| module.items.get(key)))
            .collect();
        item(&mut out, platforms, &items);
    }
    out
}

/// What the root of the crate has apart from the modules.
const ROOT: &str = "\
/// A pointer to the first value of an array that a method takes.
///
/// A header can write what a method takes as an array, `(float [2])values`.
/// C passes a pointer to the first value, and the runtime of Objective-C
/// still writes the type as the array. So this is that pointer, `*mut T`
/// or `*const T`, under the type that the runtime has: a message with a
/// pointer alone is one that `objc2` does not let through when it checks.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayArgument<P, const N: usize>(pub P);

unsafe impl<T: ::objc2::encode::Encode, const N: usize> ::objc2::encode::Encode
    for ArrayArgument<*mut T, N>
{
    const ENCODING: ::objc2::encode::Encoding =
        ::objc2::encode::Encoding::Array(N as u64, &T::ENCODING);
}

unsafe impl<T: ::objc2::encode::Encode, const N: usize> ::objc2::encode::Encode
    for ArrayArgument<*const T, N>
{
    const ENCODING: ::objc2::encode::Encoding =
        ::objc2::encode::Encoding::Array(N as u64, &T::ENCODING);
}
";

/// The part of the check against the runtime that is the same for every
/// platform. It is kept as a file of its own, which is not a part of this
/// crate, so that it reads as the code that it is.
const CHECK: &str = include_str!("runtime_check.rs");

/// How a method is passed: the types of what it takes, and of what it
/// gives.
type Passed<'a> = (&'a [String], &'a str);

/// A method to ask the runtime about: its class, whether the class itself
/// is called, and the selector.
type Asked<'a> = (&'a str, bool, &'a str);

/// The types of the blocks that a text names: what stands inside each
/// `DynBlock<..>`, also for a block inside another.
fn blocks<'a>(text: &'a str, into: &mut BTreeSet<&'a str>) {
    const OPEN: &str = "DynBlock<";
    let mut rest = text;
    while let Some(at) = rest.find(OPEN) {
        rest = &rest[at + OPEN.len()..];
        // Up to the `>` that closes it. The one of `->` closes nothing.
        let (mut depth, mut before) = (1, ' ');
        for (index, letter) in rest.char_indices() {
            match letter {
                '<' => depth += 1,
                '>' if before != '-' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                into.insert(&rest[..index]);
                break;
            }
            before = letter;
        }
    }
}

/// The test that asks the system it runs on about what the crate declares
/// for one platform: the runtime of Objective-C about each method of a
/// class and of a protocol, and the loader about each function and
/// variable. `apart` names the modules that a build for the simulator
/// leaves out.
fn runtime(platform: Platform, bound: &Bound, apart: &BTreeSet<String>) -> String {
    let os = platform.name();
    let mut out = format!(
        "// Generated by rnkit-codegen. Do not edit.\n\
         //! Asks the system that the test runs on about what the crate declares\n\
         //! for {}: the runtime of Objective-C whether each class and each\n\
         //! protocol has each method with the types that the crate gives it,\n\
         //! and the loader whether each function and variable is there.\n\
         //!\n\
         //! A system has what its version has, so what is missing is printed\n\
         //! and only a method with other types than the crate gives it fails\n\
         //! the test. Each framework is asked about when its feature is on:\n\
         //! run it with `--features all -- --ignored --nocapture`.\n\
         //!\n\
         //! An object takes a message as its own class has the method, so\n\
         //! every class of the system below a class of the crate is asked\n\
         //! as well. What one of those has with other types is printed: a\n\
         //! class that the system keeps to itself may have a method of its\n\
         //! own by the same name.\n\
         //!\n\
         //! The runtime has a protocol when something that is loaded uses\n\
         //! it. Every class that has a protocol and a method of it by\n\
         //! itself is asked about that method too.\n\
         //!\n\
         //! The test also names the type of every block that the crate\n\
         //! declares, as one that a closure of Rust can become. That is\n\
         //! checked when the test is compiled.\n\
         #![cfg(target_os = \"{os}\")]\n\
         #![allow(deprecated, non_snake_case, unused, clippy::all)]\n\n\
         {CHECK}\n\
         #[rustfmt::skip]\nmod modules {{\n    use super::{{Report, methods, protocols, symbols}};\n",
        title(platform)
    );
    let mut called = Vec::new();
    for (name, module) in &bound.modules {
        // The methods that are passed the same way are asked about together.
        // First those of classes, then those of protocols.
        let mut passed: [BTreeMap<Passed<'_>, Vec<Asked<'_>>>; 2] = Default::default();
        for item in module.items.values() {
            for member in item.parts.iter().flat_map(|part| &part.members) {
                let Some(wire) = &member.wire else {
                    continue;
                };
                let (of_class, selector) = (member.key.starts_with('+'), &member.key[1..]);
                passed[usize::from(wire.protocol)]
                    .entry((&wire.arguments, &wire.returns))
                    .or_default()
                    .push((&wire.class, of_class, selector));
            }
        }
        let mut closures = BTreeSet::new();
        for part in module.items.values().flat_map(|item| &item.parts) {
            blocks(&part.open, &mut closures);
            blocks(&part.close, &mut closures);
            for member in &part.members {
                blocks(&member.text, &mut closures);
            }
        }
        let none = passed.iter().all(BTreeMap::is_empty);
        if none && module.symbols.is_empty() && closures.is_empty() {
            continue;
        }
        let on = if apart.contains(name) {
            format!("all(feature = \"{name}\", {DEVICE})")
        } else {
            format!("feature = \"{name}\"")
        };
        let _ = writeln!(
            out,
            "\n    #[cfg({on})]\n    pub fn module_{name}(report: &mut Report) {{"
        );
        let own = |written: &str| written.replace("crate::", "::rnkit_apple_sdk::");
        if !closures.is_empty() {
            out.push_str("        fn block<F: ?Sized + ::block2::BlockFn>() {}\n");
        }
        for signature in &closures {
            let _ = writeln!(out, "        block::<{}>();", own(signature));
        }
        for (asks, passed) in ["methods", "protocols"].iter().zip(&passed) {
            for ((arguments, returns), of) in passed {
                let arguments: String = arguments
                    .iter()
                    .map(|argument| format!("{},", own(argument)))
                    .collect();
                let _ = writeln!(
                    out,
                    "        {asks}::<({arguments}), {}>(report, \"{name}\", &[",
                    own(returns)
                );
                for (class, of_class, selector) in of {
                    let _ = writeln!(
                        out,
                        "            (\"{class}\", {of_class}, \"{selector}\"),"
                    );
                }
                out.push_str("        ]);\n");
            }
        }
        if !module.symbols.is_empty() {
            let _ = writeln!(out, "        symbols(report, \"{name}\", &[");
            for symbol in &module.symbols {
                let _ = writeln!(out, "            \"{symbol}\",");
            }
            out.push_str("        ]);\n");
        }
        out.push_str("    }\n");
        called.push((name.as_str(), on));
    }
    out.push_str(
        "}\n\n#[test]\n#[ignore = \"asks the system it runs on, and a system has what its version has\"]\n\
         fn the_system_has_what_the_crate_declares() {\n    let mut report = Report::default();\n",
    );
    for (name, on) in called {
        let _ = writeln!(
            out,
            "    #[cfg({on})]\n    modules::module_{name}(&mut report);"
        );
    }
    out.push_str("    report.finish();\n}\n");
    out
}

/// The files of the crate, by their path in it.
pub fn files(
    bounds: &[(Platform, &Bound)],
    versions: &BTreeMap<String, String>,
    about: &About<'_>,
) -> Result<BTreeMap<String, String>> {
    let platforms: Vec<Platform> = bounds.iter().map(|(platform, _)| *platform).collect();
    let names: BTreeSet<&str> = bounds
        .iter()
        .flat_map(|(_, bound)| bound.modules.keys())
        .map(String::as_str)
        .collect();
    let mut files = BTreeMap::new();
    let mut lib = String::new();
    // Only iOS has a simulator.
    let phone = platforms
        .iter()
        .position(|platform| *platform == Platform::Ios);
    let gone = phone.map_or_else(BTreeSet::new, |at| device_only(bounds[at].1, about.apart));
    // What each feature turns on, and for each platform the crates that it
    // needs with the features that it needs of them.
    let mut features: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut crates: Vec<BTreeSet<&str>> = vec![BTreeSet::new(); platforms.len()];
    for name in &names {
        let found: Vec<Option<&Module>> = bounds
            .iter()
            .map(|(_, bound)| bound.modules.get(*name))
            .collect();
        files.insert(format!("src/{name}.rs"), module(&platforms, &found));
        let have: Vec<bool> = found.iter().map(Option::is_some).collect();
        let mut on = vec![format!("feature = \"{name}\"")];
        on.extend(condition(&platforms, &have));
        if gone.contains(*name) {
            on.push(DEVICE.to_owned());
        }
        let _ = match on.as_slice() {
            [one] => writeln!(lib, "#[cfg({one})]"),
            many => writeln!(lib, "#[cfg(all({}))]", many.join(", ")),
        };
        let _ = writeln!(lib, "#[rustfmt::skip]\npub mod {name};");

        let turns_on = features.entry(name).or_default();
        for (at, module) in found.iter().enumerate() {
            for need in module.iter().flat_map(|module| &module.needs) {
                match need {
                    // `objc2` itself is always there.
                    Need::Crate(needed) if needed == "objc2" => {}
                    Need::Crate(needed) => {
                        turns_on.insert(format!("dep:{needed}"));
                        crates[at].insert(needed.as_str());
                    }
                    Need::Module(needed) => {
                        turns_on.insert(needed.clone());
                    }
                }
            }
        }
    }

    let version = |name: &str| {
        versions
            .get(name)
            .ok_or_else(|| Error(format!("the source of the crate `{name}` is missing")))
    };
    let mut manifest = format!(
        "# Generated by rnkit-codegen. Do not edit.\n\
         [package]\nname = \"{CRATE}\"\n\
         description = \"Rust bindings for the Apple APIs that the objc2 crates leave out\"\n\
         version.workspace = true\nedition.workspace = true\nrepository.workspace = true\n\
         publish.workspace = true\nlicense.workspace = true\nhomepage.workspace = true\nkeywords = [\"bindings\", \"ios\", \"macos\", \"objective-c\", \"sdk\"]\ncategories = [\"api-bindings\", \"external-ffi-bindings\"]\n\n[package.metadata.docs.rs]\ntargets = [\"aarch64-apple-darwin\", \"aarch64-apple-ios\"]\n\n[lints.rust]\nunused_must_use = \"deny\"\n"
    );
    let named: Vec<String> = platforms
        .iter()
        .map(|platform| format!("target_os = \"{}\"", platform.name()))
        .collect();
    let all_of_them = match named.as_slice() {
        [one] => one.clone(),
        many => format!("any({})", many.join(", ")),
    };
    let _ = writeln!(
        manifest,
        "\n[target.'cfg({all_of_them})'.dependencies]\nobjc2 = \"{}\"",
        version("objc2")?
    );
    // A crate of `objc2` turns on all that it has unless it is told not
    // to, which is how its authors build it. Where some of that brings a
    // framework that the platform does not have, the rest is asked for by
    // name.
    for (at, (platform, needed)) in platforms.iter().zip(&crates).enumerate() {
        // The crates that the simulator cannot link come last, under a
        // condition that leaves the simulator out.
        let (device, everywhere): (Vec<&str>, Vec<&str>) = needed
            .iter()
            .copied()
            .partition(|name| Some(at) == phone && about.apart.contains(*name));
        let os = format!("target_os = \"{}\"", platform.name());
        let _ = writeln!(manifest, "\n[target.'cfg({os})'.dependencies]");
        for (count, name) in everywhere.iter().chain(&device).enumerate() {
            if count == everywhere.len() {
                let _ = writeln!(
                    manifest,
                    "\n# What the simulator cannot link.\n\
                     [target.'cfg(all({os}, {DEVICE}))'.dependencies]"
                );
            }
            match about.limited.get(at).and_then(|limited| limited.get(*name)) {
                Some(features) => {
                    let list: Vec<String> = features
                        .iter()
                        .map(|feature| format!("\"{feature}\""))
                        .collect();
                    let _ = writeln!(
                        manifest,
                        "{name} = {{ version = \"{}\", optional = true, default-features = false, features = [{}] }}",
                        version(name)?,
                        list.join(", ")
                    );
                }
                None => {
                    let _ = writeln!(
                        manifest,
                        "{name} = {{ version = \"{}\", optional = true }}",
                        version(name)?
                    );
                }
            }
        }
    }
    for (platform, _) in bounds {
        let _ = writeln!(
            manifest,
            "\n[[test]]\nname = \"runtime-{0}\"\npath = \"tests/runtime_{0}.rs\"",
            platform.name()
        );
    }
    manifest.push_str("\n[features]\ndefault = []\n# Every framework.\nall = [\n");
    for name in &names {
        let _ = writeln!(manifest, "    \"{name}\",");
    }
    manifest.push_str("]\n");
    for (name, turns_on) in &features {
        let list: Vec<String> = turns_on
            .iter()
            .filter(|needed| needed.as_str() != *name)
            .map(|needed| format!("\"{needed}\""))
            .collect();
        let _ = writeln!(manifest, "{name} = [{}]", list.join(", "));
    }
    files.insert("Cargo.toml".to_owned(), manifest);

    let sdks: Vec<String> = about
        .sdks
        .iter()
        .map(|(platform, version)| format!("{} {version}", title(*platform)))
        .collect();
    // The names of the modules, in lines of a comment that is not too wide.
    let mut simulator = String::new();
    if !gone.is_empty() {
        simulator.push_str(
            "//!\n\
             //! The simulator of iOS lacks some frameworks, so a build for it\n\
             //! leaves these modules out:\n",
        );
        let mut line = String::new();
        for name in &gone {
            if line.len() + name.len() > 60 {
                let _ = writeln!(simulator, "//! {},", line.trim_end_matches(", "));
                line.clear();
            }
            let _ = write!(line, "`{name}`, ");
        }
        let _ = writeln!(simulator, "//! {}.", line.trim_end_matches(", "));
    }
    let head = format!(
        "// Generated by rnkit-codegen. Do not edit.\n\
         //! Rust bindings for what the SDKs of macOS and iOS declare and the\n\
         //! `objc2` crates leave out.\n\
         //!\n\
         //! Generated from the SDKs of {} against the framework crates of\n\
         //! `objc2` {}. A type that one of those crates has stays the type of\n\
         //! that crate. What the crate leaves out of a class is a trait here,\n\
         //! `NSViewExt` for `NSView`, and its methods are there once the trait\n\
         //! is in scope. What it leaves out of a protocol is a trait that\n\
         //! every type with the protocol has, `MTLDeviceExt` for `MTLDevice`.\n\
         //! A type that no crate has is a type here, under its name in the\n\
         //! headers.\n\
         //!\n\
         //! Every framework is a module with a feature by its name. The module\n\
         //! `c` holds the structs that the frameworks use from the headers\n\
         //! outside them. `api-macos.tsv` and `api-ios.tsv`, in the directory\n\
         //! above this crate, list every declaration of the SDKs with its path\n\
         //! in Rust.\n\
         {simulator}\
         //!\n\
         //! Every method and function is `unsafe`: the headers do not say\n\
         //! what a call needs to be sound. A function of C gives an object\n\
         //! back as a pointer, as the header leaves open who owns it. The\n\
         //! layout of each struct was asked of clang for arm64, and is\n\
         //! checked against it there when the crate is compiled.\n\
         #![cfg({all_of_them})]\n\
         #![recursion_limit = \"1024\"]\n\
         #![allow(\n    clippy::all,\n    dead_code,\n    deprecated,\n    improper_ctypes,\n    \
         non_camel_case_types,\n    non_snake_case,\n    non_upper_case_globals,\n    \
         unused_imports,\n    unused_unsafe\n)]\n\
         #![allow(rustdoc::all)]\n\n",
        sdks.join(" and "),
        about.objc2
    );
    files.insert(
        "src/compat.rs".to_owned(),
        include_str!("compat.rs").to_owned(),
    );
    files.insert(
        "src/lib.rs".to_owned(),
        head + "mod compat;\npub use compat::class_available;\n\n" + ROOT + "\n" + &lib,
    );
    let none = BTreeSet::new();
    for (at, (platform, bound)) in bounds.iter().enumerate() {
        let apart = if Some(at) == phone { &gone } else { &none };
        files.insert(
            format!("tests/runtime_{}.rs", platform.name()),
            runtime(*platform, bound, apart),
        );
    }
    Ok(files)
}

/// Writes the files of the crate into its directory, and takes away the
/// modules of an earlier run that are no longer written.
pub fn write(directory: &Path, files: &BTreeMap<String, String>) -> Result<()> {
    let source = directory.join("src");
    std::fs::create_dir_all(&source)?;
    for entry in std::fs::read_dir(&source)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let kept = files.contains_key(&format!("src/{name}"));
        if !kept && path.extension().is_some_and(|extension| extension == "rs") {
            std::fs::remove_file(&path)?;
        }
    }
    for (name, text) in files {
        let path = directory.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // A file that did not change keeps its time, so that nothing is
        // built again for it.
        if std::fs::read_to_string(&path).is_ok_and(|known| known == *text) {
            continue;
        }
        std::fs::write(&path, text)
            .map_err(|error| Error(format!("{}: {error}", path.display())))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apple::bind::{
        self,
        tests::{lists, sdk},
    };

    #[test]
    fn the_crate_is_written_for_two_platforms() {
        let crates = BTreeMap::new();
        let mac = bind::bind(&sdk(Platform::Macos), &lists(), &crates);
        let ios = bind::bind(&sdk(Platform::Ios), &lists(), &crates);
        let versions = BTreeMap::from(
            [("objc2", "0.6.5"), ("block2", "0.6.2")]
                .map(|(name, version)| (name.to_owned(), version.to_owned())),
        );
        let about = About {
            sdks: &[
                (Platform::Macos, "27.2".to_owned()),
                (Platform::Ios, "27.2".to_owned()),
            ],
            objc2: "0.6.5",
            limited: &[BTreeMap::new(), BTreeMap::new()],
            apart: &BTreeSet::new(),
        };
        let files = files(
            &[(Platform::Macos, &mac), (Platform::Ios, &ios)],
            &versions,
            &about,
        )
        .unwrap();
        assert_eq!(
            files.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "Cargo.toml",
                "src/Kit.rs",
                "src/compat.rs",
                "src/lib.rs",
                "tests/runtime_ios.rs",
                "tests/runtime_macos.rs"
            ]
        );

        let manifest = &files["Cargo.toml"];
        assert!(manifest.contains(
            "[target.'cfg(any(target_os = \"macos\", target_os = \"ios\"))'.dependencies]\nobjc2 = \"0.6.5\"\n"
        ));
        // The module has a block, which is a type of another crate.
        assert!(manifest.contains(
            "\n[target.'cfg(target_os = \"ios\")'.dependencies]\n\
             block2 = { version = \"0.6.2\", optional = true }\n"
        ));
        assert!(manifest.contains("all = [\n    \"Kit\",\n]\nKit = [\"dep:block2\"]\n"));
        // Each framework is checked when its feature is on, so the tests
        // do not ask for all of them.
        assert!(
            manifest
                .contains("[[test]]\nname = \"runtime-ios\"\npath = \"tests/runtime_ios.rs\"\n")
        );
        assert!(!manifest.contains("required-features"));

        let root = &files["src/lib.rs"];
        assert!(root.contains("#![cfg(any(target_os = \"macos\", target_os = \"ios\"))]"));
        assert!(root.contains("the SDKs of macOS 27.2 and iOS 27.2"));
        assert!(root.contains("pub struct ArrayArgument<P, const N: usize>(pub P);"));
        assert!(root.ends_with("#[cfg(feature = \"Kit\")]\n#[rustfmt::skip]\npub mod Kit;\n"));

        let kit = &files["src/Kit.rs"];
        assert!(kit.starts_with(
            "// Generated by rnkit-codegen. Do not edit.\n\
             #[link(name = \"Kit\", kind = \"framework\")]\nunsafe extern \"C\" {}\n"
        ));
        // What only one platform has is there for that platform only,
        // inside a declaration that both have and as a whole declaration.
        assert!(kit.contains(
            "    ::objc2::extern_methods!(\n        #[cfg(target_os = \"macos\")]\n        \
             #[unsafe(method(onlyMac))]\n"
        ));
        assert!(kit.contains(
            "#[cfg(target_os = \"macos\")]\nunsafe extern \"C-unwind\" {\n    pub fn KTMake("
        ));
        assert_eq!(kit.matches("#[cfg(target_os").count(), 2);
        // The versions that have a declaration stand in front of it.
        assert!(kit.contains(
            "        /// macOS 13.0 · iOS 13.0\n        #[unsafe(method(getValues:))]\n"
        ));
        assert_eq!(kit.matches("pub struct KTWidget;").count(), 1);

        let on_mac = &files["tests/runtime_macos.rs"];
        assert!(
            on_mac.starts_with("// Generated by rnkit-codegen. Do not edit.\n//! Asks the system")
        );
        assert!(on_mac.contains("#![cfg(target_os = \"macos\")]\n"));
        assert!(on_mac.contains("fn types(written: &str) -> Option<Vec<String>> {"));
        // The compiler is asked whether a closure can become each block.
        assert!(on_mac.contains(
            "    #[cfg(feature = \"Kit\")]\n    pub fn module_Kit(report: &mut Report) {\n        \
             fn block<F: ?Sized + ::block2::BlockFn>() {}\n        \
             block::<dyn Fn(::objc2::runtime::Bool) -> ::objc2::runtime::Bool>();\n        \
             methods::<(), ::objc2::runtime::Bool>(report, \"Kit\", &[\n            \
             (\"KTWidget\", false, \"onlyMac\"),\n        ]);\n"
        ));
        assert!(on_mac.contains(
            "methods::<(::rnkit_apple_sdk::ArrayArgument<*mut ::core::ffi::c_float, 2>,), ()>(report, \"Kit\", &[\n            \
             (\"KTWidget\", false, \"getValues:\"),"
        ));
        assert!(on_mac.contains(
            "methods::<(::rnkit_apple_sdk::Kit::KTSize,), *mut ::objc2::runtime::AnyObject>(report, \"Kit\", &[\n            \
             (\"KTWidget\", true, \"widgetWithSize:\"),"
        ));
        assert!(on_mac.contains(
            "        symbols(report, \"Kit\", &[\n            \"KTMake\",\n            \"KTVersion\",\n        ]);"
        ));
        assert!(on_mac.ends_with(
            "    let mut report = Report::default();\n    #[cfg(feature = \"Kit\")]\n    \
             modules::module_Kit(&mut report);\n    report.finish();\n}\n"
        ));

        let on_ios = &files["tests/runtime_ios.rs"];
        assert!(on_ios.contains("#![cfg(target_os = \"ios\")]\n"));
        assert!(!on_ios.contains("onlyMac") && !on_ios.contains("KTMake"));
        assert!(on_ios.contains("\"KTVersion\","));
    }

    /// A module that needs the crates and the modules given, and takes
    /// one function from a library.
    fn needing(crates: &[&str], modules: &[&str]) -> Module {
        let crates = crates.iter().map(|name| Need::Crate((*name).to_owned()));
        let modules = modules.iter().map(|name| Need::Module((*name).to_owned()));
        Module {
            needs: crates.chain(modules).collect(),
            symbols: BTreeSet::from(["make".to_owned()]),
            ..Module::default()
        }
    }

    #[test]
    fn what_the_simulator_lacks_is_left_out_of_a_build_for_it() {
        // The simulator lacks the framework `Fast`, and the framework of
        // the crate that `Far` needs. `Near` needs `Far`, and `Plain`
        // needs none of them. Only iOS has `Phone`.
        let bound = |phone: bool| {
            let mut modules = BTreeMap::from([
                ("Fast".to_owned(), needing(&[], &[])),
                ("Far".to_owned(), needing(&["objc2-far", "objc2-near"], &[])),
                ("Near".to_owned(), needing(&["objc2-near"], &["Far"])),
                ("Plain".to_owned(), needing(&["objc2-near"], &[])),
            ]);
            if phone {
                modules.insert("Phone".to_owned(), needing(&["objc2-far"], &[]));
            }
            Bound {
                modules,
                ..Bound::default()
            }
        };
        let (mac, ios) = (bound(false), bound(true));
        let apart = BTreeSet::from(["Fast".to_owned(), "objc2-far".to_owned()]);
        assert_eq!(
            device_only(&ios, &apart).into_iter().collect::<Vec<_>>(),
            ["Far", "Fast", "Near", "Phone"]
        );

        let versions = BTreeMap::from(
            [
                ("objc2", "0.6.5"),
                ("objc2-far", "0.3.2"),
                ("objc2-near", "0.3.2"),
            ]
            .map(|(name, version)| (name.to_owned(), version.to_owned())),
        );
        let about = About {
            sdks: &[
                (Platform::Macos, "27.2".to_owned()),
                (Platform::Ios, "27.2".to_owned()),
            ],
            objc2: "0.6.5",
            limited: &[BTreeMap::new(), BTreeMap::new()],
            apart: &apart,
        };
        let files = files(
            &[(Platform::Macos, &mac), (Platform::Ios, &ios)],
            &versions,
            &about,
        )
        .unwrap();

        // The Mac links the crate, and so does a device. A build for the
        // simulator does not have it at all.
        let manifest = &files["Cargo.toml"];
        assert!(manifest.contains(
            "\n[target.'cfg(target_os = \"macos\")'.dependencies]\n\
             objc2-far = { version = \"0.3.2\", optional = true }\n\
             objc2-near = { version = \"0.3.2\", optional = true }\n\
             \n[target.'cfg(target_os = \"ios\")'.dependencies]\n\
             objc2-near = { version = \"0.3.2\", optional = true }\n\
             \n# What the simulator cannot link.\n\
             [target.'cfg(all(target_os = \"ios\", not(target_abi = \"sim\")))'.dependencies]\n\
             objc2-far = { version = \"0.3.2\", optional = true }\n\
             \n[[test]]\n"
        ));
        // The feature stays what it is: in the simulator it turns on
        // nothing that is there.
        assert!(manifest.contains("\nFar = [\"dep:objc2-far\", \"dep:objc2-near\"]\n"));

        let root = &files["src/lib.rs"];
        assert!(root.contains(
            "//! The simulator of iOS lacks some frameworks, so a build for it\n\
             //! leaves these modules out:\n\
             //! `Far`, `Fast`, `Near`, `Phone`.\n//!\n"
        ));
        assert!(root.ends_with(
            "#[cfg(all(feature = \"Far\", not(target_abi = \"sim\")))]\n#[rustfmt::skip]\npub mod Far;\n\
             #[cfg(all(feature = \"Fast\", not(target_abi = \"sim\")))]\n#[rustfmt::skip]\npub mod Fast;\n\
             #[cfg(all(feature = \"Near\", not(target_abi = \"sim\")))]\n#[rustfmt::skip]\npub mod Near;\n\
             #[cfg(all(feature = \"Phone\", target_os = \"ios\", not(target_abi = \"sim\")))]\n\
             #[rustfmt::skip]\npub mod Phone;\n\
             #[cfg(feature = \"Plain\")]\n#[rustfmt::skip]\npub mod Plain;\n"
        ));

        // The check on iOS runs in the simulator too, without them.
        let on_ios = &files["tests/runtime_ios.rs"];
        assert!(on_ios.contains(
            "    #[cfg(all(feature = \"Fast\", not(target_abi = \"sim\")))]\n    \
             pub fn module_Fast(report: &mut Report) {\n"
        ));
        assert!(on_ios.contains(
            "    #[cfg(all(feature = \"Fast\", not(target_abi = \"sim\")))]\n    \
             modules::module_Fast(&mut report);\n"
        ));
        assert!(on_ios.contains(
            "    #[cfg(feature = \"Plain\")]\n    modules::module_Plain(&mut report);\n"
        ));
        let on_mac = &files["tests/runtime_macos.rs"];
        assert!(
            on_mac.contains(
                "    #[cfg(feature = \"Fast\")]\n    modules::module_Fast(&mut report);\n"
            )
        );
        assert!(!on_mac.contains("target_abi"));
    }

    #[test]
    fn the_blocks_of_a_text_are_found() {
        let mut found = BTreeSet::new();
        blocks(
            "fn run(&self, done: &::block2::DynBlock<dyn Fn(*mut NSError) -> Bool>, \
             each: Option<&::block2::DynBlock<dyn Fn(::core::ptr::NonNull<::block2::DynBlock<dyn Fn()>>, \
             Option<&T>)>>) -> bool;",
            &mut found,
        );
        assert_eq!(
            found.into_iter().collect::<Vec<_>>(),
            [
                "dyn Fn()",
                "dyn Fn(*mut NSError) -> Bool",
                "dyn Fn(::core::ptr::NonNull<::block2::DynBlock<dyn Fn()>>, Option<&T>)",
            ]
        );
    }

    #[test]
    fn a_file_that_did_not_change_is_not_written_again() {
        let directory =
            std::env::temp_dir().join(format!("rnkit-emit-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let files = |kit: &str| {
            BTreeMap::from([
                ("Cargo.toml".to_owned(), "[package]\n".to_owned()),
                ("src/lib.rs".to_owned(), "pub mod Kit;\n".to_owned()),
                ("src/Kit.rs".to_owned(), kit.to_owned()),
                ("tests/runtime_macos.rs".to_owned(), String::new()),
            ])
        };
        write(&directory, &files("// one\n")).unwrap();
        // A module of an earlier run that is no longer written goes away.
        std::fs::write(directory.join("src/Old.rs"), "").unwrap();
        std::fs::write(directory.join("src/notes.txt"), "kept").unwrap();
        let time = |name: &str| {
            std::fs::metadata(directory.join(name))
                .unwrap()
                .modified()
                .unwrap()
        };
        let before = time("src/lib.rs");
        std::thread::sleep(std::time::Duration::from_millis(20));
        write(&directory, &files("// two\n")).unwrap();
        let read = |name: &str| std::fs::read_to_string(directory.join(name)).ok();
        let found = (
            read("src/Kit.rs"),
            read("src/Old.rs"),
            read("src/notes.txt"),
            time("src/lib.rs") == before,
        );
        let _ = std::fs::remove_dir_all(&directory);
        assert_eq!(
            found,
            (
                Some("// two\n".to_owned()),
                None,
                Some("kept".to_owned()),
                true
            )
        );
    }
}
