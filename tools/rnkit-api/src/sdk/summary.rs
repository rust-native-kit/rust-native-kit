//! Use the same inventory reader, simulator overlay and mapping rules as
//! a lookup. Never materialize a JSON record for every declaration.
use super::{Entry, inventories, visit};
use anyhow::Result;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

#[derive(Default)]
struct Counts {
    mapped: u64,
    review: u64,
    unbound: u64,
}

impl Counts {
    fn include(&mut self, row: &Entry<'_>) {
        if row.rust().is_empty() {
            self.unbound += 1;
        } else if row.needs_review() {
            self.review += 1;
        } else {
            self.mapped += 1;
        }
    }

    fn report(&self) -> Value {
        json!({
            "total":self.mapped + self.review + self.unbound,
            "mapped":self.mapped, "unbound":self.unbound, "review":self.review,
        })
    }
}

struct Gap {
    rows: u64,
    calls: u64,
    source: &'static str,
    line: usize,
}

#[derive(Default)]
struct Layer {
    rows: Counts,
    calls: Counts,
    by_kind: BTreeMap<String, Counts>,
    reasons: BTreeMap<String, Gap>,
}

impl Layer {
    fn include(&mut self, row: &Entry<'_>) {
        self.rows.include(row);
        let kind = row.f[1];
        // Only explicit callable declarations. A JS 'member' can also be
        // data. A final class can be constructed without being subclassable.
        let callable = matches!(
            kind,
            "method"
                | "class method"
                | "static method"
                | "constructor"
                | "function"
                | "setter"
                | "class setter"
                | "indexed getter"
                | "indexed setter"
                | "named getter"
                | "named setter"
                | "named deleter"
                | "swift.method"
                | "swift.type.method"
                | "swift.func"
                | "swift.func.op"
                | "swift.init"
                | "swift.subscript"
        );
        if callable {
            self.calls.include(row);
        }
        if row.rust().is_empty() {
            let reason = row.reason();
            if let Some(gap) = self.reasons.get_mut(reason) {
                gap.rows += 1;
                gap.calls += u64::from(callable);
            } else {
                self.reasons.insert(
                    reason.to_owned(),
                    Gap {
                        rows: 1,
                        calls: u64::from(callable),
                        source: row.path,
                        line: row.index,
                    },
                );
            }
        }
        if let Some(count) = self.by_kind.get_mut(kind) {
            count.include(row);
        } else {
            let mut count = Counts::default();
            count.include(row);
            self.by_kind.insert(kind.to_owned(), count);
        }
    }
}

pub(crate) fn collect(
    root: &Path,
    target: &str,
    simulator: bool,
    reports: &mut Vec<Value>,
) -> Result<()> {
    let mut layers = BTreeMap::new();
    for &(format, _) in inventories(target) {
        layers.insert(format.name(), Layer::default());
    }
    let mut sources = Vec::new();
    visit(root, "", simulator, target, "", &mut sources, |row| {
        layers.get_mut(row.format.name()).unwrap().include(row)
    })?;
    for &(format, _) in inventories(target) {
        let name = format.name();
        let layer = &layers[name];
        let by_kind: BTreeMap<_, _> = layer
            .by_kind
            .iter()
            .map(|(kind, counts)| (kind, counts.report()))
            .collect();
        let sources: Vec<_> = sources.iter().filter(|s| s["kind"] == name).collect();
        let mut reasons: Vec<_> = layer.reasons.iter().collect();
        reasons.sort_by_key(|(_, gap)| std::cmp::Reverse((gap.calls, gap.rows)));
        let reasons: Vec<_> = reasons
            .into_iter()
            .map(|(reason, gap)| {
                json!({
                    "reason":reason, "rows":gap.rows, "calls":gap.calls,
                    "source":gap.source, "line":gap.line,
                })
            })
            .collect();
        reports.push(json!({
            "target":target, "layer":name, "sources":sources,
            "rows":layer.rows.report(), "calls":layer.calls.report(), "byKind":by_kind,
            "unboundReasons":reasons
        }));
    }
    Ok(())
}
