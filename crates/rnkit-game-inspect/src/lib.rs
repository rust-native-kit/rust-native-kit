//! Portable frame traces. Durations are integer microseconds. Capture costs
//! are bounded and sorting/serialization occurs outside of the timed loop.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufReader, BufWriter, Read, Write},
    path::Path,
};
mod display;
mod live;
mod motion;
mod recording;
pub use recording::{RecordedControls, RecordedDevice, RecordedViewport};
mod script;
mod timeline;
pub use display::{DisplayCadence, DisplayFrame, DisplayStats, DisplayTrace, PresentationSource};
pub use live::{Counters, FrameWindow};
pub use motion::MotionCheck;
pub use script::{InputReport, InputScript, InputStep, PointerPhase, RecordingSize, ScriptPointer};
pub use timeline::{TimelineFrame, TimelineStats};
pub const MAX_SAMPLES: usize = 120_000;

/// A bounded, one-run configuration shared by the launcher and verification
/// build. The ID is used only to reject stale results. It is never a path.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CaptureRequest {
    pub id: String,
    pub frames: usize,
    pub warmup: usize,
    pub render_timing: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gpu_passes: bool,
    pub target_hz: Option<u32>,
}
impl CaptureRequest {
    pub const MAX_BYTES: usize = 512;
    /// Decode an optional post-capture check without adding a required field
    /// to existing Rust request literals. Legacy requests remain unchanged.
    pub fn parse_with_motion(bytes: &[u8]) -> Option<(Self, bool)> {
        if bytes.len() > Self::MAX_BYTES {
            return None;
        }
        let mut data = rnkit_game_save::unique_json(bytes).ok()?;
        let motion = match data.as_object_mut()?.remove("verify_motion") {
            None => false,
            Some(value) => value.as_bool()?,
        };
        Some((Self::parse(&serde_json::to_vec(&data).ok()?)?, motion))
    }

    pub fn encode_with_motion(&self, verify_motion: bool) -> serde_json::Result<String> {
        if !verify_motion {
            return serde_json::to_string(self);
        }
        let mut data = serde_json::to_value(self)?;
        data["verify_motion"] = true.into();
        serde_json::to_string(&data)
    }
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > Self::MAX_BYTES {
            return None;
        }
        let x: Self = serde_json::from_slice(bytes).ok()?;
        ((1..=64).contains(&x.id.len())
            && x.id.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-')
            && (2..=MAX_SAMPLES).contains(&x.frames)
            && x.warmup > 0
            && x.warmup < x.frames
            && x.target_hz.is_none_or(|hz| (1..=1000).contains(&hz)))
        .then_some(x)
    }

    pub fn verify(&self, data: &Trace, platform: &str) -> io::Result<()> {
        let p = &data.profile;
        let bad = |why| io::Error::new(io::ErrorKind::InvalidData, why);
        if p.capture_id.as_deref() != Some(&self.id) {
            return Err(bad("trace belongs to a different capture"));
        }
        if p.os != platform {
            return Err(bad("unexpected platform in trace"));
        }
        if p.warmup != self.warmup || data.frames.len() != self.frames || !data.full() {
            return Err(bad("incomplete capture or incorrect warmup"));
        }
        if self.target_hz.is_some_and(|hz| hz != p.target_hz) || p.target_hz == 0 {
            return Err(bad("wrong target frequency in trace"));
        }
        if p.workload != "full" || p.pixels.contains(&0) {
            return Err(bad("expected a full scene and a valid viewport"));
        }
        if data
            .frames
            .iter()
            .enumerate()
            .any(|(i, f)| i as u64 != f.number || i >= p.warmup && f.interval == 0)
        {
            return Err(bad("missing or unordered frame intervals"));
        }
        if self.gpu_passes != p.gpu_requested {
            return Err(bad("GPU diagnostics setting differs from request"));
        }
        if self.render_timing && data.render_cpu.len() <= self.warmup {
            return Err(bad("render timing requested but no render samples arrived"));
        }
        Ok(())
    }
}

#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Frame {
    pub number: u64,
    pub tick: u64,
    pub interval: u64,
    pub main: u64,
    pub simulation: u64,
    pub presentation: u64,
    pub steps: u32,
    pub dropped: u64,
    pub input_to_tick: Option<u64>,
}
/// Host-side render schedule spans. GPU execution can overlap these spans
/// and several render frames can be in flight at once. No frame join is
/// implied between these records and the main thread's fixed updates.
#[derive(Default, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RenderFrame {
    pub total: u64,
    pub acquire: u64,
    pub graph: u64,
    pub submit: u64,
    pub present_tail: u64,
}
#[derive(Default, Clone, Copy, Debug, Serialize)]
pub struct RenderStats {
    pub total: Stats,
    pub acquire: Stats,
    pub graph: Stats,
    pub submit: Stats,
    pub present_tail: Stats,
}
impl RenderStats {
    pub fn new(s: &[RenderFrame]) -> Self {
        Self {
            total: Stats::new(s.iter().map(|x| x.total)),
            acquire: Stats::new(s.iter().map(|x| x.acquire)),
            graph: Stats::new(s.iter().map(|x| x.graph)),
            submit: Stats::new(s.iter().map(|x| x.submit)),
            present_tail: Stats::new(s.iter().map(|x| x.present_tail)),
        }
    }
}
/// A point sample supplied by the platform. Thermal labels are OS-specific.
/// Missing data says nothing about temperature or low power mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerConditions {
    pub thermal: Option<String>,
    pub low_power_mode: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_at_start: Option<PowerConditions>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_at_end: Option<PowerConditions>,
    /// Measured frames while no window could be seen. A system may then show
    /// fewer frames than the game could. Missing if the system does not tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_frames: Option<usize>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gpu_requested: bool,
    /// Whether the active render device enables timestamp queries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_timestamp_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_id: Option<String>,
    pub name: String,
    /// Requested frame budget used by the profiler.
    pub target_hz: u32,
    #[serde(default)]
    pub simulation_hz: Option<u32>,
    #[serde(default)]
    pub requested_display_hz: Option<u32>,
    #[serde(default)]
    pub canvas_samples: Option<u32>,
    pub pixels: [u32; 2],
    /// Last logical margins, in left/top/right/bottom order.
    #[serde(default)]
    pub safe_area: [f32; 4],
    #[serde(default)]
    pub gameplay_start: Option<u64>,
    #[serde(default)]
    pub scene_pixels: Option<[u32; 2]>,
    pub warmup: usize,
    pub first_update: u64,
    #[serde(default)]
    pub first_render: Option<u64>,
    #[serde(default)]
    pub loading_submitted: Option<u64>,
    #[serde(default)]
    pub pipelines_ready: Option<u64>,
    #[serde(default)]
    pub startup_timeout: bool,
    #[serde(default)]
    pub driver: String,
    #[serde(default)]
    pub device_type: String,
    #[serde(default)]
    pub workload: String,
    #[serde(default)]
    pub present_mode: String,
    pub adapter: String,
    pub backend: String,
    pub os: String,
    pub arch: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trace {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Counters::is_empty")]
    pub counters: Counters,
    pub profile: Profile,
    pub frames: Vec<Frame>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub render_cpu: Vec<RenderFrame>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<DisplayTrace>,
    /// Processor, graphics and display on one clock, frame by frame.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timeline: Vec<TimelineFrame>,
    /// Optional post-capture primary-window check. No pixel data is stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<MotionCheck>,
    /// Development-only fixed-tick input, when explicitly requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<InputReport>,
    /// Independent GPU durations by pass. Timings may arrive several frames
    /// later and nested passes overlap. Do not sum these into a frame time.
    pub gpu: BTreeMap<String, Vec<u64>>,
    limit: usize,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub samples: usize,
    pub mean: f64,
    pub p50: u64,
    pub p95: u64,
    pub p99: u64,
    pub max: u64,
}
impl Stats {
    pub fn new(values: impl IntoIterator<Item = u64>) -> Self {
        let mut data: Vec<_> = values.into_iter().collect();
        let n = data.len();
        if n == 0 {
            return Self::default();
        }
        data.sort_unstable();
        let rank = |p: usize| data[(p * n).div_ceil(100) - 1];
        Self {
            samples: n,
            mean: data.iter().map(|&v| v as f64).sum::<f64>() / n as f64,
            p50: rank(50),
            p95: rank(95),
            p99: rank(99),
            max: data[n - 1],
        }
    }
}
#[derive(Debug, Serialize)]
pub struct Summary {
    #[serde(skip_serializing_if = "Counters::is_empty")]
    pub counters: Counters,
    /// Actual main-loop cadence and simulated steps per second of elapsed time.
    pub hz: f64,
    pub tick_hz: f64,
    pub interval: Stats,
    /// Last in the preceding main update to First in the current one. Can
    /// include rendering, presentation, synchronization, OS work or sleep.
    pub between_updates: Stats,
    /// Intervals above the target period, rounded up to whole microseconds.
    pub over_budget: usize,
    pub main: Stats,
    pub simulation: Stats,
    pub presentation: Stats,
    pub input_to_tick: Stats,
    pub late: usize,
    pub stalls: usize,
    pub dropped_us: u128,
    pub render_cpu: RenderStats,
    pub display: Option<DisplayStats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeline: Option<TimelineStats>,
    pub gpu: BTreeMap<String, Stats>,
}

impl Trace {
    pub fn new(profile: Profile, frames: usize) -> Self {
        let limit = frames.clamp(1, MAX_SAMPLES);
        Self {
            version: 1,
            counters: Counters::default(),
            profile,
            frames: Vec::with_capacity(limit),
            render_cpu: Vec::new(),
            display: None,
            timeline: Vec::new(),
            motion: None,
            input: None,
            gpu: BTreeMap::new(),
            limit,
        }
    }
    pub fn full(&self) -> bool {
        self.frames.len() >= self.limit
    }
    pub fn record(&mut self, frame: Frame) {
        if !self.full() {
            self.frames.push(frame);
        }
    }
    pub fn gpu_pass(&mut self, name: &str, us: u64) {
        if let Some(v) = self.gpu.get_mut(name) {
            if v.len() < self.limit {
                v.push(us);
            }
        } else if self.gpu.len() < 64 && name.len() <= 256 {
            let mut samples = Vec::with_capacity(self.limit.min(2048));
            samples.push(us);
            self.gpu.insert(name.to_owned(), samples);
        }
    }
    pub fn summary(&self) -> Summary {
        let frames = &self.frames[self.profile.warmup.min(self.frames.len())..];
        let interval = Stats::new(frames.iter().map(|f| f.interval).filter(|&t| t > 0));
        let hz = self.profile.target_hz.max(1) as u128;
        let between_updates = Stats::new(
            self.frames
                .windows(2)
                .skip(self.profile.warmup.saturating_sub(1))
                .filter(|w| w[1].number == w[0].number.saturating_add(1) && w[1].interval > 0)
                .map(|w| w[1].interval.saturating_sub(w[0].main)),
        );
        let steps: u128 = frames
            .iter()
            .filter(|f| f.interval > 0)
            .map(|f| f.steps as u128)
            .sum();
        let late = |threshold| {
            frames
                .iter()
                .filter(|f| f.interval as u128 * hz > threshold)
                .count()
        };
        Summary {
            counters: self.counters.clone(),
            hz: if interval.mean > 0. {
                1e6 / interval.mean
            } else {
                0.
            },
            tick_hz: if interval.mean > 0. {
                steps as f64 * 1e6 / (interval.mean * interval.samples as f64)
            } else {
                0.
            },
            between_updates,
            over_budget: frames
                .iter()
                .filter(|f| f.interval as u128 > 1_000_000u128.div_ceil(hz))
                .count(),
            interval,
            main: Stats::new(frames.iter().map(|f| f.main)),
            simulation: Stats::new(frames.iter().filter(|f| f.steps > 0).map(|f| f.simulation)),
            presentation: Stats::new(frames.iter().map(|f| f.presentation)),
            input_to_tick: Stats::new(frames.iter().filter_map(|f| f.input_to_tick)),
            late: late(1_500_000),
            stalls: late(2_000_000),
            dropped_us: frames.iter().map(|f| f.dropped as u128).sum(),
            display: self
                .display
                .as_ref()
                .map(|d| d.summary_with_target(self.profile.warmup, self.profile.target_hz)),
            render_cpu: RenderStats::new(
                &self.render_cpu[self.profile.warmup.min(self.render_cpu.len())..],
            ),
            timeline: (!self.timeline.is_empty()).then(|| TimelineStats::new(&self.timeline)),
            gpu: self
                .gpu
                .iter()
                .map(|(name, values)| (name.clone(), Stats::new(values.iter().copied())))
                .collect(),
        }
    }

    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        // Collectors poll from another process and must never observe a
        // partially serialized JSON document. Stream to avoid a second trace.
        rnkit_game_save::atomic_write_with(
            path,
            |file| {
                let mut out = BufWriter::new(file);
                serde_json::to_writer(&mut out, self)?;
                out.flush()
            },
            |file| {
                if file.metadata()?.len() > 96 * 1024 * 1024 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "trace exceeds reader limit",
                    ));
                }
                Ok(())
            },
        )
    }
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        const LIMIT: u64 = 96 * 1024 * 1024;
        let stream = File::open(path)?;
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported or oversized RNKit frame trace",
            )
        };
        if stream.metadata()?.len() > LIMIT {
            return Err(invalid());
        }
        let data: Self = serde_json::from_reader(BufReader::new(stream.take(LIMIT)))?;
        if data.version != 1
            || !data.counters.valid()
            || data.limit > MAX_SAMPLES
            || data.frames.len() > data.limit
            || data.render_cpu.len() > data.limit
            || data
                .motion
                .is_some_and(|check| !check.valid_for(data.profile.pixels))
            || data
                .display
                .as_ref()
                .is_some_and(|d| d.frames.len() != data.frames.len())
            || data.timeline.len() > data.frames.len()
            || !timeline::valid(&data.timeline)
            || data.gpu.len() > 64
            || data
                .gpu
                .iter()
                .any(|(k, v)| k.len() > 256 || v.len() > MAX_SAMPLES)
        {
            return Err(invalid());
        }
        Ok(data)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn align_the_preceding_main_update_with_the_current_interval() {
        let mut trace = Trace::new(
            Profile {
                target_hz: 120,
                warmup: 1,
                ..Default::default()
            },
            8,
        );
        for (n, (interval, main, steps)) in [(0, 2000, 3), (8334, 7000, 1), (16666, 500, 2)]
            .into_iter()
            .enumerate()
        {
            trace.record(Frame {
                number: n as u64,
                interval,
                main,
                steps,
                ..Default::default()
            });
        }
        let s = trace.summary();
        assert_eq!(s.between_updates, Stats::new([6334, 9666]));
        assert_eq!((s.hz, s.tick_hz, s.over_budget), (80., 120., 1));
        trace.profile.warmup = 8;
        assert_eq!(trace.summary().tick_hz, 0.);
        assert_eq!(trace.summary().between_updates.samples, 0);
    }
    #[test]
    fn warmup_stalls_and_optional_measurements() {
        let mut trace = Trace::new(
            Profile {
                target_hz: 60,
                warmup: 1,
                ..Default::default()
            },
            101,
        );
        for n in 0..161 {
            trace.record(Frame {
                number: n,
                interval: match n {
                    0 => 100000,
                    99 => 29000,
                    100 => 52000,
                    _ => 16000,
                },
                steps: (n % 2) as u32,
                input_to_tick: (n == 3).then_some(45),
                ..Default::default()
            });
        }
        trace.gpu_pass("opaque", 321);
        let summary = trace.summary();
        assert!(trace.full());
        assert_eq!(summary.interval.samples, 100);
        assert_eq!(summary.interval.p99, 29000);
        assert_eq!(summary.simulation.samples, 50);
        assert_eq!((summary.late, summary.stalls), (2, 1));
        assert_eq!(summary.input_to_tick.mean, 45.);
        assert_eq!(summary.gpu["opaque"].p50, 321);
    }
}

#[cfg(test)]
mod protocol {
    use super::*;
    fn request() -> CaptureRequest {
        CaptureRequest {
            id: "local-001".into(),
            frames: 3,
            warmup: 1,
            render_timing: false,
            gpu_passes: false,
            target_hz: Some(60),
        }
    }
    #[test]
    fn optional_gpu_collection_preserves_legacy_requests_and_checks_the_acknowledgement() {
        let mut wanted = request();
        let legacy = serde_json::to_string(&wanted).unwrap();
        assert!(!legacy.contains("gpu_passes"));
        assert!(!CaptureRequest::parse(legacy.as_bytes()).unwrap().gpu_passes);
        wanted.gpu_passes = true;
        assert!(
            CaptureRequest::parse(&serde_json::to_vec(&wanted).unwrap())
                .unwrap()
                .gpu_passes
        );
        let mut trace = Trace::new(
            Profile {
                warmup: 1,
                target_hz: 60,
                capture_id: Some(wanted.id.clone()),
                pixels: [100, 100],
                workload: "full".into(),
                os: "ios".into(),
                ..Default::default()
            },
            3,
        );
        for number in 0..3 {
            trace.record(Frame {
                number,
                interval: 16_667,
                ..Default::default()
            });
        }
        assert!(wanted.verify(&trace, "ios").is_err());
        trace.profile.gpu_requested = true;
        trace.profile.gpu_timestamp_queries = Some(false);
        wanted.verify(&trace, "ios").unwrap();
        assert!(trace.summary().gpu.is_empty());
    }
    #[test]
    fn rejects_stale_partial_and_inconsistent_records() {
        let request = request();
        let profile = Profile {
            os: "android".into(),
            capture_id: Some(request.id.clone()),
            target_hz: 60,
            warmup: 1,
            pixels: [384, 720],
            workload: "full".into(),
            ..Default::default()
        };
        let mut trace = Trace::new(profile, 3);
        for number in 0..2 {
            trace.record(Frame {
                number,
                interval: 16_667,
                ..Default::default()
            });
        }
        assert!(request.verify(&trace, "android").is_err());
        trace.record(Frame {
            number: 2,
            interval: 16_667,
            ..Default::default()
        });
        request.verify(&trace, "android").unwrap();
        assert!(request.verify(&trace, "ios").is_err());
        assert!(
            CaptureRequest {
                id: "local-002".into(),
                ..request.clone()
            }
            .verify(&trace, "android")
            .is_err()
        );
        trace.frames[2].number = 4;
        assert!(request.verify(&trace, "android").is_err());
        trace.frames[2].number = 2;
        trace.profile.workload = "clear-2d".into();
        assert!(request.verify(&trace, "android").is_err());
    }
    #[test]
    fn request_size_and_numeric_limits_apply_before_allocation() {
        let valid = request();
        let decode = |r| CaptureRequest::parse(&serde_json::to_vec(&r).unwrap());
        assert_eq!(decode(valid.clone()), Some(valid.clone()));
        for invalid in [
            CaptureRequest {
                frames: MAX_SAMPLES + 1,
                ..valid.clone()
            },
            CaptureRequest {
                id: "../abc".into(),
                ..valid.clone()
            },
            CaptureRequest {
                warmup: 3,
                ..valid.clone()
            },
            CaptureRequest {
                target_hz: Some(0),
                ..valid.clone()
            },
            CaptureRequest { warmup: 0, ..valid },
        ] {
            assert!(decode(invalid).is_none());
        }
        assert!(CaptureRequest::parse(&[b' '; 513]).is_none());
    }
}
