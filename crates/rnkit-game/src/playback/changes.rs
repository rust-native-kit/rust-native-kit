//! A read-only hint for the 3D presenter. Never drain on read:
//! each mounted renderer has its own cursor and may skip any number of ticks.
use super::ScenePlayer;
use bevy::ecs::world::WorldId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
    world: WorldId,
    sequence: u64,
}

pub(super) struct Changes {
    base: u64,
    sequence: u64,
    indices: Vec<usize>,
}

impl Changes {
    pub(super) fn new(nodes: usize) -> Self {
        Self {
            base: 0,
            sequence: 0,
            indices: Vec::with_capacity(nodes),
        }
    }
    pub(super) fn begin(&mut self) {
        self.indices.clear();
        self.base = self.sequence;
        self.sample();
    }
    // Interpolation only affects transforms already recorded at the fixed
    // tick, including children of a moving parent. Keep that same base.
    pub(super) fn sample(&mut self) {
        self.sequence = self.sequence.wrapping_add(1);
    }
    pub(super) fn record(&mut self, index: usize) {
        // At most once for each node in a tick.
        self.indices.push(index);
    }
}

impl ScenePlayer {
    pub(crate) fn stamp(&self) -> Stamp {
        Stamp {
            world: self.world().id(),
            sequence: self.changes.sequence,
        }
    }
    pub(crate) fn changes_since(&self, previous: Stamp) -> Option<&[usize]> {
        let current = self.stamp();
        if previous == current {
            return Some(&[]);
        }
        let changes = &self.changes;
        (previous.world == current.world
            && (changes.base..changes.sequence).contains(&previous.sequence))
        .then_some(&changes.indices)
    }
}
