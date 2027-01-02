//! Nothing of a view is seen before its first picture is complete.
use crate::{FrameControl, host::RendererStartup};
use bevy::prelude::*;
#[cfg(not(target_os = "android"))]
use bevy::render::{
    Render, RenderApp, RenderSystems,
    render_resource::SurfaceTexture,
    renderer::{RenderGraph, RenderGraphSystems},
    view::ExtractedWindow,
};
use std::time::Duration;

/// A broken shader or file must not hide a game forever.
const LONGEST: Duration = Duration::from_secs(8);

/// Shaders are compiled while the game draws. Until then ground, sky and light
/// are missing one after the other, in another order each time. Draw without
/// showing it, and begin the time of the game with the first whole picture.
/// Game views do this by themselves.
pub fn cover_until_ready(app: &mut App) {
    if !crate::host::warm_up(app, LONGEST, false) {
        return;
    }
    app.init_resource::<FrameControl>();
    let clock = app.world().resource::<FrameControl>().clone();
    clock.cover(true);
    let open = clock.clone();
    app.add_systems(
        Last,
        move |startup: Res<RendererStartup>, mut done: Local<bool>| {
            if *done {
                return;
            }
            if startup.blocks_simulation() {
                // Also in a view that only draws on demand.
                open.warm_up(2);
            } else {
                *done = true;
                open.cover(false);
                // Android shows the third of them.
                open.warm_up(if cfg!(target_os = "android") { 5 } else { 2 });
            }
        },
    );
    // Vulkan never gets a picture back that is not presented, and stops after
    // a few. The Android view keeps itself out of sight instead.
    #[cfg(not(target_os = "android"))]
    skip_covered(app, clock);
}

#[cfg(not(target_os = "android"))]
fn skip_covered(app: &mut App, clock: FrameControl) {
    #[derive(Resource, Default)]
    struct Kept(Vec<SurfaceTexture>);
    let keep = move |mut windows: Query<&mut ExtractedWindow>, mut kept: ResMut<Kept>| {
        if !clock.is_covered() {
            return;
        }
        for mut window in &mut windows {
            kept.0.extend(window.swap_chain_texture.take());
            window.swap_chain_texture_view = None;
        }
    };
    // The commands of the frame still use it until they are submitted.
    let release = |mut kept: ResMut<Kept>| {
        if !kept.0.is_empty() {
            kept.0.clear();
        }
    };
    let render = app.sub_app_mut(RenderApp);
    render
        .init_resource::<Kept>()
        .add_systems(RenderGraph, keep.in_set(RenderGraphSystems::Finish))
        .add_systems(Render, release.in_set(RenderSystems::Cleanup));
}
