//! `rnkit-codegen android summary|list <platform>`, `android diff <old> <new>`,
//! `android generate <platform> <crate directory> [--baseline <older platform>]`,
//! `windows generate <NuGet packages> <windows crate source> <crate directory>`,
//! `apple crates <objc2 source> <version of the framework crates> <directory>`,
//! `apple sdk <macOS SDK> <iOS SDK> <iOS simulator SDK> <crate sources> <crate directory> <table of macOS> <table of iOS> [signature directory]`,
//! `web tables <Web IDL package> <browser data> <web-sys source> <js-sys source> <table> <table of the language>` and
//! `web sdk <Web IDL package> <web-sys source> <js-sys source> <crate directory>`.
use rnkit_codegen::android::{Api, MemberKind, emit};
use std::{path::Path, process::ExitCode};

/// Prints a line. A closed pipe, as with `| head`, is not an error.
macro_rules! say {
    ($($argument:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), $($argument)*);
    }};
}

fn run(arguments: &[String]) -> rnkit_codegen::Result<bool> {
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        ["changes", old, new, options @ ..] if matches!(options, [] | ["--check"]) => {
            let report = rnkit_codegen::changes::compare(
                &std::fs::read_to_string(old)?,
                &std::fs::read_to_string(new)?,
            )?;
            std::io::Write::write_all(&mut std::io::stdout().lock(), report.tsv.as_bytes())?;
            eprintln!("{} changes, {} to review", report.count, report.reviews);
            if !options.is_empty() && report.reviews != 0 {
                return Err(std::io::Error::other("binding changes require review").into());
            }
        }
        ["android", "references", list, snapshot] => {
            let output = rnkit_codegen::android::libraries::capture(Path::new(list))?;
            std::fs::write(snapshot, output)?;
        }
        ["android", "libraries", platform, core, material, out] => {
            let output = rnkit_codegen::android::libraries::generate(
                Path::new(platform),
                Path::new(core),
                Path::new(material),
            )?;
            for (file, content) in &output.files {
                let path = Path::new(out).join(file);
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(path, content)?;
            }
            std::fs::write(
                Path::new(out).join("api.tsv"),
                emit::table_text(&output.table),
            )?;
            say!(
                "{} library rows, {} with Rust names",
                output.table.len(),
                output.table.iter().filter(|r| r.rust.is_ok()).count()
            );
        }
        ["android", "summary", platform] => {
            let counts = Api::read_platform(Path::new(platform))?.counts();
            say!(
                "types {} constructors {} methods {} fields {}",
                counts.types,
                counts.constructors,
                counts.methods,
                counts.fields
            );
        }
        ["android", "list", platform] => {
            for (name, found) in &Api::read_platform(Path::new(platform))?.types {
                let level = |value: &Option<String>| value.clone().unwrap_or_default();
                say!(
                    "{name}\ttype\t\t{}\t{}",
                    level(&found.since),
                    level(&found.deprecated_in)
                );
                for member in &found.members {
                    let kind = match member.kind {
                        MemberKind::Constructor => "constructor",
                        MemberKind::Method => "method",
                        MemberKind::Field => "field",
                    };
                    say!(
                        "{name}\t{kind}\t{}\t{}\t{}",
                        member.key(),
                        level(&member.since),
                        level(&member.deprecated_in)
                    );
                }
            }
        }
        ["android", "generate", platform, out]
        | ["android", "generate", platform, out, "--baseline", _] => {
            let out = Path::new(out);
            let table = out.join("api.tsv");
            // Names that an earlier run assigned stay as they are.
            let previous = std::fs::read_to_string(&table).ok();
            let baseline = arguments.get(5).map(Path::new);
            let output = rnkit_codegen::android::generate_with_baseline(
                Path::new(platform),
                baseline,
                previous.as_deref(),
            )?;
            let level = &output.level;
            let roots: std::collections::BTreeSet<&str> = output
                .files
                .keys()
                .filter_map(|path| path.strip_prefix("src/")?.split('/').next())
                .filter(|root| !root.ends_with(".rs"))
                .collect();
            for root in roots {
                let stale = out.join("src").join(root);
                if stale.exists() {
                    std::fs::remove_dir_all(stale)?;
                }
            }
            for (path, content) in &output.files {
                let path = out.join(path);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(path, content)?;
            }
            std::fs::write(&table, emit::table_text(&output.table))?;
            let declared =
                |row: &&emit::Row| matches!(row.kind, "type" | "constructor" | "method" | "field");
            let bound = output
                .table
                .iter()
                .filter(declared)
                .filter(|row| row.rust.is_ok())
                .count();
            say!(
                "API level {level}: {} files, {} declarations, {bound} bound, {} features",
                output.files.len(),
                output.table.iter().filter(declared).count(),
                output.features.len()
            );
            let interfaces: Vec<&emit::Row> = output
                .table
                .iter()
                .filter(|row| row.kind == "implement")
                .collect();
            say!(
                "  interfaces: {}, of which Rust can implement {}",
                interfaces.len(),
                interfaces.iter().filter(|row| row.rust.is_ok()).count()
            );
            let extended: Vec<&emit::Row> = output
                .table
                .iter()
                .filter(|row| row.kind == "extend")
                .collect();
            say!(
                "  classes: {}, of which Rust can extend {}",
                extended.len(),
                extended.iter().filter(|row| row.rust.is_ok()).count()
            );
            say!(
                "  bound for a class below only: {}",
                output
                    .table
                    .iter()
                    .filter(declared)
                    .filter(|row| row.reach == "subclass")
                    .count()
            );
            say!(
                "  inherited methods under another name: {}",
                output
                    .table
                    .iter()
                    .filter(|row| row.kind == "inherited")
                    .count()
            );
            let mut reasons = std::collections::BTreeMap::new();
            for row in output.table.iter().filter(declared) {
                if let Err(reason) = &row.rust {
                    let reason = if reason.starts_with("hidden type") {
                        "hidden type".to_owned()
                    } else {
                        reason.clone()
                    };
                    *reasons.entry(reason).or_insert(0usize) += 1;
                }
            }
            for (reason, count) in reasons {
                say!("  not bound, {reason}: {count}");
            }
        }
        ["windows", "generate", packages, windows, out] => {
            let report = rnkit_codegen::windows::generate(
                Path::new(packages),
                Path::new(windows),
                Path::new(out),
            )?;
            let (declared, bound) = report.declarations();
            say!(
                "Windows App SDK {}: {} files, {} namespaces, {declared} declarations, {bound} bound, {} features",
                report.version,
                report.files,
                report.namespaces,
                report.features
            );
            for (package, version) in &report.packages {
                say!("  from {package} {version}");
            }
            say!(
                "  the windows crate {} supplies {} types of the system",
                report.system,
                report.shared
            );
            for kept in &report.kept {
                say!("  kept as generated: {kept}");
            }
            let (interfaces, implementable) = report.count("implement");
            say!(
                "  interfaces and delegates, of which Rust can implement: {interfaces}, {implementable}"
            );
            let (constructors, derivable) = report.count("compose");
            say!(
                "  constructors of classes to derive from, of which Rust can use: {constructors}, {derivable}"
            );
            for (reason, count) in report.reasons() {
                say!("  not bound, {reason}: {count}");
            }
        }
        [
            "apple",
            "swift-bind",
            mac,
            ios,
            simulator,
            out,
            "--modules",
            list,
            rest @ ..,
        ] => {
            use rnkit_swift_bindgen::{exceptions, manifest, scan};
            let (excluded, emit) = match rest {
                [] => (String::new(), None),
                ["--except", file] => (std::fs::read_to_string(file)?, None),
                ["--emit", dir] => (String::new(), Some(Path::new(dir))),
                ["--except", file, "--emit", dir] => {
                    (std::fs::read_to_string(file)?, Some(Path::new(dir)))
                }
                _ => {
                    eprintln!("expected [--except <exceptions.tsv>] [--emit <review-dir>]");
                    return Ok(false);
                }
            };
            let invalid = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidData, e);
            let selected = list.split(',').map(str::to_owned).collect();
            let compile = |os, source: &str| {
                let skip = exceptions(&excluded, os).map_err(invalid)?;
                scan(&std::fs::read_to_string(source)?, os, &selected, &skip).map_err(invalid)
            };
            let mac = compile("macos", mac)?;
            let ios = compile("ios", ios)?;
            let sim = compile("ios-sim", simulator)?;
            let delta = rnkit_swift_bindgen::simulator_delta(&ios.inventory, &sim.inventory)
                .map_err(invalid)?;
            let cargo = manifest(&mac, &ios, &sim, &selected).map_err(invalid)?;
            let out = Path::new(out);
            std::fs::create_dir_all(out)?;
            std::fs::write(out.join("Cargo.toml"), cargo)?;
            std::fs::write(out.join("exceptions.tsv"), excluded)?;
            std::fs::write(out.join("simulator.tsv"), delta)?;
            for (os, report) in [("macos", mac), ("ios", ios), ("ios-sim", sim)] {
                if os != "ios-sim" {
                    std::fs::write(out.join(format!("api-{os}.tsv")), &report.inventory)?;
                }
                if let Some(dir) = emit {
                    let target = dir.join(os);
                    std::fs::create_dir_all(&target)?;
                    for (module, code) in &report.modules {
                        std::fs::write(target.join(format!("{module}.swift")), &code.swift)?;
                        std::fs::write(target.join(format!("{module}.rs")), &code.rust)?;
                        std::fs::write(
                            target.join(format!("{module}.symbols")),
                            code.symbols.join("\n") + "\n",
                        )?;
                    }
                }
                say!(
                    "{} {}: {} Swift declarations, {} with Rust paths across {} modules, {} entry points before compiler verification",
                    os,
                    report.version,
                    report.declarations,
                    report.supported,
                    report.modules.len(),
                    report.modules.values().map(|v| v.calls).sum::<usize>()
                );
            }
        }
        ["apple", "swift-index", os, sdk, out, rest @ ..] => {
            let Some(platform) = rnkit_codegen::apple::swift::catalog::Target::named(os) else {
                eprintln!("expected macos, ios or ios-sim");
                return Ok(false);
            };
            let graphs = match rest {
                [] => None,
                ["--graphs", dir] => Some(Path::new(dir)),
                _ => {
                    eprintln!("expected --graphs <directory>");
                    return Ok(false);
                }
            };
            let report =
                rnkit_codegen::apple::swift::catalog::inventory(platform, Path::new(sdk), graphs)?;
            std::fs::write(out, &report.table)?;
            say!(
                "{os} Swift index: {} modules, {} empty, {} Swift IDs, {} foreign projections",
                report.modules,
                report.empty,
                report.swift,
                report.imported
            );
        }
        ["apple", "swift", os, sdk, table, out] => {
            let Some(platform) = rnkit_codegen::apple::sdk::Platform::named(os) else {
                eprintln!("expected macos or ios");
                return Ok(false);
            };
            let rows = rnkit_codegen::apple::swift::inventory(
                platform,
                Path::new(sdk),
                &std::fs::read_to_string(table)?,
            )?;
            std::fs::write(out, &rows)?;
            let empty = rows
                .lines()
                .filter(|r| r.ends_with("\tno public symbols"))
                .count();
            say!(
                "{} Swift declarations on {os}, {empty} modules with no public symbols",
                rows.lines().count() - 2 - empty
            );
        }
        ["apple", "crates", objc2, version, directory] => {
            let count =
                rnkit_codegen::apple::manifest(Path::new(objc2), version, Path::new(directory))?;
            say!(
                "{directory}/Cargo.toml depends on the {count} framework crates of objc2 at {version}"
            );
        }
        [
            "apple",
            "sdk",
            macos,
            ios,
            simulator,
            crates,
            directory,
            macos_table,
            ios_table,
            signatures @ ..,
        ] if signatures.len() <= 1 => {
            use rnkit_codegen::apple::sdk::Platform;
            let generated = rnkit_codegen::apple::sdk(
                &[
                    (Platform::Macos, Path::new(macos)),
                    (Platform::Ios, Path::new(ios)),
                ],
                Path::new(simulator),
                Path::new(crates),
                Path::new(directory),
            )?;
            for (one, out) in generated.iter().zip([macos_table, ios_table]) {
                std::fs::write(out, &one.table.text)?;
                let report = &one.table.report;
                if let Some(directory) = signatures.first() {
                    std::fs::create_dir_all(directory)?;
                    let file = format!("{}-signatures.tsv", report.platform.to_ascii_lowercase());
                    std::fs::write(Path::new(directory).join(file), &one.table.signatures)?;
                }
                say!(
                    "{} SDK {} against the framework crates of objc2 {}",
                    report.platform,
                    report.sdk,
                    report.objc2
                );
                say!(
                    "  {} frameworks: {} read, {} only in Swift, {} without headers, {} not read",
                    report.frameworks,
                    report.read,
                    report.swift,
                    report.empty,
                    report.unread.len()
                );
                for (name, error) in &report.unread {
                    say!("    {name}: {error}");
                }
                say!(
                    "  {} frameworks have a crate; {} headers were left out",
                    report.with_crate,
                    report.dropped
                );
                say!(
                    "  {} declarations: {} bound by the crates, {} by {directory}, in {} modules",
                    report.declarations,
                    report.bound,
                    report.written,
                    one.modules
                );
                say!(
                    "  not in the table: {} marked as unavailable on the platform, {} without a name",
                    report.unavailable,
                    report.unnamed
                );
                for (name, why) in &one.unusable {
                    say!("  cannot be linked, {name}: {why}");
                }
                if !one.lacks.is_empty() {
                    say!(
                        "  the simulator lacks {} frameworks: {}",
                        one.lacks.len(),
                        one.lacks.join(", ")
                    );
                    for (name, why) in &one.apart {
                        say!("  cannot be linked in the simulator, {name}: {why}");
                    }
                    say!(
                        "  not in a build for the simulator: {} modules: {}",
                        one.apart_modules.len(),
                        one.apart_modules.join(", ")
                    );
                }
                for (name, error) in &one.without_tree {
                    say!("  no tree, {name}: {error}");
                }
                say!("  {} headers were left out of the trees", one.left_out);
                for (reason, count) in &report.reasons {
                    say!("  not bound, {reason}: {count}");
                }
                let mut unwritten: Vec<(&String, &usize)> = report.unwritten.iter().collect();
                unwritten.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                for (reason, count) in unwritten {
                    say!("  not written, {reason}: {count}");
                }
            }
        }
        ["web", "sdk", idl, web_sys, js_sys, out] => {
            let crates = [Path::new(web_sys), Path::new(js_sys)];
            let sdk = rnkit_codegen::web::sdk(Path::new(idl), &crates)?;
            let out = Path::new(out);
            // Every module is written again, so one that is no longer made
            // does not stay.
            let stale = out.join("src/types");
            if stale.exists() {
                std::fs::remove_dir_all(stale)?;
            }
            for (path, content) in &sdk.files {
                let path = out.join(path);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(path, content)?;
            }
            let mut reasons: std::collections::BTreeMap<&str, usize> = Default::default();
            for reason in sdk.left.values() {
                *reasons.entry(reason).or_default() += 1;
            }
            say!(
                "{}: {} files, {} types, {} traits for types of the crates, {} functions, {} features, {} declarations",
                rnkit_codegen::web::sdk::NAME,
                sdk.files.len(),
                sdk.types,
                sdk.traits,
                sdk.functions,
                sdk.features,
                sdk.made.len()
            );
            for (reason, count) in reasons {
                say!("  not made, {reason}: {count}");
            }
        }
        ["web", "tables", idl, compat, web_sys, js_sys, out, language] => {
            let crates = [Path::new(web_sys), Path::new(js_sys)];
            let tables = rnkit_codegen::web::tables(Path::new(idl), Path::new(compat), &crates)?;
            let overloads = Path::new(out).with_extension("overloads.tsv");
            if overloads == Path::new(language) {
                return Err(std::io::Error::other(
                    "overload index and language table must be separate files",
                )
                .into());
            }
            std::fs::write(overloads, &tables.overloads)?;
            std::fs::write(out, &tables.web.text)?;
            std::fs::write(language, &tables.language.text)?;
            let report = &tables.web.report;
            let crates: Vec<String> = report
                .crates
                .iter()
                .map(|(name, version)| format!("{name} {version}"))
                .collect();
            say!(
                "the web of @webref/idl {} against {}",
                report.standard,
                crates.join(" and ")
            );
            say!(
                "  {} standards, {} declarations, {} bound",
                report.files,
                report.declarations,
                report.bound
            );
            say!(
                "  of the bound: {} only with the cfg for unstable APIs, {} not with every number of arguments, {} under another type",
                report.unstable,
                report.partial,
                report.elsewhere
            );
            say!(
                "  of the bound: {} only in {}, {} with more numbers of arguments there, {} with the whole of an enum there",
                report.made,
                rnkit_codegen::web::sdk::NAME,
                report.completed,
                report.widened
            );
            for (reason, count) in &report.reasons {
                say!("  not bound, {reason}: {count}");
            }
            say!(
                "  browsers, by @mdn/browser-compat-data {}: {} declarations known, {} in Chrome, Firefox and Safari ({} of them bound), {} in none",
                report.compat,
                report.known,
                report.everywhere,
                report.everywhere_bound,
                report.nowhere
            );
            if !report.unused.is_empty() {
                say!(
                    "  mixins that no type includes: {}",
                    report.unused.join(", ")
                );
            }
            let report = &tables.language.report;
            say!(
                "the language, as @mdn/browser-compat-data {} lists it",
                report.compat
            );
            say!(
                "  {} objects, {} declarations, {} bound",
                report.files,
                report.declarations,
                report.bound
            );
            say!(
                "  of the bound: {} only with the cfg for unstable APIs, {} under another type",
                report.unstable,
                report.elsewhere
            );
            for (reason, count) in &report.reasons {
                say!("  not bound, {reason}: {count}");
            }
            say!(
                "  browsers: {} declarations known, {} in Chrome, Firefox and Safari ({} of them bound), {} in none",
                report.known,
                report.everywhere,
                report.everywhere_bound,
                report.nowhere
            );
            say!(
                "  {} language declarations reached through rnkit-web-sdk::js",
                report.made
            );
            for (name, types, members) in &tables.beyond {
                say!("{name} binds {types} types and {members} members that are in neither table");
            }
        }
        ["android", "diff", old, new] => {
            let diff =
                Api::read_platform(Path::new(old))?.diff(&Api::read_platform(Path::new(new))?);
            for name in &diff.added_types {
                say!("+ {name}");
            }
            for name in &diff.removed_types {
                say!("- {name}");
            }
            for (owner, key) in &diff.added_members {
                say!("+ {owner}#{key}");
            }
            for (owner, key) in &diff.removed_members {
                say!("- {owner}#{key}");
            }
            for (owner, key) in &diff.newly_deprecated {
                say!("! {owner}#{key}");
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!(
                "usage: rnkit-codegen changes <old.tsv> <new.tsv> [--check] | android summary|list <platform> | android references <gradle-artifacts.tsv> <snapshot.tsv> | android libraries <platform> <core.aar> <material.aar> <crate> | android diff <old> <new> | android generate <platform> <crate> [--baseline <older platform>] | windows generate <NuGet packages> <windows crate source> <crate> | apple swift-bind <macOS index> <iOS index> <iOS simulator index> <crate directory> --modules <modules> [--except <exceptions.tsv>] [--emit <review-dir>] | apple swift-index <macos|ios|ios-sim> <SDK> <output> [--graphs <directory>] | apple swift <macos|ios> <SDK> <table> <output> | apple crates <objc2 source> <version> <directory> | apple sdk <macOS SDK> <iOS SDK> <iOS simulator SDK> <crate sources> <crate directory> <table of macOS> <table of iOS> [signature directory] | web tables <Web IDL package> <browser data> <web-sys source> <js-sys source> <table> <table of the language> | web sdk <Web IDL package> <web-sys source> <js-sys source> <crate directory>"
            );
            ExitCode::from(2)
        }
        Err(error) => {
            eprintln!("rnkit-codegen: {error}");
            ExitCode::FAILURE
        }
    }
}
