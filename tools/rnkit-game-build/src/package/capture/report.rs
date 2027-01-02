//! A self-contained viewer for version 2 project captures. Only data from
//! verified traces enter the viewer. No files need to be fetched by the page.
use super::{CaptureRequest, Options, Trace, surface};
use anyhow::{Context, Result, ensure};
use rnkit_game_save::{read_bounded, unique_json};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const TEMPLATE: &str = include_str!("project.html");
const MARKER: &str = "<!doctype html>\n<!-- RNKit project frame report -->";
const MAX_POINTS: usize = 240_000;
const MAX_SUMMARY_BYTES: usize = 32 * 1024 * 1024;

fn input(dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dir.join(name);
    ensure!(
        path.symlink_metadata()?.is_file(),
        "expected a regular {name}"
    );
    Ok(path)
}

// Decimal JSON round trips can differ by a few ULPs. Counts, durations,
// IDs, arrays and object keys must still match exactly.
fn matches_data(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) if x.is_f64() && y.is_f64() => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() <= f64::EPSILON * 8. * x.abs().max(y.abs())
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| matches_data(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|i| matches_data(v, i)))
        }
        _ => a == b,
    }
}

fn layer(data: &Value, os: &str) -> Result<Option<surface::LayerSample>> {
    if data.is_null() {
        return Ok(None);
    }
    ensure!(os == "android", "unexpected Android layer");
    let sample = surface::from_offsets(
        serde_json::from_value(data["refresh_period_ns"].clone())?,
        serde_json::from_value(data["offsets_ns"].clone())?,
        serde_json::from_value(data["unresolved_tail"].clone())?,
    )
    .context("invalid Android layer offsets")?;
    ensure!(
        matches_data(data, &json!(sample)),
        "inconsistent Android layer statistics"
    );
    Ok(Some(sample))
}

fn plan(summary: &Value) -> Result<Options> {
    let threshold = |k: &str| -> Result<Option<f64>> {
        if summary[k].is_null() {
            return Ok(None);
        }
        Ok(Some(
            summary[k]
                .as_f64()
                .filter(|n| n.is_finite() && *n > 0.)
                .context("invalid measurement threshold")?,
        ))
    };
    Ok(Options {
        min_fps: threshold("min_updates_hz")?,
        max_p95_ms: threshold("max_p95_ms")?,
        min_present_fps: threshold("min_present_fps")?,
        max_present_p95_ms: threshold("max_present_p95_ms")?,
        gpu_passes: summary["gpu_passes"].as_bool().unwrap_or(false),
        verify_motion: summary["verify_motion"].as_bool().unwrap_or(false),
        ..Default::default()
    })
}

fn read_round(dir: &Path, number: usize, row: &Value, kind: &str, plan: &Options) -> Result<Trace> {
    let name = format!("trace-{number:03}.json");
    ensure!(
        row["round"] == number && row["file"] == name,
        "unexpected capture file or round number"
    );
    let trace = Trace::open(input(dir, &name)?)?;
    let profile = &trace.profile;
    ensure!(
        matches_data(&row["profile"], &json!(profile)),
        "trace profile mismatch"
    );
    let os = match kind {
        "android_usb" | "android_emulator" | "android_unclassified" => "android",
        "ios_device" | "ios_simulator" => "ios",
        "desktop" if matches!(profile.os.as_str(), "macos" | "windows") => profile.os.as_str(),
        _ => anyhow::bail!("unsupported capture environment"),
    };
    let request = CaptureRequest {
        id: row["profile"]["capture_id"]
            .as_str()
            .context("missing capture ID")?
            .to_owned(),
        frames: row["summary"]["interval"]["samples"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| n.checked_add(profile.warmup))
            .context("missing measured sample count")?,
        warmup: profile.warmup,
        target_hz: Some(profile.target_hz),
        render_timing: !trace.render_cpu.is_empty(),
        gpu_passes: plan.gpu_passes,
    };
    ensure!(
        request.frames.saturating_sub(request.warmup) >= 2
            && CaptureRequest::parse(&serde_json::to_vec(&request)?).is_some(),
        "invalid capture request"
    );
    request.verify(&trace, os)?;
    Ok(trace)
}

// Retain the slowest real update in each bucket for exceptionally long
// captures. Percentiles and budget checks always use ALL measured frames.
fn series(trace: &Trace, limit: usize) -> (usize, Vec<Value>) {
    let warmup = trace.profile.warmup;
    let measured = &trace.frames[warmup..];
    let stride = measured.len().div_ceil(limit);
    let points = measured
        .chunks(stride)
        .map(|chunk| {
            let f = chunk.iter().max_by_key(|f| f.interval).unwrap();
            let previous = &trace.frames[f.number as usize - 1];
            // The interval ends at the start of f. Only the preceding main
            // update belongs inside this interval. Do not align render samples.
            let line = trace.timeline.get(f.number as usize);
            json!([
                f.number,
                f.interval,
                previous.main,
                f.main,
                f.simulation,
                f.presentation,
                f.steps,
                f.dropped,
                f.input_to_tick,
                f.tick,
                // Main, render and graphics spans, then the picture.
                line.map(|l| (l.main, l.render, l.gpu, l.shown))
            ])
        })
        .collect();
    (stride, points)
}

fn write_data(dir: &Path, out: &mut File) -> Result<()> {
    let summary = unique_json(&read_bounded(
        input(dir, "summary.json")?,
        MAX_SUMMARY_BYTES,
    )?)?;
    ensure!(
        summary["version"] == 2 && summary["complete"] == true,
        "expected a complete v2 project capture"
    );
    let rows = summary["rounds"].as_array().context("missing rounds")?;
    ensure!(
        (1..=1000).contains(&rows.len()) && summary["requested_rounds"] == rows.len(),
        "inconsistent round count"
    );
    let kind = summary["environment"]["kind"]
        .as_str()
        .context("missing environment")?;
    let package = summary["package"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 256)
        .context("missing package")?;
    let plan = plan(&summary)?;
    let input = if summary["input_script"].is_null() {
        None
    } else {
        ensure!(
            summary["input_script"] == "input-script.json",
            "unexpected input document name"
        );
        Some(rnkit_game_inspect::InputScript::open(input(
            dir,
            "input-script.json",
        )?)?)
    };
    let thresholds =
        plan.min_fps.is_some() || plan.max_p95_ms.is_some() || plan.check_presentations();
    let checks = input.is_some() || plan.verify_motion || thresholds;
    let mut ids = HashSet::new();
    out.write_all(b"[")?;
    for (index, row) in rows.iter().enumerate() {
        let round = index + 1;
        let mut trace = read_round(dir, round, row, kind, &plan)
            .with_context(|| format!("reading round {round}"))?;
        ensure!(
            ids.insert(trace.profile.capture_id.take()),
            "repeated capture ID in round {round}"
        );
        let stats = trace.summary();
        ensure!(
            matches_data(&row["summary"], &json!(stats)),
            "summary and trace disagree in round {round}"
        );
        ensure!(
            row["input"] == json!(trace.input),
            "input report and trace disagree in round {round}"
        );
        let issues = plan.issues(&trace, &stats, input.as_ref());
        ensure!(
            row["issues"] == json!(issues),
            "budget results disagree in round {round}"
        );
        let surface = layer(&row["android_surface"], &trace.profile.os)?;
        ensure!(
            row["motion"] == json!(trace.motion) && (!plan.verify_motion || surface.is_none()),
            "motion check and trace disagree in round {round}"
        );
        let (stride, points) = series(&trace, MAX_POINTS / rows.len());
        // Decimal strings retain the full u64 range in the browser.
        let counters: Vec<_> = stats
            .counters
            .iter()
            .map(|(k, v)| (k, v.to_string()))
            .collect();
        let data = json!({"counters":counters,"round":round,"package":package,"kind":kind,"profile":trace.profile,"checks":checks,
            "thresholds":thresholds,"motion_requested":plan.verify_motion,"script":input,
            "display_hz":stats.display.as_ref().and_then(|s|s.verified_hz()),
            "issues":issues,"stats":stats,"layer":surface,"input":trace.input,"motion":trace.motion,"stride":stride,"points":points});
        if index != 0 {
            out.write_all(b",")?;
        }
        // Data is inert JSON and cannot close the script element.
        out.write_all(
            serde_json::to_string(&data)?
                .replace('<', "\\u003c")
                .as_bytes(),
        )?;
    }
    out.write_all(b"]")?;
    Ok(())
}

pub(crate) fn write(dir: &Path) -> Result<()> {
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
    let (before, after) = TEMPLATE
        .split_once("{{RNKIT_PROJECT}}")
        .context("invalid report template")?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(before.as_bytes())?;
    write_data(dir, file.as_file_mut())?;
    file.write_all(after.as_bytes())?;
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
    use rnkit_game_inspect::{DisplayFrame, DisplayTrace, Frame, PresentationSource, Profile};
    use std::fs;

    fn trace() -> Trace {
        let mut t = Trace::new(
            Profile {
                os: "android".into(),
                pixels: [320, 200],
                target_hz: 60,
                warmup: 1,
                workload: "full".into(),
                capture_id: Some("diagnostic-1".into()),
                adapter: "gpu </script><script>unexpected()".into(),
                ..Default::default()
            },
            5,
        );
        for (n, gap) in [0, 16_670, 37_500, 10_001, 16_666].into_iter().enumerate() {
            t.record(Frame {
                number: n as u64,
                interval: gap,
                main: 100 + n as u64,
                steps: 1,
                ..Default::default()
            });
        }
        t
    }
    fn fixture(dir: &Path, t: &Trace, opts: &Options) -> Result<Value> {
        let file = "trace-001.json";
        t.save(dir.join(file))?;
        let stats = t.summary();
        let summary = json!({"version":2,"complete":true,"package":"new-project","requested_rounds":1,
            "verify_motion":opts.verify_motion,
            "environment":{"kind":if t.profile.os=="android" {"android_emulator"}else{"desktop"}},
            "max_p95_ms":opts.max_p95_ms,"min_present_fps":opts.min_present_fps,
            "rounds":[{"round":1,"file":file,"profile":t.profile,"summary":stats,"motion":t.motion,"issues":opts.issues(t,&stats,None)}]});
        fs::write(dir.join("summary.json"), serde_json::to_vec(&summary)?)?;
        Ok(summary)
    }
    fn data(dir: &Path) -> Result<Value> {
        let page = fs::read_to_string(dir.join("frames.html"))?;
        let raw = page
            .split_once("id=\"capture\">")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        assert!(page.starts_with(MARKER) && !raw.contains('<'));
        assert!(!page.contains("<script>unexpected()") && !page.contains("diagnostic-1"));
        Ok(serde_json::from_str(raw)?)
    }
    #[test]
    fn game_counter_rows_are_optional_inert_and_preserve_large_values() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let mut trace = trace();
        fixture(dir, &trace, &Options::default())?;
        write(dir)?;
        assert_eq!(data(dir)?[0]["counters"], json!([]));
        let label = "Score </script><script>unexpected()";
        assert!(trace.counters.set(label, u64::MAX));
        assert!(trace.counters.set("Contacts", 0));
        fixture(dir, &trace, &Options::default())?;
        write(dir)?;
        assert_eq!(
            data(dir)?[0]["counters"],
            json!([["Contacts", "0"], [label, u64::MAX.to_string()]])
        );
        Ok(())
    }

    #[test]
    fn input_document_report_and_raw_frames_must_agree() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let mut t = trace();
        t.frames.last_mut().unwrap().tick = 5;
        t.input = Some(rnkit_game_inspect::InputReport {
            hz: 60,
            ticks: 5,
            movement_ticks: 5,
            actions: 1,
            ..Default::default()
        });
        let mut summary = fixture(dir, &t, &Options::default())?;
        let path = dir.join("input-script.json");
        let json = r#"{"version":1,"hz":60,"steps":[{"ticks":5,"direction":[1,0],"action":true}]}"#;
        fs::write(&path, json)?;
        summary["input_script"] = json!("input-script.json");
        summary["rounds"][0]["input"] = json!(t.input);
        summary["rounds"][0]["issues"] = json!([]);
        fs::write(dir.join("summary.json"), serde_json::to_vec(&summary)?)?;
        write(dir)?;
        let view = data(dir)?;
        assert_eq!(view[0]["input"]["ticks"], 5);
        assert_eq!(view[0]["checks"], true);
        fs::write(&path, json.replace("true", "false"))?;
        assert!(write(dir).is_err());
        fs::write(&path, json)?;
        summary["rounds"][0]["input"]["ticks"] = json!(6);
        fs::write(dir.join("summary.json"), serde_json::to_vec(&summary)?)?;
        assert!(write(dir).is_err());
        assert_eq!(data(dir)?, view);
        Ok(())
    }

    #[test]
    fn motion_is_optional_but_cannot_be_inferred_from_fast_updates() -> Result<()> {
        use rnkit_game_inspect::MotionCheck;
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let mut t = trace();
        let opts = Options {
            verify_motion: true,
            ..Default::default()
        };
        let compared = |changed| MotionCheck::Compared {
            frames: 2,
            samples: 320 * 200,
            changed,
        };
        for (check, ok) in [
            (None, false),
            (Some(MotionCheck::Uniform), false),
            (Some(MotionCheck::TimedOut), false),
            (Some(compared(7)), false),
            (Some(compared(8)), true),
        ] {
            t.motion = check;
            fixture(dir, &t, &opts)?;
            write(dir)?;
            let view = data(dir)?;
            assert_eq!(view[0]["issues"].as_array().unwrap().is_empty(), ok);
            assert_eq!(view[0]["motion"], json!(check));
        }
        t.motion = Some(compared(320 * 200 + 1));
        fixture(dir, &t, &opts)?;
        assert!(write(dir).is_err());
        Ok(())
    }
    #[test]
    fn measured_intervals_pair_with_previous_cpu_and_preserve_long_frames() {
        let mut t = trace();
        let (stride, all) = series(&t, MAX_POINTS);
        assert_eq!((stride, all.len()), (1, 4));
        assert_eq!(
            all[0],
            json!([1, 16670, 100, 101, 0, 0, 1, 0, null, 0, null])
        );
        // The shared clock belongs to the frame itself, not to the one before.
        t.timeline = (0..t.frames.len() as u64)
            .map(|i| rnkit_game_inspect::TimelineFrame {
                main: [i * 10, i * 10 + 4],
                gpu: Some([i * 10 + 5, i * 10 + 8]),
                ..Default::default()
            })
            .collect();
        let (_, all) = series(&t, MAX_POINTS);
        assert_eq!(all[0][10], json!([[10, 14], null, [15, 18], null]));
        let (stride, compact) = series(&t, 2);
        assert_eq!((stride, compact.len()), (2, 2));
        assert_eq!(compact[0], all[1]);
        assert_eq!(compact[1], all[3]);
    }
    #[test]
    fn failed_budgets_still_produce_a_report_and_layer_never_counts_as_display() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let opts = Options {
            max_p95_ms: Some(20.),
            min_present_fps: Some(20.),
            ..Default::default()
        };
        let mut summary = fixture(dir, &trace(), &opts)?;
        let layer = surface::from_offsets(16666666, vec![0, 16666666, 33333333], 0).unwrap();
        summary["rounds"][0]["android_surface"] = json!(layer);
        fs::write(dir.join("summary.json"), serde_json::to_vec(&summary)?)?;
        write(dir)?;
        write(dir)?;
        let row = &data(dir)?[0];
        assert_eq!(row["issues"].as_array().unwrap().len(), 2);
        assert!(row["checks"] == true && row["layer"]["hz"].as_f64().unwrap() > 59.);
        assert!(row["display_hz"].is_null());
        summary["rounds"][0]["android_surface"]["hz"] = json!(122);
        fs::write(dir.join("summary.json"), serde_json::to_vec(&summary)?)?;
        assert!(write(dir).is_err());
        Ok(())
    }
    #[test]
    fn only_verified_display_times_produce_the_display_rate() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let mut t = trace();
        t.profile.os = "macos".into();
        t.display = Some(DisplayTrace {
            source: PresentationSource::MetalDrawable,
            frames: (0..5)
                .map(|n| DisplayFrame::Presented(n * 20_000_000))
                .collect(),
        });
        fixture(dir, &t, &Options::default())?;
        write(dir)?;
        assert_eq!(data(dir)?[0]["display_hz"], json!(50.0));
        t.display.as_mut().unwrap().frames[2] = DisplayFrame::Unavailable;
        fixture(dir, &t, &Options::default())?;
        write(dir)?;
        assert!(data(dir)?[0]["display_hz"].is_null());
        Ok(())
    }
    #[test]
    fn rejects_mixed_incomplete_or_substituted_inputs_and_preserves_previous_output() -> Result<()>
    {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        let t = trace();
        let original = fixture(dir, &t, &Options::default())?;
        write(dir)?;
        let path = dir.join("frames.html");
        let old = fs::read(&path)?;
        let reject = |summary: &Value| -> Result<()> {
            fs::write(dir.join("summary.json"), serde_json::to_vec(summary)?)?;
            assert!(write(dir).is_err());
            assert_eq!(fs::read(&path)?, old);
            Ok(())
        };
        for (pointer, value) in [
            ("/complete", json!(false)),
            ("/requested_rounds", json!(2)),
            ("/rounds/0/file", json!("../trace-001.json")),
            ("/rounds/0/round", json!(2)),
            ("/rounds/0/profile/capture_id", json!("different")),
            ("/rounds/0/summary/hz", json!(420.0)),
            ("/rounds/0/issues", json!(["bad"])),
            ("/environment/kind", json!("desktop")),
        ] {
            let mut bad = original.clone();
            *bad.pointer_mut(pointer).unwrap() = value;
            reject(&bad)?;
        }
        let mut repeated = original.clone();
        repeated["requested_rounds"] = json!(2);
        let mut other = original["rounds"][0].clone();
        other["round"] = json!(2);
        other["file"] = json!("trace-002.json");
        repeated["rounds"].as_array_mut().unwrap().push(other);
        t.save(dir.join("trace-002.json"))?;
        reject(&repeated)?;
        let mut unordered = trace();
        unordered.frames[2].number = 1;
        unordered.save(dir.join("trace-001.json"))?;
        reject(&original)?;
        fixture(dir, &t, &Options::default())?;
        fs::write(&path, "user page")?;
        assert!(write(dir).is_err());
        assert_eq!(fs::read_to_string(&path)?, "user page");
        Ok(())
    }
}
