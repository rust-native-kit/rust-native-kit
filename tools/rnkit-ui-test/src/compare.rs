//! Compare successful measurements from one scenario across native hosts.
//! The report contains no paths, selector strings, device IDs or input values.
use super::valid_name;
use anyhow::{Result, ensure};
use rnkit_build::Target;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Report {
    schema: u32,
    ok: bool,
    target: Target,
    release: bool,
    stage: String,
    host: String,
    #[serde(rename = "code")]
    failure: Option<Value>,
    ui: Observations,
}

#[derive(Deserialize)]
struct Observations {
    name: String,
    status: String,
    driver: String,
    steps: usize,
    completed: usize,
    #[serde(rename = "failedStep")]
    failure: Option<Value>,
    measurements: Vec<Distance>,
}

#[derive(Deserialize)]
struct Distance {
    number: usize,
    kind: String,
    actual: f64,
    expected: u16,
    tolerance: u16,
}

fn read(path: &Path, input: usize) -> Result<Report> {
    // Bound the actual read even if the file changes after the size check.
    const MAX: u64 = 4 * 1024 * 1024;
    ensure!(
        fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX),
        "Input {input} must be a regular file of at most 4 MiB"
    );
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(MAX + 1).read_to_end(&mut data))
        .map_err(|_| anyhow::anyhow!("Could not read input {input}"))?;
    ensure!(data.len() as u64 <= MAX, "Input {input} grew beyond 4 MiB");
    // A serde error may include part of the input. Never echo raw reports.
    let report: Report = serde_json::from_slice(&data)
        .map_err(|_| anyhow::anyhow!("Input {input} needs a UI report with layout measurements"))?;
    let ui = &report.ui;
    ensure!(
        report.schema == 1
            && report.ok
            && report.failure.is_none()
            && report.stage == "complete"
            && report.host == "built"
            && valid_name(&ui.name)
            && ui.status == "passed"
            && ui.failure.is_none()
            && (1..=1024).contains(&ui.steps)
            && ui.completed == ui.steps
            && !ui.measurements.is_empty()
            && ui.measurements.len() <= ui.steps,
        "Input {input} must contain a completed, passing layout scenario"
    );
    ensure!(
        matches!(
            (report.target, ui.driver.as_str()),
            (Target::Macos, "appkit-ax")
                | (Target::Ios, "xcuitest")
                | (Target::Android, "uiautomation")
                | (Target::Windows, "uia")
                | (Target::Web, "chromium" | "webkit" | "firefox")
        ),
        "Input {input} has an unexpected driver for its target"
    );
    let mut last = 0;
    for point in &ui.measurements {
        ensure!(
            point.number > last
                && point.number <= ui.steps
                && matches!(
                    point.kind.as_str(),
                    "width" | "height" | "below" | "right_of"
                )
                && point.actual.is_finite()
                && (point.actual - f64::from(point.expected)).abs() <= f64::from(point.tolerance),
            "Input {input} has an inconsistent measurement at step {}",
            point.number
        );
        last = point.number;
    }
    Ok(report)
}

#[derive(Serialize)]
pub struct LayoutComparison {
    schema: u32,
    name: String,
    steps: usize,
    release: bool,
    pub ok: bool,
    code: Option<&'static str>,
    inputs: Vec<Input>,
    measurements: Vec<Row>,
    #[serde(rename = "maxSpread")]
    max_spread: f64,
    limit: Option<f64>,
}

#[derive(Serialize)]
struct Input {
    target: Target,
    driver: String,
}

#[derive(Serialize)]
struct Row {
    number: usize,
    kind: String,
    expected: u16,
    actual: Vec<f64>,
    spread: f64,
    ok: bool,
}

impl std::fmt::Display for LayoutComparison {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            out,
            "{} · {} measurements · largest spread {}",
            self.name,
            self.measurements.len(),
            self.max_spread
        )?;
        for (i, input) in self.inputs.iter().enumerate() {
            writeln!(
                out,
                "  {}  {} ({})",
                i + 1,
                input.target.name(),
                input.driver
            )?;
        }
        if let Some(limit) = self.limit {
            writeln!(
                out,
                "Spread limit {limit} · {}",
                if self.ok { "passed" } else { "failed" }
            )?;
        }
        for row in &self.measurements {
            // Report all violations, or show where the largest difference was.
            if !row.ok || (self.ok && row.spread == self.max_spread && row.spread > 0.) {
                writeln!(
                    out,
                    "Step {} {} · spread {} · values {:?}",
                    row.number, row.kind, row.spread, row.actual
                )?;
            }
        }
        Ok(())
    }
}

/// The input order determines the order of every row of observed values.
/// Each host may set a different tolerance for its accessibility frames.
pub fn compare_layout(
    paths: &[PathBuf],
    limit: Option<f64>,
    require_all: bool,
) -> Result<LayoutComparison> {
    ensure!(
        (2..=64).contains(&paths.len()),
        "Choose between 2 and 64 UI reports"
    );
    ensure!(
        limit.is_none_or(|v| v.is_finite() && v >= 0.),
        "The spread limit must be a nonnegative finite length"
    );
    let reports = paths
        .iter()
        .enumerate()
        .map(|(i, path)| read(path, i + 1))
        .collect::<Result<Vec<_>>>()?;
    let first = &reports[0];
    let ui = &first.ui;
    for (index, next) in reports.iter().enumerate().skip(1) {
        ensure!(
            next.release == first.release
                && next.ui.name == ui.name
                && next.ui.steps == ui.steps
                && next.ui.measurements.len() == ui.measurements.len()
                && ui
                    .measurements
                    .iter()
                    .zip(&next.ui.measurements)
                    .all(|(a, b)| a.number == b.number
                        && a.kind == b.kind
                        && a.expected == b.expected),
            "Input {} differs in build profile, scenario or measurement steps",
            index + 1
        );
    }
    if require_all {
        for target in [
            Target::Ios,
            Target::Android,
            Target::Macos,
            Target::Windows,
            Target::Web,
        ] {
            ensure!(
                reports.iter().any(|r| r.target == target),
                "Missing report for {}",
                target.name()
            );
        }
    }
    let inputs: Vec<_> = reports
        .iter()
        .map(|r| Input {
            target: r.target,
            driver: r.ui.driver.clone(),
        })
        .collect();
    let mut maximum: f64 = 0.;
    let mut rows = Vec::with_capacity(ui.measurements.len());
    for (i, point) in ui.measurements.iter().enumerate() {
        let mut low = point.actual;
        let mut high = point.actual;
        let mut values = Vec::with_capacity(inputs.len());
        for report in &reports {
            let v = report.ui.measurements[i].actual;
            low = low.min(v);
            high = high.max(v);
            values.push(v);
        }
        let spread = high - low;
        maximum = maximum.max(spread);
        rows.push(Row {
            number: point.number,
            kind: point.kind.clone(),
            expected: point.expected,
            actual: values,
            spread,
            ok: limit.is_none_or(|n| spread <= n),
        });
    }
    let ok = limit.is_none_or(|n| maximum <= n);
    Ok(LayoutComparison {
        schema: 1,
        name: ui.name.clone(),
        steps: ui.steps,
        release: first.release,
        ok,
        code: (!ok).then_some("LAYOUT_SPREAD"),
        inputs,
        measurements: rows,
        max_spread: maximum,
        limit,
    })
}
