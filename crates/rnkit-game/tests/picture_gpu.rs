//! Every setting of a picture on a real graphics processor, one after the
//! other in the same running game, below a HUD that must not change.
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
    render::{CameraPose, GraphicsTier},
    scene::*,
    sprites::Draw2D,
};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

const SIZE: UVec2 = UVec2::new(320, 200);

struct Stage(ScenePlayer);
impl Stage {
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
            let id = e.insert("Floor", None)?;
            let node = e.node(id)?;
            node.local.translation.y = -0.6;
            node.local.scale = vec3(12., 0.2, 12.);
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [150, 150, 150]))?;
            // Too small for a shadow map to show where they touch the floor.
            for i in 0..14 {
                let id = e.insert("Pebble", None)?;
                let node = e.node(id)?;
                let x = 0.85 + (i % 7) as f32 * 0.12;
                let side = if i < 7 { 1. } else { -1. };
                node.local.translation = vec3(x * side, -0.485, 0.1 + (i % 3) as f32 * 0.2);
                node.local.scale = vec3(0.05, 0.03, 0.05);
                node.set(Primitive::KEY, Primitive::new(Shape::Box, [170, 150, 120]))?;
            }
            let id = e.insert("Cube", None)?;
            let node = e.node(id)?;
            node.local.rotation = Quat::from_rotation_y(0.6);
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [220, 60, 40]))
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
                eye: vec3(0., 1.1, 3.6),
                target: vec3(0., 0.75, 0.),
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
    fn show(&mut self, picture: Picture, tier: GraphicsTier) -> Shot {
        let world = self.app.world_mut();
        world.resource_mut::<SceneQuality>().0 = tier;
        let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
        session.game.scene.0.set_picture(picture).unwrap();
        // Smoothing over time and the light of the sky need some pictures.
        for _ in 0..24 {
            self.app.update();
        }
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
            assert!(Instant::now() < limit, "no picture for {picture:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
struct Shot(Image);
impl Shot {
    fn at(&self, x: u32, y: u32) -> Vec3 {
        let color = self.0.get_color_at(x, y).unwrap().to_srgba();
        vec3(color.red, color.green, color.blue)
    }
    fn mean(&self) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for y in (24..SIZE.y).step_by(3) {
            for x in (0..SIZE.x).step_by(3) {
                sum += self.at(x, y);
            }
        }
        sum / ((SIZE.y - 24).div_ceil(3) * SIZE.x.div_ceil(3)) as f32
    }
    /// Pixels between two very different neighbors that are neither of them.
    fn soft_edges(&self) -> usize {
        let light = |x, y| self.at(x, y).element_sum();
        (30..SIZE.y)
            .flat_map(|y| (1..SIZE.x - 1).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let (a, b, c) = (light(x - 1, y), light(x, y), light(x + 1, y));
                (a - c).abs() > 0.5 && (b - a).abs() > 0.12 && (b - c).abs() > 0.12
            })
            .count()
    }
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn every_setting_draws_and_the_hud_stays_the_same() {
    use GraphicsTier::*;
    let base = Picture {
        smoothing: Smoothing::Off,
        bloom: 0.,
        occlusion: false,
        contact_shadows: false,
        ..Picture::default()
    };
    for sky in [false, true] {
        let mut studio = Studio::open(sky);
        let plain = studio.show(base, High);
        let light = plain.mean();
        eprintln!(
            "PICTURE sky {sky}   mean {light}   soft edges {}",
            plain.soft_edges()
        );
        assert!(light.min_element() > 0.05 && light.max_element() < 0.95);
        let top = plain.at(SIZE.x / 2, 4);
        if sky {
            assert!(top.z > top.x + 0.05 && top.z > 0.3, "blue above {top}");
        } else {
            assert!(top.max_element() < 0.3, "the background color {top}");
        }
        let variants = [
            (
                "fast edges",
                Picture {
                    smoothing: Smoothing::Fast,
                    ..base
                },
            ),
            (
                "sharp edges",
                Picture {
                    smoothing: Smoothing::Sharp,
                    ..base
                },
            ),
            (
                "steady edges",
                Picture {
                    smoothing: Smoothing::Steady,
                    ..base
                },
            ),
            (
                "bright",
                Picture {
                    exposure: 1.5,
                    ..base
                },
            ),
            (
                "gray",
                Picture {
                    saturation: 0.,
                    ..base
                },
            ),
            (
                "contrast",
                Picture {
                    contrast: 1.6,
                    ..base
                },
            ),
            ("warm", Picture { warmth: 1., ..base }),
            (
                "vignette",
                Picture {
                    vignette: 1.,
                    ..base
                },
            ),
            ("fringe", Picture { fringe: 1., ..base }),
            ("bloom", Picture { bloom: 1., ..base }),
            (
                "occlusion",
                Picture {
                    occlusion: true,
                    ..base
                },
            ),
            (
                "contact",
                Picture {
                    contact_shadows: true,
                    ..base
                },
            ),
            (
                "motion",
                Picture {
                    motion_blur: 1.,
                    ..base
                },
            ),
            (
                "focus",
                Picture {
                    focus: 1.,
                    aperture: 0.5,
                    ..base
                },
            ),
            (
                "adapt",
                Picture {
                    auto_exposure: true,
                    ..base
                },
            ),
            (
                "film",
                Picture {
                    tone: Tone::Film,
                    ..base
                },
            ),
            (
                "soft",
                Picture {
                    tone: Tone::Soft,
                    ..base
                },
            ),
            (
                "exact",
                Picture {
                    tone: Tone::Exact,
                    ..base
                },
            ),
            (
                "everything",
                Picture {
                    auto_exposure: true,
                    vignette: 0.4,
                    fringe: 0.2,
                    motion_blur: 0.5,
                    focus: 3.5,
                    ..Picture::default()
                },
            ),
        ];
        for (name, picture) in variants {
            let shot = studio.show(picture, High);
            let mean = shot.mean();
            if picture.auto_exposure {
                // The eye takes a moment to get used to the old light again.
                let start = Instant::now();
                while start.elapsed() < Duration::from_secs(4) {
                    studio.show(base, High);
                }
            }
            assert!(
                mean.min_element() > 0.03 && mean.max_element() < 0.98,
                "{name} {mean}"
            );
            // A setting that changes nothing is broken.
            let differs = (24..SIZE.y)
                .flat_map(|y| (0..SIZE.x).map(move |x| (x, y)))
                .filter(|&(x, y)| shot.at(x, y).distance(plain.at(x, y)) > 0.008)
                .count();
            eprintln!("PICTURE {name} changes {differs} pixels");
            // Contact shadows are a few pixels beside each pebble.
            let least = if name == "contact" { 10 } else { 40 };
            // Nothing moves here. The turning cube below checks it.
            let still = name == "motion";
            assert!(still || differs > least, "{name} has no effect");
            let hud = shot.at(12, 12) * 255.;
            assert!(
                hud.distance(vec3(40., 200., 90.)) < 4.,
                "{name} changed the HUD to {hud}"
            );
            match name {
                "fast edges" | "sharp edges" | "steady edges" => {
                    let all = (0..SIZE.y).flat_map(|y| (0..SIZE.x).map(move |x| (x, y)));
                    let changed = all
                        .filter(|&(x, y)| shot.at(x, y).distance(plain.at(x, y)) > 0.03)
                        .count();
                    // Edges only, not the whole picture.
                    assert!((120..6000).contains(&changed), "{name} {changed}");
                    assert!(sky || shot.soft_edges() > plain.soft_edges() + 20);
                }
                "bright" => assert!(mean.element_sum() > light.element_sum() + 0.2),
                "gray" => assert!(mean.max_element() - mean.min_element() < 0.02, "{mean}"),
                "warm" => assert!(mean.x - mean.z > light.x - light.z + 0.02, "{mean} {light}"),
                "vignette" => {
                    let corner = (SIZE.x - 3, SIZE.y - 3);
                    let [a, b] = [&shot, &plain].map(|s| s.at(corner.0, corner.1).element_sum());
                    assert!(a < b * 0.9, "{a} {b}");
                }
                _ => {}
            }
        }
        // Turn the cube evenly until its picture is taken.
        let mut turning = |blur: f32| {
            let picture = Picture {
                motion_blur: blur,
                ..base
            };
            studio.show(picture, High);
            let (tx, rx) = mpsc::sync_channel(1);
            let mut asked = false;
            for i in 0..400 {
                let world = studio.app.world_mut();
                let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
                let player = &mut session.game.scene.0;
                let id = player
                    .nodes()
                    .iter()
                    .find(|n| n.primitive.is_some_and(|p| p.color == [220, 60, 40]))
                    .unwrap()
                    .id;
                let mut local = player.local(id).unwrap();
                local.rotation = Quat::from_rotation_y(0.6 + i as f32 * 0.12);
                player.set_local(id, local).unwrap();
                if i == 12 && !asked {
                    asked = true;
                    let tx = tx.clone();
                    studio
                        .app
                        .world_mut()
                        .spawn(Screenshot(studio.target.clone()))
                        .observe(move |event: On<ScreenshotCaptured>| {
                            let _ = tx.try_send(event.image.clone());
                        });
                }
                studio.app.update();
                if let Ok(image) = rx.try_recv() {
                    return Shot(image);
                }
            }
            panic!("no picture of the turning cube");
        };
        let (sharp, blurred) = (turning(0.), turning(1.));
        let differs = (24..SIZE.y)
            .flat_map(|y| (0..SIZE.x).map(move |x| (x, y)))
            .filter(|&(x, y)| sharp.at(x, y).distance(blurred.at(x, y)) > 0.02)
            .count();
        eprintln!("PICTURE motion blur changes {differs} pixels of a turning cube");
        assert!(differs > 60, "motion blur has no effect");
        turning(0.);
        {
            let world = studio.app.world_mut();
            let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
            session.game.scene.0 = Stage::new(sky).0;
        }
        // Back to the start, nothing may linger.
        let again = studio.show(base, High).mean();
        assert!(again.distance(light) < 0.01, "{again} {light}");
        // Air that catches light brightens the view, and leaves with it.
        let air = |studio: &mut Studio, haze| {
            let world = studio.app.world_mut();
            let mut session = world.resource_mut::<Session<SceneRunner<Stage>>>();
            let player = &mut session.game.scene.0;
            let settings = Environment {
                haze,
                ..player.environment().unwrap()
            };
            player.set_environment(settings).unwrap();
        };
        air(&mut studio, 0.6);
        for tier in [Balanced, High, Ultra] {
            let hazy = studio.show(base, tier).mean();
            eprintln!("PICTURE haze {tier:?} {hazy}");
            assert!(hazy.element_sum() > light.element_sum() + 0.03, "{hazy}");
        }
        air(&mut studio, 0.);
        let again = studio.show(base, High).mean();
        assert!(again.distance(light) < 0.01, "haze stayed {again} {light}");
        for tier in [Economy, Balanced, Ultra] {
            let shot = studio.show(Picture::default(), tier).mean();
            assert!(shot.distance(light) < 0.15, "{tier:?} {shot} {light}");
        }
    }
}
