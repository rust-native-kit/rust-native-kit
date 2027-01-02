//! Reflection probes. Six cameras look around once, one after the other room.
//! The pictures become a cube map, which the renderer then blurs for rough
//! surfaces. Afterwards a probe costs no more than the light of the sky.
use super::*;
use crate::scene::Probe3D;
use bevy::{
    asset::RenderAssetUsages,
    camera::{Exposure, Hdr, ImageRenderTarget, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    light::{
        AtmosphereEnvironmentMapLight, EnvironmentMapLight, GeneratedEnvironmentMapLight,
        LightProbe, ParallaxCorrection,
    },
    render::{
        gpu_readback::{Readback, ReadbackComplete},
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
            TextureViewDimension,
        },
    },
};
use std::sync::{Arc, Mutex};

pub(super) fn install<S: SceneSource>(app: &mut App) {
    if app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        app.add_systems(Update, sync::<S>.in_set(Stage::Present));
    }
}

/// Where the faces of a cube map look, with their own right and up. A cube map
/// counts its z axis the other way.
const FACES: [[Vec3; 3]; 6] = [
    [Vec3::Z, Vec3::Y, Vec3::X],
    [Vec3::NEG_Z, Vec3::Y, Vec3::NEG_X],
    [Vec3::X, Vec3::Z, Vec3::Y],
    [Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y],
    [Vec3::X, Vec3::Y, Vec3::NEG_Z],
    [Vec3::NEG_X, Vec3::Y, Vec3::Z],
];
/// Pictures that a step needs until the renderer has certainly done it.
const PASSES: u32 = 4;
type Pixels = Arc<Mutex<[Option<Vec<u8>>; 6]>>;

enum Step {
    /// The cameras look around.
    Looking {
        cameras: Vec<Entity>,
        images: Vec<Handle<Image>>,
        pictures: u32,
    },
    /// Their pictures come back from the card.
    Reading {
        readers: Vec<Entity>,
        pixels: Pixels,
    },
    /// The renderer blurs the cube map.
    Blurring { maker: Entity, pictures: u32 },
}
struct Entry {
    /// What the map was made for: place, size and revision.
    made: Option<(Mat4, u32, u64)>,
    entity: Option<Entity>,
    settings: Probe3D,
    seen: bool,
}
#[derive(Default)]
struct Probes {
    entries: HashMap<NodeId, Entry>,
    work: Option<(NodeId, Step)>,
}
impl Step {
    fn stop(self, commands: &mut Commands) {
        let all = match self {
            Self::Looking { cameras, .. } => cameras,
            Self::Reading { readers, .. } => readers,
            Self::Blurring { maker, .. } => vec![maker],
        };
        for entity in all {
            commands.entity(entity).try_despawn();
        }
    }
}

type Eye<'a> = (
    &'a Camera,
    &'a Exposure,
    Option<&'a EnvironmentMapLight>,
    Option<&'a bevy::pbr::AtmosphereSettings>,
    Option<&'a bevy::pbr::DistanceFog>,
);
#[allow(clippy::too_many_arguments)]
fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    settled: Option<Res<picture::Settled>>,
    startup: Option<Res<crate::host::RendererStartup>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    eyes: Query<Eye, With<SceneEye>>,
    skies: Query<(), With<AtmosphereEnvironmentMapLight>>,
    maps: Query<&EnvironmentMapLight, Without<SceneEye>>,
    mut probes: Local<Probes>,
    mut waiting: Local<Option<crate::host::LoadingTicket>>,
) {
    let Ok((camera, exposure, light, air, fog)) = eyes.single() else {
        return;
    };
    let player = session.game.scene.scene_player();
    let player = player.filter(|_| camera.is_active);
    let probes = &mut *probes;
    let revision = player.map_or(0, ScenePlayer::probe_revision);
    for (id, settings, world) in player.into_iter().flat_map(ScenePlayer::probes) {
        let place = placed(world);
        let entry = probes.entries.entry(id).or_insert(Entry {
            made: None,
            entity: None,
            settings,
            seen: true,
        });
        entry.seen = true;
        if entry.settings != settings {
            entry.settings = settings;
            if let Some(entity) = entry.entity
                && let Ok(map) = maps.get(entity)
            {
                let map = map.clone();
                commands.entity(entity).insert(lit(settings, exposure, map));
            }
        }
        let wanted = (place, settings.detail.pixels(), revision);
        if entry.made == Some(wanted) || probes.work.is_some() {
            continue;
        }
        // A probe that moves with a door looks around when it rests.
        entry.made = Some(wanted);
        if waiting.is_none()
            && entry.entity.is_none()
            && let Some(startup) = &startup
        {
            // A game begins with its rooms lit.
            *waiting = Some(startup.begin_loading());
        }
        let (_, rotation, middle) = place.to_scale_rotation_translation();
        let size = settings.detail.pixels();
        let pictures: Vec<_> = (0..6)
            .map(|_| {
                let mut image =
                    Image::new_target_texture(size, size, TextureFormat::Rgba16Float, None);
                image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
                images.add(image)
            })
            .collect();
        let cameras = FACES.iter().zip(&pictures).enumerate();
        let cameras = cameras
            .map(|(i, ([right, up, ahead], image))| {
                let look = Quat::from_mat3(&Mat3::from_cols(*right, *up, -*ahead));
                let mut eye = commands.spawn((
                    Camera3d::default(),
                    Camera {
                        order: -20 + i as isize,
                        clear_color: camera.clear_color,
                        ..default()
                    },
                    RenderTarget::Image(ImageRenderTarget {
                        handle: image.clone(),
                        scale_factor: 1.,
                    }),
                    Projection::Perspective(PerspectiveProjection {
                        fov: std::f32::consts::FRAC_PI_2,
                        aspect_ratio: 1.,
                        near: 0.05,
                        ..default()
                    }),
                    Transform::from_translation(middle).with_rotation(rotation * look),
                    Hdr,
                    Msaa::Off,
                    Tonemapping::None,
                    *exposure,
                ));
                if let Some(light) = light {
                    eye.insert(light.clone());
                }
                if let Some(air) = air {
                    eye.insert(air.clone());
                }
                if let Some(fog) = fog {
                    eye.insert(fog.clone());
                }
                eye.id()
            })
            .collect();
        let step = Step::Looking {
            cameras,
            images: pictures,
            pictures: 0,
        };
        probes.work = Some((id, step));
    }
    probes.entries.retain(|_, entry| {
        if !entry.seen
            && let Some(entity) = entry.entity
        {
            commands.entity(entity).try_despawn();
        }
        std::mem::take(&mut entry.seen)
    });
    let Some((id, mut step)) = probes.work.take() else {
        *waiting = None;
        return;
    };
    let Some(entry) = probes.entries.get_mut(&id) else {
        step.stop(&mut commands);
        return;
    };
    // A view that only draws on demand would stop in the middle.
    session.game.handle().request_frame();
    // Shapes without their shaders are missing in a picture.
    let ready = skies.is_empty() && settled.is_none_or(|s| s.ready());
    step = match step {
        Step::Looking {
            cameras,
            images: pictures,
            pictures: count,
        } if count >= PASSES => {
            for camera in cameras {
                commands.entity(camera).despawn();
            }
            let pixels = Pixels::default();
            let readers = pictures.into_iter().enumerate().map(|(i, image)| {
                let out = pixels.clone();
                let keep = move |event: On<ReadbackComplete>, mut commands: Commands| {
                    let mut all = out.lock().unwrap_or_else(|e| e.into_inner());
                    all[i] = Some(event.data.clone());
                    commands.entity(event.entity).try_despawn();
                };
                commands.spawn(Readback::texture(image)).observe(keep).id()
            });
            Step::Reading {
                readers: readers.collect(),
                pixels,
            }
        }
        Step::Looking {
            cameras,
            images,
            pictures,
        } => Step::Looking {
            cameras,
            images,
            pictures: if ready { pictures + 1 } else { 0 },
        },
        Step::Reading { readers, pixels } => {
            let cube = {
                let mut all = pixels.lock().unwrap_or_else(|e| e.into_inner());
                all.iter().all(Option::is_some).then(|| {
                    let faces = all.iter_mut().filter_map(Option::take);
                    faces.collect::<Vec<_>>()
                })
            };
            match cube {
                None => Step::Reading { readers, pixels },
                Some(faces) => {
                    let size = entry.made.map_or(64, |(_, size, _)| size);
                    let map = GeneratedEnvironmentMapLight {
                        environment_map: images.add(cube_map(size, faces.concat())),
                        ..default()
                    };
                    Step::Blurring {
                        maker: commands.spawn(map).id(),
                        pictures: 0,
                    }
                }
            }
        }
        Step::Blurring { maker, pictures } => {
            if pictures < PASSES {
                let pictures = if ready && maps.contains(maker) {
                    pictures + 1
                } else {
                    0
                };
                Step::Blurring { maker, pictures }
            } else {
                if let Ok(map) = maps.get(maker)
                    && let Some((place, ..)) = entry.made
                {
                    if let Some(old) = entry.entity.take() {
                        commands.entity(old).try_despawn();
                    }
                    let (scale, rotation, translation) = place.to_scale_rotation_translation();
                    let probe = (
                        Transform {
                            translation,
                            rotation,
                            scale,
                        },
                        Visibility::default(),
                        lit(entry.settings, exposure, map.clone()),
                    );
                    entry.entity = Some(commands.spawn(probe).id());
                }
                commands.entity(maker).despawn();
                return;
            }
        }
    };
    probes.work = Some((id, step));
}
/// The axes of the box, without the numbers that a parent's turning leaves.
fn placed(world: Mat4) -> Mat4 {
    let (scale, rotation, at) = world.to_scale_rotation_translation();
    Mat4::from_scale_rotation_translation(scale.abs().max(Vec3::splat(0.01)), rotation, at)
}
fn lit(
    settings: Probe3D,
    exposure: &Exposure,
    map: EnvironmentMapLight,
) -> (LightProbe, ParallaxCorrection, EnvironmentMapLight) {
    (
        LightProbe {
            falloff: Vec3::splat(settings.fade),
        },
        if settings.walls {
            ParallaxCorrection::Auto
        } else {
            ParallaxCorrection::None
        },
        EnvironmentMapLight {
            // The cameras already took the exposure away.
            intensity: settings.brightness / exposure.exposure(),
            ..map
        },
    )
}
fn cube_map(size: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::default(),
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_face_is_a_turned_camera() {
        for [right, up, ahead] in FACES {
            assert_eq!(right.cross(up), -ahead);
        }
    }
}
