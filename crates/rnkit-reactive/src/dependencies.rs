//! Inline storage for the common one-property case. Large dependency sets
//! need fast membership tests in both directions when a branch changes.
use super::{Key, Keys};
use std::collections::HashSet;

const INLINE_SEARCH: usize = 16;

#[derive(Default)]
pub(super) struct Dependencies {
    pub keys: Keys,
    #[expect(
        clippy::box_collection,
        reason = "keep the optional index to one pointer on every small property tracker"
    )]
    index: Option<Box<HashSet<Key>>>,
}

impl Dependencies {
    pub fn track(&mut self, key: Key) {
        if self.keys.len() == INLINE_SEARCH && self.index.is_none() {
            self.index = Some(Box::new(self.keys.iter().copied().collect()));
        }
        let new = match &mut self.index {
            Some(index) => index.insert(key),
            None => !self.keys.contains(&key),
        };
        if new {
            self.keys.push(key);
        }
    }

    pub fn contains(&self, key: &Key) -> bool {
        self.index
            .as_ref()
            .map_or_else(|| self.keys.contains(key), |index| index.contains(key))
    }
}
