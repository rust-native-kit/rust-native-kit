//! Produce an offline, interactive report from a completed capture.
//! The game binary and mobile packages do not need a web runtime.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

const TEMPLATE: &str = include_str!("frames.html");
const MARKER: &str = "<!doctype html>\n<!-- RNKit Game frame report -->";
const CSV_HEADER: &str = "run,frame,interval_us,main_schedule_us";

fn trace(report: &[Value], csv: &str) -> Result<Vec<Vec<[u32; 2]>>> {
    let mut lines = csv.lines();
    ensure!(lines.next() == Some(CSV_HEADER), "unrecognized frame trace");
    ensure!(!report.is_empty(), "empty report.json");
    let mut traces = Vec::with_capacity(report.len());
    for (index, run) in report.iter().enumerate() {
        let number = index + 1;
        ensure!(
            run["samples"] == 180 && run["warmup_frames"] == 60,
            "run {number}: expected 60 warm-up and 180 measured frames"
        );
        let mut samples = Vec::with_capacity(180);
        let mut total = 0u64;
        for frame in 61..=240 {
            let line = lines
                .next()
                .with_context(|| format!("missing run {number} frame {frame}"))?;
            let mut cols = line.split(',');
            let mut field = || {
                cols.next()
                    .and_then(|s| s.parse::<u32>().ok())
                    .with_context(|| format!("invalid data at run {number} frame {frame}"))
            };
            ensure!(
                field()? as usize == number && field()? == frame,
                "expected run {number} frame {frame}"
            );
            let pair = [field()?, field()?];
            ensure!(cols.next().is_none(), "unexpected column in frames.csv");
            total += u64::from(pair[0]);
            samples.push(pair);
        }
        ensure!(
            total > 0 && run["frame_time_sum_us"] == total,
            "run {number}: elapsed time mismatch"
        );
        traces.push(samples);
    }
    ensure!(lines.next().is_none(), "extra rows in frames.csv");
    Ok(traces)
}

fn render(rows: &[Value], csv: &str) -> Result<String> {
    let traces = trace(rows, csv)?;
    let mut runs = Vec::with_capacity(rows.len());
    for (row, samples) in rows.iter().zip(traces) {
        let name = row["name"].as_str().context("missing scene name")?;
        ensure!(
            !name.is_empty() && !name.contains(['/', '\\']),
            "invalid screenshot name"
        );
        let round = row["round"].as_u64().context("missing round number")?;
        runs.push(json!({
            "scene": name, "round": round, "data": samples,
            "width": row["width_px"], "height": row["height_px"],
            "device": row["adapter"]["name"], "backend": row["adapter"]["backend"],
            "os": row["os"], "timing": row["timing"], "maps": row["maps"],
        }));
    }
    // A scene name or adapter string must not be able to close the data tag.
    let data = serde_json::to_string(&runs)?.replace('<', "\\u003c");
    Ok(TEMPLATE.replacen("{{RNKIT_CAPTURE}}", &data, 1))
}

pub(super) fn write(dir: &Path) -> Result<()> {
    let report = fs::read(dir.join("report.json")).context("read report.json")?;
    let csv = fs::read_to_string(dir.join("frames.csv")).context("read frames.csv")?;
    let rows: Vec<Value> = serde_json::from_slice(&report)?;
    let html = render(&rows, &csv)?;
    let dest = dir.join("frames.html");
    let replace = dest.try_exists()?;
    if replace {
        let mut head = [0; MARKER.len()];
        ensure!(
            dest.symlink_metadata()?.is_file()
                && File::open(&dest)?.read_exact(&mut head).is_ok()
                && head == MARKER.as_bytes(),
            "preserving existing file {}",
            dest.display()
        );
    }
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(html.as_bytes())?;
    if replace {
        file.persist(&dest)?;
    } else {
        file.persist_noclobber(&dest)?;
    }
    println!("Frame report in {}", dest.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (Vec<Value>, String) {
        let rows = vec![json!({
           "name":"Harbor", "round":1, "samples":180, "warmup_frames":60,
           "frame_time_sum_us":1_800_000, "adapter":{"name":"</script><script>unexpected()"}
        })];
        let mut csv = format!("{CSV_HEADER}\r\n");
        for n in 61..=240 {
            csv.push_str(&format!("1,{n},10000,2010\r\n"));
        }
        (rows, csv)
    }

    #[test]
    fn binds_escaped_metadata_to_the_original_frames() -> Result<()> {
        let (rows, csv) = sample();
        let page = render(&rows, &csv)?;
        assert!(page.starts_with(MARKER));
        assert!(!page.contains("{{RNKIT_CAPTURE}}") && !page.contains("<script>unexpected"));
        assert!(page.contains("\\u003c/script>"));
        assert_eq!(page.matches("[10000,2010]").count(), 180);
        Ok(())
    }

    #[test]
    fn incomplete_or_mismatched_traces_fail() {
        let (mut rows, csv) = sample();
        for bad in [
            csv.replace("1,71,", "2,71,"),
            csv.replace("1,140,", "1,141,"),
            csv.replacen("10000", "10", 1),
            csv.replace("1,80,10000,2010\r\n", ""),
        ] {
            assert!(render(&rows, &bad).is_err());
        }
        rows[0]["name"] = json!("../elsewhere");
        assert!(render(&rows, &csv).is_err());
    }

    #[test]
    fn updates_only_reports_created_by_this_command() -> Result<()> {
        let d = tempfile::tempdir()?;
        let dir = d.path();
        let (rows, csv) = sample();
        fs::write(dir.join("report.json"), serde_json::to_vec(&rows)?)?;
        fs::write(dir.join("frames.csv"), csv)?;
        write(dir)?;
        write(dir)?;
        fs::write(dir.join("frames.html"), "my existing page")?;
        assert!(write(dir).is_err());
        assert_eq!(
            fs::read_to_string(dir.join("frames.html"))?,
            "my existing page"
        );
        Ok(())
    }
}
