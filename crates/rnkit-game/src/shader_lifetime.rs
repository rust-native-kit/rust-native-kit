//! Exercise the same macro that Bevy's renderer uses, without requiring a GPU.
use bevy::{
    app::{App, TaskPoolPlugin},
    asset::{AssetApp, AssetPath, AssetPlugin, AssetServer, Handle, StrongHandle, embedded_path},
    shader::{Shader, ShaderLoader, load_shader_library},
};
use std::{
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

fn open() -> (App, Weak<StrongHandle>) {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<Shader>()
        .init_asset_loader::<ShaderLoader>();
    let register = |app: &mut App| {
        load_shader_library!(app, "lifetime.wesl");
    };
    register(&mut app);
    app.finish();
    app.cleanup();

    let path = AssetPath::from_path_buf(embedded_path!("lifetime.wesl")).with_source("embedded");
    let handle = app
        .world()
        .resource::<AssetServer>()
        .get_handle::<Shader>(path)
        .expect("library must stay resident while the app is alive");
    let id = handle.id();
    let Handle::Strong(strong) = handle else {
        panic!("an imported library needs a strong handle");
    };
    let weak = Arc::downgrade(&strong);
    drop(strong);
    let start = Instant::now();
    loop {
        app.update();
        if app.world().resource::<AssetServer>().is_loaded(id) {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "shader load timed out"
        );
        std::thread::yield_now();
    }
    assert!(weak.upgrade().is_some());
    (app, weak)
}

#[test]
fn shader_libraries_live_only_as_long_as_their_own_view() {
    let (first, primary) = open();
    for _ in 0..16 {
        let (second, secondary) = open();
        assert!(!Weak::ptr_eq(&primary, &secondary));
        drop(second);
        assert!(
            secondary.upgrade().is_none(),
            "closed game still owns a shader"
        );
        assert!(primary.upgrade().is_some(), "other game lost its shader");
    }
    drop(first);
    assert!(primary.upgrade().is_none());
}
