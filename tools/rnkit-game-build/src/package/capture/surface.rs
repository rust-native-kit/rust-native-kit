//! Android compositor samples are NOT indexed by simulation or renderer
//! frame. Keep them outside DisplayTrace and all presentation budgets.
use serde::Serialize;

#[derive(Debug, Serialize)]
pub(super) struct LayerSample {
    source: &'static str,
    scope: &'static str,
    pub(super) refresh_period_ns: u64,
    pub(super) offsets_ns: Vec<u64>,
    pub(super) hz: f64,
    pub(super) p50_ns: u64,
    pub(super) p95_ns: u64,
    unresolved_tail: usize,
}

/// Only issue commands for a known, unambiguous QA NativeActivity. Never
/// send a display name, other process name or untrusted shell text to adb.
pub(super) fn observe(
    package: &str,
    mut query: impl FnMut(&[&str]) -> Option<String>,
) -> Option<LayerSample> {
    if !package.ends_with(".qa")
        || !package
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'.' | b'_'))
    {
        return None;
    }
    let activity = format!("{package}/android.app.NativeActivity");
    let list = query(&["--list", "|", "grep", "-F", &activity])?;
    let layer = find_layer(&activity, &list)?;
    let samples = query(&["--latency", layer])?;
    parse(&samples)
}

fn find_layer<'a>(activity: &str, list: &'a str) -> Option<&'a str> {
    let mut matched = None;
    for line in list.lines() {
        let line = line.trim();
        let candidate = if let Some(state) = line.strip_prefix("RequestedLayerState{") {
            state.strip_suffix('}')?.split_ascii_whitespace().next()?
        } else {
            line
        };
        let Some(suffix) = candidate.strip_prefix(activity) else {
            continue;
        };
        if !suffix.is_empty() {
            let Some(id) = suffix.strip_prefix('#') else {
                continue;
            };
            // Reconstructing a substring from a near match can target a
            // different layer. Only a numeric SurfaceFlinger id is valid.
            id.parse::<u64>().ok()?;
            if !id.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
        }
        if matched.replace(candidate).is_some() {
            return None;
        }
    }
    matched
}

// FrameTracker::dumpStats reports requested, actual and ready timestamps
// in nanoseconds. The first line is the display period, not a game frame.
// https://android.googlesource.com/platform/frameworks/native/+/refs/heads/main/services/surfaceflinger/FrameTracker.cpp
fn parse(data: &str) -> Option<LayerSample> {
    const PENDING: u64 = i64::MAX as u64;
    let mut lines = data.lines().map(str::trim).filter(|s| !s.is_empty());
    let refresh_period_ns = lines.next()?.parse::<u64>().ok()?;
    if !(1..PENDING).contains(&refresh_period_ns) {
        return None;
    }
    let mut times = Vec::new();
    let mut unresolved_tail = 0;
    for (index, line) in lines.enumerate() {
        if index >= 256 {
            return None;
        }
        let mut row = line.split_ascii_whitespace();
        let requested = row.next()?.parse::<u64>().ok()?;
        let actual = row.next()?.parse::<u64>().ok()?;
        let ready = row.next()?.parse::<u64>().ok()?;
        if row.next().is_some() || actual > PENDING {
            return None;
        }
        if times.is_empty() && [requested, actual, ready] == [0; 3] {
            continue;
        }
        if actual == PENDING || actual == 0 {
            unresolved_tail += 1;
            continue;
        }
        if unresolved_tail != 0 || times.last().is_some_and(|v| *v >= actual) {
            // Do not bridge gaps or sort out-of-order timestamps into a
            // misleadingly smooth cadence.
            return None;
        }
        times.push(actual);
    }
    if times.len() < 2 {
        return None;
    }
    let first = times[0];
    for t in &mut times {
        *t -= first;
    }
    from_offsets(refresh_period_ns, times, unresolved_tail)
}

pub(super) fn from_offsets(
    refresh_period_ns: u64,
    times: Vec<u64>,
    unresolved_tail: usize,
) -> Option<LayerSample> {
    if !(1..i64::MAX as u64).contains(&refresh_period_ns)
        || times.len() < 2
        || times.len().saturating_add(unresolved_tail) > 256
        || times[0] != 0
        || *times.last()? >= i64::MAX as u64
        || times.windows(2).any(|pair| pair[1] <= pair[0])
    {
        return None;
    }
    let mut gaps = times.windows(2).map(|t| t[1] - t[0]).collect::<Vec<_>>();
    gaps.sort_unstable();
    let percentile = |p: usize| gaps[(gaps.len() * p).div_ceil(100) - 1];
    Some(LayerSample {
        source: "android_surface_flinger",
        scope: "rolling_layer_sample_after_capture",
        refresh_period_ns,
        hz: gaps.len() as f64 * 1e9 / *times.last()? as f64,
        p50_ns: percentile(50),
        p95_ns: percentile(95),
        offsets_ns: times,
        unresolved_tail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const ACTIVITY: &str = "dev.example.g.qa/android.app.NativeActivity";

    #[test]
    fn only_an_exact_unique_game_layer_is_eligible() {
        let name = format!("{ACTIVITY}#236");
        let list = format!(
            "RequestedLayerState{{ActivityRecordInputSink {name} parentId=1}}\n\
             RequestedLayerState{{{name} parentId=235}}\n\
             RequestedLayerState{{Surface(name={name})}}\n{ACTIVITY}Extra"
        );
        assert_eq!(find_layer(ACTIVITY, &list), Some(name.as_str()));
        assert_eq!(find_layer(ACTIVITY, ACTIVITY), Some(ACTIVITY));
        assert!(find_layer(ACTIVITY, &format!("{list}\n{ACTIVITY}#237")).is_none());
        assert!(find_layer(ACTIVITY, &format!("{ACTIVITY}#22;suffix")).is_none());
        assert!(observe("dev.game", |_| panic!("not a QA package")).is_none());
        assert!(observe("dev.a/b.qa", |_| panic!("not a package")).is_none());
    }

    #[test]
    fn layer_intervals_are_observations_not_refresh_requests() {
        let s = parse("16666666\n0 0 0\n42 100000000 89\n43 120000000 90\n44 150000000 93\n45 9223372036854775807 94\n").unwrap();
        assert_eq!(s.hz, 40.);
        assert_eq!(s.p50_ns, 20_000_000);
        assert_eq!(s.p95_ns, 30_000_000);
        assert_eq!(s.offsets_ns, [0, 20_000_000, 50_000_000]);
        assert_eq!(s.unresolved_tail, 1);
        for bad in [
            "0\n0 12 0\n0 19 0",
            "Permission denied",
            "1\n0 2 0",
            "1\n0 5 0\n0 4 0",
            "1\n0 5 0\n0 5 0",
            "1\n0 2 0\n0 0 0\n0 9 0",
            "1\n0 2 0\n0 3 0 x",
        ] {
            assert!(parse(bad).is_none());
        }
    }
}
