//! Opt-in check of Bevy's real render startup, including device-dependent imports.
#![cfg(all(feature = "2d", feature = "window"))]

use bevy::{
    asset::StrongHandle, prelude::*, render::pipelined_rendering::PipelinedRenderingPlugin,
    shader::Shader, window::ExitCondition,
};
use std::{
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

type Probe = Weak<StrongHandle>;

fn open() -> (App, [Probe; 2]) {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    );
    app.finish();
    app.cleanup();
    let started = Instant::now();
    loop {
        app.update();
        let assets = app.world().resource::<AssetServer>();
        let pending = [
            "embedded://bevy_render/utils.wesl",
            "embedded://bevy_sprite_render/mesh2d/bindings.wesl",
        ]
        .map(|path| {
            let handle = assets.get_handle::<Shader>(path)?;
            if !assets.is_loaded(handle.id()) {
                return None;
            }
            let Handle::Strong(inner) = handle else {
                panic!("expected a strong library handle for {path}");
            };
            Some(Arc::downgrade(&inner))
        });
        if let [Some(library), Some(bindings)] = pending {
            return (app, [library, bindings]);
        }
        assert!(
            started.elapsed() < Duration::from_secs(15),
            "GPU startup did not load both shaders. Loaded paths: {:?}",
            app.world()
                .resource::<Assets<Shader>>()
                .ids()
                .filter_map(|id| assets.get_path(id))
                .collect::<Vec<_>>()
        );
        std::thread::yield_now();
    }
}

fn close(app: App, probes: &[Probe; 2]) {
    drop(app);
    let start = Instant::now();
    while probes.iter().any(|p| p.strong_count() > 0) {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "strong references after close: library {}, Mesh2d {}",
            probes[0].strong_count(),
            probes[1].strong_count(),
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "requires a working graphics adapter"]
fn render_startup_releases_library_and_mesh_bindings_per_view() {
    let (mut primary, live) = open();
    for _ in 0..8 {
        let (secondary, temporary) = open();
        primary.update();
        close(secondary, &temporary);
        assert!(live.iter().all(|p| p.upgrade().is_some()));
    }
    close(primary, &live);
}
