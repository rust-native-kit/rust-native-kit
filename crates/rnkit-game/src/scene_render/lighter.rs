//! Imported models get lighter with the distance. The versions are made once
//! for each mesh, away from the renderer, while the original is drawn.
use super::{models::ModelRoot, *};
use crate::{
    assets::{LEAST_TRIANGLES, LighterMesh, lighter_meshes},
    streaming::ModelLibrary,
};
use bevy::{
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{
        Indices, PrimitiveTopology, VertexAttributeValues as V,
        morph::MorphWeights,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
    world_serialization::WorldInstanceReady,
};
use std::sync::Arc;

/// How imported 3D models become lighter when they are small on the screen.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ModelDetail {
    /// Largest deviation from the original surface in pixels. 0 always draws
    /// the original. 1.5 is faster and smooths fine folds of far surfaces.
    pub pixels: f32,
}
impl Default for ModelDetail {
    fn default() -> Self {
        Self { pixels: 0.5 }
    }
}
/// Meshes that are simplified at the same time.
const JOBS: usize = 2;
/// Return to a lighter version only well below its limit.
const KEEP: f32 = 0.8;
/// A shadow map is coarser than the picture. Its models may deviate by this
/// many times more.
const SHADOW: f32 = 3.;
/// Only shadows see this layer. The camera does not.
const LAYER: usize = 31;

/// What lights of a scene shine on: everything visible, and the stand-ins
/// that only cast shadows.
pub(super) fn light_layers() -> RenderLayers {
    RenderLayers::from_layers(&[0, LAYER])
}
/// Casts the shadow of a part with a lighter version.
#[derive(Component)]
pub(super) struct StandIn;

/// A drawn part of an imported model.
#[derive(Component)]
pub(super) struct Part {
    root: Entity,
    original: Handle<Mesh>,
    /// 0 is the original.
    level: usize,
    /// Size of one unit of the mesh in units of the model. Unknown at first.
    unit: Option<f32>,
    /// The stand-in for its shadow and the level of that one.
    shadow: Option<(Entity, usize)>,
}
enum State {
    /// With the versions that the build made.
    Waiting(Option<Arc<Vec<LighterMesh>>>),
    Working(Task<Vec<(Mesh, f32)>>),
    /// From fine to coarse, each with its deviation in units of the mesh.
    Ready(Vec<(Handle<Mesh>, f32)>),
}
#[derive(Resource, Default)]
pub(super) struct Lighter(HashMap<AssetId<Mesh>, State>);

pub(super) fn install<S: SceneSource>(app: &mut App) {
    app.init_resource::<Lighter>()
        .init_resource::<ModelDetail>()
        .add_systems(
            Update,
            (
                prepare.run_if(resource_exists::<Messages<AssetEvent<Mesh>>>),
                choose::<S>,
            )
                .chain()
                .in_set(Stage::Present),
        );
}

/// Observes each new instance of a model.
pub(super) fn collect(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    detail: Option<Res<ModelDetail>>,
    children: Query<&Children>,
    parts: Query<&Mesh3d, Without<MorphWeights>>,
    meshes: Res<Assets<Mesh>>,
    library: Option<Res<ModelLibrary>>,
    mut lighter: ResMut<Lighter>,
) {
    if detail.is_none_or(|d| d.pixels <= 0.) {
        return;
    }
    for id in children.iter_descendants(event.entity) {
        let Ok(Mesh3d(handle)) = parts.get(id) else {
            continue;
        };
        let suits = meshes.get(handle).is_some_and(|mesh| {
            mesh.primitive_topology() == PrimitiveTopology::TriangleList
                && !mesh.has_morph_targets()
                && mesh.indices().map_or(mesh.count_vertices(), Indices::len) >= LEAST_TRIANGLES * 3
        });
        if suits {
            lighter.0.entry(handle.id()).or_insert_with(|| {
                State::Waiting(library.as_ref().and_then(|l| l.lighter(handle.id())))
            });
            commands.entity(id).insert(Part {
                root: event.entity,
                original: handle.clone(),
                level: 0,
                unit: None,
                shadow: None,
            });
        }
    }
}

/// The values of some vertices. None for formats no importer writes.
fn pick(values: &V, keep: &[u32]) -> Option<V> {
    macro_rules! pick {
        ($($kind:ident)*) => {
            match values {
                $(V::$kind(all) => V::$kind(keep.iter().map(|&i| all[i as usize]).collect()),)*
                _ => return None,
            }
        };
    }
    Some(pick!(
        Float32 Float32x2 Float32x3 Float32x4 Uint16x2 Uint16x4 Uint8x4 Unorm8x4
        Unorm16x2 Unorm16x4 Snorm8x4 Snorm16x2 Snorm16x4 Uint32 Uint32x4
    ))
}
/// A mesh of its own with only the vertices that are still in use.
fn compact(mesh: &Mesh, indices: &[u32]) -> Option<Mesh> {
    let mut names = vec![u32::MAX; mesh.count_vertices()];
    let mut keep = Vec::new();
    let indices: Vec<u32> = indices
        .iter()
        .map(|&i| {
            let name = &mut names[i as usize];
            if *name == u32::MAX {
                *name = keep.len() as u32;
                keep.push(i);
            }
            *name
        })
        .collect();
    // The render world keeps it. Nothing else reads these versions.
    let usage = bevy::asset::RenderAssetUsages::RENDER_WORLD;
    let mut result = Mesh::new(PrimitiveTopology::TriangleList, usage);
    for (attribute, values) in mesh.attributes() {
        result.insert_attribute(*attribute, pick(values, &keep)?);
    }
    result.insert_indices(if keep.len() <= usize::from(u16::MAX) {
        Indices::U16(indices.into_iter().map(|i| i as u16).collect())
    } else {
        Indices::U32(indices)
    });
    Some(result)
}
/// Indices for a mesh that repeats its vertices for each triangle. Those that
/// are the same in every attribute become one.
fn shared(mesh: &Mesh) -> Vec<u32> {
    let columns: Vec<(&[u8], usize)> = mesh
        .attributes()
        .map(|(attribute, values)| (values.get_bytes(), attribute.format.size() as usize))
        .collect();
    let mut known = HashMap::<Vec<u8>, u32>::new();
    let mut key = Vec::new();
    (0..mesh.count_vertices())
        .map(|i| {
            key.clear();
            for (bytes, size) in &columns {
                key.extend_from_slice(&bytes[i * size..(i + 1) * size]);
            }
            if let Some(&same) = known.get(&key) {
                return same;
            }
            known.insert(key.clone(), i as u32);
            i as u32
        })
        .collect()
}
fn make(mesh: &Mesh, built: Option<&Vec<LighterMesh>>) -> Vec<(Mesh, f32)> {
    let finish = |versions: &[LighterMesh]| {
        versions
            .iter()
            .map_while(|v| Some((compact(mesh, &v.indices)?, v.error)))
            .collect()
    };
    if let Some(versions) = built {
        return finish(versions);
    }
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(V::as_float3);
    let Some(positions) = positions else {
        return Vec::new();
    };
    let indices = match mesh.indices() {
        Some(indices) => indices.iter().map(|i| i as u32).collect(),
        None => shared(mesh),
    };
    finish(&lighter_meshes(positions, &indices))
}

fn prepare(
    mut lighter: ResMut<Lighter>,
    mut events: MessageReader<AssetEvent<Mesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for event in events.read() {
        if let AssetEvent::Removed { id } = event {
            lighter.0.remove(id);
        }
    }
    let mut busy = 0;
    let mut finished = false;
    for state in lighter.bypass_change_detection().0.values_mut() {
        if let State::Working(task) = state {
            match check_ready(task) {
                Some(versions) => {
                    let ready = versions
                        .into_iter()
                        .map(|(mesh, error)| (meshes.add(mesh), error));
                    *state = State::Ready(ready.collect());
                    finished = true;
                }
                None => busy += 1,
            }
        }
    }
    if finished {
        lighter.set_changed();
    }
    for (id, state) in &mut lighter.bypass_change_detection().0 {
        if busy >= JOBS {
            return;
        }
        if let State::Waiting(built) = state {
            let built = built.take();
            *state = match meshes.get(*id).cloned() {
                Some(mesh) => {
                    busy += 1;
                    State::Working(
                        AsyncComputeTaskPool::get()
                            .spawn(async move { make(&mesh, built.as_deref()) }),
                    )
                }
                None => State::Ready(Vec::new()),
            };
        }
    }
}

/// The lightest version within the allowed deviation, in units of the mesh.
fn level(errors: impl Iterator<Item = f32>, allowed: f32, now: usize) -> usize {
    errors
        .enumerate()
        .take_while(|(i, error)| {
            let keep = if *i + 1 > now { KEEP } else { 1. };
            *error <= allowed * keep
        })
        .count()
}
fn largest(m: Mat4) -> f32 {
    [m.x_axis, m.y_axis, m.z_axis]
        .map(|v| v.truncate().length())
        .into_iter()
        .fold(0., f32::max)
}

/// How large the model draws one unit of a mesh. The bones place a skinned
/// mesh, wherever its own node is.
fn unit(model: Mat4, drawn: Mat4) -> f32 {
    (largest(drawn) / largest(model).max(1e-9)).max(1e-9)
}

type Lit = Or<(With<DirectionalLight>, With<PointLight>, With<SpotLight>)>;
type Drawn = (
    Entity,
    &'static mut Part,
    &'static mut Mesh3d,
    &'static GlobalTransform,
    Option<&'static SkinnedMesh>,
    Option<&'static MeshMaterial3d<StandardMaterial>>,
    Option<&'static VisibilityRange>,
);
/// What the choice depends on besides the models.
type Seen = (Vec3, f32, f32, bool);

fn choose<S: SceneSource>(
    mut commands: Commands,
    session: Res<Session<SceneRunner<S>>>,
    (detail, lighter): (Res<ModelDetail>, Res<Lighter>),
    cameras: Query<(&Camera, &Projection, &Transform), With<SceneEye>>,
    roots: Query<(&ModelRoot, &GlobalTransform)>,
    places: Query<&GlobalTransform>,
    lights: Query<Option<&RenderLayers>, Lit>,
    moved: Query<(), (With<Part>, Changed<GlobalTransform>)>,
    binds: Option<Res<Assets<SkinnedMeshInverseBindposes>>>,
    mut parts: Query<Drawn, Without<StandIn>>,
    mut stand_ins: Query<&mut Mesh3d, With<StandIn>>,
    (mut near, mut last): (Local<HashMap<Entity, f32>>, Local<Option<Seen>>),
) {
    if parts.is_empty() {
        return;
    }
    let (Some(player), Ok((camera, Projection::Perspective(lens), view))) =
        (session.game.scene.scene_player(), cameras.single())
    else {
        return;
    };
    let Some(size) = camera.physical_viewport_size().filter(|_| camera.is_active) else {
        return;
    };
    let scale = size.y as f32 * 0.5 / (lens.fov * 0.5).tan();
    // A light of the game itself does not know the stand-ins. Then the models
    // cast their own shadows.
    let ours = lights
        .iter()
        .all(|layers| layers.is_some_and(|l| l.intersects(&RenderLayers::layer(LAYER))));
    let now = Some((view.translation, scale, detail.pixels, ours));
    if *last == now && !lighter.is_changed() && moved.is_empty() {
        return;
    }
    *last = now;
    near.clear();
    for (entity, mut part, mut mesh, place, skin, paint, range) in &mut parts {
        let Some(State::Ready(versions)) = lighter.0.get(&part.original.id()) else {
            continue;
        };
        if versions.is_empty() {
            continue;
        }
        let Ok((ModelRoot(id), root)) = roots.get(part.root) else {
            continue;
        };
        // Meters of deviation that are one pixel at the closest place.
        let pixel = *near.entry(part.root).or_insert_with(|| {
            let Some(node) = player.spatial_node(*id) else {
                return 0.;
            };
            let sides = [node.world.x_axis, node.world.y_axis, node.world.z_axis];
            let radius = sides.map(|v| v.truncate().length_squared());
            let radius = radius.into_iter().sum::<f32>().sqrt() * 0.5;
            let distance = view.translation.distance(node.world.w_axis.truncate());
            let model = player.node(*id).map_or(1., |n| largest(n.world));
            (distance - radius).max(0.) / scale / model.max(1e-9)
        });
        let skinned = skin.is_some();
        let unit = *part.bypass_change_detection().unit.get_or_insert_with(|| {
            let skin = skin.and_then(|skin| {
                let joint = places.get(*skin.joints.first()?).ok()?.to_matrix();
                let bind = binds.as_ref()?.get(&skin.inverse_bindposes)?;
                Some(joint * *bind.first()?)
            });
            unit(root.to_matrix(), skin.unwrap_or(place.to_matrix()))
        });
        let allowed = detail.pixels * pixel / unit;
        let choice = |allowed, now| level(versions.iter().map(|v| v.1), allowed, now);
        let version = |level: usize| match level {
            0 => part.original.clone(),
            n => versions[n - 1].0.clone(),
        };
        let own = choice(allowed, part.level);
        // Moving bones would cost more than a second mesh saves.
        let cast = match (ours && !skinned, paint) {
            (true, Some(paint)) => {
                let before = part.shadow.map_or(own, |s| s.1);
                Some((choice(allowed * SHADOW, before), paint)).filter(|c| c.0 > own)
            }
            _ => None,
        };
        let shadow = match (cast, part.shadow) {
            (Some((level, _)), Some((id, before))) => {
                if level != before
                    && let Ok(mut mesh) = stand_ins.get_mut(id)
                {
                    mesh.0 = version(level);
                }
                Some((id, level))
            }
            (Some((level, paint)), None) => {
                let mut stand_in = commands.spawn((
                    StandIn,
                    Mesh3d(version(level)),
                    paint.clone(),
                    RenderLayers::layer(LAYER),
                    ChildOf(entity),
                ));
                if let Some(range) = range {
                    stand_in.insert(range.clone());
                }
                let id = stand_in.id();
                commands.entity(entity).insert(NotShadowCaster);
                Some((id, level))
            }
            (None, Some((id, _))) => {
                commands.entity(id).try_despawn();
                commands.entity(entity).remove::<NotShadowCaster>();
                None
            }
            (None, None) => None,
        };
        if own != part.level {
            mesh.0 = version(own);
        }
        if own != part.level || shadow != part.shadow {
            part.level = own;
            part.shadow = shadow;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_follow_the_error_without_flicker() {
        let errors = [0.01, 0.03, 0.1];
        let at = |allowed: f32, now: usize| level(errors.into_iter(), allowed, now);
        assert_eq!([0.001, 0.02, 0.05, 1.].map(|v| at(v, 0)), [0, 1, 2, 3]);
        assert_eq!((at(0.031, 1), at(0.031, 2)), (1, 2), "stays near a limit");
        assert_eq!(at(0.029, 2), 1);
        for now in 0..4 {
            for i in 0..200 {
                let allowed = i as f32 * 0.001;
                let chosen = at(allowed, now);
                assert_eq!(at(allowed, chosen), chosen);
                assert!(chosen == 0 || errors[chosen - 1] <= allowed);
            }
        }
    }

    #[test]
    fn a_mesh_in_centimeters_is_measured_in_meters() {
        let scale = |v: f32| Mat4::from_scale(Vec3::splat(v));
        // The model is twice its size, with bones that shrink centimeters.
        let near = |a: f32, b: f32| (a / b - 1.).abs() < 1e-5;
        assert!(near(unit(scale(2.), scale(2.) * scale(0.01)), 0.01));
        // The same with the size in the bind pose.
        let bones = scale(2.) * scale(100.) * scale(0.0001);
        assert!(near(unit(scale(2.), bones), 0.01));
        assert!(near(unit(scale(3.), scale(3.)), 1.));
    }

    #[test]
    fn a_mesh_without_indices_gives_the_same_versions() {
        let ball: Mesh = Sphere::new(1.).mesh().uv(48, 24);
        let count = |mesh: &Mesh| -> Vec<usize> {
            make(mesh, None)
                .iter()
                .map(|(m, _)| m.indices().unwrap().len())
                .collect()
        };
        let mut loose = ball.clone();
        loose.duplicate_vertices();
        assert!(loose.indices().is_none());
        assert!(count(&ball).len() > 3);
        assert_eq!(count(&loose), count(&ball));
    }

    #[test]
    fn versions_keep_all_attributes_of_their_vertices() {
        let ball: Mesh = Sphere::new(1.).mesh().uv(64, 32);
        let versions = make(&ball, None);
        assert!(versions.len() >= 4);
        let all = |mesh: &Mesh| {
            let get = |a| mesh.attribute(a).unwrap().clone();
            let (V::Float32x3(p), V::Float32x3(n), V::Float32x2(uv)) = (
                get(Mesh::ATTRIBUTE_POSITION),
                get(Mesh::ATTRIBUTE_NORMAL),
                get(Mesh::ATTRIBUTE_UV_0),
            ) else {
                panic!("other formats");
            };
            p.into_iter().zip(n).zip(uv).collect::<Vec<_>>()
        };
        let original = all(&ball);
        let mut before = ball.count_vertices();
        for (mesh, _) in &versions {
            assert!(mesh.count_vertices() < before);
            before = mesh.count_vertices();
            assert!(all(mesh).iter().all(|v| original.contains(v)));
            let most = mesh.indices().unwrap().iter().max().unwrap();
            assert_eq!(most + 1, mesh.count_vertices());
        }
    }
}
