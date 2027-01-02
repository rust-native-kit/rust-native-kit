//! Read portable measurements from a local game or a device.
use rnkit_game_inspect::{DisplayFrame, Stats, Summary, Trace};
use serde_json::{Value, json};
use std::{env, process::ExitCode};

// A profiler is often piped into a pager or 'head'. Closing the reader
// early is a normal exit. Other errors must reach the caller.
macro_rules! line {
    ($($arg:tt)*) => {{
        use std::io::{Write,ErrorKind};
        if let Err(e)=writeln!(std::io::stdout().lock(),$($arg)*) {
            if e.kind()==ErrorKind::BrokenPipe{std::process::exit(0);}
            eprintln!("{e}");
            std::process::exit(1);
        }
    }};
}
const USAGE: &str = "rnkit-game-profiler TRACE.json [--compare BASELINE.json] [--json|--csv] [--verify-motion] [--max-p95-us N] [--min-present-fps N] [--max-present-p95-us N]";
fn row(name: &str, v: Stats) {
    if v.samples == 0 {
        line!("{name:<25}     no samples");
        return;
    }
    line!(
        "{name:<25} {:>7} {:>9.3} {:>9.3} {:>9.3} {:>9.3} {:>9.3}",
        v.samples,
        v.mean / 1000.,
        v.p50 as f64 / 1000.,
        v.p95 as f64 / 1000.,
        v.p99 as f64 / 1000.,
        v.max as f64 / 1000.
    );
}
fn report(t: &Trace, r: &Summary) {
    let p = &t.profile;
    line!(
        "{}   {} / {}  {}  {}  {}x{}",
        p.name,
        p.os,
        p.arch,
        p.adapter,
        p.backend,
        p.pixels[0],
        p.pixels[1]
    );
    if p.workload == "live" {
        line!(
            "Live CPU recording   {} frames   Budget {} Hz",
            t.frames.len(),
            p.target_hz
        );
    } else {
        line!(
            "First main update {:.2} ms   Warmup {}   Target {} Hz",
            p.first_update as f64 / 1000.,
            p.warmup,
            p.target_hz
        );
    }
    if !r.counters.is_empty() {
        line!("Project counters at the latest sample");
        for (name, value) in r.counters.iter() {
            line!("  {name:<28} {value}");
        }
    }
    for (label, sample) in [("start", &p.power_at_start), ("end", &p.power_at_end)] {
        if let Some(sample) = sample {
            let power = match sample.low_power_mode {
                Some(true) => "on",
                Some(false) => "off",
                None => "unknown",
            };
            line!(
                "At {label}   thermal {}   low power {power}",
                sample.thermal.as_deref().unwrap_or("unknown")
            );
        }
    }
    if let Some(hidden) = p.hidden_frames.filter(|n| *n > 0) {
        line!(
            "The window was hidden for {hidden} measured frames. The system may have slowed the display. Bring the game to the front and measure again."
        );
    }
    if let Some(hz) = p.simulation_hz {
        line!("Simulation {} Hz", hz);
    }
    if let Some(samples) = p.canvas_samples {
        line!("2D canvas   {samples} sample(s) per pixel");
    }
    if let Some(hz) = p.requested_display_hz {
        line!("OS display request {} Hz", hz);
    }
    if let Some(start) = p.gameplay_start {
        line!("Gameplay after startup {:.2} ms", start as f64 / 1000.);
    }
    line!(
        "Measured main loop {:.2} Hz   Simulation {:.2} ticks/s   Over budget {}/{}",
        r.hz,
        r.tick_hz,
        r.over_budget,
        r.interval.samples
    );
    if let Some(input) = &t.input {
        line!(
            "Input replay   {} ticks at {} Hz   {} movement ticks   {} actions   {} secondary   {} resets   {} pointer events",
            input.ticks,
            input.hz,
            input.movement_ticks,
            input.actions,
            input.secondary,
            input.resets,
            input.pointers
        );
        if let Some(reason) = &input.error {
            line!("Replay interrupted   {reason}");
        }
    }
    if let Some(check) = t.motion {
        line!("Post-capture window motion   {check:?}");
    }
    if let Some(display) = &r.display {
        let rate = display
            .verified_hz()
            .map(|v| format!("{v:.2} frames/s"))
            .unwrap_or("incomplete".into());
        line!(
            "OS presentation {rate}   {:?}   shown {}   skipped {}   pending {}   unavailable {}   invalid {}",
            display.source,
            display.presented,
            display.skipped,
            display.pending,
            display.unavailable,
            display.invalid
        );
    } else {
        line!("OS presentation not measured");
    }
    if let Some(t) = p.first_render {
        line!("First render CPU marker {:.2} ms", t as f64 / 1000.);
    }
    if let Some(t) = p.loading_submitted {
        line!("Loading screen submitted {:.2} ms", t as f64 / 1000.);
    }
    if let Some(t) = p.pipelines_ready {
        line!("Pipeline queue settled {:.2} ms", t as f64 / 1000.);
    }
    if p.startup_timeout {
        line!("Warning  Startup timeout");
    }
    line!(
        "Loop {:.2} Hz   >1.5 periods {}   >2 periods {}   Time discarded {} us",
        r.hz,
        r.late,
        r.stalls,
        r.dropped_us
    );
    line!(
        "{:<25} {:>7} {:>9} {:>9} {:>9} {:>9} {:>9}",
        "Stage (ms)",
        "count",
        "mean",
        "p50",
        "p95",
        "p99",
        "max"
    );
    for (name, v) in [
        ("Loop interval", r.interval),
        ("Main update", r.main),
        ("Between main updates", r.between_updates),
        ("Simulation (active)", r.simulation),
        ("Presentation systems", r.presentation),
        ("Host sample to tick", r.input_to_tick),
    ] {
        row(name, v);
    }
    if let Some(display) = &r.display {
        row("Display interval", display.interval);
        if let Some(cadence) = display.cadence {
            line!(
                "Display at {} Hz budget   >1.5 periods {}   >2 periods {}   longest late run {}",
                cadence.target_hz,
                cadence.late,
                cadence.stalls,
                cadence.longest_late_run
            );
        }
        if let Some([a, b]) = display.longest_gap {
            line!(
                "Longest display gap   updates {a} to {b}   {:.3} ms",
                display.interval.max as f64 / 1000.
            );
        }
    }
    if !p.driver.is_empty() {
        line!(
            "Driver {}   {}   {}   {}",
            p.driver,
            p.device_type,
            p.present_mode,
            p.workload
        );
    }
    if let Some(line) = &r.timeline {
        row("Input to picture", line.latency);
        row("GPU work", line.gpu);
        row("GPU waits after submit", line.gpu_wait);
        line!(
            "Longest part   main {} frames   render {}   GPU {}",
            line.longest_main,
            line.longest_render,
            line.longest_gpu
        );
    }
    if r.render_cpu.total.samples > 0 {
        line!("Render thread CPU spans (overlap main updates and GPU execution)");
        for (name, v) in [
            ("Render schedule", r.render_cpu.total),
            ("Acquire window", r.render_cpu.acquire),
            ("Graph before submit", r.render_cpu.graph),
            ("Graph submission", r.render_cpu.submit),
            ("Readback and present", r.render_cpu.present_tail),
        ] {
            row(name, v);
        }
    }
    if r.gpu.is_empty() {
        if p.gpu_requested && p.gpu_timestamp_queries == Some(false) {
            line!("Timestamp queries unavailable on this device");
        } else {
            line!("GPU pass timestamps not recorded");
        }
    }
    for (name, v) in &r.gpu {
        row(name, *v);
    }
    let mut frames: Vec<_> = t.frames.iter().skip(p.warmup).collect();
    frames.sort_unstable_by_key(|f| std::cmp::Reverse(f.interval));
    for f in frames.into_iter().take(5) {
        line!(
            "Long interval   frame {:>5}  tick {:>5}  {:>7.3} ms  steps {}  main {:.3} ms",
            f.number,
            f.tick,
            f.interval as f64 / 1000.,
            f.steps,
            f.main as f64 / 1000.
        );
    }
}
// Captures store a bounded, validated document beside each trace. Reading
// a trace by itself remains possible even when someone only shared frames.json.
fn input_at(path: &str, t: &Trace) -> Result<Option<rnkit_game_inspect::InputScript>, String> {
    let Some(report) = &t.input else {
        return Ok(None);
    };
    if let Some(reason) = &report.error {
        return Err(format!("interrupted input in {path}: {reason}"));
    }
    let doc = std::path::Path::new(path).with_file_name("input-script.json");
    if !std::fs::symlink_metadata(&doc).is_ok_and(|m| m.is_file()) {
        return Err(format!(
            "Comparing replays needs {}. Keep the original input file beside the trace.",
            doc.display()
        ));
    }
    let script = rnkit_game_inspect::InputScript::open(&doc)
        .map_err(|e| format!("{} ({e})", doc.display()))?;
    script.check_rate(report.hz).map_err(|e| e.to_string())?;
    // Short live recordings may end before the first cycle. A completed
    // measurement must agree with its input counters as well as its rate.
    if t.frames
        .last()
        .is_some_and(|f| f.tick >= u64::from(script.ticks()))
    {
        script.verify(t).map_err(|e| format!("{path} ({e})"))?;
    }
    Ok(Some(script))
}

fn matching_input(a: &str, x: &Trace, b: &str, y: &Trace) -> Result<(), String> {
    if x.input.is_some() != y.input.is_some() {
        return Err(
            "Cannot compare a replay with live input. Record both runs with the same input.".into(),
        );
    }
    if input_at(a, x)? != input_at(b, y)? {
        return Err(
            "Input scripts differ. Record both runs with the same file and tick rate.".into(),
        );
    }
    Ok(())
}

fn compare(a: &Trace, b: &Trace, x: &Summary) -> Result<Comparison, String> {
    let (p, q) = (&a.profile, &b.profile);
    let mut differences = Vec::new();
    macro_rules! check {
        ($label:expr, $now:expr, $base:expr) => {
            if $now != $base {
                differences.push(format!("{}   {:?} vs {:?}", $label, $now, $base));
            }
        };
    }
    macro_rules! fields {
        ($($field:ident),* $(,)?)=>{$(
            check!(stringify!($field),p.$field,q.$field);
        )*};
    }
    fields!(
        name,
        target_hz,
        simulation_hz,
        requested_display_hz,
        canvas_samples,
        pixels,
        scene_pixels,
        gpu_requested,
        gpu_timestamp_queries,
        adapter,
        driver,
        workload,
        present_mode,
        backend,
        os,
        arch,
        warmup,
        device_type,
        safe_area
    );
    check!("GPU samples", !a.gpu.is_empty(), !b.gpu.is_empty());
    check!(
        "render CPU",
        !a.render_cpu.is_empty(),
        !b.render_cpu.is_empty()
    );
    check!(
        "OS presentation",
        a.display.as_ref().map(|d| d.source),
        b.display.as_ref().map(|d| d.source)
    );
    check!("motion check", a.motion.is_some(), b.motion.is_some());
    check!("frames", a.frames.len(), b.frames.len());
    if !differences.is_empty() {
        let hint = if p.workload == "live" && a.frames.len() != b.frames.len() {
            "\nFor Studio, wait for both counters to reach 240 frames before saving."
        } else {
            ""
        };
        return Err(format!(
            "capture conditions differ (current vs baseline)\n  {}{hint}",
            differences.join("\n  ")
        ));
    }
    if p.startup_timeout || q.startup_timeout {
        return Err("cannot compare a capture that timed out during startup".into());
    }
    if [a.motion, b.motion]
        .into_iter()
        .flatten()
        .any(|m| !m.passed())
    {
        return Err("cannot compare captures with a failed motion check".into());
    }
    let y = b.summary();
    if x.interval.samples == 0 || x.interval.samples != y.interval.samples {
        return Err(format!(
            "Measured intervals differ ({} vs {}). Record the same number of updates without pausing or resizing midway.",
            x.interval.samples, y.interval.samples
        ));
    }
    let display_change = match (&x.display, &y.display) {
        (Some(current), Some(base)) => {
            let (new, old) = current
                .verified_hz()
                .zip(base.verified_hz())
                .ok_or("cannot compare incomplete OS presentation records")?;
            Some((new - old, Gap::between(current.interval, base.interval)))
        }
        (None, None) => None,
        _ => return Err("cannot compare different OS presentation records".into()),
    };
    Ok(Comparison {
        display_change,
        baseline: y,
    })
}

#[derive(Clone, Copy)]
struct Gap {
    p95: i128,
    p99: i128,
}

impl Gap {
    fn between(a: Stats, b: Stats) -> Self {
        Self {
            p95: i128::from(a.p95) - i128::from(b.p95),
            p99: i128::from(a.p99) - i128::from(b.p99),
        }
    }

    fn json(self) -> Result<Value, String> {
        // Never panic on an out-of-range difference in a supplied trace.
        serde_json::to_value(std::collections::BTreeMap::from([
            ("p95_us", self.p95),
            ("p99_us", self.p99),
        ]))
        .map_err(|err| err.to_string())
    }
}

struct Comparison {
    baseline: Summary,
    display_change: Option<(f64, Gap)>,
}

impl Comparison {
    fn rows(&self, x: &Summary) -> [(&'static str, &'static str, Gap); 4] {
        let y = &self.baseline;
        [
            ("Loop", "interval", Gap::between(x.interval, y.interval)),
            ("Main", "main", Gap::between(x.main, y.main)),
            (
                "Simulation",
                "simulation",
                Gap::between(x.simulation, y.simulation),
            ),
            (
                "Prepare view",
                "presentation",
                Gap::between(x.presentation, y.presentation),
            ),
        ]
    }

    fn print(&self, x: &Summary) {
        if let Some((hz, g)) = self.display_change {
            line!(
                "Display   change {hz:+.2} frames/s   p95 {:+.3} ms   p99 {:+.3} ms",
                g.p95 as f64 / 1000.,
                g.p99 as f64 / 1000.
            );
        }
        for (name, _, g) in self.rows(x) {
            line!(
                "{name:<15} p95 change {:+.3} ms   p99 change {:+.3} ms",
                g.p95 as f64 / 1000.,
                g.p99 as f64 / 1000.
            );
        }
    }

    fn json(&self, x: &Summary, base: &Trace) -> Result<Value, String> {
        let mut change = json!({
            "updates_per_second": x.hz - self.baseline.hz,
            "ticks_per_second": x.tick_hz - self.baseline.tick_hz,
            "display": null,
        });
        if let Some((hz, g)) = self.display_change {
            change["display"] = g.json()?;
            change["display"]["frames_per_second"] = json!(hz);
        }
        for (_, key, g) in self.rows(x) {
            change[key] = g.json()?;
        }
        let summary = serde_json::to_value(&self.baseline).map_err(|e| e.to_string())?;
        Ok(json!({
            "baseline_id": base.profile.capture_id,
            "baseline_motion": base.motion,
            "baseline_input": base.input,
            "baseline": summary,
            "change": change,
        }))
    }
}
fn run() -> Result<bool, String> {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        return Err(USAGE.into());
    };
    if matches!(path.as_str(), "-h" | "--help") {
        line!("{USAGE}");
        return Ok(true);
    }
    let mut baseline = None;
    let mut verify_motion = false;
    let mut limit: Option<u64> = None;
    let mut min_present: Option<f64> = None;
    let mut max_present: Option<u64> = None;
    let mut format = "table";
    while let Some(key) = args.next() {
        match key.as_str() {
            "--min-present-fps" => {
                min_present = Some(
                    args.next()
                        .ok_or(USAGE)?
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite() && *v > 0.)
                        .ok_or(USAGE)?,
                )
            }
            "--max-present-p95-us" => {
                max_present = Some(
                    args.next()
                        .ok_or(USAGE)?
                        .parse::<u64>()
                        .ok()
                        .filter(|v| *v > 0)
                        .ok_or(USAGE)?,
                )
            }
            "--compare" if baseline.is_none() => baseline = Some(args.next().ok_or(USAGE)?),
            "--verify-motion" => verify_motion = true,
            "--max-p95-us" => limit = Some(args.next().ok_or(USAGE)?.parse().map_err(|_| USAGE)?),
            "--json" if format == "table" => format = "json",
            "--csv" if format == "table" => format = "csv",
            _ => return Err(USAGE.into()),
        }
    }
    if baseline.is_some() && format == "csv" {
        return Err("use --compare with the table or JSON format".into());
    }
    let open = |p: &str| Trace::open(p).map_err(|e| format!("{p} ({e})"));
    let trace = open(&path)?;
    let baseline = baseline
        .as_deref()
        .map(|b| {
            let base = open(b)?;
            matching_input(&path, &trace, b, &base)?;
            Ok::<_, String>(base)
        })
        .transpose()?;
    let r = trace.summary();
    if r.interval.samples == 0 {
        return Err("no measured intervals after warmup".into());
    }
    match format {
        "json" => {
            let mut result = serde_json::to_value(&r).map_err(|e| e.to_string())?;
            if let Some(motion) = trace.motion {
                result["motion"] = json!(motion);
            }
            if let Some(input) = &trace.input {
                result["input"] = json!(input);
            }
            if let Some(base) = &baseline {
                result["comparison"] = compare(&trace, base, &r)?.json(&r, base)?;
            }
            line!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
        }
        "csv" => {
            line!(
                "frame,tick,interval_us,main_us,simulation_us,presentation_us,steps,dropped_us,sample_to_tick_us,display_state,display_ns"
            );
            for (number, f) in trace.frames.iter().enumerate() {
                let (state, timestamp) =
                    match trace.display.as_ref().and_then(|d| d.frames.get(number)) {
                        Some(DisplayFrame::Presented(at)) => ("presented", at.to_string()),
                        Some(DisplayFrame::Skipped) => ("skipped", String::new()),
                        Some(DisplayFrame::Pending) => ("pending", String::new()),
                        Some(DisplayFrame::Unavailable) => ("unavailable", String::new()),
                        None => ("unmeasured", String::new()),
                    };
                line!(
                    "{},{},{},{},{},{},{},{},{},{state},{timestamp}",
                    f.number,
                    f.tick,
                    f.interval,
                    f.main,
                    f.simulation,
                    f.presentation,
                    f.steps,
                    f.dropped,
                    f.input_to_tick.map(|v| v.to_string()).unwrap_or_default()
                );
            }
        }
        _ => {
            report(&trace, &r);
            if let Some(base) = &baseline {
                compare(&trace, base, &r)?.print(&r);
            }
        }
    }
    if verify_motion && !trace.motion.is_some_and(|check| check.passed()) {
        eprintln!(
            "window motion missing or unconfirmed. Record a moving scene with --verify-motion"
        );
        return Ok(false);
    }
    if min_present.is_some() || max_present.is_some() {
        let Some((display, rate)) = r
            .display
            .as_ref()
            .and_then(|d| d.verified_hz().map(|rate| (d, rate)))
        else {
            return Err("OS presentation times missing or incomplete".into());
        };
        if min_present.is_some_and(|min| rate < min)
            || max_present.is_some_and(|max| display.interval.p95 > max)
        {
            eprintln!(
                "OS presentation   {rate:.3} frames/s   p95 {} us",
                display.interval.p95
            );
            return Ok(false);
        }
    }
    if let Some(limit) = limit
        && r.interval.p95 > limit
    {
        eprintln!(
            "Main update interval p95 {} us exceeds the limit of {limit} us",
            r.interval.p95
        );
        return Ok(false);
    }
    Ok(true)
}
fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("capture checks failed");
            ExitCode::from(2)
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_game_inspect::{Frame, MotionCheck, Profile};

    #[test]
    fn comparisons_require_the_same_input_and_missing_files_do_not_become_live_input() {
        let live = sample(8333);
        let mut replay = sample(8333);
        replay.input = Some(rnkit_game_inspect::InputReport {
            hz: 120,
            ..Default::default()
        });
        assert!(matching_input("a", &live, "b", &live).is_ok());
        assert!(
            matching_input("a", &live, "b", &replay)
                .unwrap_err()
                .contains("live input")
        );
        assert!(
            matching_input("missing/a", &replay, "missing/b", &replay)
                .unwrap_err()
                .contains("input-script.json")
        );
    }

    fn sample(interval: u64) -> Trace {
        let mut trace = Trace::new(
            Profile {
                pixels: [16, 16],
                target_hz: 60,
                warmup: 1,
                ..Default::default()
            },
            3,
        );
        for number in 0..3 {
            trace.record(Frame {
                number,
                interval,
                steps: 1,
                ..Default::default()
            });
        }
        trace
    }

    #[test]
    fn changes_are_signed_in_microseconds_and_do_not_imply_display_events() {
        let current = sample(16_000);
        let baseline = sample(24_000);
        let stats = current.summary();
        let result = compare(&current, &baseline, &stats)
            .unwrap()
            .json(&stats, &baseline)
            .unwrap();
        assert_eq!(result["baseline"]["interval"]["p95"], 24_000);
        assert_eq!(result["change"]["interval"]["p95_us"], -8_000);
        assert!(result["change"]["updates_per_second"].as_f64().unwrap() > 0.);
        assert!(result["change"]["display"].is_null());
    }

    #[test]
    fn compare_explains_each_changed_setting() {
        let mut a = sample(16_000);
        a.profile.workload = "live".into();
        let mut b = a.clone();
        b.profile.target_hz = 120;
        b.profile.pixels = [64, 32];
        b.frames.pop();
        let error = compare(&a, &b, &a.summary()).err().unwrap();
        for field in ["target_hz", "pixels", "frames", "240"] {
            assert!(error.contains(field), "{error}");
        }
    }

    #[test]
    fn compare_rejects_failed_motion_and_mismatched_conditions() {
        let mut a = sample(16_000);
        let mut b = sample(24_000);
        let stats = a.summary();
        a.motion = Some(MotionCheck::Compared {
            frames: 2,
            samples: 256,
            changed: 100,
        });
        assert!(compare(&a, &b, &stats).is_err());
        b.motion = Some(MotionCheck::Uniform);
        assert!(compare(&a, &b, &stats).is_err());
        b.motion = a.motion;
        assert!(compare(&a, &b, &stats).is_ok());
        b.profile.startup_timeout = true;
        assert!(compare(&a, &b, &stats).is_err());
        b.profile.startup_timeout = false;
        b.frames[2].interval = 0;
        assert!(compare(&a, &b, &stats).is_err());
    }
}
