//! Small, explicit handoff between two successful dev builds.
//! Keep handles until a restart is requested. Do not serialize per keystroke.
use super::{CURRENT, Client};
use rnkit_live_protocol::restore::{Capture, ITEM_LIMIT, RESTORE_LIMIT, Saved, Snapshot};
use rnkit_reactive::{State, state};
use std::{any::type_name, collections::BTreeMap, fmt::Display, rc::Weak, str::FromStr};

struct Reader {
    alive: Box<dyn Fn() -> bool>,
    read: Box<dyn Fn() -> Option<Saved>>,
}

#[derive(Default)]
pub(super) struct Book {
    pub(super) previous: Option<Snapshot>,
    readers: BTreeMap<String, Vec<Reader>>,
}
impl Book {
    fn take<T: FromStr>(&mut self, stamp: &str, key: &str, version: u32) -> Option<T> {
        let saved = self
            .previous
            .get_or_insert_with(|| Snapshot::empty(stamp))
            .values
            .remove(key)?;
        if saved.kind != type_name::<T>() || saved.version != version {
            return None;
        }
        saved.data.parse().ok()
    }
    fn record<T: Display + 'static>(&mut self, key: &str, version: u32, value: State<T>) {
        let readers = self.readers.entry(key.into()).or_default();
        readers.retain(|r| (r.alive)());
        readers.push(Reader {
            alive: Box::new(move || value.is_alive()),
            read: Box::new(move || {
                let data = value.try_with(ToString::to_string)?;
                (data.len() <= ITEM_LIMIT).then(|| Saved {
                    kind: type_name::<T>().into(),
                    version,
                    data,
                })
            }),
        });
    }
    fn capture(&self, target: &str) -> String {
        let mut snapshot = Snapshot::empty(target);
        let mut remaining = RESTORE_LIMIT;
        for (key, instances) in &self.readers {
            let mut live = instances.iter().filter(|r| (r.alive)());
            let Some(first) = live.next() else { continue };
            // A duplicate logical key may belong to another window or row.
            // Never guess which instance should supply the saved value.
            if live.next().is_some() {
                continue;
            }
            if let Some(saved) = (first.read)() {
                let cost = key.len() + saved.kind.len() + saved.data.len() + 48;
                if cost > remaining {
                    continue;
                }
                remaining -= cost;
                snapshot.values.insert(key.clone(), saved);
            }
        }
        snapshot
            .encode()
            .unwrap_or_else(|| Snapshot::empty(target).encode().unwrap())
    }
}

impl Client {
    pub(super) fn capture(&self, request: &Capture) -> Option<String> {
        if self.build.borrow().as_deref() != Some(request.current.as_str()) {
            return None;
        }
        Some(self.book.borrow().capture(&request.next))
    }
}

pub fn restorable<T: Display + FromStr + 'static>(
    key: &str,
    version: u32,
    init: impl FnOnce() -> T,
) -> State<T> {
    if key.is_empty() || key.len() > 160 {
        return state(init);
    }
    let Some(client) = CURRENT.with_borrow(Weak::upgrade) else {
        return state(init);
    };
    let Some(stamp) = client.build.borrow().clone() else {
        return state(init);
    };
    let saved = client.book.borrow_mut().take(&stamp, key, version);
    let value = state(|| saved.unwrap_or_else(init));
    client.book.borrow_mut().record(key, version, value);
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use rnkit_reactive::StateScope;
    #[test]
    fn only_compatible_unique_active_keys_cross_the_boundary() {
        let root = StateScope::default();
        let dead = StateScope::default();
        let mut book = Book::default();
        root.build(|| {
            let page = state(|| 3u32);
            book.record("page", 1, page);
            page.set(12);
            book.record("schema", 1, page);
            book.record("kind", 1, page);
            book.record("same", 1, page);
            book.record("same", 1, state(|| 7u32));
            book.record("other", 2, state(|| "안녕".to_string()));
            book.record("big", 1, state(|| "a".repeat(ITEM_LIMIT + 1)));
            let _private = state(|| "unregistered");
        });
        dead.build(|| book.record("removed", 1, state(|| 92)));
        drop(dead);
        let body = book.capture("target");
        assert!(!body.contains("unregistered"));
        let data = Snapshot::decode(body.as_bytes(), "target").unwrap();
        assert_eq!(data.values.len(), 4);
        let mut fresh = Book {
            previous: Some(data),
            ..Default::default()
        };
        assert_eq!(fresh.take::<u32>("target", "page", 1), Some(12));
        assert_eq!(fresh.take::<u32>("target", "page", 1), None);
        assert_eq!(
            fresh.take::<String>("target", "other", 2).as_deref(),
            Some("안녕")
        );
        assert_eq!(fresh.take::<u32>("target", "schema", 2), None);
        assert_eq!(fresh.take::<u64>("target", "kind", 1), None);
    }
}
