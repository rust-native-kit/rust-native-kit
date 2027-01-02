//! Asynchronous glTF scenes. Keep a Model resource to share mesh, material
//! and clip handles across instances. Each spawn still owns its own player.
use bevy::{
    asset::{AssetPath, RenderAssetUsages},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

/// One opaque mesh per static chunk. Each box can have its own color and
/// rotation. Use a white material and keep independently moving actors out.
#[derive(Default)]
pub struct BlockBatch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl BlockBatch {
    /// Sizes must be positive. Rotation is applied around the box center.
    pub fn push(&mut self, center: Vec3, size: Vec3, rotation: Quat, color: Color) {
        debug_assert!(size.cmpgt(Vec3::ZERO).all() && rotation.is_normalized());
        let rgba = color.to_linear().to_f32_array();
        let half = size * 0.5;
        for axis in 0..3 {
            let v = Vec3::AXES[(axis + 2) % 3];
            for sign in [-1., 1.] {
                let normal = Vec3::AXES[axis] * sign;
                let u = Vec3::AXES[(axis + 1) % 3] * sign;
                let base = self.positions.len() as u32;
                for corner in [-u - v, u - v, u + v, -u + v] {
                    self.positions
                        .push((center + rotation * ((normal + corner) * half)).to_array());
                }
                self.normals.extend([(rotation * normal).to_array(); 4]);
                self.colors.extend([rgba; 4]);
                self.indices
                    .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }
    }
    pub fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normals_and_winding_agree_for_rotated_blocks() {
        let mut batch = BlockBatch::default();
        for angle in [0., 0.43] {
            batch.push(
                Vec3::Y,
                vec3(1., 0.08, 0.99),
                Quat::from_rotation_z(angle),
                Color::WHITE,
            );
        }
        for tri in batch.indices.chunks_exact(3) {
            let vertex = |i: usize| Vec3::from_array(batch.positions[tri[i] as usize]);
            let cross = (vertex(1) - vertex(0))
                .cross(vertex(2) - vertex(0))
                .normalize();
            assert!(cross.dot(Vec3::from_array(batch.normals[tri[0] as usize])) > 0.999);
        }
        let mesh = batch.into_mesh();
        assert_eq!(mesh.count_vertices(), 48);
        assert_eq!(mesh.indices().unwrap().len(), 72);
    }
}
#[derive(Clone, Component)]
struct Motion {
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
}
#[derive(Clone, Resource)]
pub struct Model {
    root: WorldAssetRoot,
    motion: Option<Motion>,
}
impl Model {
    pub fn load(assets: &AssetServer, source: impl Into<AssetPath<'static>>, scene: usize) -> Self {
        Self {
            root: WorldAssetRoot(assets.load(GltfAssetLabel::Scene(scene).from_asset(source))),
            motion: None,
        }
    }
    pub fn with_loop(
        mut self,
        graphs: &mut Assets<AnimationGraph>,
        clip: Handle<AnimationClip>,
    ) -> Self {
        let (graph, node) = AnimationGraph::from_clip(clip);
        self.motion = Some(Motion {
            graph: graphs.add(graph),
            node,
        });
        self
    }
    pub fn spawn(&self, commands: &mut Commands, transform: Transform) -> Entity {
        let mut root = commands.spawn((self.root.clone(), transform));
        if let Some(clip) = &self.motion {
            root.insert(clip.clone()).observe(start_animation);
        }
        root.id()
    }
}
fn start_animation(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    motion: Query<&Motion>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let Ok(clip) = motion.get(event.entity) else {
        return;
    };
    for id in children.iter_descendants(event.entity) {
        if let Ok(mut player) = players.get_mut(id) {
            player.play(clip.node).repeat();
            commands
                .entity(id)
                .insert(AnimationGraphHandle(clip.graph.clone()));
        }
    }
}

pub use rnkit_gpu::{GameViewport, ViewFit};

mod rig;
pub use rig::{BindPose, Bone, Rig, RigError, Skeleton};
mod geometry;
pub use geometry::{Geometry, GeometryError, Influence, Vertex};
mod instance;
pub use instance::{InstancePool, PoolMember, PoolQuery};
mod water;
pub use water::{Water, WaterPlugin};
