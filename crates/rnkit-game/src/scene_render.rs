//! A reusable retained 3D presenter for authored primitives. Entity IDs,
//! meshes, and material handles stay local to the rendering world.
use crate::{
    GameScene, SceneRunner, Session,
    host::{DirectSceneDrawing, Stage},
    playback::Stamp,
    scene::{DrawDistance, NodeId, Primitive, RenderNode, SceneCamera, ScenePlayer, Shape},
};
use bevy::platform::collections::HashMap;
use bevy::{
    camera::visibility::{VisibilityRange, VisibilitySystems},
    prelude::*,
    render::view::NoIndirectDrawing,
    transform::TransformSystems,
};
mod decals;
mod detail;
mod haze;
mod lean_shaders;
mod lighter;
mod lights;
pub use lighter::ModelDetail;
mod mirror;
mod models;
mod particles;
mod picture;
pub use picture::SceneQuality;
mod probes;
mod reach;
mod resolution;
pub use resolution::{SceneResolution, SceneScale};
mod scatter;
mod sky_tables;
pub(crate) mod surfaces;
mod terrain;
mod water;
use surfaces::{Dressed, Skin, Wrap};

/// Implement on a GameScene, then call install_scene_renderer::<Self>(app)
/// from install(). Use OVERLAY for a 2D HUD and the planar view.
pub trait SceneSource: GameScene {
    fn scene_camera(&self) -> SceneCamera;
    fn scene_nodes(&self) -> &[RenderNode];
    /// Return the player backing `scene_nodes` to reuse its change tracking.
    /// Custom slices and existing implementations still get a full sync.
    fn scene_player(&self) -> Option<&ScenePlayer> {
        None
    }
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct SceneLighting {
    pub clear: Color,
    pub ambient: f32,
    pub sun: f32,
    pub shadows: bool,
    /// Extra drawings of the scene per frame for the shadows of point and
    /// spot lights. A point light takes six, a spot light one. The lights that
    /// matter most to the camera get them, the others shine without a shadow.
    /// Suns are not counted. Lower it for phones, 0 turns these shadows off.
    pub shadow_views: usize,
}
impl Default for SceneLighting {
    fn default() -> Self {
        Self {
            clear: Color::srgb_u8(29, 34, 45),
            ambient: 600.,
            sun: 12300.,
            shadows: true,
            shadow_views: 24,
        }
    }
}

#[derive(Component)]
struct SceneEye;
#[derive(Component)]
struct SceneSun;
#[derive(Component, PartialEq)]
struct ModelMatrix(Mat4);
struct Entry {
    entity: Entity,
    primitive: Primitive,
    skin: Option<(Skin, Vec3)>,
    range: Option<DrawDistance>,
    seen: u64,
}
#[derive(Default)]
struct Cache {
    frame: u64,
    stamp: Option<Stamp>,
    objects: HashMap<NodeId, Entry>,
    surfaces: u64,
    paints: HashMap<(Primitive, Option<Skin>), (u64, Handle<StandardMaterial>)>,
}

fn visibility(range: DrawDistance) -> VisibilityRange {
    let [appear, full, fade, gone] = range.margins();
    VisibilityRange {
        start_margin: appear..full,
        end_margin: fade..gone,
        use_aabb: false,
    }
}

// Reuse the existing draw objects only if all changes are transforms.
// Any structural/material change falls through to a full reconciliation.
fn sync_transforms(
    cache: &Cache,
    updates: &[usize],
    player: Option<&ScenePlayer>,
    nodes: &[RenderNode],
    matrices: &mut Query<&mut ModelMatrix>,
) -> bool {
    for &i in updates {
        let node = &nodes[i];
        match (
            node.primitive
                .filter(|_| node.visible && player.is_none_or(|p| p.model_at(i).is_none())),
            cache.objects.get(&node.id),
        ) {
            (None, None) => {}
            (Some(p), Some(entry)) if p == entry.primitive => {
                let Ok(mut matrix) = matrices.get_mut(entry.entity) else {
                    return false;
                };
                matrix.set_if_neq(ModelMatrix(node.world));
            }
            _ => return false,
        }
    }
    true
}

pub fn install_scene_renderer<S: SceneSource>(app: &mut App) {
    picture::install::<S>(app);
    resolution::install(app);
    mirror::install(app);
    terrain::install::<S>(app);
    decals::install::<S>(app);
    probes::install::<S>(app);
    water::install::<S>(app);
    scatter::install::<S>(app);
    lighter::install::<S>(app);
    models::install::<S>(app);
    app.init_resource::<SceneLighting>()
        .init_resource::<detail::Shapes>()
        .init_resource::<Dressed>()
        .add_systems(Startup, init)
        .add_systems(
            Update,
            // Lights follow the camera mode chosen by the first system.
            (
                (
                    sync::<S>,
                    surfaces::dress,
                    detail::choose_detail,
                    lights::sync::<S>,
                    haze::sync::<S>,
                )
                    .chain(),
                particles::sync::<S>,
            )
                .in_set(Stage::Present),
        )
        .add_systems(
            PostUpdate,
            apply_matrices
                .after(TransformSystems::Propagate)
                .before(VisibilitySystems::CheckVisibility),
        );
}

fn ambient(light: &SceneLighting) -> GlobalAmbientLight {
    GlobalAmbientLight {
        color: Color::srgb(0.87, 0.93, 1.),
        brightness: light.ambient,
        ..default()
    }
}

fn init(
    mut commands: Commands,
    light: Res<SceneLighting>,
    direct: Option<Res<DirectSceneDrawing>>,
    adapter: Option<Res<bevy::render::renderer::RenderAdapterInfo>>,
) {
    // Three thousand objects took 63 ms of processor time with indirect draws
    // on DirectX, and 7 ms without.
    let direct =
        direct.is_some() || adapter.is_some_and(|a| a.backend == rnkit_gpu::wgpu::Backend::Dx12);
    let eye = (
        SceneEye,
        Camera3d::default(),
        Camera {
            is_active: false,
            clear_color: ClearColorConfig::Custom(light.clear),
            ..default()
        },
        Msaa::Off,
    );
    // The mode must be present at spawn. Do not register a requirement on
    // Camera3d, as that would alter user cameras and third-party plugins.
    if direct {
        commands.spawn((eye, NoIndirectDrawing));
    } else {
        commands.spawn(eye);
    }
    commands.insert_resource(ambient(&light));
    commands.spawn((
        SceneSun,
        lighter::light_layers(),
        DirectionalLight {
            illuminance: light.sun,
            shadow_maps_enabled: light.shadows,
            // Only drawn where the picture of the scene asks for them.
            contact_shadows_enabled: light.shadows,
            color: Color::srgb(1., 0.96, 0.90),
            ..default()
        },
        Transform::from_xyz(4., 7., 4.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn material(p: Primitive) -> StandardMaterial {
    let [r, g, b] = p.color;
    StandardMaterial {
        base_color: Color::srgb_u8(r, g, b),
        metallic: p.metallic as f32 / 255.,
        perceptual_roughness: (p.roughness as f32 / 255.).max(0.089),
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

fn paint_key(p: Primitive, skin: &Option<(Skin, Vec3)>) -> (Primitive, Option<Skin>) {
    (p, skin.as_ref().map(|(skin, _)| skin.clone()))
}

fn sync<S: SceneSource>(
    game: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut cache: Local<Cache>,
    mut cameras: Query<(&mut Camera, &mut Projection, &mut Transform), With<SceneEye>>,
    mut matrices: Query<&mut ModelMatrix>,
    mut removed: RemovedComponents<ModelMatrix>,
    (mut meshes, mut shapes, mut dressed): (
        ResMut<Assets<Mesh>>,
        ResMut<detail::Shapes>,
        ResMut<Dressed>,
    ),
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let scene = &game.game.scene;
    let Ok((mut camera, mut projection, mut view)) = cameras.single_mut() else {
        return;
    };
    let active = match scene.scene_camera() {
        SceneCamera::Spatial { pose, fov_y } if pose.perspective(Vec2::ONE, fov_y).is_some() => {
            let target = Transform::from_translation(pose.eye).looking_at(pose.target, Vec3::Y);
            view.set_if_neq(target);
            if let Projection::Perspective(p) = projection.as_ref()
                && (p.fov != fov_y || p.near != 0.03 || p.far != 5000.)
                && let Projection::Perspective(current) = projection.as_mut()
            {
                current.fov = fov_y;
                current.near = 0.03;
                current.far = 5000.;
            }
            true
        }
        _ => false,
    };
    if camera.is_active != active {
        camera.is_active = active;
    }

    let cache = &mut *cache;
    let invalidated = !removed.is_empty();
    removed.clear();
    let nodes = if active { scene.scene_nodes() } else { &[] };
    let player = active
        .then(|| scene.scene_player())
        .flatten()
        .filter(|player| std::ptr::eq(nodes, player.nodes()));
    let last = cache.stamp;
    cache.stamp = player.map(ScenePlayer::stamp);
    let surfaces = player.map_or(0, |p| p.surface_revision);
    let dressed_again = std::mem::replace(&mut cache.surfaces, surfaces) != surfaces;
    if !invalidated
        && !dressed_again
        && let Some(previous) = last
        && let Some(changes) = player.and_then(|p| p.changes_since(previous))
        && sync_transforms(cache, changes, player, nodes, &mut matrices)
    {
        return;
    }
    cache.frame = cache.frame.wrapping_add(1);
    let frame = cache.frame;
    if active {
        for (i, node) in nodes.iter().enumerate() {
            let Some(p) = node
                .primitive
                .filter(|_| node.visible && player.is_none_or(|p| p.model_at(i).is_none()))
            else {
                continue;
            };
            let range = player.and_then(|p| p.distance_at(i));
            let skin = player
                .and_then(|p| p.surface_at(i))
                .map(|(surface, size)| (Skin(surface.clone()), size));
            if let Some(old) = cache.objects.get_mut(&node.id)
                && old.primitive == p
                && old.range == range
                && old.skin == skin
                && let Ok(mut stored) = matrices.get_mut(old.entity)
            {
                stored.set_if_neq(ModelMatrix(node.world));
                old.seen = frame;
                if let Some(paint) = cache.paints.get_mut(&paint_key(p, &skin)) {
                    paint.0 = frame;
                }
                continue;
            }
            let mirrored = skin
                .as_ref()
                .is_some_and(|(s, _)| s.0.reflections && s.0.opacity >= 1.);
            let (model, round) = {
                let wrap = skin.as_ref().and_then(|(s, size)| Wrap::new(&s.0, *size));
                shapes.start(p.shape, wrap, &mut meshes)
            };
            let paint = cache.paints.entry(paint_key(p, &skin)).or_insert_with(|| {
                let handle = match &skin {
                    Some((skin, _)) => {
                        let handle = materials.add(surfaces::material(p, &skin.0));
                        dressed.add(&handle, &skin.0);
                        handle
                    }
                    None => materials.add(material(p)),
                };
                (frame, handle)
            });
            paint.0 = frame;
            let bundle = (
                Mesh3d(model),
                MeshMaterial3d(paint.1.clone()),
                ModelMatrix(node.world),
            );
            if let Some(old) = cache.objects.get_mut(&node.id)
                && let Ok(mut entity) = commands.get_entity(old.entity)
            {
                entity.insert(bundle);
                match mirrored {
                    true => entity.insert(mirror::Mirrored),
                    false => entity.remove::<mirror::Mirrored>(),
                };
                match round {
                    Some(round) => entity.insert(round),
                    None => entity.remove::<detail::Round>(),
                };
                match range {
                    Some(range) => entity.insert(visibility(range)),
                    None => entity.remove::<VisibilityRange>(),
                };
                old.seen = frame;
                old.primitive = p;
                old.skin = skin;
                old.range = range;
            } else {
                let mut entity = commands.spawn(bundle);
                if mirrored {
                    entity.insert(mirror::Mirrored);
                }
                if let Some(round) = round {
                    entity.insert(round);
                }
                if let Some(range) = range {
                    entity.insert(visibility(range));
                }
                let entity = entity.id();
                cache.objects.insert(
                    node.id,
                    Entry {
                        entity,
                        primitive: p,
                        skin,
                        range,
                        seen: frame,
                    },
                );
            }
        }
    }
    cache.objects.retain(|_, entry| {
        if entry.seen == frame {
            return true;
        }
        commands.entity(entry.entity).try_despawn();
        false
    });
    // At most one live handle per material value.
    cache.paints.retain(|_, (seen, _)| *seen == frame);
    shapes.tidy();
}

// Parent rotation after non-uniform scaling can produce shear. Project the
// complete matrix after Bevy's TRS pass so the drawing and picking agree.
type DirtyMatrix = Or<(Changed<ModelMatrix>, Changed<GlobalTransform>)>;
fn apply_matrices(mut query: Query<(&ModelMatrix, &mut GlobalTransform), DirtyMatrix>) {
    for (matrix, mut global) in &mut query {
        global.set_if_neq(GlobalTransform::from(matrix.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_draws_are_fixed_at_spawn_only_for_the_authored_camera() {
        for direct in [false, true] {
            let mut app = App::new();
            app.init_resource::<SceneLighting>()
                .add_systems(Startup, init);
            if direct {
                app.insert_resource(DirectSceneDrawing);
            }
            app.update();
            // A late preference change cannot migrate an existing camera.
            let world = app.world_mut();
            if direct {
                world.remove_resource::<DirectSceneDrawing>();
            } else {
                world.insert_resource(DirectSceneDrawing);
            }
            let custom = world.spawn(Camera3d::default()).id();
            app.update();
            let world = app.world_mut();
            assert!(world.get::<NoIndirectDrawing>(custom).is_none());
            let mut cameras = world.query_filtered::<Has<NoIndirectDrawing>, With<SceneEye>>();
            assert_eq!(cameras.single(world).unwrap(), direct);
            let mut lights = world.query_filtered::<&DirectionalLight, With<SceneSun>>();
            assert!(lights.single(world).unwrap().shadow_maps_enabled);
        }
    }
}
