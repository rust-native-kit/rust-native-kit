//! Most page lists begin with consecutive numeric keys. Their logical slots
//! form one interval, even after prepending. Arbitrary IDs use the same public
//! contract and a hash table only for entries outside that initial interval.
use crate::ListError;
use std::collections::{HashMap, hash_map::Entry};

#[derive(Default)]
pub(super) struct Slots {
    // Key at virtual slot zero. Negative slots hold prepended rows.
    origin: u64,
    start: i64,
    end: i64,
    other: HashMap<u64, i64>,
}

impl Slots {
    fn in_range(&self, key: u64) -> Option<i64> {
        // Modular subtraction is one-to-one for all u64 keys, including
        // ranges crossing zero. Lists and grids are limited to < 2^48 slots.
        let slot = key.wrapping_sub(self.origin) as i64;
        (self.start..self.end).contains(&slot).then_some(slot)
    }

    pub fn get(&self, key: u64) -> Option<i64> {
        self.in_range(key).or_else(|| self.other.get(&key).copied())
    }

    /// The caller adds exactly one new logical slot at either end. The first
    /// gap freezes the interval. A later append can never re-map old keys.
    #[inline]
    pub fn insert(&mut self, key: u64, slot: i64, remaining: usize) -> Result<(), ListError> {
        if self.start == self.end {
            self.origin = key.wrapping_sub_signed(slot);
            self.start = slot;
            self.end = slot + 1;
            return Ok(());
        }
        if self.other.is_empty() && self.origin.wrapping_add_signed(slot) == key {
            if slot < self.start {
                debug_assert_eq!(slot + 1, self.start);
                self.start = slot;
            } else {
                debug_assert_eq!(slot, self.end);
                self.end += 1;
            }
            return Ok(());
        }
        if self.in_range(key).is_some() {
            return Err(ListError::Duplicate(key));
        }
        if self.other.is_empty() {
            self.other.reserve(remaining);
        }
        match self.other.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(slot);
                Ok(())
            }
            Entry::Occupied(_) => Err(ListError::Duplicate(key)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_keys_span_zero_then_switch_to_arbitrary_ids() {
        let mut keys = Slots::default();
        for i in [0_i64, 1, -1, -2, 2] {
            keys.insert(i as u64, i, 20).unwrap();
        }
        assert_eq!(keys.other.capacity(), 0);
        let gap = 1 << 63;
        keys.insert(gap, 3, 2).unwrap();
        keys.insert(4, 4, 1).unwrap();
        for i in [-2_i64, 0, 2, 4] {
            assert_eq!(keys.get(i as u64), Some(i));
            assert_eq!(
                keys.insert(i as u64, 5, 1),
                Err(ListError::Duplicate(i as u64))
            );
        }
        assert_eq!(keys.get(gap), Some(3));
        assert_eq!(keys.get(3), None);
        assert_eq!(keys.insert(gap, -3, 0), Err(ListError::Duplicate(gap)));
        assert_eq!(keys.get(gap), Some(3));
    }
}
