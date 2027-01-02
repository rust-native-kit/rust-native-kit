//! Polished surfaces that mirror what stands around them, such as marble, wet
//! roads and mirrors. They are drawn after everything else that is solid.
use super::*;
use crate::render::GraphicsTier;
use bevy::{
    asset::embedded_asset,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, ScreenSpaceTransmission},
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// On a shape whose surface asks for reflections.
#[derive(Component)]
pub(super) struct Mirrored;

type PolishedMaterial = ExtendedMaterial<StandardMaterial, Polished>;
#[derive(Clone, Copy, Default, ShaderType, Debug)]
struct Values {
    settings: Vec4,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct Polished {
    #[uniform(100)]
    values: Values,
}
impl MaterialExtension for Polished {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_game/scene_render/mirror/polished.wesl".into()
    }
}

pub(super) fn install(app: &mut App) {
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    embedded_asset!(app, "mirror/polished.wesl");
    if !app.is_plugin_added::<MaterialPlugin<PolishedMaterial>>() {
        app.add_plugins(MaterialPlugin::<PolishedMaterial>::default());
    }
    // After the shapes and their images of this picture are complete.
    app.add_systems(
        PostUpdate,
        polish.before(VisibilitySystems::CheckVisibility),
    );
}

/// The polished twin of each plain material in use.
type Twins =
    HashMap<AssetId<StandardMaterial>, (Handle<StandardMaterial>, Handle<PolishedMaterial>)>;

fn twin(base: &StandardMaterial, steps: f32) -> PolishedMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            // Lets it read the picture around it. The shader keeps it opaque.
            specular_transmission: 0.001,
            ..base.clone()
        },
        extension: Polished {
            values: Values {
                settings: Vec4::new(steps, 0., 0., 0.),
            },
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn polish(
    mut commands: Commands,
    fresh: Query<(Entity, &MeshMaterial3d<StandardMaterial>), With<Mirrored>>,
    dull: Query<Entity, (With<MeshMaterial3d<PolishedMaterial>>, Without<Mirrored>)>,
    used: Query<&MeshMaterial3d<PolishedMaterial>>,
    eyes: Query<(Entity, Has<ScreenSpaceTransmission>), With<SceneEye>>,
    plain: Res<Assets<StandardMaterial>>,
    mut polished: ResMut<Assets<PolishedMaterial>>,
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    quality: Res<SceneQuality>,
    mut twins: Local<Twins>,
    mut tier: Local<Option<GraphicsTier>>,
) {
    let steps = match quality.0 {
        GraphicsTier::Economy | GraphicsTier::Balanced => 0.,
        GraphicsTier::High => 24.,
        GraphicsTier::Ultra => 40.,
    };
    let all = tier.replace(quality.0) != Some(quality.0);
    let changed: Vec<_> = events
        .read()
        .filter_map(|event| match event {
            AssetEvent::Modified { id } => Some(*id),
            _ => None,
        })
        .collect();
    for (id, (_, handle)) in twins.iter() {
        if (all || changed.contains(id))
            && let Some(base) = plain.get(*id)
            && let Some(mut stored) = polished.get_mut(handle)
        {
            *stored = twin(base, steps);
        }
    }
    for entity in &dull {
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<PolishedMaterial>>();
    }
    let mut made = false;
    for (entity, material) in &fresh {
        let Some(base) = plain.get(&material.0) else {
            continue;
        };
        let (_, handle) = twins
            .entry(material.0.id())
            .or_insert_with(|| (material.0.clone(), polished.add(twin(base, steps))));
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(handle.clone()));
        made = true;
    }
    if made {
        for (eye, ready) in &eyes {
            if !ready {
                commands
                    .entity(eye)
                    .insert(ScreenSpaceTransmission::default());
            }
        }
    } else if !twins.is_empty() {
        twins.retain(|_, (_, handle)| used.iter().any(|m| m.0 == *handle));
    }
}
