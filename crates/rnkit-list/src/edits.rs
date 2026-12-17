use super::{Change, Entry, ListError, ListHandle, Order, Table};

pub(super) enum Placement {
    Start,
    End(Option<super::Follow>),
    Before(u64),
    After(u64),
}

impl<T> Table<T> {
    pub(super) fn target(&self, placement: Placement) -> Result<usize, ListError> {
        match placement {
            Placement::Start => Ok(0),
            Placement::End(_) => Ok(self.entries.len()),
            Placement::Before(key) => self.index(key).ok_or(ListError::Missing(key)),
            Placement::After(key) => self
                .index(key)
                .map(|i| i + 1)
                .ok_or(ListError::Missing(key)),
        }
    }

    pub(super) fn put(&mut self, index: usize, batch: Vec<Entry<T>>, height: u16) {
        let n = batch.len();
        let before = self.before.len();
        self.slots.prepare(before, self.after.len());
        let pos = self
            .slots
            .make_space(index as i32 - before as i32, n as i32);
        for (i, entry) in batch.iter().enumerate() {
            self.slots
                .insert(entry.key, i64::from(pos) + i as i64, n - i)
                .expect("validated key");
        }
        if index < before {
            self.before.insert(before - index, n, height);
        } else {
            self.after.insert(index - before, n, height);
        }
        if n == 1 {
            self.entries
                .insert(index, batch.into_iter().next().unwrap());
        } else {
            self.entries.extend(batch);
            self.entries.make_contiguous()[index..].rotate_right(n);
        }
    }

    fn take(&mut self, index: usize) -> (Entry<T>, u16) {
        let before = self.before.len();
        self.slots.prepare(before, self.after.len());
        let entry = self.entries.remove(index).unwrap();
        self.slots.remove(entry.key, index as i32 - before as i32);
        let height = if index < before {
            self.before.remove(before - 1 - index)
        } else {
            self.after.remove(index - before)
        };
        (entry, height)
    }

    fn move_row(&mut self, from: usize, to: usize) {
        // A drag normally crosses very few neighbours. Rotate just those
        // entries, including across the seam where prepended history ends.
        // Bound the number of individual key probes and height updates for
        // long-distance jumps. For those, two linear passes are cheaper.
        if from.abs_diff(to) > 256 {
            let (entry, height) = self.take(from);
            self.put(to, vec![entry], height);
            return;
        }
        let before = self.before.len();
        self.slots.prepare(before, self.after.len());
        let mut i = from;
        let height = self.height(i);
        while i != to {
            let next = if i < to { i + 1 } else { i - 1 };
            self.entries.swap(i, next);
            self.slots
                .relocate(self.entries[i].key, i as i32 - before as i32);
            self.set_height(i, self.height(next));
            i = next;
        }
        self.slots
            .relocate(self.entries[to].key, to as i32 - before as i32);
        self.set_height(to, height);
    }

    fn compact(&mut self) {
        let n = self.entries.len();
        if n == 0 {
            *self = Self::default();
        } else if self.slots.needs_compaction(n) {
            let mut slots = Order::default();
            for (i, entry) in self.entries.iter().enumerate() {
                slots
                    .insert(entry.key, i as i64 - self.before.len() as i64, n - i)
                    .expect("unique rows");
            }
            self.slots = slots;
        }
    }
}

impl<T> ListHandle<T> {
    /// Insert in iterator order. The target and every incoming key are
    /// checked before changing the collection.
    pub fn insert_before(
        &self,
        key: u64,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), ListError> {
        self.insert(Placement::Before(key), items)
    }
    /// Insert after an existing key. Inserting after the last key is an append.
    pub fn insert_after(
        &self,
        key: u64,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), ListError> {
        self.insert(Placement::After(key), items)
    }
    /// Remove a record by key and return it to the caller.
    pub fn remove(&self, key: u64) -> Result<T, ListError> {
        let store = self.store()?;
        let mut table = store.table.borrow_mut();
        let index = table.index(key).ok_or(ListError::Missing(key))?;
        let (entry, height) = table.take(index);
        table.compact();
        drop(table);
        store.notify(Change::Remove {
            index,
            key,
            height,
            preserve: store.preserve.get(),
        });
        Ok(entry.item)
    }
    /// Empty the list with one native update. An empty list does no work.
    pub fn clear(&self) -> Result<(), ListError> {
        let store = self.store()?;
        let removed = store.table.take();
        if !removed.entries.is_empty() {
            store.notify(Change::Clear);
        }
        drop(removed);
        Ok(())
    }
    /// Move a row, including its late height measurement, before another key.
    pub fn move_before(&self, key: u64, before: u64) -> Result<(), ListError> {
        self.move_to(key, Placement::Before(before))
    }
    /// Move a row after another key. Adjacent rows already in order are untouched.
    pub fn move_after(&self, key: u64, after: u64) -> Result<(), ListError> {
        self.move_to(key, Placement::After(after))
    }

    fn move_to(&self, key: u64, placement: Placement) -> Result<(), ListError> {
        let store = self.store()?;
        let mut table = store.table.borrow_mut();
        let from = table.index(key).ok_or(ListError::Missing(key))?;
        let gap = table.target(placement)?;
        let to = gap - usize::from(gap > from);
        if from == to {
            return Ok(());
        }
        let old_top = table.top(from);
        table.move_row(from, to);
        drop(table);
        store.notify(Change::Move {
            from,
            to,
            old_top,
            preserve: store.preserve.get(),
        });
        Ok(())
    }
}
