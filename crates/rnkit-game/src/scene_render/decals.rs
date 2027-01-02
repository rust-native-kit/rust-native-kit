//! Decals as boxes that find the surfaces inside them in the depth of the
//! picture. Their number is not limited, and all shapes, models and terrains
//! take them.
use super::*;
use crate::{
    scene::{Decal3D, SceneDecal},
    streaming::surfaces::SurfaceImages,
};
use bevy::{
    asset::embedded_asset,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{
        ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
        MaterialPlugin,
    },
    render::render_resource::{
        AsBindGroup, CompareFunction, Face, RenderPipelineDescriptor, ShaderType,
        SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use std::sync::Arc;

type DecalMaterial = ExtendedMaterial<StandardMaterial, Projected>;

#[derive(Clone, Copy, Default, ShaderType, Debug)]
struct Values {
    settings: Vec4,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct Projected {
    #[uniform(100)]
    values: Values,
    #[texture(102)]
    #[sampler(101)]
    color_image: Handle<Image>,
    #[texture(103)]
    bump_image: Handle<Image>,
}
impl MaterialExtension for Projected {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_game/scene_render/decals/decal.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_oit() -> bool {
        false
    }
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The far sides of the box, also with the camera inside it. The shader
        // puts them at the depth of the surface.
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_compare = Some(CompareFunction::GreaterEqual);
            depth.depth_write_enabled = Some(false);
        }
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}

pub(super) fn install<S: SceneSource>(app: &mut App) {
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    embedded_asset!(app, "decals/decal.wesl");
    if !app.is_plugin_added::<MaterialPlugin<DecalMaterial>>() {
        app.add_plugins(MaterialPlugin::<DecalMaterial>::default());
    }
    app.add_systems(Update, sync::<S>.in_set(Stage::Present));
}

struct Entry {
    entity: Entity,
    decal: Arc<Decal3D>,
    seen: bool,
}
struct Paint {
    decal: Arc<Decal3D>,
    material: Handle<DecalMaterial>,
    used: bool,
}
#[derive(Default)]
struct Decals {
    entries: HashMap<NodeId, Entry>,
    paints: Vec<Paint>,
    images: u64,
    shape: Option<(Handle<Mesh>, Handle<Image>)>,
}

fn material(
    decal: &Decal3D,
    library: Option<&SurfaceImages>,
    white: &Handle<Image>,
) -> DecalMaterial {
    let [r, g, b] = decal.color;
    let find = |image: &Option<crate::scene::SpriteImage>, color| {
        library?.get(&image.as_ref()?.id, color, false)
    };
    let color = find(&decal.color_image, true);
    let bump = find(&decal.normal_image, false);
    let settings = Vec4::new(
        f32::from(color.is_some()),
        f32::from(bump.is_some()),
        decal.angle.to_radians().cos(),
        0.,
    );
    // While its image loads, a decal is not a gray spot.
    let waiting = decal.color_image.is_some() && color.is_none();
    let tint = Color::srgb_u8(r, g, b);
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: tint.with_alpha(if waiting { 0. } else { decal.opacity }),
            metallic: f32::from(decal.metallic) / 255.,
            perceptual_roughness: (f32::from(decal.roughness) / 255.).max(0.089),
            emissive: tint.to_linear() * decal.brightness,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: Projected {
            values: Values { settings },
            color_image: color.unwrap_or_else(|| white.clone()),
            bump_image: bump.unwrap_or_else(|| white.clone()),
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut decals: Local<Decals>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<DecalMaterial>>,
    library: Option<Res<SurfaceImages>>,
    eyes: Query<&Camera, With<SceneEye>>,
    mut matrices: Query<&mut ModelMatrix>,
) {
    let active = eyes.single().is_ok_and(|camera| camera.is_active);
    let player = session.game.scene.scene_player().filter(|_| active);
    let decals = &mut *decals;
    let loaded = library.as_ref().map_or(0, |l| l.revision);
    if decals.images != loaded {
        decals.images = loaded;
        if let Some((_, white)) = &decals.shape {
            for paint in &decals.paints {
                if let Some(mut stored) = materials.get_mut(&paint.material) {
                    *stored = material(&paint.decal, library.as_deref(), white);
                }
            }
        }
    }
    let mut changed = false;
    for (id, SceneDecal(decal), world) in player.into_iter().flat_map(ScenePlayer::decal_frames) {
        let (cube, white) = decals.shape.get_or_insert_with(|| {
            (
                meshes.add(Cuboid::new(1., 1., 1.)),
                super::terrain::white(&mut images),
            )
        });
        let old = decals.entries.get_mut(&id);
        if let Some(old) = old {
            old.seen = true;
            if let Ok(mut matrix) = matrices.get_mut(old.entity) {
                matrix.set_if_neq(ModelMatrix(world));
            }
            if Arc::ptr_eq(&old.decal, decal) || old.decal == *decal {
                continue;
            }
        }
        changed = true;
        let known = decals.paints.iter().find(|p| p.decal == *decal);
        let paint = match known {
            Some(paint) => paint.material.clone(),
            None => {
                let handle = materials.add(material(decal, library.as_deref(), white));
                decals.paints.push(Paint {
                    decal: decal.clone(),
                    material: handle.clone(),
                    used: true,
                });
                handle
            }
        };
        if let Some(old) = decals.entries.get_mut(&id) {
            commands.entity(old.entity).insert(MeshMaterial3d(paint));
            old.decal = decal.clone();
        } else {
            let entity = commands
                .spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(paint),
                    ModelMatrix(world),
                    NotShadowCaster,
                ))
                .id();
            decals.entries.insert(
                id,
                Entry {
                    entity,
                    decal: decal.clone(),
                    seen: true,
                },
            );
        }
    }
    decals.entries.retain(|_, entry| {
        if !entry.seen {
            commands.entity(entry.entity).try_despawn();
            changed = true;
        }
        std::mem::take(&mut entry.seen)
    });
    if changed {
        for paint in &mut decals.paints {
            paint.used = decals.entries.values().any(|e| e.decal == paint.decal);
        }
        decals.paints.retain(|paint| paint.used);
    }
}
