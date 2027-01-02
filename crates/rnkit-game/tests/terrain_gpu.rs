//! Terrain on a real graphics processor: its layers, its shape, and a crater
//! that appears while the game runs.
#![cfg(all(
    feature = "native",
    feature = "2d",
    feature = "3d",
    any(windows, target_os = "macos")
))]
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

const SIZE: UVec2 = UVec2::new(480, 300);

struct Stage(ScenePlayer);
impl Stage {
    fn new(sky: bool) -> Self {
        let mut ground = Terrain::new(60., 10., 64).unwrap();
        // Red on the left, green on the right.
        ground.layers[0].color = [30, 170, 40];
        ground.layers[1].color = [200, 30, 30];
        for z in -8..=8 {
            for x in 0..=8 {
                let at = vec2(-x as f32 * 4. - 6., z as f32 * 4.);
                let tool = Sculpt::Paint {
                    layer: 1,
                    amount: 1.,
                };
                for _ in 0..3 {
                    ground.sculpt(at, 5., tool);
                }
            }
        }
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
            let id = e.insert("Mark", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3(9., 0., 6.);
            node.local.scale = vec3(7., 2., 7.);
            let mark = Decal3D {
                color: [20, 40, 230],
                ..Decal3D::default()
            };
            node.set(Decal3D::KEY, mark)?;
            let id = e.insert("Ground", None)?;
            e.node(id)?.set(Terrain::KEY, &ground)
        })
        .unwrap();
        Self(ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap())
    }
}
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
        SceneCamera::Spatial {
            pose: CameraPose {
                eye: vec3(0., 9., 16.),
                target: vec3(0., 0., 0.),
            },
            fov_y: 0.8,
        }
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
        SceneRunner::new(Stage::new(sky)).mount(&mut app);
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
    #[allow(dead_code)]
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
    /// A shader that one graphics system refuses only leaves a hole.
    fn check_shaders(&self) {
        use bevy::render::{
            RenderApp,
            render_resource::{CachedPipelineState, PipelineCache},
        };
        let cache = self.app.sub_app(RenderApp).world();
        for pipeline in cache.resource::<PipelineCache>().pipelines() {
            if let CachedPipelineState::Err(error) = &pipeline.state {
                panic!("{error}");
            }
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
                self.check_shaders();
                return Shot(image);
            }
            assert!(Instant::now() < limit, "no picture");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
struct Shot(Image);
impl Shot {
    fn save(&self, name: &str) {
        if let Some(dir) = std::env::var_os("RNKIT_SHOTS") {
            let image = self.0.clone().try_into_dynamic().unwrap().to_rgb8();
            image
                .save(std::path::Path::new(&dir).join(format!("{name}.png")))
                .unwrap();
        }
    }
    /// Average color of a square around a place from 0 to 1.
    fn at(&self, x: f32, y: f32) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for j in 0..9u32 {
            for i in 0..9u32 {
                let x = (x * SIZE.x as f32) as u32 + i - 4;
                let y = (y * SIZE.y as f32) as u32 + j - 4;
                let c = self.0.get_color_at(x, y).unwrap().to_srgba();
                sum += vec3(c.red, c.green, c.blue);
            }
        }
        sum / 81.
    }
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn painted_ground_is_drawn_and_a_crater_appears() {
    let mut studio = Studio::open(true);
    studio.run(40);
    let before = studio.shot();
    let (left, right) = (before.at(0.25, 0.6), before.at(0.62, 0.35));
    let mark = before.at(0.93, 0.82);
    eprintln!("TERRAIN mark {mark}");
    assert!(
        mark.z > mark.y * 1.5,
        "a blue decal on the green ground {mark}"
    );
    eprintln!("TERRAIN left {left} right {right}");
    assert!(left.x > left.y * 1.5, "red ground on the left {left}");
    assert!(right.y > right.x * 1.5, "green ground on the right {right}");
    {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let player = &mut session.game.scene.0;
        let id = player.terrains().next().unwrap().0;
        for _ in 0..3 {
            player
                .sculpt_terrain(id, vec3(6., 0., 0.), 5., Sculpt::Raise(-3.))
                .unwrap()
                .expect("inside the terrain");
        }
    }
    studio.run(40);
    let after = studio.shot();
    // Its sides face other ways. The bottom is as flat as before.
    let row = (0..24).map(|i| 0.55 + i as f32 * 0.018);
    let change = row
        .map(|x| after.at(x, 0.45).distance(before.at(x, 0.45)))
        .fold(0., f32::max);
    // The decal fades without a trace.
    {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let player = &mut session.game.scene.0;
        let id = player
            .nodes()
            .iter()
            .map(|n| n.id)
            .find(|id| player.decal(*id).is_some())
            .unwrap();
        let faded = Decal3D {
            opacity: 0.,
            ..player.decal(id).unwrap().clone()
        };
        player.set_decal(id, faded).unwrap();
    }
    studio.run(30);
    let plain = studio.shot().at(0.93, 0.82);
    assert!(plain.y > plain.z * 1.3, "green again {plain}");
    let still = after.at(0.25, 0.8).distance(before.at(0.25, 0.8));
    eprintln!("TERRAIN crater {change:.3} elsewhere {still:.3}");
    assert!(change > 0.04, "the crater is visible {change}");
    assert!(still < 0.02, "the rest stays {still}");
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn water_shows_the_ground_near_the_shore_and_hides_the_deep() {
    let mut studio = Studio::open(true);
    let mut ground = Terrain::new(60., 10., 64).unwrap();
    // A beach that sinks from left to right.
    ground.shape(|at| -at.x * 0.12);
    ground.layers[0].color = [214, 150, 70];
    let mut doc = SceneDocument::new("Beach").unwrap();
    let lake = doc
        .edit(|e| {
            let id = e.insert("Look", None)?;
            let node = e.node(id)?;
            node.set(Picture::KEY, Picture::default())?;
            let environment = Environment {
                sky: true,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            let id = e.insert("Beach", None)?;
            e.node(id)?.set(Terrain::KEY, &ground)?;
            for z in [-6., 0., 6.] {
                let id = e.insert("Post", None)?;
                let node = e.node(id)?;
                node.local.translation = vec3(6., 0., z);
                node.local.scale = vec3(0.8, 4., 0.8);
                node.set(
                    Primitive::KEY,
                    Primitive::new(Shape::Cylinder, [200, 190, 170]),
                )?;
            }
            let id = e.insert("Lake", None)?;
            let node = e.node(id)?;
            node.local.scale = vec3(60., 1., 60.);
            node.set(Water3D::KEY, Water3D::default())?;
            Ok(id)
        })
        .unwrap();
    {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let player = ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap();
        assert_eq!(player.water_height(5., 5.), Some(0.));
        assert_eq!(player.water_height(500., 5.), None);
        session.game.scene.0 = player;
    }
    studio.run(40);
    let shot = studio.shot();
    shot.save("water");
    let (dry, shallow, deep) = (shot.at(0.2, 0.6), shot.at(0.75, 0.6), shot.at(0.93, 0.3));
    eprintln!("WATER dry {dry} shallow {shallow} deep {deep}");
    let blue = |c: Vec3| c.z / c.element_sum();
    assert!(blue(dry) < 0.25, "sand {dry}");
    assert!(blue(shallow) > blue(dry) + 0.03, "shallow {shallow}");
    assert!(blue(deep) > blue(shallow) + 0.03, "deep {deep}");
    // Dry it out while the game runs.
    {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let clear = Water3D {
            waves: 0.,
            foam: 0.,
            clarity: 1000.,
            ..Water3D::default()
        };
        session.game.scene.0.set_water(lake, clear).unwrap();
    }
    studio.run(30);
    let clear = studio.shot();
    clear.save("water-clear");
    assert!(blue(clear.at(0.93, 0.3)) < blue(deep) - 0.05);
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn grass_grows_on_its_ground_and_leaves_the_path_free() {
    let mut studio = Studio::open(true);
    let mut ground = Terrain::new(120., 10., 128).unwrap();
    ground.hills(2, 40., 2.5);
    ground.layers[1].color = [150, 110, 70];
    for i in 0..60 {
        let z = i as f32 * 2. - 60.;
        let at = vec2((z * 0.12).sin() * 5. + 2., z);
        for _ in 0..2 {
            let tool = Sculpt::Paint {
                layer: 1,
                amount: 1.,
            };
            ground.sculpt(at, 3.4, tool);
        }
    }
    let scene = |grass: bool| {
        let mut doc = SceneDocument::new("Meadow").unwrap();
        doc.edit(|e| {
            let id = e.insert("Look", None)?;
            let node = e.node(id)?;
            node.set(Picture::KEY, Picture::default())?;
            let environment = Environment {
                sky: true,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            let id = e.insert("Hills", None)?;
            e.node(id)?.local.translation.y = 5.5;
            e.node(id)?.set(Terrain::KEY, &ground)?;
            let id = e.insert("Grass", None)?;
            let node = e.node(id)?;
            node.local.scale = vec3(120., 1., 120.);
            node.set(
                Scatter3D::KEY,
                Scatter3D {
                    density: if grass { 24. } else { 0.0001 },
                    ..Scatter3D::default()
                },
            )
        })
        .unwrap();
        ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
    };
    let show = |studio: &mut Studio, grass| {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        session.game.scene.0 = scene(grass);
        // A few parts per picture.
        studio.run(160);
        studio.shot()
    };
    let bare = show(&mut studio, false);
    let meadow = show(&mut studio, true);
    bare.save("bare");
    meadow.save("meadow");
    let world = studio.app.world_mut();
    let mut drawn = world.query::<&Mesh3d>();
    eprintln!("MEADOW {} parts", drawn.iter(world).count());
    let rough = |shot: &Shot, x: std::ops::Range<u32>| {
        let light = |x, y| shot.0.get_color_at(x, y).unwrap().to_srgba().green;
        let mut sum = 0.;
        for y in 200..290 {
            for x in x.clone() {
                sum += (light(x, y) - light(x + 1, y)).abs();
            }
        }
        sum / (90 * x.len()) as f32
    };
    let (before, after) = (rough(&bare, 10..110), rough(&meadow, 10..110));
    eprintln!("MEADOW detail {before:.4} to {after:.4}");
    assert!(after > before * 3., "blades are visible");
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn a_polished_floor_mirrors_what_stands_on_it() {
    let mut studio = Studio::open(true);
    let mut doc = SceneDocument::new("Hall").unwrap();
    let floor = doc
        .edit(|e| {
            let id = e.insert("Look", None)?;
            let node = e.node(id)?;
            node.set(Picture::KEY, Picture::default())?;
            let environment = Environment {
                sky: true,
                ..Environment::default()
            };
            node.set(Environment::KEY, environment)?;
            let id = e.insert("Wall", None)?;
            let node = e.node(id)?;
            node.local.translation = vec3(0., 3., -4.);
            node.local.scale = vec3(6., 6., 0.5);
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [230, 30, 20]))?;
            let id = e.insert("Floor", None)?;
            let node = e.node(id)?;
            node.local.translation.y = -0.1;
            node.local.scale = vec3(40., 0.2, 40.);
            let marble = Primitive {
                roughness: 20,
                metallic: 200,
                ..Primitive::new(Shape::Box, [210, 210, 210])
            };
            node.set(Primitive::KEY, marble)?;
            let surface = Surface3D {
                reflections: true,
                ..Surface3D::default()
            };
            node.set(Surface3D::KEY, surface)?;
            Ok(id)
        })
        .unwrap();
    {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        session.game.scene.0 = ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap();
    }
    let red = |c: Vec3| c.x / c.element_sum();
    studio.run(50);
    let polished = studio.shot();
    polished.save("polished");
    let set = |studio: &mut Studio, reflections| {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        let surface = Surface3D {
            reflections,
            ..Surface3D::default()
        };
        session.game.scene.0.set_surface(floor, surface).unwrap();
        studio.run(50);
        studio.shot()
    };
    let dull = set(&mut studio, false);
    dull.save("dull");
    let (a, b) = (polished.at(0.5, 0.62), dull.at(0.5, 0.62));
    eprintln!("MIRROR on {a} off {b}");
    assert!(
        red(a) > red(b) + 0.08,
        "the red wall is in the floor {a} {b}"
    );
    // Beside the wall it mirrors the sky as before.
    let (c, d) = (polished.at(0.04, 0.8), dull.at(0.04, 0.8));
    assert!(c.distance(d) < 0.06, "{c} {d}");
    let again = set(&mut studio, true);
    assert!(
        red(again.at(0.5, 0.62)) > red(b) + 0.08,
        "switched on again"
    );
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn changing_levels_again_and_again_leaves_nothing_behind() {
    let mut studio = Studio::open(true);
    let level = |seed: u32| {
        let mut ground = Terrain::new(60., 10., 64).unwrap();
        ground.hills(seed, 20., 3.);
        let mut doc = SceneDocument::new("Level").unwrap();
        doc.edit(|e| {
            let id = e.insert("Look", None)?;
            e.node(id)?.set(Picture::KEY, Picture::default())?;
            let id = e.insert("Hills", None)?;
            e.node(id)?.set(Terrain::KEY, &ground)?;
            let id = e.insert("Grass", None)?;
            e.node(id)?.local.scale = vec3(60., 1., 60.);
            let grass = Scatter3D {
                seed,
                density: 2.,
                distance: 25.,
                ..Scatter3D::default()
            };
            e.node(id)?.set(Scatter3D::KEY, grass)?;
            let id = e.insert("Lake", None)?;
            e.node(id)?.local.scale = vec3(60., 1., 60.);
            e.node(id)?.set(Water3D::KEY, Water3D::default())?;
            let id = e.insert("Spot", None)?;
            let spot = Decal3D {
                color: [seed as u8, 10, 10],
                ..Decal3D::default()
            };
            e.node(id)?.set(Decal3D::KEY, spot)?;
            let id = e.insert("Mirror", None)?;
            let node = e.node(id)?;
            node.local.scale = vec3(3. + seed as f32 * 0.1, 0.2, 3.);
            let shape = Primitive {
                roughness: 10,
                ..Primitive::new(Shape::Box, [200, seed as u8, 200])
            };
            node.set(Primitive::KEY, shape)?;
            let surface = Surface3D {
                reflections: true,
                ..Surface3D::default()
            };
            node.set(Surface3D::KEY, surface)
        })
        .unwrap();
        ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
    };
    let empty = || {
        let doc = SceneDocument::new("Empty").unwrap();
        ScenePlayer::new(&doc, rnkit_game::TickRate::HZ_60).unwrap()
    };
    let show = |studio: &mut Studio, player, frames| {
        let world = studio.app.world_mut();
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        session.game.scene.0 = player;
        studio.run(frames);
    };
    let count = |studio: &mut Studio| {
        let world = studio.app.world_mut();
        let mut all = world.query::<Entity>();
        [
            all.iter(world).count(),
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<Image>>().len(),
            world.resource::<Assets<StandardMaterial>>().len(),
        ]
    };
    for seed in 0..3 {
        show(&mut studio, level(seed), 20);
    }
    show(&mut studio, empty(), 10);
    let first = count(&mut studio);
    for seed in 3..43 {
        show(&mut studio, level(seed), 12);
    }
    let busy = count(&mut studio);
    show(&mut studio, empty(), 10);
    let last = count(&mut studio);
    eprintln!("LEVELS entities, meshes, images, materials {first:?} {busy:?} {last:?}");
    assert!(busy[1] > first[1], "a level has its own meshes");
    assert_eq!(first, last);
}

#[test]
#[ignore = "requires an adapter with graphics times"]
fn a_recording_places_every_frame_on_one_clock() {
    let dir = tempfile::tempdir().unwrap();
    let file = std::env::var_os("RNKIT_TRACE")
        .map_or_else(|| dir.path().join("trace.json"), std::path::PathBuf::from);
    let mut studio = Studio::open(true);
    studio.run(30);
    let mut capture = rnkit_game::Capture::new("timeline", &file);
    capture.frames = 120;
    capture.warmup = 10;
    capture.exit = false;
    capture.render_timing = true;
    capture.attach::<SceneRunner<Stage>>(&mut studio.app);
    for _ in 0..200 {
        studio.app.update();
        std::thread::sleep(Duration::from_millis(4));
    }
    let trace = rnkit_game::inspect::Trace::open(&file).unwrap();
    let line = &trace.timeline;
    assert_eq!(line.len(), trace.frames.len());
    let placed = line.iter().filter(|f| f.gpu.is_some()).count();
    assert!(placed + 4 >= line.len(), "{placed} of {}", line.len());
    for (i, frame) in line.iter().enumerate() {
        let render = frame.render.expect("the render schedule ran");
        assert!(render[0] <= render[1]);
        if let Some(gpu) = frame.gpu {
            // It cannot start before its commands. A busy card can be a second
            // late, but another clock would be off by far more.
            assert!(gpu[0] + 200 >= render[0], "frame {i}: {frame:?}");
            assert!(gpu[1] < render[1] + 10_000_000, "frame {i}: {frame:?}");
        }
    }
    let stats = rnkit_game::inspect::TimelineStats::new(line);
    eprintln!("TIMELINE {placed} frames, {stats:?}");
}
