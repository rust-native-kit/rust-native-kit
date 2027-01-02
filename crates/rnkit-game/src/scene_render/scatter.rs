//! Plants and stones in square parts around the camera. All that stands in a
//! part is one mesh, and only a few parts are made per picture.
use super::*;
use crate::{
    scene::{Scatter3D, SceneScatter, Terrain},
    streaming::ModelLibrary,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::primitives::Aabb,
    light::NotShadowCaster,
    mesh::{
        AttributeQuantization, Indices, MeshAttributeCompressionFlags, MeshCompressionArgs,
        PrimitiveTopology, VertexAttributeValues,
    },
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};
use std::sync::Arc;

/// Vertices that are made in one picture, about a millisecond of work.
const BUDGET: usize = 24_000;
/// Shares of the plants that exist in a mesh, from near to far.
const SHARES: [f32; 3] = [1., 0.5, 0.25];

type GrassMaterial = ExtendedMaterial<StandardMaterial, Blades>;

#[derive(Clone, Copy, Default, ShaderType, Debug)]
struct Wind {
    settings: Vec4,
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct Blades {
    #[uniform(100)]
    wind: Wind,
}
impl MaterialExtension for Blades {
    fn vertex_shader() -> ShaderRef {
        "embedded://rnkit_game/scene_render/scatter/grass.wesl".into()
    }
    // Shade in corners and smoothing must know that the grass is in front.
    fn prepass_vertex_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn enable_shadows() -> bool {
        false
    }
}

pub(super) fn install<S: SceneSource>(app: &mut App) {
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    embedded_asset!(app, "scatter/grass.wesl");
    if !app.is_plugin_added::<MaterialPlugin<GrassMaterial>>() {
        app.add_plugins(MaterialPlugin::<GrassMaterial>::default());
    }
    app.add_systems(Update, sync::<S>.in_set(Stage::Present));
}

/// Even, repeatable numbers between 0 and 1 without a state.
fn random(seed: u32, x: i32, z: i32, plant: u32, what: u32) -> f32 {
    let mut n = seed
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((x as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add((z as u32).wrapping_mul(0xC2B2_AE3D))
        .wrapping_add(plant.wrapping_mul(0x27D4_EB2F))
        .wrapping_add(what.wrapping_mul(0x1656_67B1));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// The ground that plants stand on.
#[derive(Clone)]
struct Soil {
    terrains: Vec<(Arc<Terrain>, Mat4, Mat4)>,
    /// Nothing grows below these.
    waters: Vec<(Mat4, Mat4)>,
    /// Area of the node, and its height where there is no terrain.
    area: Mat4,
    inverse: Mat4,
}
impl Soil {
    fn at(&self, x: f32, z: f32, settings: &Scatter3D) -> Option<(Vec3, Vec3)> {
        let own = self.inverse.transform_point3(Vec3::new(x, 0., z));
        if own.x.abs() > 0.5 || own.z.abs() > 0.5 {
            return None;
        }
        let mut best: Option<(Vec3, Vec3)> = None;
        for (terrain, world, inverse) in &self.terrains {
            let p = inverse.transform_point3(Vec3::new(x, 0., z));
            let Some((y, normal)) = terrain.ground(p.x, p.z) else {
                continue;
            };
            if settings.ground > 0 {
                let side = terrain.side() - 1;
                let cell =
                    |v: f32| ((v / terrain.size() + 0.5) * side as f32).round().max(0.) as usize;
                let share = terrain.vertex_paint(cell(p.x).min(side), cell(p.z).min(side));
                if share[usize::from(settings.ground) - 1] < 140 {
                    continue;
                }
            }
            let place = world.transform_point3(Vec3::new(p.x, y, p.z));
            if best.is_none_or(|(b, _)| place.y > b.y) {
                // Correct for uneven scale, too.
                let normal = inverse
                    .transpose()
                    .transform_vector3(normal)
                    .normalize_or(Vec3::Y);
                best = Some((place, normal));
            }
        }
        if best.is_none() && self.terrains.is_empty() {
            let place = self.area.transform_point3(Vec3::new(own.x, 0., own.z));
            best = Some((Vec3::new(x, place.y, z), Vec3::Y));
        }
        best.filter(|(place, n)| {
            n.y >= settings.slope.to_radians().cos() - 1e-4
                && !self.waters.iter().any(|(world, inverse)| {
                    let p = inverse.transform_point3(*place);
                    p.x.abs() <= 0.5
                        && p.z.abs() <= 0.5
                        && place.y < world.transform_point3(Vec3::new(p.x, 0., p.z)).y
                })
        })
    }
    fn same(&self, other: &Self, min: Vec2, max: Vec2) -> bool {
        self.area == other.area
            && self.waters == other.waters
            && self.terrains.len() == other.terrains.len()
            && self.terrains.iter().zip(&other.terrains).all(|(a, b)| {
                a.1 == b.1
                    && (Arc::ptr_eq(&a.0, &b.0) || {
                        let corner = |p: Vec2| a.2.transform_point3(Vec3::new(p.x, 0., p.y));
                        let all = [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y)];
                        let all = all.map(corner).map(|p| Vec2::new(p.x, p.z));
                        let low = all.into_iter().reduce(Vec2::min).unwrap_or_default();
                        let high = all.into_iter().reduce(Vec2::max).unwrap_or_default();
                        a.0.same_between(&b.0, low, high)
                    })
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plant {
    place: Vec3,
    turn: Quat,
    size: f32,
    /// Plants with a high rank leave first in the distance.
    rank: f32,
}
/// All plants of a part whose rank is below `share`.
fn plants(settings: &Scatter3D, soil: &Soil, part: IVec2, edge: f32, share: f32) -> Vec<Plant> {
    let expected = settings.density * edge * edge;
    // A part with less than one plant sometimes has one.
    let extra = random(settings.seed, part.x, part.y, 0, 9);
    let count = (expected + extra) as u32;
    let mut out = Vec::new();
    // Rows with some disorder cover the ground more evenly than pure chance.
    let row = (count as f32).sqrt().ceil().max(1.) as u32;
    for i in 0..count {
        let number = |what| random(settings.seed, part.x, part.y, i, what);
        let rank = number(0);
        if rank >= share {
            continue;
        }
        let cell = Vec2::new((i % row) as f32, (i / row) as f32);
        let rows = Vec2::new(row as f32, count.div_ceil(row) as f32);
        let jitter = Vec2::new(number(1), number(2)) * 1.4 - 0.2;
        let at = (part.as_vec2() + (cell + jitter) / rows) * edge;
        let Some((place, normal)) = soil.at(at.x, at.y, settings) else {
            continue;
        };
        let up = Vec3::Y.lerp(normal, settings.lean).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, up)
            * Quat::from_rotation_y(number(3) * std::f32::consts::TAU);
        out.push(Plant {
            place,
            turn,
            size: settings.size * (1. + (number(4) * 2. - 1.) * settings.variation * 0.8),
            rank,
        });
    }
    out
}

#[derive(Default)]
struct Shape {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    tangents: Vec<[f32; 4]>,
    roots: Vec<[f32; 2]>,
    indices: Vec<u32>,
}
impl Shape {
    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        if !self.uvs.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        }
        if !self.colors.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        }
        if !self.tangents.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents);
        }
        if !self.roots.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.roots);
        }
        mesh.insert_indices(Indices::U32(self.indices));
        // A meadow is the largest thing in the memory of a phone. Half the
        // size, and too fine to see.
        let args = MeshCompressionArgs {
            // Without positions. With them the plants are not seen at all.
            compress_attributes: MeshAttributeCompressionFlags::all()
                - MeshAttributeCompressionFlags::COMPRESS_POSITION,
            quantize_attributes: vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Float16)]
                .into(),
            compress_indices: true,
        };
        if let Err(errors) = mesh.compress_mesh(&args) {
            debug!("Plants stay uncompressed: {errors:?}");
        }
        mesh
    }
    fn bounds(&self) -> Option<Aabb> {
        Aabb::enclosing(self.positions.iter().map(|p| Vec3::from(*p)))
    }
}
/// Tufts of bent blades, relative to `origin`.
fn grass(settings: &Scatter3D, plants: &[Plant], origin: Vec3, blades: usize) -> Shape {
    let color = |c: [u8; 3]| Color::srgb_u8(c[0], c[1], c[2]).to_linear().to_vec3();
    let (root_color, tip_color) = (color(settings.root), color(settings.tip));
    let mut shape = Shape::default();
    for plant in plants {
        let root = plant.place - origin;
        for blade in 0..blades {
            let number = |what| random(blade as u32, 0, 0, (plant.rank * 1e6) as u32, what);
            let turn = plant.turn
                * Quat::from_rotation_y(
                    (blade as f32 + number(1)) * std::f32::consts::TAU / blades as f32,
                );
            let high = plant.size * (0.7 + 0.5 * number(2));
            let wide = high * 0.045 + 0.006;
            let out = turn * Vec3::X;
            let up = turn * Vec3::Y;
            let across = turn * Vec3::Z;
            let foot = root + out * plant.size * 0.1 * number(3);
            let bend = high * (0.25 + 0.45 * number(4));
            let first = shape.positions.len() as u32;
            let tone = 0.8 + 0.4 * number(5);
            // Two at the ground, two in the middle, one at the tip.
            for (h, w) in [(0f32, 1f32), (0., -1.), (0.55, 0.8), (0.55, -0.8), (1., 0.)] {
                let p = foot + up * high * h + out * bend * h * h + across * wide * w;
                // Mostly up, or a meadow would be as rough as a brush.
                let n = (up * 1.6 + out * (0.2 - h * 0.5) + across * w * 0.35).normalize();
                shape.positions.push(p.to_array());
                shape.normals.push(n.to_array());
                shape.uvs.push([plant.rank, h]);
                shape.roots.push([root.x, root.z]);
                let c = root_color.lerp(tip_color, h) * tone;
                shape.colors.push(c.extend(p.y - root.y).to_array());
            }
            let faces = [0, 1, 2, 2, 1, 3, 2, 3, 4];
            shape.indices.extend(faces.map(|i| first + i));
        }
    }
    shape
}

/// A mesh of a model with its place in it.
#[derive(Clone)]
struct Piece {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    place: Mat4,
}
fn floats<const N: usize>(mesh: &Mesh, key: bevy::mesh::MeshVertexAttribute) -> Vec<[f32; N]> {
    let values = mesh.attribute(key);
    match (values, N) {
        (Some(VertexAttributeValues::Float32x2(v)), 2) => {
            v.iter().map(|v| std::array::from_fn(|i| v[i])).collect()
        }
        (Some(VertexAttributeValues::Float32x3(v)), 3) => {
            v.iter().map(|v| std::array::from_fn(|i| v[i])).collect()
        }
        (Some(VertexAttributeValues::Float32x4(v)), 4) => {
            v.iter().map(|v| std::array::from_fn(|i| v[i])).collect()
        }
        _ => Vec::new(),
    }
}
/// Copies of one piece in one mesh. `indices` may be a lighter version.
fn copies(mesh: &Mesh, indices: &[u32], place: Mat4, plants: &[Plant], origin: Vec3) -> Shape {
    let positions = floats::<3>(mesh, Mesh::ATTRIBUTE_POSITION);
    let normals = floats::<3>(mesh, Mesh::ATTRIBUTE_NORMAL);
    let uvs = floats::<2>(mesh, Mesh::ATTRIBUTE_UV_0);
    let colors = floats::<4>(mesh, Mesh::ATTRIBUTE_COLOR);
    let tangents = floats::<4>(mesh, Mesh::ATTRIBUTE_TANGENT);
    // Only vertices that the version uses.
    let mut place_of = vec![u32::MAX; positions.len()];
    let mut used = Vec::new();
    for &i in indices {
        if let Some(slot) = place_of.get_mut(i as usize)
            && *slot == u32::MAX
        {
            *slot = used.len() as u32;
            used.push(i as usize);
        }
    }
    let mut shape = Shape::default();
    for plant in plants {
        let first = shape.positions.len() as u32;
        let world = Mat4::from_scale_rotation_translation(
            Vec3::splat(plant.size),
            plant.turn,
            plant.place - origin,
        ) * place;
        let turn = world.inverse().transpose();
        for &i in &used {
            let p = world.transform_point3(positions[i].into());
            shape.positions.push(p.to_array());
            let n = normals.get(i).map_or(Vec3::Y, |n| Vec3::from(*n));
            shape
                .normals
                .push(turn.transform_vector3(n).normalize_or(Vec3::Y).to_array());
            if let Some(uv) = uvs.get(i) {
                shape.uvs.push(*uv);
            }
            if let Some(c) = colors.get(i) {
                shape.colors.push(*c);
            }
            if let Some(t) = tangents.get(i) {
                let way = world.transform_vector3(Vec3::new(t[0], t[1], t[2]));
                shape
                    .tangents
                    .push(way.normalize_or(Vec3::X).extend(t[3]).to_array());
            }
        }
        shape.indices.extend(
            indices
                .iter()
                .filter_map(|&i| place_of.get(i as usize).filter(|p| **p != u32::MAX))
                .map(|i| first + i),
        );
    }
    shape
}
/// Drawn pieces of the first visible scene of a model.
fn pieces(
    library: &ModelLibrary,
    worlds: &Assets<WorldAsset>,
    id: &crate::scene::AssetId,
) -> Option<Vec<Piece>> {
    let file = library.get(id)?;
    let scene = usize::from(file.info.first_visible()?);
    let world = &worlds.get(file.scenes.get(scene)?)?.world;
    let mut out = Vec::new();
    for entity in world.iter_entities() {
        let (Some(mesh), Some(material)) = (
            entity.get::<Mesh3d>(),
            entity.get::<MeshMaterial3d<StandardMaterial>>(),
        ) else {
            continue;
        };
        let mut place = Mat4::IDENTITY;
        let mut at = Some(entity.id());
        while let Some(e) = at.and_then(|e| world.get_entity(e).ok()) {
            if let Some(t) = e.get::<Transform>() {
                place = t.to_matrix() * place;
            }
            at = e.get::<ChildOf>().map(|p| p.parent());
        }
        out.push(Piece {
            mesh: mesh.0.clone(),
            material: material.0.clone(),
            place,
        });
    }
    Some(out)
}

struct Part {
    level: usize,
    entities: Vec<Entity>,
    soil: Arc<Soil>,
}
struct Field {
    settings: Scatter3D,
    /// Meters along an edge of a part.
    edge: f32,
    grass: Option<Handle<GrassMaterial>>,
    pieces: Vec<Piece>,
    library: u64,
    parts: HashMap<IVec2, Part>,
    soil: Arc<Soil>,
    seen: bool,
}
impl Field {
    fn clear(&mut self, commands: &mut Commands) {
        for (_, part) in self.parts.drain() {
            for entity in part.entities {
                commands.entity(entity).try_despawn();
            }
        }
    }
}
/// Large plants stand far apart and need large parts.
fn edge_of(settings: &Scatter3D) -> f32 {
    let plants = if settings.model.is_some() { 24. } else { 400. };
    (plants / settings.density)
        .sqrt()
        .clamp(6., settings.distance.max(6.))
}
/// Detail of a part at a distance. Matches the shader, which hides the rest.
fn level_of(distance: f32, grass: bool, reach: f32) -> usize {
    if grass {
        let keep = (14. / distance.max(0.1)).clamp(0.18, 1.);
        SHARES.iter().rposition(|share| *share >= keep).unwrap_or(0)
    } else {
        // Models change their triangles, not their number.
        ((distance / reach * 3.) as usize).min(2)
    }
}

#[allow(clippy::too_many_arguments)]
fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut fields: Local<HashMap<NodeId, Field>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut grasses: ResMut<Assets<GrassMaterial>>,
    library: Option<Res<ModelLibrary>>,
    worlds: Option<Res<Assets<WorldAsset>>>,
    eyes: Query<(&Camera, &Transform), With<SceneEye>>,
    quality: Res<SceneQuality>,
    mut tier: Local<Option<SceneQuality>>,
) {
    let Ok((camera, view)) = eyes.single() else {
        return;
    };
    if tier.replace(*quality) != Some(*quality) {
        for field in fields.values_mut() {
            field.clear(&mut commands);
        }
    }
    let part_of = match quality.0 {
        crate::render::GraphicsTier::Economy => 0.3,
        crate::render::GraphicsTier::Balanced => 0.55,
        _ => 1.,
    };
    let player = session.game.scene.scene_player();
    let player = player.filter(|p| camera.is_active && p.has_scatters());
    let terrains: Vec<_> = player
        .into_iter()
        .flat_map(ScenePlayer::terrain_frames)
        .map(|(_, t, world)| (t.ground.clone(), world, world.inverse()))
        .collect();
    let waters: Vec<_> = player
        .into_iter()
        .flat_map(ScenePlayer::water_frames)
        .map(|(.., world)| (world, world.inverse()))
        .collect();
    let files = library.as_ref().map_or(0, |l| l.revision());
    let eye = view.translation;
    let mut budget = BUDGET;
    let mut waiting = false;
    for (id, SceneScatter(settings), area) in
        player.into_iter().flat_map(ScenePlayer::scatter_frames)
    {
        let field = fields.entry(id).or_insert_with(|| Field {
            settings: (**settings).clone(),
            edge: edge_of(settings),
            grass: None,
            pieces: Vec::new(),
            library: 0,
            parts: HashMap::default(),
            soil: Arc::new(Soil {
                terrains: Vec::new(),
                waters: Vec::new(),
                area: Mat4::ZERO,
                inverse: Mat4::ZERO,
            }),
            seen: true,
        });
        field.seen = true;
        if field.settings != **settings {
            field.clear(&mut commands);
            field.settings = (**settings).clone();
            field.edge = edge_of(settings);
            (field.grass, field.library) = (None, 0);
        }
        let same = field.soil.area == area
            && field.soil.waters == waters
            && field.soil.terrains.len() == terrains.len()
            && field
                .soil
                .terrains
                .iter()
                .zip(&terrains)
                .all(|(a, b)| Arc::ptr_eq(&a.0, &b.0) && a.1 == b.1);
        if !same {
            field.soil = Arc::new(Soil {
                terrains: terrains.clone(),
                waters: waters.clone(),
                area,
                inverse: area.inverse(),
            });
        }
        if let Some(model) = &settings.model {
            if field.library != files || field.pieces.is_empty() {
                field.library = files;
                let found = library
                    .as_deref()
                    .zip(worlds.as_deref())
                    .and_then(|(l, w)| pieces(l, w, &model.id));
                field.clear(&mut commands);
                field.pieces = found.unwrap_or_default();
            }
            if field.pieces.is_empty() {
                continue;
            }
        } else if field.grass.is_none() {
            field.grass = Some(grasses.add(ExtendedMaterial {
                base: StandardMaterial {
                    perceptual_roughness: 0.75,
                    reflectance: 0.2,
                    cull_mode: None,
                    ..default()
                },
                extension: Blades {
                    wind: Wind {
                        settings: Vec4::new(settings.wind, settings.distance, 0., 0.),
                    },
                },
            }));
        }

        let edge = field.edge;
        let reach = settings.distance;
        let middle = Vec2::new(eye.x, eye.z);
        let nearest = |part: IVec2| {
            let low = part.as_vec2() * edge;
            middle.distance(middle.clamp(low, low + edge))
        };
        // Within the area of the node, too.
        let corners = [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)]
            .map(|(x, z)| area.transform_point3(Vec3::new(x, 0., z)))
            .map(|p| Vec2::new(p.x, p.z));
        let area_low = corners.into_iter().reduce(Vec2::min).unwrap_or_default();
        let area_high = corners.into_iter().reduce(Vec2::max).unwrap_or_default();
        let low = ((middle - reach).max(area_low) / edge).floor().as_ivec2();
        let high = ((middle + reach).min(area_high) / edge).floor().as_ivec2();
        field.parts.retain(|part, made| {
            // A little beyond, so that a step back does not make it again.
            let stay = nearest(*part) <= reach * 1.1;
            if !stay {
                for entity in &made.entities {
                    commands.entity(*entity).try_despawn();
                }
            }
            stay
        });
        let is_grass = field.grass.is_some();
        let mut wanted: Vec<(f32, IVec2, usize)> = Vec::new();
        for z in low.y..=high.y {
            for x in low.x..=high.x {
                let part = IVec2::new(x, z);
                let distance = nearest(part);
                if distance > reach {
                    continue;
                }
                let level = level_of(distance, is_grass, reach);
                match field.parts.get_mut(&part) {
                    Some(made) => {
                        let mut stale = false;
                        if !Arc::ptr_eq(&made.soil, &field.soil) {
                            let min = part.as_vec2() * edge;
                            stale = !made.soil.same(&field.soil, min, min + edge);
                            if !stale {
                                made.soil = field.soil.clone();
                            }
                        }
                        // More than needed is only a little slower. Wait with
                        // less until the part is clearly farther away.
                        let coarser = level > made.level
                            && level_of(distance * 0.85, is_grass, reach) > made.level;
                        if stale || level < made.level || coarser {
                            wanted.push((distance, part, level));
                        }
                    }
                    None => wanted.push((distance, part, level)),
                }
            }
        }
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, part, level) in wanted {
            if budget == 0 {
                waiting = true;
                break;
            }
            let share = if is_grass {
                SHARES[level] * part_of
            } else {
                1.
            };
            let plants = plants(settings, &field.soil, part, edge, share);
            let origin = plants.first().map_or(Vec3::ZERO, |p| p.place.round());
            let mut entities = Vec::new();
            let mut spent = 200;
            if let Some(material) = &field.grass {
                let shape = grass(settings, &plants, origin, 4 - level);
                spent += shape.positions.len();
                if let Some(mut bounds) = shape.bounds() {
                    // Room for the wind.
                    bounds.half_extents += Vec3A::splat(settings.size);
                    let entity = commands.spawn((
                        Mesh3d(meshes.add(shape.mesh())),
                        MeshMaterial3d(material.clone()),
                        ModelMatrix(Mat4::from_translation(origin)),
                        bounds,
                        NotShadowCaster,
                    ));
                    entities.push(entity.id());
                }
            } else {
                for piece in field.pieces.iter().filter(|_| !plants.is_empty()) {
                    let Some(source) = meshes.get(&piece.mesh) else {
                        continue;
                    };
                    let versions = library.as_ref().and_then(|l| l.lighter(piece.mesh.id()));
                    // Pixels per meter at the near side of this level.
                    let near = (level as f32 / 3. * reach).max(1.);
                    let lighter = versions.as_ref().and_then(|versions| {
                        versions
                            .iter()
                            .rev()
                            .find(|v| level > 0 && v.error * settings.size * 1200. / near < 1.5)
                    });
                    let all: Vec<u32>;
                    let indices = match lighter {
                        Some(version) => version.indices.as_slice(),
                        None => {
                            all = match source.indices() {
                                Some(i) => i.iter().map(|i| i as u32).collect(),
                                None => (0..source.count_vertices() as u32).collect(),
                            };
                            &all
                        }
                    };
                    let shape = copies(source, indices, piece.place, &plants, origin);
                    spent += shape.positions.len();
                    let Some(bounds) = shape.bounds() else {
                        continue;
                    };
                    let mut entity = commands.spawn((
                        Mesh3d(meshes.add(shape.mesh())),
                        MeshMaterial3d(piece.material.clone()),
                        ModelMatrix(Mat4::from_translation(origin)),
                        bounds,
                    ));
                    if level == 2 {
                        entity.insert(NotShadowCaster);
                    }
                    entities.push(entity.id());
                }
            }
            budget = budget.saturating_sub(spent);
            let made = Part {
                level,
                entities,
                soil: field.soil.clone(),
            };
            if let Some(old) = field.parts.insert(part, made) {
                for entity in old.entities {
                    commands.entity(entity).try_despawn();
                }
            }
        }
    }
    fields.retain(|_, field| {
        if !field.seen {
            field.clear(&mut commands);
        }
        std::mem::take(&mut field.seen)
    });
    if waiting {
        session.game.handle().request_frame();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Sculpt;

    fn soil(terrain: Terrain) -> Soil {
        let area = Mat4::from_scale(Vec3::new(100., 1., 100.));
        Soil {
            terrains: vec![(Arc::new(terrain), Mat4::IDENTITY, Mat4::IDENTITY)],
            waters: Vec::new(),
            area,
            inverse: area.inverse(),
        }
    }
    #[test]
    fn plants_stand_on_their_ground_and_never_move() {
        let mut t = Terrain::new(100., 20., 128).unwrap();
        t.hills(3, 30., 5.);
        t.sculpt(
            Vec2::new(10., 10.),
            12.,
            Sculpt::Paint {
                layer: 1,
                amount: 1.,
            },
        );
        t.sculpt(
            Vec2::new(10., 10.),
            12.,
            Sculpt::Paint {
                layer: 1,
                amount: 1.,
            },
        );
        let soil = soil(t.clone());
        let settings = Scatter3D::default();
        let edge = edge_of(&settings);
        let mut count = 0;
        for x in -6..6 {
            for z in -6..6 {
                let part = IVec2::new(x, z);
                let all = plants(&settings, &soil, part, edge, 1.);
                assert_eq!(all, plants(&settings, &soil, part, edge, 1.));
                let half = plants(&settings, &soil, part, edge, 0.5);
                assert!(
                    half.iter().all(|p| all.contains(p)),
                    "far plants are near ones"
                );
                for p in &all {
                    let (y, n) = t.ground(p.place.x, p.place.z).unwrap();
                    assert!((p.place.y - y).abs() < 1e-3);
                    assert!(n.y >= 40f32.to_radians().cos() - 1e-3);
                    let away = Vec2::new(p.place.x, p.place.z).distance(Vec2::splat(10.));
                    assert!(away > 6., "grass on the painted path {away}");
                }
                count += all.len();
            }
        }
        // Nothing below a lake that covers everything up to one meter.
        let lake = Mat4::from_scale_rotation_translation(
            Vec3::new(100., 1., 100.),
            Quat::IDENTITY,
            Vec3::Y,
        );
        let wet = Soil {
            waters: vec![(lake, lake.inverse())],
            ..soil.clone()
        };
        let dry = plants(&settings, &wet, IVec2::ZERO, edge, 1.);
        assert!(dry.iter().all(|p| p.place.y >= 1.));
        assert!(!wet.same(&soil, Vec2::ZERO, Vec2::ONE));
        // About as many as asked for, less the path.
        let area = (12. * edge).powi(2);
        let density = count as f32 / area;
        assert!((18. ..25.).contains(&density), "{density} per square meter");
    }
    #[test]
    fn painting_makes_only_the_parts_below_the_brush_again() {
        let mut t = Terrain::new(100., 20., 128).unwrap();
        let before = soil(t.clone());
        t.sculpt(Vec2::new(-20., 0.), 3., Sculpt::Raise(1.));
        let after = soil(t);
        let at = |x: f32, z: f32| {
            let low = Vec2::new(x, z);
            before.same(&after, low, low + 6.)
        };
        assert!(!at(-22., -2.) && !at(-24., 0.));
        assert!(at(0., 0.) && at(-40., 0.) && at(-20., 12.));
    }
    #[test]
    fn levels_never_miss_plants_that_the_shader_still_shows() {
        for d in 1..200 {
            let distance = d as f32;
            let keep = (14. / distance).clamp(0.18, 1.);
            assert!(SHARES[level_of(distance, true, 60.)] >= keep, "{distance}");
        }
        assert_eq!(level_of(5., true, 60.), 0);
        assert_eq!(level_of(100., true, 200.), 2);
        assert_eq!(
            [10., 100., 190.].map(|d| level_of(d, false, 200.)),
            [0, 1, 2]
        );
    }
}
