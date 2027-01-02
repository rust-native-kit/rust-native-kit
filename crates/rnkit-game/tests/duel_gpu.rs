//! Scenes that another engine draws as well, at the same size and pace.
//! `RNKIT_DUEL=folder cargo test --profile play ... --test duel_gpu -- --ignored --nocapture`
#![cfg(all(
    feature = "native",
    feature = "2d",
    feature = "3d",
    feature = "physics3d",
    target_os = "macos"
))]
use bevy::{
    prelude::*,
    render::{
        RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::TextureFormat,
        renderer::{RenderDevice, RenderQueue},
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game::{
    GameContext, GameScene, SceneRunner,
    gpu::{NativeImageTarget, resize_native_window, wgpu::PollType},
    render::{CameraPose, GraphicsTier},
    scene::*,
};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

struct Stage(ScenePlayer, CameraPose);
impl GameScene for Stage {
    type Command = ();
    type Event = ();
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.0.step_context(ctx);
    }
    fn install(app: &mut App) {
        install_scene_renderer::<Self>(app);
    }
}
impl SceneSource for Stage {
    fn scene_camera(&self) -> SceneCamera {
        SceneCamera::Spatial {
            pose: self.1,
            fov_y: 60_f32.to_radians(),
        }
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.0.nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(&self.0)
    }
}
fn open(folder: &std::path::Path, name: &str, tier: GraphicsTier) -> App {
    let text = std::fs::read_to_string(folder.join("cameras.json")).unwrap();
    let cameras: serde_json::Value = serde_json::from_str(&text).unwrap();
    let point = |key: &str| {
        // `look-nosky` is a variant of `look`.
        let at = &cameras[name.split('-').next().unwrap()][key];
        Vec3::from_array([0, 1, 2].map(|i| at[i].as_f64().unwrap() as f32))
    };
    let pose = CameraPose {
        eye: point("eye"),
        target: point("target"),
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    );
    let window = app
        .world_mut()
        .spawn((Window::default(), PrimaryWindow))
        .id();
    rnkit_game::host::use_single_threaded_schedules(&mut app);
    let doc = SceneDocument::load(folder.join(format!("scenes/{name}.scene"))).unwrap();
    let player = ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap();
    SceneRunner::new(Stage(player, pose)).mount(&mut app);
    app.add_systems(
        PostUpdate,
        NativeImageTarget::redirect.before(bevy::camera::CameraUpdateSystems),
    );
    app.finish();
    app.cleanup();
    app.insert_resource(SceneQuality(tier));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / 60.,
    )));
    let size = uvec2(1920, 1080);
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    let texture = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    resize_native_window(app.world_mut(), window, size, Some(1.));
    app.insert_resource(NativeImageTarget { texture, scale: 1. });
    app
}
/// The middle one and the one that only a tenth is faster than, which other
/// programs on the same card disturb least.
fn middle(values: &mut [f64]) -> (f64, f64) {
    values.sort_by(f64::total_cmp);
    (values[values.len() / 2], values[values.len() / 10])
}

/// Milliseconds of every pass in one picture. The card works on several at
/// once and starts early on what has to wait, so each counts from the end of
/// the one before.
fn passes(app: &mut App, queue: &RenderQueue) {
    const PICTURES: usize = 30;
    let device = app.world().resource::<RenderDevice>().clone();
    let mut sums = std::collections::BTreeMap::<String, u64>::new();
    for round in 0..4 {
        assert!(rnkit_game::apple::follow_passes(queue, true));
        for _ in 0..PICTURES {
            app.update();
            device.poll(PollType::Poll).unwrap();
        }
        device.poll(PollType::wait_indefinitely()).unwrap();
        let mut found = rnkit_game::apple::take_passes(queue);
        rnkit_game::apple::follow_passes(queue, false);
        if round == 0 {
            // The card was at rest.
            continue;
        }
        found.sort_by_key(|pass| pass.2);
        let mut before = 0;
        for (name, start, end) in found {
            *sums.entry(name).or_default() += end - start.max(before);
            before = end;
        }
    }
    let mut rows: Vec<_> = sums
        .into_iter()
        .map(|(name, sum)| (sum as f64 / 1e6 / (3 * PICTURES) as f64, name))
        .collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "PASS {:7.3} together",
        rows.iter().map(|r| r.0).sum::<f64>()
    );
    for (ms, name) in rows.iter().filter(|(ms, _)| *ms > 0.02) {
        println!("PASS {ms:7.3} {name}");
    }
}

#[test]
#[ignore = "a measurement, requires RNKIT_DUEL and a 3D adapter"]
fn the_same_scenes_at_full_speed() {
    let folder = PathBuf::from(std::env::var_os("RNKIT_DUEL").expect("RNKIT_DUEL"));
    let only = std::env::var("RNKIT_SCENE").ok();
    let tier = match std::env::var("RNKIT_TIER").as_deref() {
        Ok("economy") => GraphicsTier::Economy,
        Ok("balanced") => GraphicsTier::Balanced,
        Ok("ultra") => GraphicsTier::Ultra,
        _ => GraphicsTier::High,
    };
    let names = only.as_deref().unwrap_or("many,physics,lamps,look");
    for name in names.split(',') {
        let mut app = open(&folder, name, tier);
        let queue = app.world().resource::<RenderQueue>().clone();
        let device = app.world().resource::<RenderDevice>().clone();
        let frame = Arc::new(AtomicU64::new(0));
        let ended = Arc::new(AtomicU64::new(0));
        let spans = Arc::new(Mutex::new(Vec::<(u64, u64, u64)>::new()));
        let (now, last, out) = (frame.clone(), ended.clone(), spans.clone());
        // The renderer of crates.io tells no times.
        let timed = rnkit_game::apple::observe_gpu(
            &queue,
            Some((
                Arc::new(move || now.load(Relaxed)),
                Arc::new(move |number, start, end| {
                    last.fetch_max(number, Relaxed);
                    out.lock().unwrap().push((number, start, end));
                }),
            )),
        );
        // Physics is timed while everything falls and hits.
        let more: u64 = std::env::var("RNKIT_PICTURES").map_or(300, |v| v.parse().unwrap());
        let (skip, count) = if name.starts_with("physics") {
            (20, 220)
        } else {
            (120, more)
        };
        let mut cpu = Vec::new();
        let mut whole = Instant::now();
        for number in 1..=skip + count {
            if number == skip + 1 {
                whole = Instant::now();
            }
            frame.store(number, Relaxed);
            let start = Instant::now();
            app.update();
            if number > skip {
                cpu.push(start.elapsed().as_secs_f64() * 1e3);
            }
            // As a window does: two pictures may be on their way.
            if !timed {
                device.poll(PollType::wait_indefinitely()).unwrap();
            }
            while timed && ended.load(Relaxed) + 2 < number {
                std::thread::sleep(Duration::from_micros(50));
            }
        }
        let rate = count as f64 / whole.elapsed().as_secs_f64();
        std::thread::sleep(Duration::from_millis(300));
        rnkit_game::apple::observe_gpu(&queue, None);
        let mut work = std::collections::BTreeMap::<u64, (u64, u64)>::new();
        for (number, start, end) in spans.lock().unwrap().iter() {
            let span = work.entry(*number).or_insert((*start, *end));
            *span = (span.0.min(*start), span.1.max(*end));
        }
        let mut gpu: Vec<_> = work
            .range(skip + 1..)
            .map(|(_, (start, end))| (end - start) as f64 / 1e6)
            .collect();
        if gpu.is_empty() {
            gpu.push(0.);
        }
        let ((c, c99), (g, g99)) = (middle(&mut cpu), middle(&mut gpu));
        println!(
            "DUEL rnkit {name:14} {tier:?}  cpu {c:.2} ms (best {c99:.2})  gpu {g:.2} ms (best {g99:.2})  {rate:.0} pictures/s"
        );
        if std::env::var_os("RNKIT_PASSES").is_some() {
            passes(&mut app, &queue);
        }
        let picture = app.world().resource::<NativeImageTarget>().texture.clone();
        app.world_mut()
            .spawn(Screenshot::image(picture))
            .observe(save_to_disk(folder.join(format!("rnkit-{name}.png"))));
        (0..8).for_each(|_| {
            app.update();
            std::thread::sleep(Duration::from_millis(30));
        });
    }
}
