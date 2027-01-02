//! The renderer draws every pixel as if anything could be in the scene. These
//! edits skip what cannot change the picture. Each replaces a piece of a shader
//! of Bevy when it is loaded. A piece that another version of Bevy writes
//! differently stays as it is.
use bevy::{
    prelude::*,
    shader::{Shader, Source},
};
use std::borrow::Cow;

struct Edit {
    file: &'static str,
    old: &'static str,
    new: &'static str,
}
const EDITS: &[Edit] = &[
    // Without reflection probes near the pixel there is one map, of the sky.
    Edit {
        file: "bevy_pbr/light_probe/environment_map.wesl",
        old: "    // Find all reflection probes that contain the fragment. We're going to
    // accumulate all the radiance and irradiance from them in a weighted sum.
",
        new: include_str!("lean_shaders/sky_map.wesl"),
    },
    // What looks away from the sun is dark without asking for a shadow.
    Edit {
        file: "bevy_pbr/render/pbr_functions.wesl",
        old: "        var shadow: f32 = 1.0;
        if ((in.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u
                && (view_bindings::lights.directional_lights[i].flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u) {",
        new: "        // A clear coat has a normal of its own.
        @if(STANDARD_MATERIAL_CLEARCOAT)
        let rnkit_lit = true;
        @else
        let rnkit_lit = dot(in.N, (*light).direction_to_light) > 0.0;
        var shadow: f32 = f32(rnkit_lit);
        if (rnkit_lit && (in.flags & MESH_FLAGS_SHADOW_RECEIVER_BIT) != 0u
                && (view_bindings::lights.directional_lights[i].flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u) {",
    },
    // A ray of two pixels needs no sixteen steps.
    Edit {
        file: "bevy_pbr/render/pbr_functions.wesl",
        old: "    @if(BLUE_NOISE_TEXTURE)
    let noise_size = textureDimensions(view_bindings::blue_noise_texture, 0);",
        new: "    let rnkit_away = distance(world_position, view_bindings::view.world_position);
    let rnkit_pixels = view_bindings::contact_shadows_settings.length / max(rnkit_away, 0.001)
        * view_bindings::view.clip_from_view[1][1] * 0.5 * view_bindings::view.viewport.w;
    if rnkit_pixels < 1.0 {
        return 1.0;
    }
    @if(BLUE_NOISE_TEXTURE)
    let noise_size = textureDimensions(view_bindings::blue_noise_texture, 0);",
    },
    Edit {
        file: "bevy_pbr/render/pbr_functions.wesl",
        old: "    rm.linear_steps = contact_shadow_steps;",
        new: "    rm.linear_steps = clamp(u32(rnkit_pixels * 0.5), 2u, contact_shadow_steps);",
    },
    // A contact shadow read the depth five times at every step. Above the
    // nearest surface one of them already says that nothing is in the way.
    Edit {
        file: "bevy_pbr/ssr/raymarch.wesl",
        old: "    let linear_depth = 1.0 / depth_sample_linear(interp_uv, (*distance_fn).depth_tex_size);
    let unfiltered_depth = 1.0 / depth_sample_nearest(interp_uv, (*distance_fn).depth_tex_size);
",
        new: "    let unfiltered_depth = 1.0 / depth_sample_nearest(interp_uv, (*distance_fn).depth_tex_size);
    if ((*distance_fn).march_behind_surfaces && ray_depth <= unfiltered_depth) {
        return DistanceWithPenetration(1.0, true, 0.0);
    }
    let linear_depth = 1.0 / depth_sample_linear(interp_uv, (*distance_fn).depth_tex_size);
",
    },
];

pub(super) fn install(app: &mut App) {
    // A game without a picture, as in a test, has no shaders.
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    // In the frame that they arrive, before the renderer takes them over.
    app.add_systems(PreUpdate, edit);
}
fn edit(mut events: MessageReader<AssetEvent<Shader>>, shaders: Option<ResMut<Assets<Shader>>>) {
    let Some(mut shaders) = shaders else { return };
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        let Some(shader) = shaders.get(*id) else {
            continue;
        };
        let Some(text) = leaner(&shader.path, shader.source.as_str()) else {
            continue;
        };
        if let Some(mut shader) = shaders.get_mut(*id) {
            shader.source = Source::Wesl(Cow::Owned(text));
        }
    }
}
fn leaner(path: &str, source: &str) -> Option<String> {
    let mut text = Cow::Borrowed(source);
    for edit in EDITS.iter().filter(|e| path.ends_with(e.file)) {
        if text.contains(edit.old) {
            text = Cow::Owned(text.replacen(edit.old, edit.new, 1));
        } else {
            debug!("{} has changed, so it is drawn as Bevy does", edit.file);
        }
    }
    match text {
        Cow::Owned(text) => Some(text),
        Cow::Borrowed(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        render::{RenderPlugin, settings::WgpuSettings},
        window::ExitCondition,
    };

    /// Another version of Bevy would take the speed away without a word.
    #[test]
    fn every_edit_finds_its_place() {
        let mut app = App::new();
        let none = WgpuSettings {
            backends: None,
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
                    render_creation: none.into(),
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::log::LogPlugin>(),
        );
        app.finish();
        app.cleanup();
        let find = |app: &App, file: &str| {
            let shaders = app.world().get_resource::<Assets<Shader>>()?;
            let found = shaders.iter().find(|(_, s)| s.path.ends_with(file));
            found.map(|(_, s)| s.source.as_str().to_owned())
        };
        for edit in EDITS {
            let start = std::time::Instant::now();
            let text = loop {
                app.update();
                if let Some(text) = find(&app, edit.file) {
                    break text;
                }
                assert!(start.elapsed().as_secs() < 20, "{} is missing", edit.file);
                std::thread::sleep(std::time::Duration::from_millis(5));
            };
            assert_eq!(text.matches(edit.old).count(), 1, "{}", edit.file);
            let lean = leaner(edit.file, &text).unwrap();
            assert!(lean.contains(edit.new), "{}", edit.file);
        }
    }
}
