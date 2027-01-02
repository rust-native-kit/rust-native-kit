//! Scripted local poses enter at the start of a fixed tick. Presentation
//! samples must never overwrite the simulation or the next queued value.
use super::*;
use crate::scene::SceneError;

pub(super) fn checked(id: NodeId, local: LocalTransform) -> SceneResult<Transform> {
    if !local.translation.is_finite()
        || !local.rotation.is_normalized()
        || !local.scale.is_finite()
        || local.scale.abs().min_element() < 1e-6
        || !local.matrix().is_finite()
    {
        return Err(SceneError::Transform(id));
    }
    Ok(Transform {
        translation: local.translation,
        rotation: local.rotation,
        scale: local.scale,
    })
}
pub(super) fn local(t: Transform) -> LocalTransform {
    LocalTransform {
        translation: t.translation,
        rotation: t.rotation,
        scale: t.scale,
    }
}

/// One slot per authored node, allocated only if a project drives poses.
/// Pending values have a hard limit of one per node, regardless of how
/// often the player is updated between simulation ticks.
pub(super) struct Motion {
    slots: Vec<u32>,
    pending: Vec<(usize, Transform)>,
    // Only needed in a closed scene with sparse automatic movement.
    bits: Vec<u64>,
    active: Vec<usize>,
    last_tick: bool,
}

impl Motion {
    fn new(len: usize) -> Self {
        Self {
            slots: vec![0; len],
            pending: Vec::new(),
            bits: Vec::new(),
            active: Vec::new(),
            last_tick: false,
        }
    }
    fn slot(&self, index: usize) -> Option<usize> {
        (self.slots[index] as usize).checked_sub(1)
    }
    fn put(&mut self, index: usize, value: Transform) {
        if let Some(slot) = self.slot(index) {
            self.pending[slot].1 = value;
        } else {
            self.pending.push((index, value));
            // Documents are limited to 65,536 authored nodes.
            self.slots[index] = self.pending.len() as u32;
        }
    }
    pub(super) fn cancel(&mut self, index: usize) {
        if let Some(slot) = self.slot(index) {
            self.slots[index] = 0;
            self.pending.swap_remove(slot);
            if let Some((moved, _)) = self.pending.get(slot) {
                self.slots[*moved] = (slot + 1) as u32;
            }
        }
    }
    pub(super) fn retain_live(&mut self, world: &World, poses: &[Pose]) {
        for i in (0..self.pending.len()).rev() {
            let index = self.pending[i].0;
            if world.get::<Transform>(poses[index].entity).is_none() {
                self.cancel(index);
            }
        }
    }

    pub(super) fn apply(
        &mut self,
        world: &mut World,
        poses: &[Pose],
        branches: &[Branch],
        animated: Option<&[usize]>,
        moving: &[usize],
    ) {
        self.active.clear();
        if self.pending.is_empty() && !self.last_tick {
            return;
        }
        let sparse = animated.is_some();
        if sparse {
            self.bits.resize(poses.len().div_ceil(64), 0);
        }
        let mut moved = false;
        for (index, value) in self.pending.drain(..) {
            self.slots[index] = 0;
            let Some(mut t) = world.get_mut::<Transform>(poses[index].entity) else {
                continue;
            };
            let changed = t.set_if_neq(value);
            if sparse && changed {
                mark_branch(&mut self.bits, branches, index);
                moved = true;
            }
        }
        let stopping = std::mem::replace(&mut self.last_tick, moved);
        let Some(animated) = animated else { return };
        if !moved && !stopping {
            return;
        }
        // One final visit after a change restores a partially interpolated
        // branch to its fixed pose even if the game stops issuing commands.
        for &index in moving.iter().chain(animated) {
            mark(&mut self.bits, index);
        }
        // Iterating the set bits yields unique parent-before-child indices,
        // including when a child is queued before a moving ancestor.
        for (group, bits) in self.bits.iter_mut().enumerate() {
            while *bits != 0 {
                self.active
                    .push(group * 64 + bits.trailing_zeros() as usize);
                *bits &= *bits - 1;
            }
        }
    }
    pub(super) fn indices(&self) -> Option<&[usize]> {
        (!self.active.is_empty()).then_some(&self.active)
    }
}
fn mark(bits: &mut [u64], index: usize) -> bool {
    let word = &mut bits[index / 64];
    let bit = 1u64 << (index % 64);
    let fresh = *word & bit == 0;
    *word |= bit;
    fresh
}
// Recursion is bounded by the validated scene depth. A previously marked
// ancestor already included every descendant.
fn mark_branch(bits: &mut [u64], branches: &[Branch], index: usize) {
    if mark(bits, index) {
        let mut child = branches[index].first_child;
        while let Some(i) = child {
            mark_branch(bits, branches, i.get());
            child = branches[i.get()].next_sibling;
        }
    }
}

impl ScenePlayer {
    fn pose_index(&self, id: NodeId) -> SceneResult<usize> {
        self.index.get(&id).copied().ok_or(SceneError::Missing(id))
    }
    fn fixed(&self, id: NodeId, index: usize) -> SceneResult<LocalTransform> {
        self.sim
            .world()
            .get::<Transform>(self.poses[index].entity)
            .copied()
            .map(local)
            .ok_or(SceneError::Missing(id))
    }
    /// Current fixed pose in parent space, unaffected by presentation sampling.
    pub fn local(&self, id: NodeId) -> SceneResult<LocalTransform> {
        self.fixed(id, self.pose_index(id)?)
    }
    /// Read the queued pose, or the current fixed pose when none is queued.
    /// This lets multiple actions adjust the same node during a tick.
    pub fn next_local(&self, id: NodeId) -> SceneResult<LocalTransform> {
        self.next_at(id, self.pose_index(id)?)
    }

    fn next_at(&self, id: NodeId, i: usize) -> SceneResult<LocalTransform> {
        if let Some(m) = self.motion.as_ref()
            && let Some(slot) = m.slot(i)
        {
            return Ok(local(m.pending[slot].1));
        }
        self.fixed(id, i)
    }
    /// Add a displacement in parent coordinates for the next fixed step.
    ///
    /// Multiple calls in one tick add up, including after [Self::queue_local].
    /// The offset is a distance. For a speed, multiply by the fixed delta
    /// before calling this method. Rotation, scale and interpolation are
    /// preserved. Resolve collisions separately if the object has a body.
    pub fn move_by(&mut self, id: NodeId, offset: Vec3) -> SceneResult<()> {
        let index = self.pose_index(id)?;
        let mut value = self.next_at(id, index)?;
        if offset == Vec3::ZERO {
            return Ok(());
        }
        value.translation += offset;
        self.queue_at(index, checked(id, value)?);
        Ok(())
    }

    /// Set a gameplay pose for the start of the next call to [Self::step]
    /// or [Self::step_context]. Queue before stepping to apply it this tick.
    /// Systems including velocity integration run afterwards. The last valid
    /// write for one ID wins. Other moving nodes keep their interpolation.
    /// For an immediate edit or teleport use [Self::set_local] instead.
    pub fn queue_local(&mut self, id: NodeId, value: LocalTransform) -> SceneResult<()> {
        let transform = checked(id, value)?;
        let index = self.pose_index(id)?;
        self.fixed(id, index)?;
        self.queue_at(index, transform);
        Ok(())
    }

    fn queue_at(&mut self, index: usize, transform: Transform) {
        self.dirty_collider(index);
        self.motion
            .get_or_insert_with(|| Box::new(Motion::new(self.poses.len())))
            .put(index, transform);
    }
}
