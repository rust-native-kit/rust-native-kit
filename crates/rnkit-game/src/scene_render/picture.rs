//! Turns the settings of a scene into the effects of the renderer, as far as
//! the graphics quality of the device allows.
use super::{resolution::Gathered, *};
use crate::host::{LoadingTicket, RendererStartup};
use crate::{
    render::GraphicsTier,
    scene::{Picture, Smoothing, Tone},
};
use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
        fxaa::Fxaa,
        smaa::{Smaa, SmaaPreset},
        taa::TemporalAntiAliasing,
    },
    camera::{Exposure, Hdr},
    core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
        DirectionalLightShadowMap, EnvironmentMapLight, atmosphere::ScatteringMedium,
    },
    pbr::{
        AtmosphereSettings, ContactShadows, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel as Occlusion,
    },
    post_process::{
        auto_exposure::{AutoExposure, AutoExposurePlugin},
        bloom::Bloom,
        dof::{DepthOfField, DepthOfFieldMode},
        effect_stack::{ChromaticAberration, Vignette},
        motion_blur::MotionBlur,
    },
    render::{
        camera::{MipBias, TemporalJitter},
        view::{ColorGrading, ColorGradingGlobal},
    },
};

/// Graphics quality of 3D scenes. Effects and shadows follow it, the look of
/// the scene stays. Change it at any time, such as from a settings screen.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneQuality(pub GraphicsTier);
impl Default for SceneQuality {
    fn default() -> Self {
        Self(if cfg!(any(target_os = "ios", target_os = "android")) {
            GraphicsTier::Balanced
        } else {
            GraphicsTier::High
        })
    }
}

/// The one sky of a scene.
#[derive(Component)]
struct SceneSky;

pub(super) fn install<S: SceneSource>(app: &mut App) {
    app.init_resource::<SceneQuality>();
    if app.is_plugin_added::<bevy::render::RenderPlugin>()
        && !app.is_plugin_added::<AutoExposurePlugin>()
    {
        app.add_plugins(AutoExposurePlugin);
    }
    super::sky_tables::install(app);
    super::lean_shaders::install(app);
    let settled = Settled::default();
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        use bevy::render::{Render, RenderSystems};
        render
            .insert_resource(settled.clone())
            .add_systems(Render, watch.in_set(RenderSystems::Cleanup));
        app.insert_resource(settled);
    }
    app.add_systems(
        Update,
        (apply::<S>, sky_light::<S>, finish_picture::<S>)
            .chain()
            .in_set(Stage::Present),
    );
}

type Eye<'a> = (Entity, &'a Camera);
#[derive(PartialEq, Clone, Copy)]
struct Applied {
    picture: Option<Picture>,
    quality: GraphicsTier,
    /// Drawn with fewer pixels than shown.
    small: bool,
    /// Decals and water look at the depth of the picture.
    depth: bool,
    /// Strength of the light of the sky.
    sky: Option<f32>,
}

#[allow(clippy::too_many_arguments)]
fn apply<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    quality: Res<SceneQuality>,
    scale: Res<SceneScale>,
    mut commands: Commands,
    eyes: Query<Eye, With<SceneEye>>,
    skies: Query<Entity, With<SceneSky>>,
    suns: Query<Entity, With<DirectionalLight>>,
    mut media: Option<ResMut<Assets<ScatteringMedium>>>,
    mut maps: Option<ResMut<DirectionalLightShadowMap>>,
    mut last: Local<Option<Applied>>,
    mut adapted: Local<bool>,
) {
    let Ok((eye, camera)) = eyes.single() else {
        return;
    };
    if !camera.is_active {
        return;
    }
    let player = session.game.scene.scene_player();
    let now = Applied {
        picture: player.and_then(ScenePlayer::picture),
        quality: quality.0,
        small: scale.get() < 1.,
        depth: player.is_some_and(|p| p.has_decals() || p.has_water() || p.has_mirrors()),
        sky: player
            .and_then(ScenePlayer::environment)
            .filter(|e| e.sky)
            .map(|e| e.ambient),
    };
    if *last == Some(now) {
        return;
    }
    let before = last.replace(now);
    let tier = now.quality;
    let mut camera = commands.entity(eye);
    let look = |a: Applied| (a.picture, a.quality, a.small, a.depth);
    if before.map(look) != Some(look(now)) {
        effects(&mut camera, now.picture, tier, now.small);
        if now.depth {
            camera.insert(DepthPrepass);
        }
        let adapt = now.picture.is_some_and(|p| p.auto_exposure);
        if adapt {
            camera.insert(AutoExposure::default());
        } else if *adapted {
            // Bevy 0.20 keeps the last exposure of a camera forever once this
            // component is gone. One that may not change anything does.
            camera.insert(AutoExposure {
                range: -0.001..=0.001,
                // Within a second. Much faster ones swing out of control.
                speed_brighten: 6.,
                speed_darken: 6.,
                ..default()
            });
        }
        *adapted |= adapt;
        if let Some(maps) = &mut maps {
            maps.size = match tier {
                GraphicsTier::Economy => 1024,
                GraphicsTier::Balanced | GraphicsTier::High => 2048,
                GraphicsTier::Ultra => 4096,
            };
        }
        for sun in &suns {
            commands.entity(sun).insert(cascades(tier));
        }
    }
    if before.and_then(|b| b.sky).is_some() == now.sky.is_some() && before.is_some() {
        return;
    }
    let mut camera = commands.entity(eye);
    match (now.sky, &mut media) {
        (Some(_), Some(media)) => {
            camera.insert((Hdr, sky_tables()));
            if skies.is_empty() {
                let air = media.add(ScatteringMedium::earth(256, 256));
                let sky = Atmosphere {
                    // Below the horizon, far land in haze. Close to the sky
                    // above it, or a gray band ends every lake and field.
                    ground_albedo: vec3(0.2, 0.34, 0.58),
                    ..Atmosphere::earth(air)
                };
                commands.spawn((SceneSky, sky));
            }
        }
        _ => {
            camera.remove::<(AtmosphereSettings, EnvironmentMapLight)>();
            for sky in &skies {
                commands.entity(sky).despawn();
            }
        }
    }
}

/// The sky is looked up in tables that are made for every picture. Half the
/// work of the usual sizes, and at most a few of 255 steps of difference.
fn sky_tables() -> AtmosphereSettings {
    AtmosphereSettings {
        transmittance_lut_size: uvec2(256, 64),
        transmittance_lut_samples: 20,
        multiscattering_lut_dirs: 32,
        multiscattering_lut_samples: 12,
        sky_view_lut_size: uvec2(256, 128),
        aerial_view_lut_samples: 4,
        ..default()
    }
}

/// Makes the light of the sky once, and again after the sun moved.
#[derive(Component)]
struct SkyLightMaker;
#[derive(Default)]
struct SkyLight {
    /// Direction and color of the sun, and the size it was made for.
    made: Option<(Vec3, Vec3, u32)>,
    maker: Option<(Entity, u32)>,
    /// A game begins with the light of its sky, not without it.
    first: First,
}
#[derive(Default)]
enum First {
    #[default]
    Unknown,
    Waiting(#[allow(dead_code)] LoadingTicket),
    Done,
}
/// Pictures until the renderer has certainly finished a new map.
const MAKING: u32 = 4;

/// The renderer has no more pipelines to compile.
#[derive(Resource, Clone, Default)]
pub(super) struct Settled(std::sync::Arc<std::sync::atomic::AtomicBool>);
impl Settled {
    pub(super) fn ready(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }
}
fn watch(cache: Res<bevy::render::render_resource::PipelineCache>, settled: Res<Settled>) {
    use bevy::render::render_resource::CachedPipelineState;
    let ready = cache
        .pipelines()
        .all(|p| matches!(p.state, CachedPipelineState::Ok(_)));
    settled.0.store(ready, std::sync::atomic::Ordering::Relaxed);
}

/// A map of the whole sky takes as long to make as the rest of the picture.
/// Nobody sees whether the light is from a sun one degree further.
fn sky_light<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    quality: Res<SceneQuality>,
    settled: Option<Res<Settled>>,
    startup: Option<Res<RendererStartup>>,
    mut commands: Commands,
    mut eyes: Query<(Entity, &Camera, Option<&mut EnvironmentMapLight>), With<SceneEye>>,
    makers: Query<Option<&EnvironmentMapLight>, (With<SkyLightMaker>, Without<SceneEye>)>,
    suns: Query<(&DirectionalLight, &GlobalTransform, &InheritedVisibility)>,
    mut light: Local<SkyLight>,
) {
    let environment = session
        .game
        .scene
        .scene_player()
        .and_then(ScenePlayer::environment)
        .filter(|e| e.sky);
    let Ok((eye, camera, own)) = eyes.single_mut() else {
        light.first = First::Done;
        return;
    };
    if matches!(light.first, First::Unknown) {
        light.first = match startup {
            Some(startup) => First::Waiting(startup.begin_loading()),
            None => First::Done,
        };
    }
    let Some(environment) = environment.filter(|_| camera.is_active) else {
        light.first = First::Done;
        if let Some((maker, _)) = light.maker.take() {
            commands.entity(maker).try_despawn();
        }
        light.made = None;
        return;
    };
    let strength = environment.ambient;
    if let Some(mut own) = own
        && own.intensity != strength
    {
        own.intensity = strength;
    }
    if let Some((maker, pictures)) = light.maker {
        let Ok(map) = makers.get(maker) else {
            light.maker = None;
            return;
        };
        let ready = settled.is_none_or(|s| s.0.load(std::sync::atomic::Ordering::Relaxed));
        let Some(map) = map.filter(|_| ready) else {
            light.maker = Some((maker, 0));
            return;
        };
        light.maker = Some((maker, pictures + 1));
        if pictures >= MAKING {
            // The camera keeps the maps, and nobody makes them any more.
            commands.entity(eye).insert(EnvironmentMapLight {
                intensity: strength,
                ..map.clone()
            });
            commands.entity(maker).despawn();
            light.maker = None;
            light.first = First::Done;
        }
        return;
    }
    let (direction, color) = suns
        .iter()
        .filter(|(.., visible)| visible.get())
        .map(|(sun, place, _)| {
            let color = sun.color.to_linear().to_vec3() * sun.illuminance;
            (place.forward().as_vec3(), color)
        })
        .fold((Vec3::ZERO, Vec3::ZERO), |a, b| (a.0 + b.0, a.1 + b.1));
    let size = match quality.0 {
        GraphicsTier::Economy | GraphicsTier::Balanced => 64,
        GraphicsTier::High => 256,
        GraphicsTier::Ultra => 512,
    };
    let same = light.made.is_some_and(|(d, c, s)| {
        s == size && d.distance(direction) < 0.0175 && (c - color).length() <= c.length() * 0.02
    });
    if same {
        return;
    }
    light.made = Some((direction, color, size));
    let map = AtmosphereEnvironmentMapLight {
        size: UVec2::splat(size),
        ..default()
    };
    light.maker = Some((commands.spawn((SkyLightMaker, map)).id(), 0));
}

/// A view that only draws on demand would stop with half of the light of the
/// sky, or before smoothing over several pictures has settled.
#[allow(clippy::type_complexity)]
fn finish_picture<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    makers: Query<(), With<SkyLightMaker>>,
    eyes: Query<(Ref<Transform>, Ref<Camera>, Has<TemporalJitter>), With<SceneEye>>,
    mut last: Local<Option<super::Stamp>>,
    mut left: Local<u32>,
) {
    let scene = &session.game.scene;
    let stamp = scene.scene_player().map(ScenePlayer::stamp);
    let mut changed = *last != stamp || !makers.is_empty();
    *last = stamp;
    let mut steady = false;
    if let Ok((view, camera, smooth)) = eyes.single() {
        changed |= view.is_changed() || camera.is_changed();
        steady = smooth && camera.is_active;
    }
    if changed {
        // Eight places in a pixel, twice.
        *left = if steady || !makers.is_empty() { 16 } else { 0 };
    }
    if *left > 0 {
        *left -= 1;
        session.game.handle().request_frame();
    }
}

/// Fewer, closer shadow maps on slow devices.
pub(super) fn cascades(tier: GraphicsTier) -> bevy::light::CascadeShadowConfig {
    let (count, far) = match tier {
        GraphicsTier::Economy => (1, 40.),
        GraphicsTier::Balanced => (2, 80.),
        GraphicsTier::High | GraphicsTier::Ultra => (4, 150.),
    };
    CascadeShadowConfigBuilder {
        num_cascades: count,
        maximum_distance: far,
        first_cascade_far_bound: if count == 1 { far } else { 10. },
        ..default()
    }
    .into()
}

fn effects(camera: &mut EntityCommands, picture: Option<Picture>, tier: GraphicsTier, small: bool) {
    camera.remove::<(
        Gathered,
        TemporalAntiAliasing,
        TemporalJitter,
        MipBias,
        Fxaa,
        Smaa,
        ContrastAdaptiveSharpening,
        Bloom,
        ScreenSpaceAmbientOcclusion,
        ContactShadows,
        MotionBlur,
        DepthOfField,
        Vignette,
        ChromaticAberration,
    )>();
    camera.remove::<(DepthPrepass, NormalPrepass, MotionVectorPrepass)>();
    let Some(p) = picture else {
        camera.insert((
            Tonemapping::default(),
            ColorGrading::default(),
            Exposure::default(),
        ));
        return;
    };
    let mut grading = ColorGrading {
        global: ColorGradingGlobal {
            exposure: p.exposure,
            temperature: p.warmth * 0.25,
            post_saturation: p.saturation,
            ..default()
        },
        ..default()
    };
    for section in grading.all_sections_mut() {
        section.contrast = p.contrast;
    }
    camera.insert((
        Hdr,
        // White paper in the sun is just below white.
        Exposure { ev100: 10.5 },
        grading,
        match p.tone {
            Tone::Natural => Tonemapping::TonyMcMapface,
            Tone::Film => Tonemapping::AcesFitted,
            Tone::Soft => Tonemapping::AgX,
            Tone::Exact => Tonemapping::KhronosPbrNeutral,
        },
    ));
    let phone = tier <= GraphicsTier::Balanced;
    match p.smoothing {
        Smoothing::Off => {}
        Smoothing::Fast => {
            camera.insert(Fxaa::default());
        }
        Smoothing::Auto if phone => {
            camera.insert(Fxaa::default());
        }
        Smoothing::Sharp => {
            camera.insert(Smaa {
                preset: match tier {
                    GraphicsTier::Economy => SmaaPreset::Low,
                    GraphicsTier::Balanced => SmaaPreset::Medium,
                    GraphicsTier::High => SmaaPreset::High,
                    GraphicsTier::Ultra => SmaaPreset::Ultra,
                },
            });
        }
        // The same work also restores the resolution.
        Smoothing::Auto | Smoothing::Steady if small => {
            camera.insert(Gathered);
        }
        Smoothing::Auto | Smoothing::Steady => {
            camera.insert(TemporalAntiAliasing::default());
        }
    }
    if p.sharpen > 0. && p.smoothing != Smoothing::Off {
        camera.insert(ContrastAdaptiveSharpening {
            sharpening_strength: p.sharpen,
            ..default()
        });
    }
    if p.bloom > 0. && tier > GraphicsTier::Economy {
        camera.insert(Bloom {
            intensity: p.bloom * 0.5,
            max_mip_dimension: if phone { 256 } else { 512 },
            ..Bloom::NATURAL
        });
    }
    if p.vignette > 0. {
        camera.insert(Vignette {
            intensity: p.vignette,
            ..default()
        });
    }
    if p.fringe > 0. {
        camera.insert(ChromaticAberration {
            intensity: p.fringe * 0.05,
            ..default()
        });
    }
    // The rest reads the depth of the picture, which phones pay dearly for.
    if phone {
        return;
    }
    if p.occlusion {
        camera.insert(ScreenSpaceAmbientOcclusion {
            quality_level: if tier == GraphicsTier::Ultra {
                Occlusion::High
            } else {
                if matches!(p.smoothing, Smoothing::Auto | Smoothing::Steady) {
                    // Gathered over several pictures, half the samples look alike.
                    Occlusion::Low
                } else {
                    Occlusion::Medium
                }
            },
            ..default()
        });
    }
    if p.contact_shadows {
        camera.insert(ContactShadows {
            // The picture is gathered over several, which fills in the rest.
            linear_steps: if tier == GraphicsTier::Ultra { 16 } else { 8 },
            ..default()
        });
    }
    if p.motion_blur > 0. {
        camera.insert(MotionBlur {
            shutter_angle: p.motion_blur,
            samples: if tier == GraphicsTier::Ultra { 4 } else { 2 },
        });
    }
    if p.focus > 0. {
        camera.insert(DepthOfField {
            mode: if tier == GraphicsTier::Ultra {
                DepthOfFieldMode::Bokeh
            } else {
                DepthOfFieldMode::Gaussian
            },
            focal_distance: p.focus,
            aperture_f_stops: p.aperture,
            ..default()
        });
    }
}
