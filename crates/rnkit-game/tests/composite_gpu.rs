//! Read actual composited pixels without a window manager. This checks the
//! renderer and logical sizing, not presentation timing or WinUI/AppKit.
#![cfg(all(
    feature = "native",
    feature = "2d",
    feature = "3d",
    any(windows, target_os = "macos")
))]

use bevy::{
    camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::{
        RenderApp, RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_asset::RenderAssets,
        render_resource::{Extent3d, TextureFormat, TextureUsages},
        renderer::RenderAdapterInfo,
        texture::GpuImage,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game::{
    GameContext, GameScene, RenderScale, ResolutionPlugin, SceneRunner,
    gpu::{NativeImageTarget, resize_native_window},
    render::GraphicsTier,
    sprites::Draw2D,
};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

struct Composite;
impl GameScene for Composite {
    type Command = ();
    type Event = ();
    const OVERLAY: bool = true;
    fn update(&mut self, _: &mut GameContext<Self>) {}
    fn install(app: &mut App) {
        app.add_plugins(ResolutionPlugin);
        app.add_systems(
            Startup,
            |mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>| {
                commands.spawn((
                    Camera3d::default(),
                    RenderScale(1.),
                    Camera {
                        clear_color: ClearColorConfig::Custom(Color::srgb(0.03, 0.05, 0.9)),
                        ..default()
                    },
                    Tonemapping::None,
                    Msaa::Off,
                    Transform::from_xyz(0., 0., 3.4),
                ));
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.2, 1.2, 1.2))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.92, 0.04, 0.05),
                        unlit: true,
                        ..default()
                    })),
                ));
            },
        );
    }
    fn draw(&self, draw: &mut Draw2D) {
        // One HUD element over the mesh and one in fixed layout points.
        for center in [draw.size() * 0.5, Vec2::splat(12.)] {
            draw.rect(
                Rect::from_center_size(center, Vec2::splat(8.)),
                Color::srgb(0.05, 0.92, 0.1),
            );
        }
    }
}

fn readback(app: &mut App, target: &RenderTarget, limit: Instant) -> Image {
    let (tx, rx) = mpsc::sync_channel(1);
    app.world_mut().spawn(Screenshot(target.clone())).observe(
        move |event: On<ScreenshotCaptured>| {
            let _ = tx.try_send(event.image.clone());
        },
    );
    loop {
        app.update();
        if let Ok(image) = rx.try_recv() {
            return image;
        }
        assert!(
            Instant::now() < limit,
            "GPU did not complete the offscreen readback"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
#[ignore = "requires a 3D adapter with a working readback path"]
fn overlay_survives_native_resize_and_scale_changes() {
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
    SceneRunner::new(Composite).mount(&mut app);
    app.add_systems(
        PostUpdate,
        NativeImageTarget::redirect.before(CameraUpdateSystems),
    );
    app.finish();
    app.cleanup();
    let info = app.world().resource::<RenderAdapterInfo>();
    eprintln!(
        "ADAPTER {:?} {:?} {}",
        info.backend, info.device_type, info.name
    );
    let mut image = Image::new_target_texture(1, 1, TextureFormat::Bgra8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let texture = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let mut previous = None;
    let eco = GraphicsTier::Economy.budget().render_scale;
    let balanced = GraphicsTier::Balanced.budget().render_scale;
    for (w, h, scale, render_scale, render_w, render_h) in [
        (256, 192, 1., 1.0, 256, 192),
        (256, 192, 2., 1.0, 256, 192),
        (256, 192, 2., 0.5, 128, 96),
        (256, 192, 1., 0.5, 128, 96),
        (192, 320, 2., 0.5, 96, 160),
        (192, 320, 2., 1.0, 192, 320),
        (320, 192, 1., 1.0, 320, 192),
        (256, 192, 1., 1.0, 256, 192),
        (300, 240, 1.25, balanced, 240, 192),
        (300, 240, 1.50, balanced, 240, 192),
        (300, 240, 1.50, eco, 195, 156),
        (301, 241, 1.50, eco, 196, 157),
        (301, 241, 1.25, 1., 301, 241),
        (256, 192, 1., 1., 256, 192),
    ] {
        let size = UVec2::new(w, h);
        let factor: f32 = scale;
        let changed = previous != Some((size, scale));
        assert_eq!(
            resize_native_window(app.world_mut(), window, size, Some(factor)),
            changed
        );
        assert!(!resize_native_window(
            app.world_mut(),
            window,
            size,
            Some(factor)
        ));
        if previous.is_some() {
            let world = app.world_mut();
            let mut query = world.query::<&mut RenderScale>();
            let mut value = query.single_mut(world).unwrap();
            if value.0 != render_scale {
                value.0 = render_scale;
            }
        }
        previous = Some((size, scale));
        if changed {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            if images.get(&texture).unwrap().size() != size {
                images.get_mut(&texture).unwrap().resize(Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                });
            }
            app.insert_resource(NativeImageTarget {
                texture: texture.clone(),
                scale: factor,
            });
        }
        let target = RenderTarget::Image(ImageRenderTarget {
            handle: texture.clone(),
            scale_factor: factor,
        });
        let limit = Instant::now() + Duration::from_secs(30);
        // A resize may need another extraction. Require two consecutive
        // correct frames so stale geometry or a cleared overlay is detected.
        let mut valid = 0;
        for _ in 0..3 {
            app.update();
        }
        let world = app.world_mut();
        let mut cameras = world.query::<(&Camera, Option<&RenderScale>)>();
        let mut count = 0;
        for (cam, scale3d) in cameras.iter(world) {
            let logical = size.as_vec2() / factor;
            let actual = cam.logical_target_size().unwrap();
            let scene = scale3d.is_some();
            let pixels = if scene {
                UVec2::new(render_w, render_h)
            } else {
                size
            };
            assert_eq!(cam.physical_target_size(), Some(pixels));
            // For an odd-size reduced target one scalar cannot reproduce
            // both axes exactly. Only the 3D aspect can differ by rounding.
            let expected = if scene && pixels != size {
                pixels.as_vec2() / (pixels.y as f32 / logical.y)
            } else {
                logical
            };
            assert!(
                actual.abs_diff_eq(expected, 0.0001),
                "logical target at {w}x{h} scale {scale}, scene {scene}, expected {expected}, got {actual}"
            );
            assert!((actual - logical).abs().max_element() < 1.0);
            count += 1;
        }
        assert_eq!(count, 2);
        let mut attempts = 0;
        loop {
            attempts += 1;
            let shot = readback(&mut app, &target, limit);
            let point = (12. * factor).round() as u32;
            let stale = if factor <= 1.25 {
                24
            } else if factor < 2. {
                9
            } else {
                12
            };
            let colors = [
                (w / 2, h / 2),
                (w / 2 + w.min(h) / 7, h / 2),
                (w - 5, 5),
                (point, point),
                (stale, stale),
            ]
            .map(|(x, y)| {
                shot.get_color_at(x, y)
                    .map(|c| c.to_srgba().to_u8_array())
                    .unwrap_or([0; 4])
            });
            let correct = shot.size() == size
                && colors
                    .iter()
                    .zip([1usize, 0, 2, 1, 2])
                    .all(|(rgba, channel)| {
                        rgba[channel] > 150
                            && rgba[3] > 235
                            && (0..3).all(|i| i == channel || rgba[i] < 100)
                    });
            valid = if correct { valid + 1 } else { 0 };
            if valid == 2 {
                eprintln!("COMPOSITE {w}x{h} scale={scale} scene={render_scale} rgba={colors:?}");
                break;
            }
            assert!(
                attempts < 40 && Instant::now() < limit,
                "expected green, red, blue, green, blue at {size} scale {scale} scene {render_scale}, got {:?} {colors:?}",
                shot.size()
            );
        }
    }
    check_releases(&mut app, &texture);
}

// Exercise the full change, extraction, rendering and asset removal cycle.
// This checks Bevy's live entries. Driver heaps can cache allocations longer.
fn check_releases(app: &mut App, panel: &Handle<Image>) {
    let mut removed = Vec::new();
    let mut scene = app.world_mut().query::<(&mut RenderScale, &RenderTarget)>();
    let mut change = |app: &mut App, scale| {
        scene.single_mut(app.world_mut()).unwrap().0.0 = scale;
        app.update();
        let (_, target) = scene.single(app.world()).unwrap();
        target.as_image().unwrap().clone()
    };
    for _ in 0..64 {
        let image = change(app, 0.5);
        assert_ne!(&image, panel);
        let Handle::Strong(handle) = &image else {
            panic!("Expected a managed image")
        };
        removed.push((image.id(), Arc::downgrade(handle)));
        assert_eq!(
            image,
            change(app, 0.8),
            "resizing should reuse the image handle"
        );
        drop(image);
        assert_eq!(&change(app, 1.), panel);
    }
    for _ in 0..6 {
        app.update();
    }
    let images = app.world().resource::<Assets<Image>>();
    let gpu_images = app
        .sub_app(RenderApp)
        .world()
        .resource::<RenderAssets<GpuImage>>();
    for (id, weak) in &removed {
        assert!(weak.upgrade().is_none(), "3D image handle retained {id:?}");
        assert!(images.get(*id).is_none(), "3D image asset retained {id:?}");
        assert!(
            gpu_images.get(*id).is_none(),
            "3D render asset retained {id:?}"
        );
    }
    assert!(images.get(panel).is_some() && gpu_images.get(panel).is_some());
    eprintln!(
        "RELEASED {} reduced targets, panel still live",
        removed.len()
    );
}
