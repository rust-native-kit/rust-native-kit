//! Source inventory of the public Swift modules without Clang headers.
//! A symbol graph is not a C calling convention. Keep it separate from
//! the Objective-C table, including unsupported and unavailable symbols.
pub mod catalog;
use super::sdk::{Platform, availability, version};
use crate::{Error, Result, err, json::Json};
use std::{collections::BTreeSet, fs, path::Path};

fn read(graph: &str, platform: Platform, module: &str, rows: &mut BTreeSet<String>) -> Result<()> {
    Json::each_required(graph, "symbols", Default::default(), &mut |s| {
        let name = s
            .get("pathComponents")
            .map_or(&[][..], Json::items)
            .iter()
            .filter_map(Json::text)
            .collect::<Vec<_>>()
            .join(".");
        let usr = s.get("identifier").map_or("", |v| v.text_of("precise"));
        let kind = s.get("kind").map_or("", |v| v.text_of("identifier"));
        if name.is_empty() || usr.is_empty() || kind.is_empty() {
            return err(format!(
                "{module}: symbol without a path, identifier or kind"
            ));
        }
        let decl = s
            .get("declarationFragments")
            .map_or(&[][..], Json::items)
            .iter()
            .map(|f| f.text_of("spelling"))
            .collect::<String>();
        let (since, deprecated, status) = match availability(&s, platform) {
            None => (String::new(), String::new(), "unavailable"),
            Some((a, b)) if decl.is_empty() => (a, b, "missing declaration"),
            Some((a, b)) => (a, b, "declared"),
        };
        let row = [module, &name, kind, usr, &decl, &since, &deprecated, status]
            .map(|s| s.replace(['\n', '\r', '\t'], " "))
            .join("\t");
        rows.insert(row);
        Ok(())
    })
}

fn extract(
    platform: Platform,
    sdk: &Path,
    ver: &str,
    module: &str,
    rows: &mut BTreeSet<String>,
) -> Result<()> {
    let out = catalog::extract(sdk, platform.into(), ver, module)?;
    // Include extension graphs (Module@Other.symbols.json).
    let mut found = false;
    for file in fs::read_dir(&out.0)? {
        let file = file?;
        let name = file.file_name();
        let name = name.to_string_lossy();
        if name.ends_with(".symbols.json") {
            // Overlay modules may consist entirely of extensions.
            found |=
                name == format!("{module}.symbols.json") || name.starts_with(&format!("{module}@"));
            read(&fs::read_to_string(file.path())?, platform, module, rows)?;
        }
    }
    if !found {
        return err(format!("no symbol graph for {module}"));
    }
    Ok(())
}

/// Extract with the same SDK as the source table. Publish only after all
/// framework graphs, including extensions, have been read successfully.
pub fn inventory(platform: Platform, sdk: &Path, table: &str) -> Result<String> {
    let version = version(sdk, platform.sdk(), platform.name())?;
    if !table
        .lines()
        .any(|line| line.starts_with(&format!("{}\tplatform\t{version}\t", platform.name())))
    {
        return err("Swift inventory requires the matching Apple SDK table");
    }
    let mut rows = BTreeSet::new();
    let mut empty = BTreeSet::new();
    for line in table.lines() {
        let mut fields = line.split('\t');
        let module = fields.next().unwrap_or_default();
        if fields.next() != Some("framework") || fields.next() != Some("swift") {
            continue;
        }
        if !catalog::valid(module) {
            return err("invalid Swift module name");
        }
        let before = rows.len();
        extract(platform, sdk, &version, module, &mut rows)
            .map_err(|e| Error(format!("{module}: {e}")))?;
        if rows.len() == before {
            empty.insert(format!("{module}\t\tmodule\t\t\t\t\tno public symbols"));
        }
    }
    if rows.is_empty() {
        return err("no Swift declarations extracted");
    }
    let mut text = format!(
        "module\tpath\tkind\tusr\tdeclaration\tintroduced\tdeprecated\tevidence\n{}\tplatform\t{version}\t\t\t\t\t\n",
        platform.name()
    );
    rows.append(&mut empty);
    for row in rows {
        text.push_str(&row);
        text.push('\n');
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retains_overloads_and_unavailability_separately() {
        let graph = r#"{"symbols":[
        {"identifier":{"precise":"s:one"},"kind":{"identifier":"swift.method"},"pathComponents":["C","load(_:)"],"availability":[{"domain":"iOS","introduced":{"major":17,"minor":1}}],"declarationFragments":[{"spelling":"func load(_ x: "},{"spelling":"Int) async throws"}]},
        {"identifier":{"precise":"s:two"},"kind":{"identifier":"swift.method"},"pathComponents":["C","load(_:)"],"availability":[{"domain":"*","isUnconditionallyUnavailable":true}]}
        ]}"#;
        let mut rows = BTreeSet::new();
        for _ in 0..2 {
            read(graph, Platform::Ios, "Library", &mut rows).unwrap();
        }
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .any(|r| r.ends_with("async throws\t17.1\t\tdeclared"))
        );
        assert!(rows.iter().any(|r| r.ends_with("unavailable")));
        assert!(read(r#"{"symbols":[{}]}"#, Platform::Ios, "Library", &mut rows).is_err());
    }
}
