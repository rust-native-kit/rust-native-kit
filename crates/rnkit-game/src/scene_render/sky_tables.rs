//! The renderer looks the sky up in four tables and makes all of them again
//! for every picture. They only change with the sun, the air and the camera.
use bevy::{
    ecs::entity::EntityHashMap,
    pbr::{
        ExtractedAtmosphere, ExtractedDirectionalLight, GpuAtmosphereSettings,
        resources::AtmosphereTextures,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PipelineCache, TextureId},
        view::ExtractedView,
    },
};

#[derive(Clone, PartialEq)]
struct Air {
    tables: [TextureId; 2],
    sizes: [UVec2; 2],
    radius: [f32; 2],
    ground: Vec3,
    medium: AssetId<bevy::light::atmosphere::ScatteringMedium>,
}
#[derive(Clone, PartialEq)]
struct Seen {
    tables: [TextureId; 2],
    sizes: (UVec2, UVec3),
    place: Mat4,
    eye: Mat4,
    lens: Mat4,
    suns: Vec<[f32; 7]>,
}
#[derive(Default)]
struct Made {
    air: Option<Air>,
    seen: Option<Seen>,
}

pub(super) fn install(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        // After the sizes went to the shaders, and before the work is given
        // out, which takes the amount of it from the same component.
        render.add_systems(Render, keep.in_set(RenderSystems::PrepareBindGroups));
    }
}
fn keep(
    mut views: Query<(
        Entity,
        &ExtractedView,
        &ExtractedAtmosphere,
        &AtmosphereTextures,
        &mut GpuAtmosphereSettings,
    )>,
    lights: Query<&ExtractedDirectionalLight>,
    shaders: Res<PipelineCache>,
    mut made: Local<EntityHashMap<Made>>,
) {
    // Without its shaders a table stays empty.
    if shaders.waiting_pipelines().next().is_some() {
        made.clear();
        return;
    }
    made.retain(|view, _| views.contains(*view));
    for (view, eye, air, tables, mut work) in &mut views {
        let made = made.entry(view).or_default();
        let now = Air {
            tables: [
                tables.transmittance_lut.texture.id(),
                tables.multiscattering_lut.texture.id(),
            ],
            sizes: [work.transmittance_lut_size, work.multiscattering_lut_size],
            radius: [air.inner_radius, air.outer_radius],
            ground: air.ground_albedo,
            medium: air.medium,
        };
        let seen = Seen {
            tables: [
                tables.sky_view_lut.texture.id(),
                tables.aerial_view_lut.texture.id(),
            ],
            sizes: (work.sky_view_lut_size, work.aerial_view_lut_size),
            place: air.world_to_atmosphere,
            eye: eye.world_from_view.to_matrix(),
            lens: eye.clip_from_view,
            suns: lights
                .iter()
                .map(|sun| {
                    let (to, color) = (sun.transform.back(), sun.color);
                    [
                        to.x,
                        to.y,
                        to.z,
                        color.red * sun.illuminance,
                        color.green * sun.illuminance,
                        color.blue * sun.illuminance,
                        sun.sun_disk_angular_size,
                    ]
                })
                .collect(),
        };
        let same_air = made.air.as_ref() == Some(&now);
        if same_air {
            work.transmittance_lut_size = UVec2::ZERO;
            work.multiscattering_lut_size = UVec2::ZERO;
            if made.seen.as_ref() == Some(&seen) {
                work.sky_view_lut_size = UVec2::ZERO;
                work.aerial_view_lut_size = UVec3::ZERO;
            }
        }
        *made = Made {
            air: Some(now),
            seen: Some(seen),
        };
    }
}
