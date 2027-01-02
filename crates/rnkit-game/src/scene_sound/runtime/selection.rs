//! Scene-side arbitration. Allocate one index per emitter at bind time.
//! The device thread never reads the scene or performs these selections.
use super::{Audio, AudioError, Emitter, Sound};
use std::{cmp::Reverse, collections::HashMap};

// A scene has at most 65,536 nodes and at most one emitter per node.
// Compute this once per candidate rather than fetching scattered emitter data
// and reapplying transmission on each partition comparison.
const _: () = assert!(rnkit_game_scene::MAX_NODES <= u16::MAX as usize + 1);
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Candidate(u64);

impl Candidate {
    fn new(index: usize, emitter: &Emitter) -> Option<Self> {
        let gain = emitter.target?.0 * emitter.path.transmission();
        if gain <= 0. {
            return None;
        }
        // Higher priority, positive IEEE gain, incumbent, earlier scene index.
        // Gain is finite and positive, so bit order equals amplitude order.
        let key = (u64::from(emitter.settings.priority) << 56)
            | (u64::from(gain.to_bits()) << 24)
            | (u64::from(emitter.voice.is_some()) << 16)
            | u64::from(!(index as u16));
        Some(Self(key))
    }
    fn index(self) -> usize {
        usize::from(!(self.0 as u16))
    }
}

struct Group {
    sound: Sound,
    start: usize,
    count: usize,
    limit: usize,
}

#[derive(Default)]
pub(super) struct Selection {
    groups: Vec<Group>,
    candidates: Vec<Candidate>,
    total_limit: usize,
    pub(super) dirty: bool,
}

impl Selection {
    pub(super) fn new(emitters: &mut [Emitter]) -> Self {
        let mut groups = Vec::<Group>::new();
        // Different asset IDs can refer to the same registered Sound.
        let mut by_sound = HashMap::new();
        for e in &mut *emitters {
            e.group = *by_sound.entry(e.sound).or_insert_with(|| {
                let index = groups.len();
                groups.push(Group {
                    sound: e.sound,
                    start: 0,
                    count: 0,
                    limit: 0,
                });
                index
            });
            groups[e.group].count += 1;
        }
        // Reserve disjoint ranges of a single buffer for per-clip selection.
        let mut offset = 0;
        for g in &mut groups {
            g.start = offset;
            offset += g.count;
            g.count = 0;
        }
        Self {
            groups,
            candidates: vec![Candidate::default(); offset],
            total_limit: 0,
            dirty: true,
        }
    }

    pub(super) fn connect(&mut self, output: &Audio) -> Result<(), AudioError> {
        for g in &mut self.groups {
            g.limit = output.sound_limit(g.sound)?;
        }
        self.total_limit = output.voice_limit();
        self.dirty = true;
        Ok(())
    }

    pub(super) fn update(&mut self, emitters: &mut [Emitter], output: &Audio) {
        if !self.dirty {
            return;
        }
        for g in &mut self.groups {
            g.count = 0;
        }
        for (i, e) in emitters.iter_mut().enumerate() {
            e.selected = false;
            if let Some(candidate) = Candidate::new(i, e) {
                let g = &mut self.groups[e.group];
                self.candidates[g.start + g.count] = candidate;
                g.count += 1;
            }
        }
        let mut count = 0;
        for g in &self.groups {
            let group = &mut self.candidates[g.start..g.start + g.count];
            let n = best(group, g.limit);
            // Compaction can only write into this or a previous range.
            if n != 0 && count != g.start {
                self.candidates.copy_within(g.start..g.start + n, count);
            }
            count += n;
        }
        count = best(&mut self.candidates[..count], self.total_limit);
        for candidate in &self.candidates[..count] {
            emitters[candidate.index()].selected = true;
        }
        // Release every displaced voice before submitting any new starts,
        // even if the command queue happens to be full on this tick.
        for e in emitters {
            if !e.selected && (e.target.is_some() || e.voice.is_some()) {
                e.cancel(output);
                if !e.settings.looping {
                    e.finish();
                }
            }
        }
        self.dirty = false;
    }
}

// Rank only when over budget. Partition in linear time with no sorting or
// allocation. The last two keys protect an equal incumbent and stabilize ties.
fn best(candidates: &mut [Candidate], limit: usize) -> usize {
    if candidates.len() > limit {
        candidates.select_nth_unstable_by_key(limit, |&rank| Reverse(rank));
        limit
    } else {
        candidates.len()
    }
}
