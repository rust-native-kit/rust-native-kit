//! Several games in one process, closed and opened again and again.
#![cfg(all(
    feature = "native",
    feature = "2d",
    feature = "3d",
    feature = "physics3d",
    any(windows, target_os = "macos")
))]
use bevy::{
    camera::{ImageRenderTarget, RenderTarget},
    prelude::*,
    render::{
        RenderPlugin, pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::TextureFormat, renderer::RenderDevice,
    },
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game::{
    FrameControl, GameContext, GameScene, SceneRunner, Session,
    gpu::{NativeImageTarget, resize_native_window, wgpu::PollType},
    render::CameraPose,
    scene::*,
    sprites::Draw2D,
};
use std::time::Instant;

struct Stage(ScenePlayer);
impl GameScene for Stage {
    type Command = ();
    type Event = ();
    const OVERLAY: bool = true;
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.0.step_context(ctx);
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
        // A scene of a project may have its own.
        self.0.follow_camera(SceneCamera::Spatial {
            pose: CameraPose {
                eye: vec3(0., 9., 12.),
                target: vec3(0., 2., 0.),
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

/// A landscape with everything that owns materials, meshes or bodies.
fn land(seed: u32) -> ScenePlayer {
    let mut ground = Terrain::new(60., 10., 64).unwrap();
    ground.hills(seed, 20., 3.);
    let mut doc = SceneDocument::new("Land").unwrap();
    doc.edit(|e| {
        let id = e.insert("Look", None)?;
        e.node(id)?.set(Picture::KEY, Picture::default())?;
        let sky = Environment {
            sky: true,
            ..Environment::default()
        };
        e.node(id)?.set(Environment::KEY, sky)?;
        let id = e.insert("Hills", None)?;
        e.node(id)?.set(Terrain::KEY, &ground)?;
        let id = e.insert("Grass", None)?;
        e.node(id)?.local.scale = vec3(60., 1., 60.);
        let grass = Scatter3D {
            density: 4.,
            distance: 25.,
            ..Scatter3D::default()
        };
        e.node(id)?.set(Scatter3D::KEY, grass)?;
        let id = e.insert("Lake", None)?;
        e.node(id)?.local.scale = vec3(60., 1., 60.);
        e.node(id)?.set(Water3D::KEY, Water3D::default())?;
        for i in 0..40 {
            let id = e.insert("Box", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3((i % 8) as f32 * 2. - 8., 8., -(i / 8) as f32 * 2.);
            let color = [40 + i as u8 * 5, 120, seed as u8];
            node.set(Primitive::KEY, Primitive::new(Shape::Box, color))?;
            node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
        }
        Ok(())
    })
    .unwrap();
    ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
}

fn open(seed: u32) -> App {
    open_with(seed, true)
}
fn open_with(seed: u32, wait_for_shaders: bool) -> App {
    // `RNKIT_SCENE=main.scene` looks at a scene of a project instead.
    let player = match std::env::var_os("RNKIT_SCENE") {
        Some(path) => {
            let doc = SceneDocument::load(path).unwrap();
            ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
        }
        None => land(seed),
    };
    open_scene(player, wait_for_shaders)
}
fn open_scene(player: ScenePlayer, wait_for_shaders: bool) -> App {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: wait_for_shaders,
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
    SceneRunner::new(Stage(player)).mount(&mut app);
    if !wait_for_shaders {
        rnkit_game::cover_until_ready(&mut app);
    }
    app.add_systems(
        PostUpdate,
        NativeImageTarget::redirect.before(bevy::camera::CameraUpdateSystems),
    );
    app.finish();
    app.cleanup();
    let size = uvec2(640, 400);
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    let texture = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    resize_native_window(app.world_mut(), window, size, Some(1.));
    let _ = RenderTarget::Image(ImageRenderTarget {
        handle: texture.clone(),
        scale_factor: 1.,
    });
    app.insert_resource(NativeImageTarget { texture, scale: 1. });
    app
}

/// Megabytes that this process holds, or 0 where it cannot be read.
fn memory() -> f32 {
    let id = std::process::id().to_string();
    let run = |program: &str, args: &[&str]| {
        let out = std::process::Command::new(program).args(args).output();
        out.map_or(String::new(), |o| {
            String::from_utf8_lossy(&o.stdout).into_owned()
        })
    };
    if cfg!(windows) {
        let ask = format!("(Get-Process -Id {id}).PrivateMemorySize64 / 1MB");
        let text = run("powershell", &["-NoProfile", "-Command", &ask]);
        text.trim().parse().unwrap_or(0.)
    } else {
        // "phys_footprint: 512 MB", with what the system moved elsewhere.
        let text = run("footprint", &[&id]);
        let line = text.lines().find(|l| l.contains("phys_footprint:"));
        let mut words = line.unwrap_or("").split_whitespace().skip(1);
        let value: f32 = words.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
        match words.next() {
            Some("GB") => value * 1024.,
            Some("KB") => value / 1024.,
            _ => value,
        }
    }
}

/// `RNKIT_ROUNDS=200 cargo test ... --test views_gpu -- --ignored --nocapture`
#[test]
#[ignore = "a long run, requires a 3D adapter"]
fn four_games_open_and_close_without_growing() {
    let rounds: usize = std::env::var("RNKIT_ROUNDS").map_or(40, |v| v.parse().unwrap());
    let mut games: Vec<_> = (0..4).map(open).collect();
    let run = |games: &mut Vec<App>, frames: usize| {
        let start = Instant::now();
        for _ in 0..frames {
            for app in games.iter_mut() {
                app.update();
            }
        }
        for app in games.iter() {
            let device = app.world().resource::<RenderDevice>();
            device.poll(PollType::wait_indefinitely()).unwrap();
        }
        start.elapsed().as_secs_f32() * 1000. / frames as f32
    };
    run(&mut games, 60);
    let mut samples = Vec::new();
    for round in 0..rounds {
        // The oldest goes, as when a person leaves a screen.
        drop(games.remove(0));
        let start = Instant::now();
        games.push(open(round as u32 + 4));
        let fresh = &mut games[3..];
        fresh[0].update();
        fresh[0].update();
        let opened = start.elapsed().as_secs_f32() * 1000.;
        // Everything that is made in the first pictures.
        run(&mut games, 10);
        let ready = start.elapsed().as_secs_f32() * 1000.;
        let time = run(&mut games, 20);
        let ticks: Vec<_> = games
            .iter()
            .map(|a| {
                let session = a.world().resource::<Session<SceneRunner<Stage>>>();
                session.ticks
            })
            .collect();
        assert!(ticks.iter().all(|t| *t > 0), "every game runs: {ticks:?}");
        if round % (rounds / 10).max(1) == 0 || round + 1 == rounds {
            let held = memory();
            eprintln!(
                "VIEWS round {round:>4}   {held:>5.0} MB   opened in {opened:.0} ms, all made in {ready:.0}   {time:.1} ms for all four"
            );
            samples.push(held);
        }
    }
    // The first rounds still fill caches of the system.
    let half = samples.len() / 2;
    let middle = |part: &[f32]| {
        let mut part = part.to_vec();
        part.sort_by(f32::total_cmp);
        part[part.len() / 2]
    };
    let (early, late) = (middle(&samples[1..=half]), middle(&samples[half..]));
    assert!(late < early * 1.1 + 20., "{early} MB grew to {late} MB");
}

/// The picture after so many frames, as the mean color of 8 x 5 fields.
fn fields(app: &mut App, name: &str) -> Vec<Vec3> {
    use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
    let target = RenderTarget::Image(ImageRenderTarget {
        handle: app.world().resource::<NativeImageTarget>().texture.clone(),
        scale_factor: 1.,
    });
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    app.world_mut()
        .spawn(Screenshot(target))
        .observe(move |event: On<ScreenshotCaptured>| {
            let _ = tx.try_send(event.image.clone());
        });
    let start = Instant::now();
    let image = loop {
        app.update();
        if let Ok(image) = rx.try_recv() {
            break image;
        }
        assert!(start.elapsed().as_secs() < 20, "no picture");
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    let picture = image.try_into_dynamic().unwrap().to_rgb8();
    if let Some(dir) = std::env::var_os("RNKIT_PICTURES") {
        let path = std::path::Path::new(&dir).join(format!("open-{name}.png"));
        picture.save(path).unwrap();
    }
    let (w, h) = (picture.width() / 8, picture.height() / 5);
    let mut all = Vec::new();
    for y in 0..5 {
        for x in 0..8 {
            let mut sum = Vec3::ZERO;
            for (i, j) in (0..w).flat_map(|i| (0..h).map(move |j| (i, j))) {
                let p = picture.get_pixel(x * w + i, y * h + j);
                sum += vec3(p[0] as f32, p[1] as f32, p[2] as f32);
            }
            all.push(sum / (w * h) as f32);
        }
    }
    all
}

/// The first picture that is seen is a whole one, in every opening, although
/// the shaders are compiled while the game runs as in an app.
#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn every_opening_begins_with_a_whole_picture() {
    let rounds: usize = std::env::var("RNKIT_ROUNDS").map_or(6, |v| v.parse().unwrap());
    let mut first = None::<Vec<Vec3>>;
    let off = |a: &[Vec3], b: &[Vec3]| {
        let pairs = a.iter().zip(b);
        let off = pairs.map(|(a, b)| (*a - *b).abs().max_element());
        off.fold(0f32, f32::max)
    };
    for round in 0..rounds {
        let start = Instant::now();
        let mut app = open_with(1, false);
        let clock = app.world().resource::<FrameControl>().clone();
        let ticks = |app: &App| app.world().resource::<Session<SceneRunner<Stage>>>().ticks;
        let pause = || std::thread::sleep(std::time::Duration::from_millis(8));
        assert!(clock.is_covered());
        while clock.is_covered() {
            assert_eq!(ticks(&app), 0, "the game waits to be seen");
            assert!(start.elapsed().as_secs() < 20);
            app.update();
            pause();
        }
        let ready = start.elapsed().as_millis();
        let seen = fields(&mut app, &format!("{round}-first"));
        for _ in 0..100 {
            app.update();
            pause();
        }
        let end = fields(&mut app, &format!("{round}-end"));
        let first = first.get_or_insert_with(|| end.clone());
        let (begins, same) = (off(&seen, &end), off(&end, first));
        eprintln!(
            "OPENING {round:>3}   seen after {ready} ms   first picture off by {begins:.1}   from the first opening {same:.1}"
        );
        assert!(
            begins < 12.,
            "the first picture was off by {begins:.1} of 255"
        );
        assert!(same < 4., "the same scene was off by {same:.1} of 255");
        assert!(ticks(&app) > 50);
    }
}

/// The job that writes the objects ran before its place was set to zero, and
/// wrote over the materials. One in thirty openings had wrong colors then.
#[test]
#[ignore = "a long run, requires a 3D adapter"]
fn white_stays_white() {
    let rounds: usize = std::env::var("RNKIT_ROUNDS").map_or(60, |v| v.parse().unwrap());
    let mut bad = 0;
    for round in 0..rounds {
        let mut app = open_with(1, std::env::var_os("RNKIT_WAIT").is_some());
        let start = Instant::now();
        let clock = app.world().resource::<FrameControl>().clone();
        while clock.is_covered() && start.elapsed().as_secs() < 10 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        for _ in 0..4 {
            app.update();
        }
        let all = fields(&mut app, &format!("white-{round}"));
        let mid = all[20];
        let odd = mid.max_element() < 20. || mid.x > mid.y * 1.8 || mid.y > mid.x * 1.8;
        bad += usize::from(odd);
        eprintln!(
            "WHITE {round:>3} {mid:.0} {}",
            if odd { "<-- WRONG" } else { "" }
        );
    }
    eprintln!("WHITE wrong {bad} of {rounds}");
    assert_eq!(bad, 0);
}

/// Without a probe metal in a closed room mirrors a sky that is not there.
#[test]
#[ignore = "requires a 3D adapter"]
fn a_metal_ball_mirrors_its_room() {
    let look = |probe: bool| {
        let mut doc = SceneDocument::new("Room").unwrap();
        doc.edit(|e| {
            let id = e.insert("Look", None)?;
            e.node(id)?.set(Picture::KEY, Picture::default())?;
            let dark = Environment {
                default_sun: false,
                ambient: 0.,
                ..Environment::default()
            };
            e.node(id)?.set(Environment::KEY, dark)?;
            for (at, size) in [
                (vec3(0., -0.5, 0.), vec3(31., 1., 31.)),
                (vec3(0., 20.5, 0.), vec3(31., 1., 31.)),
                (vec3(-15.5, 10., 0.), vec3(1., 21., 31.)),
                (vec3(15.5, 10., 0.), vec3(1., 21., 31.)),
                (vec3(0., 10., -15.5), vec3(31., 21., 1.)),
                (vec3(0., 10., 15.5), vec3(31., 21., 1.)),
            ] {
                let id = e.insert("Wall", None)?;
                let node = e.node(id)?;
                (node.local.translation, node.local.scale) = (at, size);
                node.set(Primitive::KEY, Primitive::new(Shape::Box, [220, 20, 20]))?;
            }
            let id = e.insert("Ball", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3(0., 2., 0.);
            node.local.scale = Vec3::splat(6.);
            let metal = Primitive {
                roughness: 40,
                metallic: 255,
                ..Primitive::new(Shape::Sphere, [255; 3])
            };
            node.set(Primitive::KEY, metal)?;
            let id = e.insert("Lamp", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3(0., 16., 0.);
            let lamp = Light3D {
                brightness: 30.,
                range: 60.,
                shadows: false,
                ..Light3D::default()
            };
            node.set(Light3D::KEY, lamp)?;
            if probe {
                let id = e.insert("Probe", None)?;
                let node = e.node(id)?;
                node.local.translation = vec3(0., 10., 0.);
                node.local.scale = vec3(30., 20., 30.);
                node.set(Probe3D::KEY, Probe3D::default())?;
            }
            Ok(())
        })
        .unwrap();
        let player = ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap();
        let mut app = open_scene(player, true);
        for _ in 0..60 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        fields(&mut app, if probe { "probe" } else { "no-probe" })[20]
    };
    let (without, with) = (look(false), look(true));
    eprintln!("PROBE middle of the ball: {without:.0} without, {with:.0} with");
    assert!(with.x > without.x + 20., "the red walls are missing");
    assert!(with.x > with.y * 1.8, "the ball is not red");
}
