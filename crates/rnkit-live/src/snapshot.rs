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
    #[cfg(not(rnkit_vm_guest))]
    guest_started: bool,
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
        encode(
            target,
            self.readers.iter().filter_map(|(key, instances)| {
                let mut live = instances.iter().filter(|r| (r.alive)());
                let first = live.next()?;
                // A duplicate logical key may belong to another window or row.
                // Never guess which instance should supply the saved value.
                if live.next().is_some() {
                    return None;
                }
                Some((key.clone(), (first.read)()?))
            }),
        )
    }
}

fn encode(target: &str, values: impl IntoIterator<Item = (String, Saved)>) -> String {
    let mut snapshot = Snapshot::empty(target);
    let mut remaining = RESTORE_LIMIT;
    for (key, saved) in values {
        let cost = key.len() + saved.kind.len() + saved.data.len() + 48;
        if key.is_empty() || key.len() > 160 || saved.data.len() > ITEM_LIMIT || cost > remaining {
            continue;
        }
        remaining -= cost;
        snapshot.values.insert(key, saved);
    }
    snapshot
        .encode()
        .unwrap_or_else(|| Snapshot::empty(target).encode().unwrap())
}

#[cfg(not(rnkit_vm_guest))]
fn capture_guest(target: &str, bytes: &[u8]) -> Option<String> {
    let slots: BTreeMap<String, String> = postcard::from_bytes(bytes).ok()?;
    let mut unique = BTreeMap::new();
    for (slot, data) in slots {
        let Some((kind, version, key)) = rnkit_reactive::restart::parts(&slot) else {
            continue;
        };
        unique
            .entry(key.to_owned())
            .and_modify(|value| *value = None)
            .or_insert(Some(Saved {
                kind: kind.into(),
                version,
                data,
            }));
    }
    Some(encode(
        target,
        unique.into_iter().filter_map(|(k, v)| Some((k, v?))),
    ))
}

#[cfg(not(rnkit_vm_guest))]
impl super::Root {
    /// A native root can read the same keys during startup. Prepare the
    /// first guest's copy before building that root. Further reloads read
    /// the current guest, never this handoff.
    pub fn on_restart(&self, read: impl Fn() -> Option<Vec<u8>> + 'static) -> Option<Vec<u8>> {
        self._listener.capture.replace(Some(Box::new(read)));
        let mut book = self._client.book.borrow_mut();
        if std::mem::replace(&mut book.guest_started, true) {
            return None;
        }
        let previous = book.previous.as_ref()?;
        let slots: BTreeMap<_, _> = previous
            .values
            .iter()
            .map(|(key, value)| {
                (
                    rnkit_reactive::restart::slot(&value.kind, value.version, key),
                    &value.data,
                )
            })
            .collect();
        postcard::to_allocvec(&slots).ok()
    }
}

impl Client {
    pub(super) fn capture(&self, request: &Capture) -> Option<String> {
        if self.build.borrow().as_deref() != Some(request.current.as_str()) {
            return None;
        }
        #[cfg(not(rnkit_vm_guest))]
        if self.generation.get() != 0 {
            let listeners = self.listeners.borrow();
            let mut sources = listeners
                .iter()
                .filter_map(Weak::upgrade)
                .filter(|l| l.capture.borrow().is_some());
            let source = sources.next()?;
            if sources.next().is_some() {
                return None;
            }
            drop(listeners);
            let bytes = source.capture.borrow().as_ref()?()?;
            return capture_guest(&request.next, &bytes);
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
    fn a_restart_only_transfers_explicit_guest_values_for_the_current_build() {
        use rnkit_reactive::restart::slot;
        use std::rc::Rc;
        let wake: Rc<dyn Fn()> = Rc::new(|| {});
        let root = crate::register(None, Rc::downgrade(&wake));
        let client = &root._client;
        client.build.replace(Some("old".into()));
        client.generation.set(1);
        let key = slot("u32", 2, "reader:쪽");
        let slots = BTreeMap::from([
            (key.clone(), "17".to_owned()),
            (slot("u32", 1, "duplicate"), "45".into()),
            (slot("i32", 2, "duplicate"), "67".into()),
            (slot("String", 1, "too-big"), "a".repeat(ITEM_LIMIT + 1)),
            (
                "String:auto:project@dev:1:u32\0secret".into(),
                "private".into(),
            ),
            ("String:named:1:rnkit/tabs/history/0".into(), "route".into()),
        ]);
        assert!(
            root.on_restart(move || postcard::to_allocvec(&slots).ok())
                .is_none()
        );
        assert!(
            client
                .capture(&Capture::new("foreign", "new").unwrap())
                .is_none()
        );
        let request = Capture::new("old", "new").unwrap();
        let text = client.capture(&request).unwrap();
        let snapshot = Snapshot::decode(text.as_bytes(), "new").unwrap();
        assert_eq!(snapshot.values.len(), 1);
        assert_eq!(snapshot.values["reader:쪽"].data, "17");
        assert!(!text.contains("private") && !text.contains("route"));
        let other = crate::register(None, Rc::downgrade(&wake));
        other.on_restart(|| None);
        assert!(client.capture(&request).is_none());
        drop(other);
        drop(root);

        let next = crate::register(None, Rc::downgrade(&wake));
        next._client.book.borrow_mut().previous = Some(snapshot);
        let initial = next.on_restart(|| None).unwrap();
        assert!(next.on_restart(|| None).is_none());
        let restored: BTreeMap<String, String> = postcard::from_bytes(&initial).unwrap();
        assert_eq!(restored, BTreeMap::from([(key, "17".into())]));
        assert!(!restored.contains_key(&slot("u32", 3, "reader:쪽")));
        assert!(!restored.contains_key(&slot("i32", 2, "reader:쪽")));
    }

    #[test]
    fn malformed_and_oversized_guest_state_is_bounded() {
        assert!(capture_guest("new", &[255]).is_none());
        let slots: BTreeMap<_, _> = (0..12)
            .map(|i| {
                (
                    rnkit_reactive::restart::slot("String", 1, &i.to_string()),
                    "x".repeat(ITEM_LIMIT),
                )
            })
            .collect();
        let bytes = postcard::to_allocvec(&slots).unwrap();
        let body = capture_guest("new", &bytes).unwrap();
        let restored = Snapshot::decode(body.as_bytes(), "new").unwrap();
        assert!(!restored.values.is_empty() && restored.values.len() < slots.len());
    }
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
