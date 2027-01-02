//! A parent-first skeleton for procedural characters. Imported glTF rigs
//! can use the Model and AnimationGraph path directly.
use bevy::{
    camera::visibility::DynamicSkinnedMeshBounds,
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// Parent-relative rest pose including any joint pre-rotation.
    pub rest: Transform,
}
impl Bone {
    pub fn new(name: impl Into<String>, parent: Option<usize>, offset: Vec3) -> Self {
        Self {
            name: name.into(),
            parent,
            rest: Transform::from_translation(offset),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RigError {
    JointCount,
    Parent(usize),
    Name(usize),
    Transform(usize),
    MissingSkin,
}

#[derive(Clone)]
pub struct Skeleton {
    bones: Vec<Bone>,
    inverse: Vec<Mat4>,
}
impl Skeleton {
    /// Validate once before uploading or spawning any entities. Bevy 0.20's
    /// portable skin uniform supports at most 256 joints per skin.
    pub fn new(bones: Vec<Bone>) -> Result<Self, RigError> {
        if bones.is_empty() || bones.len() > 256 {
            return Err(RigError::JointCount);
        }
        let mut names = std::collections::HashSet::with_capacity(bones.len());
        let mut world = Vec::<Mat4>::with_capacity(bones.len());
        for (i, b) in bones.iter().enumerate() {
            if b.name.is_empty() || !names.insert(&b.name) {
                return Err(RigError::Name(i));
            }
            let parent = match b.parent {
                None => Mat4::IDENTITY,
                Some(p) if p < i => world[p],
                _ => return Err(RigError::Parent(i)),
            };
            if !b.rest.rotation.is_normalized() {
                return Err(RigError::Transform(i));
            }
            let pose = parent * b.rest.to_matrix();
            if !pose.is_finite() || pose.determinant().abs() < 1e-10 {
                return Err(RigError::Transform(i));
            }
            world.push(pose);
        }
        let inverse = world.into_iter().map(|m| m.inverse()).collect();
        Ok(Self { bones, inverse })
    }
    pub fn bones(&self) -> &[Bone] {
        &self.bones
    }
    pub fn inverse_bindposes(&self) -> &[Mat4] {
        &self.inverse
    }
    pub fn joint(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }
    pub fn upload(&self, poses: &mut Assets<SkinnedMeshInverseBindposes>) -> BindPose {
        BindPose {
            handle: poses.add(SkinnedMeshInverseBindposes::from(self.inverse.clone())),
            skeleton: self.clone(),
        }
    }
}
#[derive(Clone)]
pub struct BindPose {
    handle: Handle<SkinnedMeshInverseBindposes>,
    skeleton: Skeleton,
}
/// Joint entities belong exclusively to this instance. Its meshes and inverse
/// bind matrices can be shared with all other characters using the rig.
pub struct Rig {
    pub root: Entity,
    pub joints: Vec<Entity>,
    handle: Handle<SkinnedMeshInverseBindposes>,
}
impl BindPose {
    pub fn spawn(&self, commands: &mut Commands, transform: Transform) -> Rig {
        let root = commands.spawn((transform, Visibility::default())).id();
        let mut joints = Vec::with_capacity(self.skeleton.bones.len());
        for b in &self.skeleton.bones {
            let parent = b.parent.map_or(root, |i| joints[i]);
            let entity = commands
                .spawn((b.rest, Name::new(b.name.clone()), ChildOf(parent)))
                .id();
            joints.push(entity);
        }
        Rig {
            root,
            joints,
            handle: self.handle.clone(),
        }
    }
}
impl Rig {
    /// Attach a skinned primitive that already has joint weights and bounds.
    pub fn attach(
        &self,
        commands: &mut Commands,
        mesh: Handle<Mesh>,
        material: Handle<StandardMaterial>,
    ) -> Entity {
        commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                ChildOf(self.root),
                DynamicSkinnedMeshBounds,
                SkinnedMesh {
                    inverse_bindposes: self.handle.clone(),
                    joints: self.joints.clone(),
                },
            ))
            .id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_rest_pose_and_invalid_graph() {
        let root = Bone::new("root", None, Vec3::X);
        let child = Bone::new("child", Some(0), Vec3::Y);
        let rig = Skeleton::new(vec![root.clone(), child.clone()]).unwrap();
        assert_eq!(rig.joint("child"), Some(1));
        assert_eq!(
            rig.inverse[1].transform_point3(Vec3::X + Vec3::Y),
            Vec3::ZERO
        );
        assert!(matches!(
            Skeleton::new(vec![child]),
            Err(RigError::Parent(0))
        ));
        assert!(matches!(
            Skeleton::new(vec![root.clone(), root]),
            Err(RigError::Name(1))
        ));
    }
}
