//! All visible scene emitters share a single depth-sorted translucent mesh.
//! Keep scratch buffers and skip uploads for an unchanged paused scene.
use super::*;
use crate::particles::ParticleSample;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
};

const SIDES: usize = 8;

#[derive(Default)]
struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl Geometry {
    fn fill(&mut self, view: Transform, sorted: &[(f32, ParticleSample)]) {
        self.positions.clear();
        self.normals.clear();
        self.colors.clear();
        self.indices.clear();
        let normal = (view.rotation * Vec3::Z).to_array();
        let directions: [Vec3; SIDES] = std::array::from_fn(|i| {
            let angle = i as f32 * std::f32::consts::TAU / SIDES as f32;
            view.rotation * Vec2::from_angle(angle).extend(0.) * 0.5
        });
        for (_, sample) in sorted {
            let base = self.positions.len() as u32;
            let mut edge = sample.color;
            edge[3] = 0.;
            self.positions.push(sample.center.to_array());
            self.normals.push(normal);
            self.colors.push(sample.color);
            for (i, direction) in directions.iter().enumerate() {
                self.positions
                    .push((sample.center + direction * sample.size).to_array());
                self.normals.push(normal);
                self.colors.push(edge);
                self.indices.extend_from_slice(&[
                    base,
                    base + 1 + i as u32,
                    base + 1 + ((i + 1) % SIDES) as u32,
                ]);
            }
        }
    }
    fn take(&mut self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            std::mem::take(&mut self.positions),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, std::mem::take(&mut self.normals))
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, std::mem::take(&mut self.colors))
        .with_inserted_indices(Indices::U32(std::mem::take(&mut self.indices)))
    }
    fn update(&mut self, mesh: &mut Mesh) {
        use VertexAttributeValues::{Float32x3, Float32x4};
        if let Some(Float32x3(p)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            std::mem::swap(p, &mut self.positions);
        }
        if let Some(Float32x3(n)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
            std::mem::swap(n, &mut self.normals);
        }
        if let Some(Float32x4(c)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
            std::mem::swap(c, &mut self.colors);
        }
        if let Some(Indices::U32(i)) = mesh.indices_mut() {
            std::mem::swap(i, &mut self.indices);
        }
    }
}

#[derive(Default)]
pub(super) struct Presenter {
    geometry: Geometry,
    sorted: Vec<(f32, ParticleSample)>,
    batch: Option<(Entity, Handle<Mesh>)>,
    last: Option<((Stamp, u64, u32), Transform)>,
}

impl Presenter {
    fn collect(&mut self, view: Transform, player: &ScenePlayer) {
        let axis = view.rotation * Vec3::NEG_Z;
        self.sorted.clear();
        self.sorted.extend(player.particles().filter_map(|p| {
            let depth = (p.center - view.translation).dot(axis);
            ((0.03..5000.).contains(&depth) && p.size > 0. && p.color[3] > 0.).then_some((depth, p))
        }));
        self.sorted.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    }
    fn retire(&mut self, commands: &mut Commands) {
        if let Some((id, _)) = self.batch.take() {
            commands.entity(id).try_despawn();
        }
        self.last = None;
    }
}

pub(super) fn sync<S: SceneSource>(
    game: Res<Session<SceneRunner<S>>>,
    mut commands: Commands,
    mut state: Local<Presenter>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut visibilities: Query<&mut Visibility>,
) {
    let scene = &game.game.scene;
    let state = &mut *state;
    let Some(player) = scene.scene_player().filter(|p| p.has_emitters()) else {
        state.retire(&mut commands);
        return;
    };
    let view = match scene.scene_camera() {
        SceneCamera::Spatial { pose, fov_y } if pose.perspective(Vec2::ONE, fov_y).is_some() => {
            Transform::from_translation(pose.eye).looking_at(pose.target, Vec3::Y)
        }
        _ => {
            state.retire(&mut commands);
            return;
        }
    };
    let frame = (player.particle_frame(), view);
    if state.last == Some(frame) {
        return;
    }
    state.last = Some(frame);
    state.collect(view, player);
    if state.sorted.is_empty() {
        if let Some((id, _)) = &state.batch
            && let Ok(mut v) = visibilities.get_mut(*id)
        {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    state.geometry.fill(view, &state.sorted);
    if let Some((id, handle)) = &state.batch
        && let Ok(mut v) = visibilities.get_mut(*id)
        && let Some(mut mesh) = meshes.get_mut(handle)
    {
        v.set_if_neq(Visibility::Inherited);
        state.geometry.update(&mut mesh);
        return;
    }
    if let Some((id, _)) = state.batch.take() {
        commands.entity(id).try_despawn();
    }
    let handle = meshes.add(state.geometry.take());
    let material = materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    let entity = commands
        .spawn((
            Mesh3d(handle.clone()),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Inherited,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id();
    state.batch = Some((entity, handle));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn billboards_face_camera_and_reuse_dynamic_data() {
        let mut g = Geometry::default();
        let p = ParticleSample {
            size: 2.,
            center: Vec3::Y,
            color: [1., 0.5, 0., 1.],
        };
        let view = Transform::from_translation(Vec3::X * 10.).looking_at(Vec3::ZERO, Vec3::Y);
        g.fill(view, &[(10., p); 3]);
        assert_eq!(g.positions.len(), 3 * (SIDES + 1));
        assert_eq!(g.indices.len(), 9 * SIDES);
        assert_eq!(g.colors[0][3], 1.);
        assert_eq!(g.colors[1][3], 0.);
        assert!(g.positions.iter().all(|v| v[0].abs() < 1e-5));
        let mut mesh = g.take();
        g.fill(view, &[(10., p)]);
        g.update(&mut mesh);
        assert_eq!(mesh.count_vertices(), SIDES + 1);
        assert_eq!(mesh.indices().unwrap().len(), 3 * SIDES);
        assert!(g.positions.capacity() >= 3 * (SIDES + 1));
    }
}
