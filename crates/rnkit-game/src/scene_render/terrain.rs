//! Terrains in square parts. Each part has as many triangles as its shape and
//! its distance need, and only parts that changed are made again.
use super::*;
use crate::{
    scene::{SceneTerrain, Terrain, TerrainLayer},
    streaming::surfaces::SurfaceImages,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin},
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};
use std::sync::Arc;

/// Cells along an edge of a part.
const PART: usize = 32;
/// Every n-th vertex, from near to far.
const STEPS: [usize; 4] = [1, 2, 4, 8];
/// Pixels that the simpler ground may be wrong.
const PIXELS: f32 = 0.8;
/// Coarser only well below the limit, or a part there would flicker.
const KEEP: f32 = 0.8;

type GroundMaterial = ExtendedMaterial<StandardMaterial, Ground>;

#[derive(Clone, Copy, Default, ShaderType, Debug)]
struct GroundValues {
    colors: [Vec4; 4],
    details: [Vec4; 4],
}
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct Ground {
    #[uniform(100)]
    values: GroundValues,
    #[texture(102)]
    #[sampler(101)]
    color_0: Handle<Image>,
    #[texture(103)]
    color_1: Handle<Image>,
    #[texture(104)]
    color_2: Handle<Image>,
    #[texture(105)]
    color_3: Handle<Image>,
    #[texture(106)]
    bump_0: Handle<Image>,
    #[texture(107)]
    bump_1: Handle<Image>,
    #[texture(108)]
    bump_2: Handle<Image>,
    #[texture(109)]
    bump_3: Handle<Image>,
}
impl MaterialExtension for Ground {
    fn fragment_shader() -> ShaderRef {
        "embedded://rnkit_game/scene_render/terrain/ground.wesl".into()
    }
}

pub(super) fn install<S: SceneSource>(app: &mut App) {
    if !app.is_plugin_added::<bevy::pbr::PbrPlugin>() {
        return;
    }
    embedded_asset!(app, "terrain/ground.wesl");
    if !app.is_plugin_added::<MaterialPlugin<GroundMaterial>>() {
        app.add_plugins(MaterialPlugin::<GroundMaterial>::default());
    }
    app.add_systems(Update, sync::<S>.in_set(Stage::Present));
}

struct Part {
    entity: Entity,
    step: usize,
    /// Meters that each step differs from the real ground.
    errors: [f32; STEPS.len()],
    low: Vec3,
    high: Vec3,
}
struct Entry {
    ground: Arc<Terrain>,
    world: Mat4,
    material: Handle<GroundMaterial>,
    images: u64,
    parts: Vec<Part>,
    seen: bool,
}
#[derive(Default)]
pub(super) struct Grounds {
    entries: HashMap<NodeId, Entry>,
    white: Option<Handle<Image>>,
}

/// Vertices of a part as rows, plus an edge that hangs down and hides gaps to
/// neighbors with other steps.
fn mesh(t: &Terrain, corner: [usize; 2], step: usize) -> Mesh {
    let count = PART / step + 1;
    let row = count + 2;
    let mut positions = Vec::with_capacity(row * row);
    let mut normals = Vec::with_capacity(row * row);
    let mut colors = Vec::with_capacity(row * row);
    let drop = t.cell_size() * step as f32 * 0.75;
    for j in 0..row {
        for i in 0..row {
            let inside = |k: usize| k.clamp(1, count) - 1;
            let x = corner[0] + inside(i) * step;
            let z = corner[1] + inside(j) * step;
            let mut p = t.vertex(x, z);
            if i == 0 || j == 0 || i == row - 1 || j == row - 1 {
                p.y -= drop;
            }
            positions.push(p.to_array());
            normals.push(t.vertex_normal(x, z).to_array());
            colors.push(t.vertex_paint(x, z).map(|v| f32::from(v) / 255.));
        }
    }
    let mut indices = Vec::with_capacity((row - 1) * (row - 1) * 6);
    for j in 0..row - 1 {
        for i in 0..row - 1 {
            let a = (j * row + i) as u16;
            let (b, c) = (a + 1, a + row as u16);
            // The same diagonal as collisions.
            indices.extend([a, c, b, b, c, c + 1]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U16(indices))
}
/// How far each step is from the ground, and the space around the part.
fn measure(t: &Terrain, corner: [usize; 2]) -> ([f32; STEPS.len()], Vec3, Vec3) {
    let mut errors = [0f32; STEPS.len()];
    let low = t.vertex(corner[0], corner[1]);
    let high = t.vertex(corner[0] + PART, corner[1] + PART);
    let (mut low, mut high) = (low.min(high), low.max(high));
    for z in 0..=PART {
        for x in 0..=PART {
            let at = |x: usize, z: usize| t.vertex_height(corner[0] + x, corner[1] + z);
            let y = at(x, z);
            low.y = low.y.min(y);
            high.y = high.y.max(y);
            for (error, step) in errors.iter_mut().zip(STEPS).skip(1) {
                let (i, j) = (
                    (x / step).min(PART / step - 1) * step,
                    (z / step).min(PART / step - 1) * step,
                );
                let u = (x - i) as f32 / step as f32;
                let v = (z - j) as f32 / step as f32;
                let (near, far) = (at(i + step, j), at(i, j + step));
                let flat = if u + v <= 1. {
                    let a = at(i, j);
                    a + (near - a) * u + (far - a) * v
                } else {
                    let b = at(i + step, j + step);
                    b + (far - b) * (1. - u) + (near - b) * (1. - v)
                };
                *error = error.max((flat - y).abs());
            }
        }
    }
    (errors, low, high)
}
/// Whether a part has to be made again, including its shading at the edge.
fn differs(a: &Terrain, b: &Terrain, corner: [usize; 2]) -> bool {
    if a.same_ground(b) {
        return false;
    }
    if (a.size(), a.height(), a.cells()) != (b.size(), b.height(), b.cells()) {
        return true;
    }
    let side = a.side();
    let range = |k: usize| corner[k].saturating_sub(1)..(corner[k] + PART + 2).min(side);
    range(1).any(|z| {
        let row = |t: &Terrain| {
            let start = z * side;
            t.raw_heights()[start + range(0).start..start + range(0).end].to_vec()
        };
        row(a) != row(b) || range(0).any(|x| a.vertex_paint(x, z) != b.vertex_paint(x, z))
    })
}

fn choose(errors: &[f32; STEPS.len()], distance: f32, pixels: f32, now: usize) -> usize {
    (0..STEPS.len())
        .rev()
        .find(|&i| {
            let limit = PIXELS * if i > now { KEEP } else { 1. };
            errors[i] * pixels <= limit * distance
        })
        .unwrap_or(0)
}

fn values(layers: &[TerrainLayer]) -> GroundValues {
    let mut values = GroundValues::default();
    for (i, layer) in layers.iter().take(4).enumerate() {
        let [r, g, b] = layer.color;
        values.colors[i] = Color::srgb_u8(r, g, b)
            .to_linear()
            .to_vec3()
            .extend(layer.tile.recip());
        values.details[i].x = f32::from(layer.roughness) / 255.;
    }
    values
}
pub(super) fn white(images: &mut Assets<Image>) -> Handle<Image> {
    let mut image = Image::new_fill(
        Extent3d::default(),
        TextureDimension::D2,
        &[255; 4],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    // The first image decides how all of them are read.
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::linear()
    });
    images.add(image)
}
fn material(
    layers: &[TerrainLayer],
    library: Option<&SurfaceImages>,
    white: &Handle<Image>,
) -> GroundMaterial {
    let mut values = values(layers);
    let mut find = |i: usize, bump: bool| {
        let image = layers.get(i).and_then(|layer| {
            let image = if bump {
                &layer.normal_image
            } else {
                &layer.color_image
            };
            library?.get(&image.as_ref()?.id, !bump, false)
        });
        if image.is_some() {
            values.details[i][if bump { 2 } else { 1 }] = 1.;
        }
        image.unwrap_or_else(|| white.clone())
    };
    let [color_0, color_1, color_2, color_3] = [0, 1, 2, 3].map(|i| find(i, false));
    let [bump_0, bump_1, bump_2, bump_3] = [0, 1, 2, 3].map(|i| find(i, true));
    ExtendedMaterial {
        base: StandardMaterial::default(),
        extension: Ground {
            values,
            color_0,
            color_1,
            color_2,
            color_3,
            bump_0,
            bump_1,
            bump_2,
            bump_3,
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn sync<S: SceneSource>(
    session: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut grounds: Local<Grounds>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
    library: Option<Res<SurfaceImages>>,
    eyes: Query<(&Camera, &Projection, &Transform), With<SceneEye>>,
) {
    let Ok((camera, Projection::Perspective(lens), view)) = eyes.single() else {
        return;
    };
    let player = session.game.scene.scene_player();
    let player = player.filter(|_| camera.is_active);
    let grounds = &mut *grounds;
    // Pixels per meter at a distance of one.
    let pixels = camera
        .physical_viewport_size()
        .map_or(1000., |size| size.y as f32)
        * 0.5
        / (lens.fov * 0.5).tan();
    let loaded = library.as_ref().map_or(0, |l| l.revision);
    for (id, terrain, world) in player.into_iter().flat_map(ScenePlayer::terrain_frames) {
        let SceneTerrain { ground, .. } = terrain;
        let white = grounds
            .white
            .get_or_insert_with(|| white(&mut images))
            .clone();
        let new = !grounds.entries.contains_key(&id);
        let entry = grounds.entries.entry(id).or_insert_with(|| Entry {
            ground: ground.clone(),
            world,
            material: materials.add(material(&ground.layers, library.as_deref(), &white)),
            images: loaded,
            parts: Vec::new(),
            seen: true,
        });
        entry.seen = true;
        let old = std::mem::replace(&mut entry.ground, ground.clone());
        if entry.images != loaded || old.layers != ground.layers {
            entry.images = loaded;
            if let Some(mut stored) = materials.get_mut(&entry.material) {
                *stored = material(&ground.layers, library.as_deref(), &white);
            }
        }
        let moved = entry.world != world;
        entry.world = world;
        let rows = usize::from(ground.cells()) / PART;
        if entry.parts.len() != rows * rows {
            for part in entry.parts.drain(..) {
                commands.entity(part.entity).try_despawn();
            }
        }
        let fresh = entry.parts.is_empty();
        let eye = world.inverse().transform_point3(view.translation);
        for i in 0..rows * rows {
            let corner = [i % rows * PART, i / rows * PART];
            let changed =
                fresh || new || !Arc::ptr_eq(&old, ground) && differs(&old, ground, corner);
            if fresh {
                let part =
                    commands.spawn((MeshMaterial3d(entry.material.clone()), ModelMatrix(world)));
                entry.parts.push(Part {
                    entity: part.id(),
                    step: STEPS.len(),
                    errors: [0.; STEPS.len()],
                    low: Vec3::ZERO,
                    high: Vec3::ZERO,
                });
            }
            let part = &mut entry.parts[i];
            if changed {
                (part.errors, part.low, part.high) = measure(ground, corner);
            }
            let distance = eye.distance(eye.clamp(part.low, part.high)).max(0.01);
            let step = choose(&part.errors, distance, pixels, part.step);
            if changed || step != part.step {
                part.step = step;
                let mesh = meshes.add(mesh(ground, corner, STEPS[step]));
                commands.entity(part.entity).insert(Mesh3d(mesh));
            }
            if moved {
                commands.entity(part.entity).insert(ModelMatrix(world));
            }
        }
    }
    grounds.entries.retain(|_, entry| {
        if !entry.seen {
            for part in &entry.parts {
                commands.entity(part.entity).try_despawn();
            }
        }
        std::mem::take(&mut entry.seen)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Sculpt;

    #[test]
    fn far_parts_are_simple_and_edits_touch_only_their_parts() {
        let mut t = Terrain::new(100., 10., 128).unwrap();
        let (errors, ..) = measure(&t, [0, 0]);
        assert_eq!(errors, [0.; 4]);
        assert_eq!(choose(&errors, 1., 1000., 0), 3, "flat ground needs little");
        t.hills(4, 30., 5.);
        let (errors, low, high) = measure(&t, [32, 64]);
        assert!(
            errors[0] == 0. && errors.is_sorted() && errors[3] > 0.05,
            "{errors:?}"
        );
        assert!((high.x - low.x - 25.).abs() < 1e-3);
        assert_eq!(choose(&errors, 1., 1000., 3), 0);
        assert_eq!(choose(&errors, 10000., 1000., 0), 3);
        let mut last = 0;
        for distance in 1..3000 {
            let step = choose(&errors, distance as f32, 1000., last);
            assert!(step >= last);
            last = step;
        }
        let before = t.clone();
        t.sculpt(Vec2::new(-30., -30.), 4., Sculpt::Raise(1.));
        let changed: Vec<_> = (0..16)
            .filter(|i| differs(&before, &t, [i % 4 * 32, i / 4 * 32]))
            .collect();
        assert_eq!(changed, [0]);
        // At the border both parts need new shading.
        let before = t.clone();
        t.sculpt(Vec2::new(-25., -30.), 2., Sculpt::Raise(1.));
        assert!((0..2).all(|i| differs(&before, &t, [i * 32, 0])));
    }
    #[test]
    fn a_part_has_a_closed_edge_and_faces_up() {
        let mut t = Terrain::new(64., 8., 64).unwrap();
        t.hills(1, 20., 3.);
        for step in STEPS {
            let mesh = mesh(&t, [32, 0], step);
            let row = 32 / step + 3;
            assert_eq!(mesh.count_vertices(), row * row);
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!();
            };
            let Some(Indices::U16(indices)) = mesh.indices() else {
                panic!();
            };
            for face in indices.as_chunks::<3>().0 {
                let [a, b, c] = face.map(|i| Vec3::from(p[i as usize]));
                let up = (b - a).cross(c - a);
                // The hanging edge is vertical.
                assert!(up.y >= -1e-4, "{up}");
            }
        }
    }
}
