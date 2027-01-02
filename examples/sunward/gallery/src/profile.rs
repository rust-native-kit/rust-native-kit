//! Opt-in measurement only. Captures and disk writes are outside the samples.
use super::{Board, Studio};
use bevy::{
    animation::{RepeatAnimation, graph::AnimationNodeType},
    app::AnimationSystems,
    diagnostic::DiagnosticsStore,
    ecs::system::SystemParam,
    prelude::*,
    render::{
        diagnostic::RenderDiagnosticsPlugin,
        renderer::RenderAdapterInfo,
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{PrimaryWindow, RequestRedraw},
};
use rnkit_game::{Frames, Session};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufWriter, Write},
    path::PathBuf,
    time::Instant,
};

// This is the rate of app frames over the entire sample, including stalls.
// The reciprocal of the median interval would hide those stalls.
fn pacing(row: &mut serde_json::Value, intervals: &[u32]) {
    let total = intervals.iter().map(|&us| u64::from(us)).sum::<u64>();
    row["frame_time_sum_us"] = json!(total);
    row["mean_fps"] =
        json!((total != 0).then(|| intervals.len() as f64 * 1_000_000. / total as f64));
    row["max_frame_ms"] =
        json!(f64::from(intervals.iter().copied().max().unwrap_or_default()) / 1_000.);
    row["over_25ms"] = json!(intervals.iter().filter(|&&us| us > 25_000).count());
}

const TRACE_HEADER: &str = "run,frame,interval_us,main_schedule_us";

/// Write after the sampling window. A run is a one-based row in report.json.
fn trace_round(out: &mut impl Write, run: usize, intervals: &[u32], cpu: &[u32]) -> io::Result<()> {
    if intervals.len() != cpu.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unpaired frame timings",
        ));
    }
    for (i, (interval, schedule)) in intervals.iter().zip(cpu).enumerate() {
        let frame = WARMUP as usize + 1 + i;
        writeln!(out, "{run},{frame},{interval},{schedule}")?;
    }
    out.flush()
}

#[derive(Default)]
struct Distribution {
    intervals: Vec<u32>,
    schedule: Vec<u32>,
}
impl Distribution {
    fn summary(&mut self) -> serde_json::Value {
        self.intervals.sort_unstable();
        self.schedule.sort_unstable();
        let percentiles = |sorted: &[u32]| {
            [50, 95, 99].map(|p| {
                sorted
                    .get((p * sorted.len()).div_ceil(100).saturating_sub(1))
                    .copied()
                    .unwrap_or_default() as f64
                    / 1000.
            })
        };
        let intervals = &self.intervals;
        let over = |hz: u64| {
            intervals
                .iter()
                .filter(|&&us| u64::from(us) * hz > 1_000_000)
                .count()
        };
        let mut row = json!({
            "samples":intervals.len(),
            "frame_ms_p50_p95_p99":percentiles(intervals),
            "main_schedule_ms_p50_p95_p99":percentiles(&self.schedule),
            "over_60hz":over(60),
            "over_30hz":over(30)
        });
        pacing(&mut row, intervals);
        row
    }
}

const WARMUP: u32 = 60;

#[derive(Resource)]
pub(super) struct Capture {
    out: PathBuf,
    trace: BufWriter<fs::File>,
    frame: u32,
    rounds: u32,
    start: Instant,
    intervals: Frames,
    cpu: Frames,
    results: Vec<serde_json::Value>,
    slowest_warmup: f32,
    peer_frames: u32,
    waiting_since: Instant,
    distributions: BTreeMap<(&'static str, u32, u32, &'static str), Distribution>,
}
impl Capture {
    pub(super) fn warming_up(&self) -> bool {
        self.frame < WARMUP
    }
}

// A slow shader compile in either window can outlast the server's three
// second input timeout. Register clients only after their own warmup, then
// hold both at the starting line until each has seen a peer.
fn sample_race(frame: u32, paired: bool, waited_seconds: u64) -> Result<bool, &'static str> {
    if paired || !(WARMUP..240).contains(&frame) {
        return Ok(true);
    }
    if frame > WARMUP {
        return Err("Lost the second race client during capture");
    }
    if waited_seconds >= 30 {
        return Err("Timed out waiting for the second race client after warmup");
    }
    Ok(false)
}
struct Request {
    out: PathBuf,
    rounds: u32,
    render_stats: bool,
    playback: Playback,
}
#[derive(Clone, Copy, Default)]
pub struct Playback {
    pub fixed: bool,
    pub authored: bool,
}

// NativeActivity does not inherit shell environment variables. The developer
// tool can arm a single run via run-as in the app's own private directory.
#[cfg(any(test, target_os = "android"))]
fn android_request(root: &std::path::Path) -> Option<Request> {
    use std::io::Read;
    let path = root.join("rnkit-profile.request");
    let mut data = String::new();
    fs::File::open(&path)
        .ok()?
        .take(81)
        .read_to_string(&mut data)
        .ok()?;
    fs::remove_file(path).ok()?;
    let mut words = data.split_whitespace();
    let id: u64 = words.next()?.parse().ok()?;
    let rounds = words.next()?.parse().ok()?;
    let render_stats = match words.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let flag = |s: Option<&str>| match s {
        None | Some("0") => Some(false),
        Some("1") => Some(true),
        _ => None,
    };
    let playback = Playback {
        fixed: flag(words.next())?,
        authored: flag(words.next())?,
    };
    if data.len() > 80 || words.next().is_some() || !(1..=1000).contains(&rounds) {
        return None;
    }
    Some(Request {
        out: root.join("captures").join(id.to_string()),
        rounds,
        render_stats,
        playback,
    })
}
fn request() -> Option<Request> {
    #[cfg(target_os = "android")]
    if let Some(root) = bevy::android::ANDROID_APP
        .get()
        .and_then(|a| a.internal_data_path())
        && let Some(request) = android_request(&root)
    {
        return Some(request);
    }
    let out = std::env::var_os("RNKIT_CAPTURE").map(PathBuf::from)?;
    let rounds = std::env::var("RNKIT_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_u32)
        .clamp(1, 1000);
    Some(Request {
        out,
        rounds,
        render_stats: std::env::var_os("RNKIT_RENDER_STATS").is_some(),
        playback: Playback {
            fixed: std::env::var_os("RNKIT_STEP_PER_FRAME").is_some(),
            authored: std::env::var_os("RNKIT_PROFILE_MAPS").is_some(),
        },
    })
}
// In fixed replays the actor is already driven by simulation ticks. Sample
// imported looping clips on that same timeline, even if the scene loaded late.
// Do not replace Time<Real> because it is also the profiler's frame clock.
fn sample_loops(
    session: Res<Session<Board>>,
    graphs: Res<Assets<AnimationGraph>>,
    clips: Res<Assets<AnimationClip>>,
    mut players: Query<(&AnimationGraphHandle, &mut AnimationPlayer)>,
) {
    let seconds = session.ticks as f32 * rnkit_game::DT;
    for (handle, mut player) in &mut players {
        let Some(graph) = graphs.get(&handle.0) else {
            continue;
        };
        for (index, playback) in player.playing_animations_mut() {
            if matches!(playback.repeat_mode(), RepeatAnimation::Forever)
                && let Some(node) = graph.get(*index)
                && let AnimationNodeType::Clip(id) = &node.node_type
                && let Some(clip) = clips.get(id)
                && clip.duration() > 0.
            {
                let time = (seconds * playback.speed()).rem_euclid(clip.duration());
                playback.pause().set_seek_time(time);
            }
        }
    }
}

pub fn install(app: &mut App, replay: bool) -> Option<Playback> {
    let Request {
        out,
        rounds,
        render_stats,
        mut playback,
    } = request()?;
    if !replay {
        playback = Playback::default();
    }
    if playback.fixed {
        app.insert_resource(rnkit_game::host::StepPerFrame);
        app.add_systems(PostUpdate, sample_loops.before(AnimationSystems));
    }
    fs::create_dir_all(&out).expect("create capture directory");
    let mut trace =
        BufWriter::new(fs::File::create(out.join("frames.csv")).expect("create frame trace"));
    writeln!(trace, "{TRACE_HEADER}").expect("write frame trace header");
    if render_stats {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    app.insert_resource(Capture {
        out,
        trace,
        frame: 0,
        rounds,
        start: Instant::now(),
        intervals: default(),
        cpu: default(),
        results: vec![],
        slowest_warmup: 0.,
        peer_frames: 0,
        waiting_since: Instant::now(),
        distributions: default(),
    })
    .add_systems(First, |mut capture: ResMut<Capture>| {
        capture.start = Instant::now()
    })
    .add_systems(Last, capture);
    Some(playback)
}
#[derive(SystemParam)]
struct Metrics<'w, 's> {
    adapter: Option<Res<'w, RenderAdapterInfo>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    entities: Query<'w, 's, Entity>,
    diagnostics: Option<Res<'w, DiagnosticsStore>>,
    race: Option<Res<'w, crate::online::Race>>,
    time: Res<'w, Time<Real>>,
    redraw: MessageWriter<'w, RequestRedraw>,
}
fn capture(
    mut c: Commands,
    mut cap: ResMut<Capture>,
    mut exit: MessageWriter<AppExit>,
    mut session: ResMut<Session<Board>>,
    mut studio: ResMut<Studio>,
    mut metrics: Metrics,
) {
    let elapsed = cap.start.elapsed();
    let rival = metrics
        .race
        .as_ref()
        .and_then(|r| r.snapshot)
        .and_then(|s| s.rival);
    if studio.online {
        match sample_race(
            cap.frame,
            rival.is_some(),
            cap.waiting_since.elapsed().as_secs(),
        ) {
            Ok(true) => {}
            Ok(false) => return,
            Err(message) => {
                eprintln!("{message}");
                exit.write(AppExit::error());
                return;
            }
        }
    }
    cap.frame += 1;
    let frame = (cap.frame - 1) % 263 + 1;
    let scene = (cap.frame - 1) / 263;
    if studio.editing {
        metrics.redraw.write(RequestRedraw);
    }
    if frame <= WARMUP {
        cap.slowest_warmup = cap.slowest_warmup.max(metrics.time.delta_secs() * 1000.);
    }
    if (WARMUP + 1..=240).contains(&frame) {
        // The HUD intentionally skips paused simulation frames. Sample both
        // clocks here instead, so that a pause cannot shift one trace column.
        cap.intervals.record(metrics.time.delta());
        cap.cpu.record(elapsed);
        cap.peer_frames += u32::from(rival.is_some());
    }
    let mode = session.game.mode.name();
    match frame {
        WARMUP => {
            cap.waiting_since = Instant::now();
            cap.intervals = default();
            cap.cpu = default();
            cap.peer_frames = 0;
        }
        240 => {
            let mut passes = BTreeMap::new();
            if let Some(store) = metrics.diagnostics.as_ref() {
                for d in store.iter() {
                    let name = d.path().as_str();
                    if (name.ends_with("elapsed_gpu") || name.ends_with("elapsed_cpu"))
                        && let Some(ms) = d.average()
                    {
                        passes.insert(name.to_owned(), ms);
                    }
                }
            }
            let screen = metrics
                .window
                .single()
                .expect("primary window")
                .resolution
                .physical_size();
            let interval = cap.intervals.percentiles_ms();
            let cpu = cap.cpu.percentiles_ms();
            println!(
                "{mode} round {} frame interval p50/p95/p99 ms {interval:?}, main schedule {cpu:?}",
                scene / 2 + 1
            );
            let kind = if studio.editing {
                "editor"
            } else if studio.online {
                "race"
            } else {
                "replay"
            };
            let playback = studio.profile.unwrap_or_default();
            let timing = if playback.fixed {
                "tick_per_frame"
            } else {
                "real_time"
            };
            let maps = if playback.authored || studio.editing {
                "project"
            } else {
                "reference"
            };
            let gpu = metrics.adapter.as_deref().map(|info| {
                json!({
                    "name": info.name,
                    "backend": format!("{:?}", info.backend),
                    "type": format!("{:?}", info.device_type),
                })
            });
            let mut row = json!({
                "adapter":gpu,"os":std::env::consts::OS,"arch":std::env::consts::ARCH,
                "name":mode,"round":scene/2+1,"width_px":screen.x,"height_px":screen.y,
                "warmup_frames":WARMUP,"warmup_max_ms":cap.slowest_warmup,
                "samples":cap.intervals.len(),"frame_ms_p50_p95_p99":interval,
                "over_60hz":cap.intervals.over_budget(60),"over_30hz":cap.intervals.over_budget(30),
                "main_schedule_ms_p50_p95_p99":cpu,"render_pass_rolling_mean_ms":passes,
                "rival_score":rival.map(|(_,score)|score),
                "frames_with_rival":cap.peer_frames,
                "rival_position":rival.map(|(p,_)|p.to_array()),
                "player_position":session.game.player.to_array(),
                "entities":metrics.entities.iter().len(),"mode":kind,
                "timing":timing,"maps":maps,"phase":format!("{:?}",session.game.phase),
                "score":session.game.score,"game_ticks":session.game.tick_count,
                "ticks":session.ticks,"shards":session.game.pickups.len(),"hearts":session.game.hearts
            });
            let cap = &mut *cap;
            pacing(&mut row, cap.intervals.samples_us());
            trace_round(
                &mut cap.trace,
                cap.results.len() + 1,
                cap.intervals.samples_us(),
                cap.cpu.samples_us(),
            )
            .expect("write frame samples");
            let samples = cap
                .distributions
                .entry((mode, screen.x, screen.y, kind))
                .or_default();
            samples
                .intervals
                .extend_from_slice(cap.intervals.samples_us());
            samples.schedule.extend_from_slice(cap.cpu.samples_us());
            cap.results.push(row);
            if scene + 1 >= cap.rounds * 2 || studio.online {
                let mut summaries = vec![];
                for (&(name, w, h, run), samples) in &mut cap.distributions {
                    let mut row = samples.summary();
                    row["name"] = json!(name);
                    row["adapter"] = json!(gpu);
                    row["os"] = json!(std::env::consts::OS);
                    row["arch"] = json!(std::env::consts::ARCH);
                    row["mode"] = json!(run);
                    row["timing"] = json!(timing);
                    row["maps"] = json!(maps);
                    row["width_px"] = json!(w);
                    row["height_px"] = json!(h);
                    summaries.push(row);
                }
                for (file, rows) in [("report.json", &cap.results), ("summary.json", &summaries)] {
                    fs::write(cap.out.join(file), serde_json::to_vec_pretty(rows).unwrap())
                        .expect("write profiling results");
                }
            }
        }
        242 if scene < 2 => {
            c.spawn(Screenshot::primary_window())
                .observe(save_to_disk(cap.out.join(format!("{mode}.png"))));
        }
        263 if scene + 1 >= cap.rounds * 2 || studio.online => {
            fs::write(cap.out.join("complete"), b"ok\n").expect("finish captures");
            exit.write(AppExit::Success);
        }
        263 => {
            *session = Session::new(studio.board(session.game.mode.toggle()));
            studio.dirty = true;
            cap.slowest_warmup = 0.;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_starts_after_warmup_and_rejects_missing_peer_samples() {
        assert_eq!(sample_race(59, false, 40), Ok(true));
        assert_eq!(sample_race(60, false, 29), Ok(false));
        assert!(sample_race(60, false, 30).is_err());
        assert_eq!(sample_race(60, true, 2), Ok(true));
        assert!(sample_race(61, false, 0).is_err());
        assert!(sample_race(239, false, 0).is_err());
        assert_eq!(sample_race(240, false, 1), Ok(true));
    }
    #[test]
    fn mobile_measurement_requests_are_bounded_and_consumed_once() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("rnkit-profile.request");
        for s in [
            "../file 1 0",
            "8 1001 0",
            "1 0 0",
            "1 1 0 extra",
            "1 1 0 0 2",
            "1 1 0 0 0 0",
        ] {
            fs::write(&marker, s).unwrap();
            assert!(android_request(dir.path()).is_none());
        }
        fs::write(&marker, "42 5 1\n").unwrap();
        let Request {
            out,
            rounds,
            render_stats,
            playback,
        } = android_request(dir.path()).unwrap();
        assert_eq!(out, dir.path().join("captures/42"));
        assert_eq!(rounds, 5);
        assert!(render_stats);
        assert!(!playback.fixed && !playback.authored);
        assert!(android_request(dir.path()).is_none());
        fs::write(marker, "43 1 0 1 1\n").unwrap();
        let playback = android_request(dir.path()).unwrap().playback;
        assert!(playback.fixed && playback.authored);
    }
    #[test]
    fn aggregate_uses_all_samples_and_integer_budget_boundaries() {
        let mut d = Distribution::default();
        d.intervals.extend([16_667, 16_666, 33_333]);
        d.intervals.extend([33_334, 8_333, 8_334]);
        d.schedule.extend([100; 6]);
        let r = d.summary();
        assert_eq!(r["samples"], 6);
        assert_eq!(r["frame_ms_p50_p95_p99"], json!([16.666, 33.334, 33.334]));
        assert_eq!(r["over_60hz"], 3);
        assert_eq!(r["over_30hz"], 1);
    }

    #[test]
    fn long_frames_count_towards_elapsed_time_and_average_rate() {
        let mut row = json!({});
        pacing(&mut row, &[10_000, 10_000, 10_000, 25_000, 45_000]);
        assert_eq!(row["frame_time_sum_us"], 100_000);
        assert_eq!(row["mean_fps"], 50.0);
        assert_eq!(row["max_frame_ms"], 45.0);
        assert_eq!(row["over_25ms"], 1);
        pacing(&mut row, &[u32::MAX, u32::MAX]);
        assert_eq!(row["frame_time_sum_us"], 2 * u64::from(u32::MAX));
        pacing(&mut row, &[]);
        assert!(row["mean_fps"].is_null());
    }

    #[test]
    fn frame_trace_preserves_order_and_rejects_unpaired_samples() {
        let mut out = Vec::new();
        trace_round(&mut out, 2, &[25_100, 9_000], &[700, 820]).unwrap();
        trace_round(&mut out, 3, &[12_345], &[390]).unwrap();
        assert!(trace_round(&mut out, 4, &[5], &[]).is_err());
        assert_eq!(out, b"2,61,25100,700\n2,62,9000,820\n3,61,12345,390\n");
    }

    #[test]
    fn fixed_replay_samples_a_late_loop_from_the_simulation_clock() {
        use crate::model::Mode;
        let mode = Mode::Grove;
        let mut session = Session::new(Board::new(mode, mode.level()));
        session.ticks = 90;
        let mut clips = Assets::<AnimationClip>::default();
        let mut clip = AnimationClip::default();
        clip.set_duration(1.);
        let (graph, node) = AnimationGraph::from_clip(clips.add(clip));
        let mut graphs = Assets::<AnimationGraph>::default();
        let handle = AnimationGraphHandle(graphs.add(graph));
        let mut app = App::new();
        app.insert_resource(clips)
            .insert_resource(graphs)
            .insert_resource(session)
            .add_systems(PostUpdate, sample_loops);
        let spawn = |app: &mut App, repeat| {
            let mut player = AnimationPlayer::default();
            player.play(node).set_repeat(repeat);
            app.world_mut().spawn((player, handle.clone())).id()
        };
        let looping = spawn(&mut app, RepeatAnimation::Forever);
        let once = spawn(&mut app, RepeatAnimation::Never);
        app.update();
        let playback = |id| {
            app.world()
                .get::<AnimationPlayer>(id)
                .unwrap()
                .animation(node)
                .unwrap()
        };
        assert!(playback(looping).is_paused());
        assert!((playback(looping).seek_time() - (90. * rnkit_game::DT) % 1.).abs() < 1e-6);
        assert!(!playback(once).is_paused());
        assert_eq!(playback(once).seek_time(), 0.);
    }
}
