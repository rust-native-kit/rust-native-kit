//! A 3D scene drawn with fewer pixels must look like a full one, change at any
//! moment without a flash, and leave the HUD alone.
#![cfg(all(
    feature = "native",
    feature = "2d",
    feature = "3d",
    any(windows, target_os = "macos")
))]
#[path = "resolution/systems.rs"]
mod systems;
use rnkit_heap_count::{Counting, Heap};

#[global_allocator]
static MEMORY: Counting = Counting;

use bevy::{
    camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget},
    prelude::*,
    render::{
        RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game::{
    GameContext, GameScene, SceneRunner, Session,
    gpu::{NativeImageTarget, resize_native_window},
    render::CameraPose,
    scene::*,
    sprites::Draw2D,
};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

const SIZE: UVec2 = UVec2::new(1600, 900);

/// The scene, and whether it stands still.
struct Stage(ScenePlayer, bool);
impl Stage {
    /// Rows of thin fences and boxes with much fine detail.
    fn new(sky: bool) -> Self {
        let mut doc = SceneDocument::new("Stage").unwrap();
        doc.edit(|e| {
            let id = e.insert("Look", None)?;
            let node = e.node(id)?;
            node.set(Picture::KEY, Picture::default())?;
            let environment = Environment {
                sky,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            let mut add = |at: Vec3, size: Vec3, shape, color| {
                let id = e.insert("Part", None)?;
                let node = e.node(id)?;
                node.local.translation = at;
                node.local.scale = size;
                node.set(Primitive::KEY, Primitive::new(shape, color))
            };
            add(
                vec3(0., -0.1, 0.),
                vec3(60., 0.2, 60.),
                Shape::Box,
                [150; 3],
            )?;
            for z in 0..12 {
                for x in -14i32..=14 {
                    let tall = 0.5 + 0.4 * ((x * 7 + z * 3) % 5).abs() as f32;
                    let color = [60 + (z * 16) as u8, 120, (90 + x * 6) as u8];
                    let at = vec3(x as f32 * 0.7, tall / 2., -(z as f32) * 1.6);
                    add(at, vec3(0.06, tall, 0.06), Shape::Cylinder, color)?;
                    let at = vec3(x as f32 * 0.7 + 0.35, 0.15, -(z as f32) * 1.6);
                    add(at, Vec3::splat(0.3), Shape::Box, [200, color[0], 60])?;
                }
            }
            Ok(())
        })
        .unwrap();
        Self(
            ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap(),
            false,
        )
    }
}
impl GameScene for Stage {
    type Command = ();
    type Event = ();
    const OVERLAY: bool = true;
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        if !self.1 {
            self.0.step_context(ctx);
        }
    }
    fn install(app: &mut App) {
        install_scene_renderer::<Self>(app);
    }
    fn draw(&self, draw: &mut Draw2D) {
        let at = Rect::from_center_size(Vec2::splat(12.), Vec2::splat(12.));
        draw.rect(at, Color::srgb_u8(40, 200, 90));
    }
}
impl SceneSource for Stage {
    fn scene_camera(&self) -> SceneCamera {
        // Behind a player, if the scene has one.
        self.0.follow_camera(SceneCamera::Spatial {
            pose: CameraPose {
                eye: vec3(0.6, 1.9, 4.2),
                target: vec3(0., 0.6, -2.),
            },
            fov_y: 0.8,
        })
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.0.nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(&self.0)
    }
}

struct Studio {
    app: App,
    target: RenderTarget,
}
impl Studio {
    fn open(sky: bool) -> Self {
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
        if std::env::var_os("RNKIT_PASSES").is_some() {
            app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
        }
        // As the Studio on Windows draws.
        if std::env::var_os("RNKIT_DIRECT").is_some() {
            app.insert_resource(rnkit_game::host::DirectSceneDrawing);
        }
        SceneRunner::new(Stage::new(sky)).mount(&mut app);
        // To compare the two ways to run the systems.
        if std::env::var_os("RNKIT_SINGLE").is_some() {
            rnkit_game::host::use_single_threaded_schedules(&mut app);
        }
        app.add_systems(
            PostUpdate,
            NativeImageTarget::redirect.before(CameraUpdateSystems),
        );
        app.finish();
        app.cleanup();
        let mut image =
            Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Bgra8UnormSrgb, None);
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let texture = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        resize_native_window(app.world_mut(), window, SIZE, Some(1.));
        app.insert_resource(NativeImageTarget {
            texture: texture.clone(),
            scale: 1.,
        });
        let target = RenderTarget::Image(ImageRenderTarget {
            handle: texture,
            scale_factor: 1.,
        });
        Self { app, target }
    }
    fn set(&mut self, resolution: SceneResolution, smoothing: Smoothing) {
        let world = self.app.world_mut();
        world.insert_resource(resolution);
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let picture = Picture {
            smoothing,
            ..Picture::default()
        };
        session.game.scene.0.set_picture(picture).unwrap();
    }
    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.app.update();
        }
    }
    fn shot(&mut self) -> Shot {
        let (tx, rx) = mpsc::sync_channel(1);
        self.app
            .world_mut()
            .spawn(Screenshot(self.target.clone()))
            .observe(move |event: On<ScreenshotCaptured>| {
                let _ = tx.try_send(event.image.clone());
            });
        let limit = Instant::now() + Duration::from_secs(30);
        loop {
            self.app.update();
            if let Ok(image) = rx.try_recv() {
                return Shot(image);
            }
            assert!(Instant::now() < limit, "no picture");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    /// Milliseconds for a frame until the graphics processor has finished it.
    fn cost(&mut self) -> f32 {
        // Forget what was measured before.
        if let Some(mut store) = self
            .app
            .world_mut()
            .get_resource_mut::<bevy::diagnostic::DiagnosticsStore>()
        {
            store.iter_mut().for_each(|d| d.clear_history());
        }
        let device = self
            .app
            .world()
            .resource::<bevy::render::renderer::RenderDevice>()
            .clone();
        let wait = || {
            device
                .poll(rnkit_game::gpu::wgpu::PollType::wait_indefinitely())
                .unwrap();
        };
        self.run(10);
        wait();
        let mut times: Vec<_> = (0..60)
            .map(|_| {
                let start = Instant::now();
                self.app.update();
                wait();
                start.elapsed().as_secs_f32() * 1000.
            })
            .collect();
        times.sort_by(f32::total_cmp);
        if std::env::var_os("RNKIT_PASSES").is_some() {
            let store = self
                .app
                .world()
                .resource::<bevy::diagnostic::DiagnosticsStore>();
            let mut all: Vec<_> = store
                .iter()
                .filter(|d| d.path().as_str().contains("elapsed_"))
                // Other windows take turns on the card. Most frames are longer
                // for them, so take one that was hardly disturbed.
                .filter_map(|d| {
                    let mut all: Vec<_> = d.measurements().map(|m| m.value).collect();
                    all.sort_by(f64::total_cmp);
                    Some((*all.get(all.len() / 10)?, d.path().as_str()))
                })
                .filter(|(ms, _)| *ms > 0.04)
                .collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            let graphics = all.iter().filter(|(_, p)| p.ends_with("/elapsed_gpu"));
            // Some passes are measured inside another of the same name.
            let sum: f64 = graphics
                .filter(|(_, p)| p.split('/').count() == 3)
                .map(|(ms, _)| ms)
                .sum();
            for (ms, path) in &all {
                eprintln!("PASS {ms:6.2} {path}");
            }
            eprintln!("PASSES {sum:.2} ms of graphics work");
        }
        times[30]
    }
}
struct Shot(Image);
impl Shot {
    fn bytes(&self) -> &[u8] {
        self.0.data.as_ref().unwrap()
    }
    /// Signal to noise in decibels. Above 30 is hard to tell apart.
    fn likeness(&self, other: &Shot) -> f32 {
        let skip = (SIZE.x * 24 * 4) as usize;
        let (a, b) = (&self.bytes()[skip..], &other.bytes()[skip..]);
        let sum: f64 = a
            .iter()
            .zip(b)
            .map(|(a, b)| (f64::from(*a) - f64::from(*b)).powi(2))
            .sum();
        (10. * (255f64.powi(2) / (sum / a.len() as f64).max(1e-6)).log10()) as f32
    }
    fn hud(&self) -> Vec<u8> {
        (6..18)
            .flat_map(|y| {
                let at = ((y * SIZE.x + 6) * 4) as usize;
                self.bytes()[at..at + 48].to_vec()
            })
            .collect()
    }
    fn dark(&self) -> usize {
        self.bytes()
            .chunks(4)
            .filter(|p| p[..3].iter().all(|c| *c < 4))
            .count()
    }
    fn save(&self, name: &str) {
        if let Some(dir) = std::env::var_os("RNKIT_SHOTS") {
            let image = self.0.clone().try_into_dynamic().unwrap().to_rgb8();
            image
                .save(std::path::Path::new(&dir).join(format!("{name}.png")))
                .unwrap();
        }
    }
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn fewer_pixels_look_the_same_and_switch_without_a_flash() {
    use SceneResolution::*;
    let mut studio = Studio::open(true);
    studio.set(Full, Smoothing::Steady);
    studio.run(90);
    let full = studio.shot();
    full.save("full");
    let time = studio.cost();
    eprintln!("RESOLUTION full {time:.2} ms");
    for scale in [0.77, 0.67, 0.5] {
        studio.set(Scale(scale), Smoothing::Steady);
        // The very next frames must already show the scene.
        for _ in 0..3 {
            studio.run(1);
            let first = studio.shot();
            assert!(first.dark() < 2000, "{} black pixels", first.dark());
        }
        assert_eq!(studio.app.world().resource::<SceneScale>().get(), scale);
        studio.run(60);
        let steady = studio.shot();
        steady.save(&format!("steady-{scale}"));
        let cost = studio.cost();
        studio.set(Scale(scale), Smoothing::Off);
        studio.run(30);
        let plain = studio.shot();
        plain.save(&format!("plain-{scale}"));
        let (good, poor) = (steady.likeness(&full), plain.likeness(&full));
        eprintln!(
            "RESOLUTION {scale} {cost:.2} ms  rebuilt {good:.1} dB  only enlarged {poor:.1} dB"
        );
        assert!(good > poor + 1.5 && good > 25., "{good} {poor}");
        assert_eq!(steady.hud(), full.hud(), "the HUD must stay sharp");
    }
    studio.set(Full, Smoothing::Steady);
    studio.run(1);
    assert!(studio.shot().dark() < 2000);
    studio.run(90);
    let back = studio.shot();
    assert!(back.likeness(&full) > 38., "{}", back.likeness(&full));
    let world = studio.app.world_mut();
    let mut cameras = world.query::<&Camera>();
    // The scene and the HUD. The helper is gone.
    assert_eq!(cameras.iter(world).filter(|c| c.is_active).count(), 2);
}

/// Hills, grass, a lake, decals, and the sky. Prints what each part costs.
/// Run it with RNKIT_PASSES=1 on a graphics card that does nothing else.
#[test]
#[ignore = "a measurement, requires a 3D adapter"]
fn what_a_landscape_costs() {
    if std::env::var_os("RNKIT_SYSTEMS").is_some() {
        systems::listen();
    }
    let mut studio = Studio::open(true);
    let adapter = studio
        .app
        .world()
        .resource::<bevy::render::renderer::RenderAdapterInfo>();
    eprintln!("LANDSCAPE {} {:?}", adapter.name, adapter.backend);
    let scene = |parts: &[&str]| {
        let mut doc = SceneDocument::new("Landscape").unwrap();
        let mut ground = Terrain::new(240., 40., 256).unwrap();
        ground.hills(11, 70., 12.);
        ground.paint_slopes(24.);
        doc.edit(|e| {
            let id = e.insert("Look", None)?;
            let node = e.node(id)?;
            node.set(Picture::KEY, Picture::default())?;
            let environment = Environment {
                sky: true,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            if parts.contains(&"terrain") {
                let id = e.insert("Hills", None)?;
                e.node(id)?.set(Terrain::KEY, &ground)?;
            }
            if parts.contains(&"objects") || parts.contains(&"moving") {
                let count = std::env::var("RNKIT_COUNT").map_or(3000, |v| v.parse().unwrap());
                for i in 0..count {
                    let id = e.insert("Part", None)?;
                    let node = e.node(id)?;
                    node.local.translation =
                        vec3((i % 60) as f32 - 30., 1., -(i / 60) as f32 * 1.5);
                    node.local.scale = Vec3::splat(0.5);
                    let color = [(i % 200) as u8, 120, 90];
                    node.set(Primitive::KEY, Primitive::new(Shape::Box, color))?;
                    if parts.contains(&"moving") {
                        let turning = Velocity {
                            angular: Vec3::Y,
                            ..Velocity::default()
                        };
                        node.set(Velocity::KEY, turning)?;
                    }
                }
            }
            if parts.contains(&"grass") {
                let id = e.insert("Grass", None)?;
                e.node(id)?.local.scale = vec3(240., 1., 240.);
                e.node(id)?.set(Scatter3D::KEY, Scatter3D::default())?;
            }
            if parts.contains(&"water") {
                let id = e.insert("Lake", None)?;
                e.node(id)?.local.translation.y = -1.;
                e.node(id)?.local.scale = vec3(240., 1., 240.);
                e.node(id)?.set(Water3D::KEY, Water3D::default())?;
            }
            if parts.contains(&"decals") {
                for i in 0..40 {
                    let id = e.insert("Spot", None)?;
                    let node = e.node(id)?;
                    node.local.translation =
                        vec3((i % 8) as f32 * 2. - 8., 0., -(i / 8) as f32 * 3.);
                    node.local.scale = vec3(2., 8., 2.);
                    node.set(Decal3D::KEY, Decal3D::default())?;
                }
            }
            Ok(())
        })
        .unwrap();
        ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
    };
    for parts in [
        &["sky"][..],
        &["terrain"],
        &["terrain", "decals"],
        &["terrain", "water"],
        &["terrain", "grass"],
        &["terrain", "grass", "water", "decals"],
        &["terrain", "objects"],
        &["terrain", "moving"],
    ] {
        // Only one scene, by a word in its name.
        if std::env::var("RNKIT_ONLY").is_ok_and(|only| !parts.contains(&only.as_str())) {
            continue;
        }
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        session.game.scene.0 = scene(parts);
        studio.run(240);
        eprintln!("LANDSCAPE {parts:?}");
        let time = studio.cost();
        eprintln!("LANDSCAPE {parts:?} {time:.2} ms");
        if std::env::var_os("RNKIT_SYSTEMS").is_some() {
            let device = studio
                .app
                .world()
                .resource::<bevy::render::renderer::RenderDevice>()
                .clone();
            let mut times = Vec::new();
            let rounds = std::env::var("RNKIT_ROUNDS").map_or(120, |v| v.parse().unwrap());
            let (mut calls, mut bytes) = (0, 0);
            let all = systems::measure(rounds, || {
                let (start, heap) = (Instant::now(), Heap::now());
                studio.app.update();
                times.push(start.elapsed().as_secs_f64() * 1000.);
                let now = Heap::now();
                calls += now.calls - heap.calls;
                bytes += now.bytes - heap.bytes;
                // Apart from the card, which could otherwise hold it back.
                device
                    .poll(rnkit_game::gpu::wgpu::PollType::wait_indefinitely())
                    .unwrap();
            });
            let each = |sum: u64| sum / u64::from(rounds);
            eprintln!(
                "HEAP {parts:?} {} requests {} bytes an update",
                each(calls),
                each(bytes)
            );
            if let Ok(from) = std::env::var("RNKIT_CALLERS") {
                let frames = 5;
                let all = rnkit_heap_count::callers(from.parse().unwrap(), || {
                    (0..frames).for_each(|_| studio.app.update());
                });
                // The largest, and everything of ours.
                let ours = |who: &str| who.contains("rnkit");
                let listed = all.iter().enumerate();
                for (_, (count, bytes, who)) in listed.filter(|(i, a)| *i < 12 || ours(&a.2)) {
                    eprintln!(
                        "HEAP {:>6} x {:>8} B  {who}",
                        count / frames,
                        bytes / frames
                    );
                }
            }
            times.sort_by(f64::total_cmp);
            eprintln!("UPDATE {parts:?} {:.2} ms", times[times.len() / 2]);
            for (ms, count, name) in all.iter().take(45) {
                eprintln!("SYSTEM {ms:6.3} {count:>3} {name}");
            }
        }
        studio
            .shot()
            .save(&format!("landscape-{}", parts.join("-")));
    }
}

/// Find a place where a project is slow. Plays recorded input up to some ticks
/// and measures the picture there.
/// RNKIT_SCENE=main.scene RNKIT_SCRIPT=walk.input.json RNKIT_TICKS=60,120
#[test]
#[ignore = "a measurement of a project"]
fn what_a_moment_of_a_project_costs() {
    let Some(scene) = std::env::var_os("RNKIT_SCENE") else {
        return;
    };
    let doc = SceneDocument::load(scene).unwrap();
    let script = std::fs::read(std::env::var("RNKIT_SCRIPT").unwrap()).unwrap();
    let script: serde_json::Value = serde_json::from_slice(&script).unwrap();
    let mut inputs = Vec::new();
    for step in script["steps"].as_array().unwrap() {
        let number = |i: usize| step["direction"][i].as_f64().unwrap_or_default() as f32;
        let input = rnkit_game::Input {
            direction: vec2(number(0), number(1)),
            action: step["action"] == true,
            ..Default::default()
        };
        let ticks = step["ticks"].as_u64().unwrap() as usize;
        inputs.extend(std::iter::repeat_n(input, ticks));
    }
    let mut studio = Studio::open(true);
    studio.app.world_mut().resource_mut::<SceneQuality>().0 =
        rnkit_game::render::GraphicsTier::High;
    let player = ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap();
    let world = studio.app.world_mut();
    let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
    (session.game.scene.0, session.game.scene.1) = (player, true);
    let ticks = std::env::var("RNKIT_TICKS").unwrap();
    let (mut now, mut held) = (0, false);
    for tick in ticks.split(',').map(|t| t.parse::<usize>().unwrap()) {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let player = &mut session.game.scene.0;
        for i in now..tick {
            let mut input = inputs[i % inputs.len()];
            // A script holds the button, a tick only gets the press.
            let down = input.action;
            input.action &= !held;
            held = down;
            player.step(input);
        }
        now = tick;
        let place = player.nodes().last().unwrap().world.w_axis;
        studio.run(60);
        let time = studio.cost();
        eprintln!("MOMENT {tick} player {place:.1} {time:.2} ms");
        studio.shot().save(&format!("moment-{tick}"));
    }
}

/// Memory that is asked for in some pictures must not still be held much
/// later. The total says little, because pools grow for a long time.
#[test]
#[ignore = "a long run, requires a 3D adapter"]
fn drawing_keeps_nothing_from_picture_to_picture() {
    const PICTURES: usize = 12;
    let studio = std::cell::RefCell::new(Studio::open(true));
    studio.borrow_mut().run(600);
    let all = rnkit_heap_count::survivors(
        || studio.borrow_mut().run(PICTURES),
        || {
            studio.borrow_mut().run(600);
            // Work of the card that is not finished holds memory too.
            studio.borrow_mut().cost();
        },
    );
    for (count, bytes, who) in all.iter().take(8) {
        eprintln!("KEPT {count:>5} x {bytes:>8} B  {who}");
    }
    // What is really kept in each of many more pictures.
    let held = |studio: &std::cell::RefCell<Studio>| {
        studio.borrow_mut().cost();
        rnkit_heap_count::Heap::now().held
    };
    let before = held(&studio);
    studio.borrow_mut().run(2000);
    let each = (held(&studio) - before) / 2000;
    eprintln!("KEPT {each} B for each of 2000 pictures");
    // The list above names suspects. Memory that changes threads while it is
    // noted can appear in it by mistake, so the sum decides.
    assert!(each < 200, "{each} B are kept for each picture");
}
