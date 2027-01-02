//! When DirectX and Vulkan worked, on the same clock as the frames around it.
#![cfg(all(windows, feature = "3d", feature = "window"))]
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::TextureFormat,
        renderer::{RenderDevice, RenderQueue},
        settings::{Backends, WgpuSettings},
    },
    window::ExitCondition,
};
use rnkit_game::gpu::wgpu::PollType;
use rnkit_game_windows as times;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering::Relaxed},
};

#[test]
#[ignore = "requires a DirectX and a Vulkan adapter"]
fn graphics_times_lie_inside_their_own_frame() {
    for backend in [Backends::DX12, Backends::VULKAN] {
        check(backend);
    }
}
#[test]
#[ignore = "requires a DirectX and a Vulkan adapter"]
fn a_recording_leaves_out_the_other_game_of_the_process() {
    for backend in [Backends::DX12, Backends::VULKAN] {
        let (mut mine, mut other) = (game(backend), game(backend));
        let count = Arc::new(AtomicU64::new(0));
        let seen = count.clone();
        let queue = mine.world().resource::<RenderQueue>().clone();
        times::observe_gpu(
            &queue,
            Some((
                Arc::new(|| 1),
                Arc::new(move |_, _, _| {
                    seen.fetch_add(1, Relaxed);
                }),
            )),
        );
        (0..20).for_each(|_| other.update());
        // The other game cannot stop it either.
        let wrong = other.world().resource::<RenderQueue>().clone();
        times::observe_gpu(&wrong, None);
        assert_eq!(count.load(Relaxed), 0, "{backend:?}");
        (0..20).for_each(|_| mine.update());
        times::observe_gpu(&queue, None);
        assert!(count.load(Relaxed) >= 20, "{backend:?}");
    }
}
fn game(backend: Backends) -> App {
    let mut app = App::new();
    let gpu = WgpuSettings {
        backends: Some(backend),
        ..default()
    };
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                render_creation: gpu.into(),
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    );
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    let target = Image::new_target_texture(1600, 900, TextureFormat::Rgba8UnormSrgb, None);
    let target = world.resource_mut::<Assets<Image>>().add(target);
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Cuboid::default());
    let paint = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial::default());
    world.spawn((Mesh3d(mesh), MeshMaterial3d(paint)));
    world.spawn((
        Camera3d::default(),
        RenderTarget::Image(target.into()),
        Transform::from_xyz(1., 1., 1.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    app
}
fn check(backend: Backends) {
    let mut app = game(backend);
    let world = app.world_mut();
    let device = world.resource::<RenderDevice>().clone();
    let queue = world.resource::<RenderQueue>().clone();
    let wait = || {
        device.poll(PollType::wait_indefinitely()).unwrap();
    };
    for _ in 0..20 {
        app.update();
    }
    wait();
    // Started and stopped more than once, as in a second recording.
    for round in 0..3 {
        let frame = Arc::new(AtomicU64::new(0));
        let found = Arc::new(Mutex::new(Vec::new()));
        let (now, out) = (frame.clone(), found.clone());
        assert!(times::observe_gpu(
            &queue,
            Some((
                Arc::new(move || now.load(Relaxed)),
                Arc::new(move |number, start, end| out.lock().unwrap().push((number, start, end))),
            ))
        ));
        let mut frames = Vec::new();
        for number in 0..100 {
            frame.store(number, Relaxed);
            let start = times::host_time();
            app.update();
            wait();
            frames.push((start, times::host_time()));
        }
        times::observe_gpu(&queue, None);
        let found = std::mem::take(&mut *found.lock().unwrap());
        let mut work = vec![0; frames.len()];
        // Two clocks are read one after the other.
        let slack = 100_000;
        for (number, start, end) in &found {
            let (from, to) = frames[*number as usize];
            assert!(start <= end, "{start} {end}");
            assert!(
                start + slack >= from && *end <= to + slack,
                "frame {number}: {} before, {} after",
                from as i64 - *start as i64,
                *end as i64 - to as i64,
            );
            work[*number as usize] += end - start;
        }
        assert!(work.iter().all(|t| *t > 0), "every frame has graphics work");
        work.sort();
        eprintln!(
            "TIMES {backend:?} round {round}: {} submits, middle {} us",
            found.len(),
            work[50] / 1000
        );
        // Nothing arrives after the stop.
        app.update();
        wait();
    }
    // A game that closes during a recording takes the recording with it.
    times::observe_gpu(&queue, Some((Arc::new(|| 0), Arc::new(|_, _, _| {}))));
    app.update();
    drop((device, queue, app));
}
