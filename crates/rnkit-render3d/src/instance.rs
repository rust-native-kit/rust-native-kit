//! Reuse entities for repeated geometry such as particle sprites and debris.
//! A group shares a single mesh and a small palette of material handles. This
//! lets the renderer batch compatible instances, including shadowless FX.
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub struct PoolMember;
pub type PoolQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut MeshMaterial3d<StandardMaterial>,
    ),
    With<PoolMember>,
>;

pub struct InstancePool {
    root: Entity,
    slots: Vec<Entity>,
    active: usize,
}
impl InstancePool {
    /// Spawn once. Despawning the group root recursively despawns the slots.
    /// Slots use local transforms and inherit the root's transform.
    pub fn new(
        commands: &mut Commands,
        capacity: usize,
        mesh: Handle<Mesh>,
        initial: Handle<StandardMaterial>,
        shadows: bool,
    ) -> Self {
        let root = commands
            .spawn((Transform::IDENTITY, Visibility::Inherited))
            .id();
        let slots = (0..capacity)
            .map(|_| {
                let mut entity = commands.spawn((
                    PoolMember,
                    ChildOf(root),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(initial.clone()),
                    Visibility::Hidden,
                ));
                if !shadows {
                    entity.insert(NotShadowCaster);
                }
                entity.id()
            })
            .collect();
        Self {
            root,
            slots,
            active: 0,
        }
    }
    pub fn root(&self) -> Entity {
        self.root
    }
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
    pub fn active(&self) -> usize {
        self.active
    }

    /// Stream visible instances in priority order. No allocation, sorting,
    /// asset insertion or structural ECS updates occur here.
    pub fn show<'a>(
        &mut self,
        query: &mut PoolQuery,
        instances: impl IntoIterator<Item = (Transform, &'a Handle<StandardMaterial>)>,
    ) -> usize {
        let mut n = 0;
        for (slot, (tr, mat)) in self.slots.iter().zip(instances) {
            if let Ok((mut current, mut visible, mut material)) = query.get_mut(*slot) {
                current.set_if_neq(tr);
                visible.set_if_neq(Visibility::Inherited);
                if material.0 != *mat {
                    material.0 = mat.clone();
                }
            }
            n += 1;
        }
        if n < self.active {
            for &slot in &self.slots[n..self.active] {
                if let Ok((_, mut visible, _)) = query.get_mut(slot) {
                    *visible = Visibility::Hidden;
                }
            }
        }
        self.active = n;
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemState;
    #[test]
    fn capacity_reuse_reduction_and_recursive_despawn() {
        let mut world = World::new();
        let mat = Handle::default();
        let baseline = world.entities().count_spawned();
        let mut group = InstancePool::new(
            &mut world.commands(),
            4,
            Handle::default(),
            mat.clone(),
            false,
        );
        world.flush();
        let mut slots = SystemState::<PoolQuery>::new(&mut world);
        let root = group.root();
        let count = world.entities().len();
        for n in [3, 8, 1, 4, 0, 4] {
            let draw = (0..n).map(|i| (Transform::from_xyz(i as f32, 1., 2.), &mat));
            let mut query = slots.get_mut(&mut world).unwrap();
            assert_eq!(group.show(&mut query, draw), n.min(4));
            assert_eq!(
                query
                    .iter()
                    .filter(|(_, v, _)| **v != Visibility::Hidden)
                    .count(),
                n.min(4)
            );
            assert_eq!(world.entities().len(), count);
        }
        world.despawn(root);
        assert!(group.slots.iter().all(|id| world.get_entity(*id).is_err()));
        assert_eq!(world.entities().count_spawned(), baseline);
    }
}
