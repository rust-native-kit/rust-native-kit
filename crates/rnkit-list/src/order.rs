//! Keep the compressed key index for ordinary histories. A first middle edit
//! freezes that index and adds one signed position per original key. Shifting
//! positions is a contiguous pass even for random IDs. Lookups stay direct
//! and appends/prepends never shift an existing position.
use super::{ListError, Slots};
use std::collections::HashMap;

const REMOVED: i32 = i32::MIN;

#[derive(Default)]
pub(super) struct Order {
    keys: Slots,
    edited: Option<Box<Positions>>,
}

struct Positions {
    before: i64,
    slots: Vec<i32>,
    added: HashMap<u64, i32>,
}

impl Positions {
    fn shift(&mut self, at: i32, delta: i32) {
        // Negative positions count backwards from the original seam. On
        // this side an insertion moves the prefix, not the suffix.
        let change = |value: &mut i32| {
            if at < 0 {
                if *value != REMOVED && *value < at {
                    *value -= delta;
                }
            } else if *value >= at {
                *value += delta;
            }
        };
        self.slots.iter_mut().for_each(change);
        self.added.values_mut().for_each(change);
    }
}

impl Order {
    pub(super) fn get(&self, key: u64) -> Option<i64> {
        let Some(order) = &self.edited else {
            return self.keys.get(key);
        };
        let pos = match self.keys.get(key) {
            Some(slot) => order.slots[(slot + order.before) as usize],
            None => *order.added.get(&key)?,
        };
        (pos != REMOVED).then_some(i64::from(pos))
    }

    pub(super) fn insert(
        &mut self,
        key: u64,
        position: i64,
        remaining: usize,
    ) -> Result<(), ListError> {
        let Some(order) = &mut self.edited else {
            return self.keys.insert(key, position, remaining);
        };
        let pos = position as i32;
        if let Some(slot) = self.keys.get(key) {
            let old = &mut order.slots[(slot + order.before) as usize];
            if *old != REMOVED {
                return Err(ListError::Duplicate(key));
            }
            *old = pos;
        } else {
            if order.added.is_empty() {
                order.added.reserve(remaining);
            }
            match order.added.entry(key) {
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(pos);
                }
                std::collections::hash_map::Entry::Occupied(_) => {
                    return Err(ListError::Duplicate(key));
                }
            }
        }
        Ok(())
    }

    pub(super) fn prepare(&mut self, before: usize, after: usize) {
        self.edited.get_or_insert_with(|| {
            Box::new(Positions {
                before: before as i64,
                slots: (-(before as i32)..after as i32).collect(),
                added: HashMap::new(),
            })
        });
    }

    // Change the position of an existing key without removing and hashing
    // it again. During a rotation only the keys in the range are updated.
    pub(super) fn relocate(&mut self, key: u64, slot: i32) {
        let pos = self.edited.as_mut().unwrap();
        if let Some(original) = self.keys.get(key) {
            pos.slots[(original + pos.before) as usize] = slot;
        } else {
            *pos.added.get_mut(&key).unwrap() = slot;
        }
    }

    pub(super) fn make_space(&mut self, at: i32, count: i32) -> i32 {
        self.edited.as_mut().unwrap().shift(at, count);
        if at < 0 { at - count } else { at }
    }

    pub(super) fn remove(&mut self, key: u64, at: i32) {
        let order = self.edited.as_mut().unwrap();
        if let Some(slot) = self.keys.get(key) {
            order.slots[(slot + order.before) as usize] = REMOVED;
        } else {
            let old = order.added.remove(&key);
            debug_assert_eq!(old, Some(at));
        }
        order.shift(at, -1);
    }

    pub(super) fn needs_compaction(&self, len: usize) -> bool {
        self.edited.as_ref().is_some_and(|pos| {
            pos.slots.len().saturating_add(pos.added.capacity())
                > len.saturating_mul(3).saturating_add(256)
        })
    }
}
