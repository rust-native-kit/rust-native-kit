//! The SDK scanner and the consuming Cargo build use the same typed plan.
//! Work is proportional to the selected frameworks. No Xcode invocation is
//! needed to review drift or test overload resolution on a non-Apple host.

mod calls;
mod emit;
mod index;
mod simulator;
pub use simulator::{simulator_delta, simulator_table};
#[cfg(test)]
mod tests;
mod types;
pub use index::HEADER;
use index::{Row, Version, valid};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

#[derive(Default)]
pub struct Module {
    pub swift: String,
    pub rust: String,
    pub calls: usize,
    pub objc: bool,
    pub symbols: Vec<String>,
}
#[derive(Default)]
pub struct Report {
    pub inventory: String,
    pub modules: BTreeMap<String, Module>,
    pub declarations: usize,
    pub supported: usize,
    pub version: String,
}

pub type Exceptions = BTreeMap<String, String>;
pub fn exceptions(text: &str, os: &str) -> Result<Exceptions, String> {
    let mut denied = BTreeMap::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let mut fields = line.split('\t');
        let (Some(platform), Some(key), Some(reason)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return Err("invalid Swift exception row".into());
        };
        if !matches!(platform, "macos" | "ios" | "both")
            || !key
                .strip_prefix("rnkit_sw_")
                .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            || reason.is_empty()
            || fields.next().is_some()
        {
            return Err(format!("invalid Swift exception {key}"));
        }
        if let Some(v) = reason.strip_prefix("since=")
            && Version::parse(v)?.0[0] == 0
        {
            return Err(format!("invalid Swift availability for {key}"));
        }
        if (platform == os || (os == "ios-sim" && platform == "ios") || platform == "both")
            && denied.insert(key.into(), reason.into()).is_some()
        {
            return Err(format!("duplicate Swift exception {key}"));
        }
    }
    Ok(denied)
}
pub fn scan(
    source: &str,
    os: &str,
    selected: &BTreeSet<String>,
    skip: &Exceptions,
) -> Result<Report, String> {
    generate(source, os, selected, skip, false)
}
pub fn build(
    source: &str,
    os: &str,
    selected: &BTreeSet<String>,
    skip: &Exceptions,
) -> Result<Report, String> {
    generate(source, os, selected, skip, true)
}
fn generate(
    source: &str,
    os: &str,
    selected: &BTreeSet<String>,
    skip: &Exceptions,
    building: bool,
) -> Result<Report, String> {
    let table = index::table(source, os, &|m| !building || selected.contains(m))?;
    let mut report = Report {
        version: table.version.to_string(),
        inventory: format!(
            "{HEADER}\n{os}\tplatform\t{}\tswift\t\t\t\t\t\t\t\n",
            table.version
        ),
        ..Default::default()
    };
    let mut symbols = BTreeSet::new();
    for (module, rows) in table.rows {
        report.declarations += rows.len();
        let all = !building && selected.contains("all") && !module.starts_with('_');
        if !all && !selected.contains(module) {
            for r in rows {
                r.write(
                    &mut report.inventory,
                    if r.live() {
                        "- framework pending"
                    } else {
                        r.status
                    },
                );
            }
            continue;
        }
        let emitted = plan(
            module,
            os,
            &rows,
            skip,
            table.version,
            &mut report,
            building,
        )?;
        if !emitted.symbols.is_empty() {
            for key in &emitted.symbols {
                if !symbols.insert(key.clone()) {
                    return Err(format!("duplicate C symbol {key}"));
                }
            }
            report.modules.insert(module.into(), emitted);
        }
    }
    if !building && report.declarations == 0 {
        return Err("Swift SDK index has no declarations".into());
    }
    Ok(report)
}

fn plan(
    module: &str,
    os: &str,
    rows: &[Row<'_>],
    skip: &Exceptions,
    version: Version,
    report: &mut Report,
    building: bool,
) -> Result<Module, String> {
    let types = types::Types::collect(rows);
    let mut reasons = BTreeMap::<_, String>::new();
    let mut bound = BTreeMap::<String, Vec<String>>::new();
    let mut calls = vec![];
    let mut uses = BTreeSet::new();
    let mut names = BTreeMap::<(String, String), usize>::new();
    for row in rows {
        let reason = if !row.live() {
            row.status.trim_start_matches("- ")
        } else if row.since > version {
            "newer SDK"
        } else if matches!(row.kind, "swift.struct" | "swift.class" | "swift.enum") {
            if types.models.contains_key(row.path) {
                "unreferenced type"
            } else {
                "generic or isolated type"
            }
        } else {
            match calls::lower(*row, &types) {
                Err(why) => why,
                Ok(group) => {
                    let mut reason = "unsupported";
                    for mut call in group {
                        if let Some(why) = skip.get(&call.symbol) {
                            // A getter can predate its setter. The symbol
                            // graph supplies only one version for the pair.
                            if let Some(ver) = why.strip_prefix("since=") {
                                call.since = call.since.max(Version::parse(ver)?);
                            } else {
                                reason = why;
                                continue;
                            }
                        }
                        if call.since > version {
                            reason = "newer SDK";
                            continue;
                        }
                        if !call.owner.is_empty() {
                            uses.insert(call.owner.clone());
                        }
                        for ty in call.parameters.iter().map(|p| &p.1).chain([&call.value]) {
                            if matches!(ty.kind, types::Codec::Handle | types::Codec::Objects) {
                                uses.insert(ty.rust.clone());
                            }
                        }
                        *names
                            .entry((call.owner.clone(), call.name.clone()))
                            .or_default() += 1;
                        calls.push(call);
                    }
                    reason
                }
            }
        };
        reasons.insert(row.usr, format!("- {reason}"));
    }
    let mut unique = BTreeSet::new();
    for call in &mut calls {
        if names[&(call.owner.clone(), call.name.clone())] > 1 {
            call.overload(8);
        }
        if !unique.insert((call.owner.clone(), call.name.clone())) {
            return Err(format!("{module}: ambiguous name {}", call.path(module)));
        }
        bound
            .entry(call.usr.clone())
            .or_default()
            .push(call.path(module));
    }
    let mut models = Vec::new();
    let mut type_names = BTreeMap::new();
    for row in rows {
        if matches!(row.kind, "swift.struct" | "swift.class" | "swift.enum")
            && row.live()
            && let Some(model) = types.models.get(row.path)
            && uses.contains(&model.rust)
        {
            // Clang overlays can project the same Swift type twice. Keep
            // both USRs for drift review but emit the identical type once.
            let key = (row.path, row.kind, row.decl, row.since);
            if let Some(previous) = type_names.insert(&model.rust, key) {
                if previous != key {
                    return Err(format!("{module}: ambiguous type {}", model.rust));
                }
            } else {
                models.push(model);
                if let Some(conversions) = calls::value_access(*row, &types) {
                    for call in conversions {
                        if !unique.insert((call.owner.clone(), call.name.clone())) {
                            return Err(format!(
                                "{module}: ambiguous conversion {}",
                                call.path(module)
                            ));
                        }
                        calls.push(call);
                    }
                }
            }
            bound.insert(row.usr.into(), vec![format!("{module}::{}", model.rust)]);
        }
    }
    for row in rows {
        let status = if let Some(paths) = bound.get(row.usr) {
            report.supported += 1;
            paths.join(",")
        } else {
            reasons[row.usr].clone()
        };
        if building && status != row.status {
            return Err(format!(
                "{os}: {module}.{} changed from {} to {status}, refresh the SDK inventory",
                row.path, row.status
            ));
        }
        row.write(&mut report.inventory, &status);
    }
    let mut output = Module {
        calls: calls.len(),
        objc: calls.iter().any(calls::Call::has_objc),
        symbols: calls.iter().map(|c| c.symbol.clone()).collect(),
        ..Default::default()
    };
    if !calls.is_empty() {
        emit::rust(&mut output.rust, module, &models, &calls);
        emit::swift(&mut output.swift, module, os, &calls);
    }
    Ok(output)
}

/// Select SDK modules explicitly. Validate Cargo feature names and do not
/// silently accept typos or two modules that collide as environment keys.
pub fn manifest(
    mac: &Report,
    ios: &Report,
    sim: &Report,
    selected: &BTreeSet<String>,
) -> Result<String, String> {
    let mut output = include_str!("manifest.toml.in").to_owned();
    let selected = if selected.contains("all") {
        if selected.len() != 1 {
            return Err("select all or a list of Swift modules".into());
        }
        mac.modules
            .keys()
            .chain(ios.modules.keys())
            .chain(sim.modules.keys())
            .cloned()
            .collect::<BTreeSet<_>>()
    } else {
        selected.clone()
    };
    let mut envs = BTreeSet::new();
    let mut enabled = Vec::new();
    for module in &selected {
        if !valid(module) || module.starts_with('_') || !envs.insert(module.to_ascii_uppercase()) {
            return Err(format!("invalid or duplicate Swift module {module}"));
        }
        let both = [
            mac.modules.get(module),
            ios.modules.get(module),
            sim.modules.get(module),
        ];
        if both.iter().all(Option::is_none) {
            return Err(format!("no generated calls for {module}"));
        }
        let values = if both.into_iter().flatten().any(|x| x.objc) {
            r#""dep:objc2", "dep:objc2-ui-kit", "dep:objc2-app-kit""#
        } else {
            ""
        };
        enabled.push(format!("\"{module}\""));
        let _ = writeln!(output, "{module} = [{values}]");
    }
    let _ = writeln!(output, "all = [{}]", enabled.join(", "));
    if selected.contains("PencilKit") {
        output.push_str(include_str!("drawing.toml.in"));
    }
    Ok(output)
}
