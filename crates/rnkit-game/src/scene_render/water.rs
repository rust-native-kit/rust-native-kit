//! Water surfaces with ripples, depth and foam.
use super::*;
use crate::{
    render::GraphicsTier,
    scene::{SceneWater, Water3D},
};
use bevy::{
    asset::embedded_asset,
    light::{NotShadowCaster, NotShadowReceiver},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, ScreenSpaceTransmission},
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

type WaterMaterial = ExtendedMaterial<StandardMaterial, Ripples>;

#[derive(Clone, Copy, Default, ShaderType, Debug)]
struct Values {
    shallow: Vec4,
    deep: Vec4,
    flow: Vec4,
    motion: Vec4,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct Ripples {
    #[uniform(100)]
    values: Values,
}
impl MaterialExtension for Ripples {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_game/scene_render/water/surface.wesl".into()
    }
    // It looks at the ground in the depth, which must not contain itself.
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

pub(super) fn install<S: SceneSource>(app: &mut App) {
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    embedded_asset!(app, "water/surface.wesl");
    if !app.is_plugin_added::<MaterialPlugin<WaterMaterial>>() {
        app.add_plugins(MaterialPlugin::<WaterMaterial>::default());
    }
    app.add_systems(Update, sync::<S>.in_set(Stage::Present));
}

fn material(water: &Water3D, tier: GraphicsTier) -> WaterMaterial {
    let color = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b).to_linear().to_vec3();
    let way = Vec2::from_angle(water.flow.to_radians());
    // Steps to find what the water mirrors besides the sky.
    let steps = match tier {
        GraphicsTier::Economy | GraphicsTier::Balanced => 0.,
        GraphicsTier::High => 22.,
        GraphicsTier::Ultra => 36.,
    };
    ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.06,
            // Water mirrors half as much as glass.
            reflectance: 0.35,
            // Drawn after everything solid, with a copy of the picture below.
            // The shader decides how much of it is seen.
            specular_transmission: 0.001,
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: Ripples {
            values: Values {
                shallow: color(water.shallow).extend(water.clarity.recip()),
                deep: color(water.deep).extend(water.foam),
                flow: Vec4::new(way.x, way.y, water.length.recip(), water.waves * 0.4),
                motion: Vec4::new(water.speed, steps, 0., 0.),
            },
        },
    }
}

struct Entry {
    entity: Entity,
    material: Handle<WaterMaterial>,
    water: Water3D,
    seen: bool,
}
fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut entries: Local<HashMap<NodeId, Entry>>,
    mut plane: Local<Option<Handle<Mesh>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
    eyes: Query<(Entity, &Camera, Has<ScreenSpaceTransmission>), With<SceneEye>>,
    mut matrices: Query<&mut ModelMatrix>,
    quality: Res<SceneQuality>,
    mut tier: Local<Option<GraphicsTier>>,
) {
    let Ok((eye, camera, copies)) = eyes.single() else {
        return;
    };
    let active = camera.is_active;
    let player = session.game.scene.scene_player().filter(|_| active);
    if !copies && player.is_some_and(ScenePlayer::has_water) {
        commands
            .entity(eye)
            .insert(ScreenSpaceTransmission::default());
    }
    let changed = tier.replace(quality.0) != Some(quality.0);
    for (id, SceneWater(water), world) in player.into_iter().flat_map(ScenePlayer::water_frames) {
        // A river on a turned group still has a level surface.
        if let Some(entry) = entries.get_mut(&id) {
            entry.seen = true;
            if changed || entry.water != *water {
                entry.water = *water;
                if let Some(mut stored) = materials.get_mut(&entry.material) {
                    *stored = material(water, quality.0);
                }
            }
            if let Ok(mut matrix) = matrices.get_mut(entry.entity) {
                matrix.set_if_neq(ModelMatrix(world));
            }
            continue;
        }
        let mesh = plane
            .get_or_insert_with(|| meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(0.5))))
            .clone();
        let handle = materials.add(material(water, quality.0));
        let entity = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(handle.clone()),
                ModelMatrix(world),
                NotShadowCaster,
                // Light passes through. The shadow is on the ground below.
                NotShadowReceiver,
            ))
            .id();
        entries.insert(
            id,
            Entry {
                entity,
                material: handle,
                water: *water,
                seen: true,
            },
        );
    }
    entries.retain(|_, entry| {
        if !entry.seen {
            commands.entity(entry.entity).try_despawn();
        }
        std::mem::take(&mut entry.seen)
    });
}
