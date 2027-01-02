//! How long the first shaders take, and what a new material costs later.
#![cfg(all(feature = "3d", feature = "window"))]
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        RenderApp, RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{CachedPipelineState, PipelineCache, TextureFormat},
    },
    window::ExitCondition,
};
use std::time::{Duration, Instant};

fn settle(app: &mut App) -> (Duration, Duration, usize) {
    let start = Instant::now();
    let (mut longest, mut calm, mut count) = (Duration::ZERO, 0, 0);
    // The time of the last pipeline, not of the calm updates after it.
    let mut finished = Duration::ZERO;
    while calm < 20 {
        let before = Instant::now();
        app.update();
        longest = longest.max(before.elapsed());
        let cache = app.sub_app(RenderApp).world().resource::<PipelineCache>();
        let now = cache.pipelines().count();
        let done = |p: &bevy::render::render_resource::CachedPipeline| {
            matches!(p.state, CachedPipelineState::Ok(_))
        };
        if now > 0 && now == count && cache.pipelines().all(done) {
            calm += 1;
        } else {
            calm = 0;
        }
        if calm <= 1 {
            finished = start.elapsed();
        }
        count = now;
        assert!(
            start.elapsed() < Duration::from_secs(90),
            "{count} pipelines"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    (finished, longest, count)
}

#[test]
#[ignore = "timing, requires a 3D adapter"]
fn measure_the_first_shaders() {
    // Systems keep compiled shaders. Only the later rounds compare fairly.
    for sync in [true, false, true, false] {
        let started = Instant::now();
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: sync,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::log::LogPlugin>()
                .disable::<PipelinedRenderingPlugin>(),
        );
        app.finish();
        app.cleanup();
        let device = started.elapsed();
        let world = app.world_mut();
        let target = Image::new_target_texture(320, 200, TextureFormat::Rgba8UnormSrgb, None);
        let target = world.resource_mut::<Assets<Image>>().add(target);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
        let paint = |world: &mut World, alpha: AlphaMode| {
            world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial {
                    base_color: Color::srgba(0.9, 0.4, 0.2, 0.5),
                    alpha_mode: alpha,
                    ..default()
                })
        };
        let opaque = paint(world, AlphaMode::Opaque);
        world.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(opaque)));
        world.spawn((
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(4., 7., 4.).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        world.spawn((
            Camera3d::default(),
            RenderTarget::Image(target.into()),
            Transform::from_xyz(3., 3., 4.).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        let (first, block, count) = settle(&mut app);
        let world = app.world_mut();
        let glass = paint(world, AlphaMode::Blend);
        world.spawn((Mesh3d(mesh), MeshMaterial3d(glass)));
        let (new, hitch, more) = settle(&mut app);
        println!(
            "STARTUP one by one {sync}   device {device:.0?}   {count} pipelines {first:.0?}   longest update {block:.0?}   later {} more {new:.0?}   longest update {hitch:.1?}",
            more - count
        );
    }
}
