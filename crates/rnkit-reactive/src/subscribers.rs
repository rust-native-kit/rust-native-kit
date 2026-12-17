//! Keep registration order. Most screens detach in creation order or in
//! reverse. Only build an index if a large list loses a middle subscriber.
use super::{BindingId, Notify};
use smallvec::SmallVec;
use std::collections::HashMap;

type Edge = (BindingId, Notify);
const LINEAR_LIMIT: usize = 16;

pub(super) enum Subscribers {
    Small(SmallVec<[Edge; 1]>),
    Large(Box<Ordered>),
}

impl Default for Subscribers {
    fn default() -> Self {
        Self::Small(SmallVec::new())
    }
}

impl Subscribers {
    pub fn is_empty(&self) -> bool {
        matches!(self,Self::Small(values) if values.is_empty())
    }

    pub fn push(&mut self, edge: Edge) {
        match self {
            Self::Small(values) if values.len() < LINEAR_LIMIT => values.push(edge),
            Self::Small(values) => {
                let mut large = Ordered {
                    entries: Vec::with_capacity(LINEAR_LIMIT * 2),
                    start: 0,
                    count: 0,
                    index: None,
                };
                for value in values.drain(..) {
                    large.push(value);
                }
                large.push(edge);
                *self = Self::Large(Box::new(large));
            }
            Self::Large(values) => values.push(edge),
        }
    }

    pub fn remove(&mut self, id: BindingId) {
        match self {
            Self::Small(values) => values.retain(|(key, _)| *key != id),
            Self::Large(values) => {
                values.remove(id);
                // Hysteresis avoids rebuilding both representations near the threshold.
                if values.count <= LINEAR_LIMIT / 2 {
                    *self = Self::Small(values.entries.drain(..).flatten().collect());
                } else if values.count <= values.entries.len() / 2
                    || values.count < values.entries.capacity() / 4
                {
                    values.compact();
                }
            }
        }
    }

    pub fn notify(&self) {
        match self {
            Self::Small(values) => {
                for (id, f) in values {
                    f(*id);
                }
            }
            Self::Large(values) => {
                for (id, f) in values.entries[values.start..].iter().flatten() {
                    f(*id);
                }
            }
        }
    }
}

pub(super) struct Ordered {
    entries: Vec<Option<Edge>>,
    start: usize,
    count: usize,
    index: Option<HashMap<BindingId, usize>>,
}

impl Ordered {
    fn push(&mut self, edge: Edge) {
        if let Some(index) = &mut self.index {
            index.insert(edge.0, self.entries.len());
        }
        self.entries.push(Some(edge));
        self.count += 1;
    }

    fn remove(&mut self, id: BindingId) {
        let entries = &mut self.entries;
        let position = if let Some(index) = &mut self.index {
            index.remove(&id)
        } else if entries[self.start]
            .as_ref()
            .is_some_and(|edge| edge.0 == id)
        {
            Some(self.start)
        } else if entries
            .last()
            .and_then(Option::as_ref)
            .is_some_and(|edge| edge.0 == id)
        {
            Some(entries.len() - 1)
        } else {
            let mut index: HashMap<_, _> = entries
                .iter()
                .enumerate()
                .filter_map(|(pos, entry)| entry.as_ref().map(|edge| (edge.0, pos)))
                .collect();
            let position = index.remove(&id);
            self.index = Some(index);
            position
        };
        if let Some(position) = position {
            entries[position] = None;
            self.count -= 1;
            while entries.get(self.start).is_some_and(Option::is_none) {
                self.start += 1;
            }
            while entries.last().is_some_and(Option::is_none) {
                entries.pop();
            }
        }
    }

    fn compact(&mut self) {
        self.entries.retain(Option::is_some);
        self.start = 0;
        self.index = None;
        if self.entries.capacity() > self.count * 4 {
            self.entries.shrink_to(self.count * 2);
        }
    }
}
