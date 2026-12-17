//! Compare generated binding inventories, independently of the host SDK.
//! Absence in a fresh scan does not establish removal from the SDK.
use crate::{Error, Result, err};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

const ANDROID: &str = "class\tkind\tkey\trust\tsince\tdeprecated\treach";
const ANDROID_RANGE: &str = "class\tkind\tkey\trust\tsince\tdeprecated\treach\tremoved";
use crate::apple::swift::catalog::HEADER as SWIFT;
const APPLE: &str = "type\tkind\tkey\trust\tfeatures\tintroduced\tdeprecated";
const WINDOWS: &str = "type\tkind\tkey\trust\tfeatures\tdeprecated";
const WEB: &str = "type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated";

type Key<'a> = (&'a str, &'a str, &'a str);
struct Table<'a> {
    schema: &'a str,
    platform: Option<&'a str>,
    rows: BTreeMap<Key<'a>, &'a str>,
    unread: BTreeSet<(&'a str, &'a str)>,
}

fn parse(text: &str) -> Result<Table<'_>> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| Error("empty inventory".into()))?;
    let schema = match header {
        ANDROID | ANDROID_RANGE => ANDROID_RANGE,
        APPLE | WINDOWS | WEB | SWIFT => header,
        _ => return err("expected an Android, Apple, Windows or Web API table"),
    };
    let columns = header.split('\t').count();
    let mut table = Table {
        schema,
        platform: None,
        rows: BTreeMap::new(),
        unread: BTreeSet::new(),
    };
    for (i, line) in lines.enumerate() {
        let mut fields = line.splitn(4, '\t');
        let (Some(owner), Some(kind), Some(key), Some(tail)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return err(format!("truncated inventory at line {}", i + 2));
        };
        if owner.is_empty()
            || kind.is_empty()
            || (tail.starts_with('\t') && !(schema == WEB && kind == "browsers"))
            || tail.split('\t').count() + 3 != columns
        {
            return err(format!("invalid inventory at line {}", i + 2));
        }
        match kind {
            "platform" => {
                if table.platform.replace(owner).is_some() {
                    return err("duplicate platform row");
                }
            }
            "browsers" => {}
            "framework" => {
                if key == "unread" {
                    table.unread.insert((owner, "*"));
                }
            }
            "header" => {
                table.unread.insert((owner, key));
            }
            _ => {
                if table.rows.insert((owner, kind, key), tail).is_some() {
                    return err(format!("duplicate declaration at line {}", i + 2));
                }
            }
        }
    }
    if table.rows.is_empty() || (matches!(schema, APPLE | WEB | SWIFT) && table.platform.is_none())
    {
        return err("incomplete inventory");
    }
    Ok(table)
}

#[derive(Debug)]
pub struct Changes {
    pub tsv: String,
    pub reviews: usize,
    pub count: usize,
}

impl Changes {
    fn record(
        &mut self,
        (owner, kind, key): Key<'_>,
        change: &str,
        before: &str,
        after: &str,
        review: bool,
    ) {
        self.count += 1;
        self.reviews += usize::from(review);
        let _ = writeln!(
            self.tsv,
            "{owner}\t{kind}\t{key}\t{change}\t{before}\t{after}\t{review}"
        );
    }
}

/// The first three columns are the declaration identity, including Android
/// JVM descriptors and the declaring interface in a Windows overload key.
/// Compare the remaining fields individually so a retained Rust name cannot
/// conceal a change to the supported OS versions.
pub fn compare(old: &str, new: &str) -> Result<Changes> {
    let old = parse(old)?;
    let new = parse(new)?;
    if old.schema != new.schema || old.platform != new.platform {
        return err("inventories use different schemas or target platforms");
    }
    let mut report = Changes {
        tsv: "type\tkind\tkey\tchange\tbefore\tafter\treview\n".into(),
        count: 0,
        reviews: 0,
    };
    for &(owner, key) in new.unread.difference(&old.unread) {
        report.record((owner, "header", key), "extraction failed", "", "", true);
    }
    let incomplete: BTreeSet<_> = new.unread.iter().map(|(owner, _)| *owner).collect();
    let fields: Vec<_> = new.schema.split('\t').skip(3).collect();
    for (&key, &before) in &old.rows {
        let Some(&after) = new.rows.get(&key) else {
            let module = key.0.split('.').next().unwrap_or(key.0);
            let label = if incomplete.contains(module) {
                "incomplete scan"
            } else {
                "not observed"
            };
            report.record(key, label, before.split('\t').next().unwrap(), "", true);
            continue;
        };
        if before == after {
            continue;
        }
        let mut a = before.split('\t');
        let mut b = after.split('\t');
        for &field in &fields {
            // The older Android format had no removed column.
            let left = a.next().unwrap_or_default();
            let right = b.next().unwrap_or_default();
            if left == right {
                continue;
            }
            let change = match field {
                "rust" if right.starts_with("- ") && !left.starts_with("- ") => "binding lost",
                "rust" if left.starts_with("- ") && !right.starts_with("- ") => "binding added",
                "rust" if left.starts_with("- ") => "reason",
                "rust" => "Rust name",
                _ => field,
            };
            report.record(
                key,
                change,
                left,
                right,
                !matches!(change, "binding added" | "reason" | "deprecated"),
            );
        }
    }
    for (&key, &after) in &new.rows {
        if !old.rows.contains_key(&key) {
            let path = after.split('\t').next().unwrap();
            let missing = path.starts_with("- ");
            report.record(
                key,
                if missing { "new unbound" } else { "new bound" },
                "",
                path,
                missing,
            );
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_overloads_and_compares_old_android_ranges() {
        let a = format!("{ANDROID}\nFoo\tmethod\tx(I)V\tx_int\t29\t\t\n");
        let b = format!(
            "{ANDROID_RANGE}\nFoo\tmethod\tx(I)V\tx_int\t29\t\t\t37\nFoo\tmethod\tx(F)V\tx_float\t36.1\t\t\t\n"
        );
        let diff = compare(&a, &b).unwrap();
        assert_eq!((diff.count, diff.reviews), (2, 1));
        assert!(diff.tsv.contains("x(I)V\tremoved\t\t37"));
        assert!(diff.tsv.contains("x(F)V\tnew bound"));
        assert_eq!(compare(&b, &b).unwrap().count, 0);
    }

    #[test]
    fn browser_version_marker_has_no_rust_name() {
        let table = format!(
            "{WEB}\nweb\tplatform\twebref\tweb-sys\t\t\t\t\t\t\nweb\tbrowsers\tmdn\t\t\t\t\t\t\t\nNode\tmethod\tcloneNode\tclone_node\tNode\tdom\t1\t1\t1\t\n"
        );
        assert_eq!(compare(&table, &table).unwrap().count, 0);
        assert!(compare(&table, &table.replace("clone_node", "")).is_err());
    }

    #[test]
    fn detects_unread_headers_and_missing_bindings() {
        let base = format!("{APPLE}\nios\tplatform\t27\tobjc2\t\t\t\n");
        let a = format!("{base}Kit.A\tproperty\ta\ta\tA\t26\t\nKit.A\tproperty\tb\tb\tA\t26\t\n");
        let b = format!(
            "{base}Kit\theader\tA.h\t- not read\t\t\t\nKit.A\tproperty\tb\t- missing\t\t26\t\n"
        );
        let diff = compare(&a, &b).unwrap();
        assert!(diff.tsv.contains("extraction failed"));
        assert!(diff.tsv.contains("incomplete scan"));
        assert!(diff.tsv.contains("binding lost"));
        assert!(compare(&a, &a.replace("ios", "macos")).is_err());
        assert!(compare(&a, &format!("{a}Kit.A\tproperty\ta\ta\tA\t26\t\n")).is_err());
        assert!(compare(&a, &format!("{a}Bad\tline")).is_err());
        assert!(compare(&a, &base).is_err());
    }
}
