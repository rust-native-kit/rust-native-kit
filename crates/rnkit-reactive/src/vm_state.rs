//! Local development guest only. A snapshot travels in memory between two
//! synchronous mounts. No object graph, callback, task or pointer crosses over.
use super::{STORE, State, allocate};
use std::{
    any::{Any, TypeId, type_name},
    cell::RefCell,
    collections::BTreeMap,
    fmt::Display,
    str::FromStr,
};

type Values = BTreeMap<String, String>;
thread_local! {
    static PENDING: RefCell<Values> = const { RefCell::new(BTreeMap::new()) };
}

pub fn begin(bytes: &[u8]) {
    let values = if bytes.is_empty() {
        Values::new()
    } else {
        postcard::from_bytes(bytes).expect("invalid VM state")
    };
    PENDING.replace(values);
}

pub fn finish() {
    PENDING.with_borrow_mut(|values| values.clear());
}

pub(super) struct Slot {
    key: String,
    read: fn(&dyn Any) -> Option<String>,
    parse: fn(&str) -> Option<Box<dyn Any>>,
}

impl Slot {
    fn new<T: Display + FromStr + 'static>(key: String) -> Self {
        Self {
            key,
            read: |value| {
                Some(
                    value
                        .downcast_ref::<RefCell<T>>()?
                        .try_borrow()
                        .ok()?
                        .to_string(),
                )
            },
            parse: |text| Some(Box::new(text.parse::<T>().ok()?)),
        }
    }

    pub(super) fn restore<T: 'static>(&self) -> Option<T> {
        let saved = PENDING.with_borrow_mut(|values| values.remove(&self.key))?;
        Some(*(self.parse)(&saved)?.downcast::<T>().ok()?)
    }
}

/// Explicit dev::state slots can be selected for a bounded restart handoff.
pub fn restorable<T: Display + FromStr + 'static>(
    key: &str,
    version: u32,
    init: impl FnOnce() -> T,
) -> State<T> {
    let slot = (!key.is_empty() && key.len() <= 160)
        .then(|| Slot::new::<T>(super::restart::slot(type_name::<T>(), version, key)));
    allocate(init, slot)
}

/// Framework state such as tab history stays in memory within one session.
pub fn keyed<T: Display + FromStr + 'static>(
    key: &str,
    version: u32,
    init: impl FnOnce() -> T,
) -> State<T> {
    let slot = (!key.is_empty() && key.len() <= 160)
        .then(|| Slot::new::<T>(format!("{}:named:{version}:{key}", type_name::<T>())));
    allocate(init, slot)
}

// Keep ordinary state<T> usable without adding trait bounds on the user's T.
#[track_caller]
pub(super) fn automatic<T: 'static>(initializer: &str) -> Option<Slot> {
    macro_rules! scalar {
        ($($ty:ty),+) => {$(
            if TypeId::of::<T>() == TypeId::of::<$ty>() {
                return Some(Slot::new::<$ty>(format!("{}:auto:{initializer}@{}",type_name::<$ty>(),std::panic::Location::caller())));
            }
        )+};
    }
    scalar!(
        bool, char, String, u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64
    );
    None
}

pub fn snapshot() -> Vec<u8> {
    // Only unique live sites are eligible. Avoid calling user Display code
    // while the thread-local store is borrowed.
    let entries = STORE.with_borrow(|store| {
        store
            .values()
            .filter(|e| e.site.is_some())
            .cloned()
            .collect::<Vec<_>>()
    });
    let mut sites = BTreeMap::new();
    for entry in &entries {
        let Some(slot) = &entry.site else { continue };
        sites
            .entry(&slot.key)
            .and_modify(|v| *v = None)
            .or_insert(Some((entry, slot)));
    }
    let mut remaining = 256 * 1024;
    let mut values = BTreeMap::new();
    for (key, site) in sites {
        let Some((entry, slot)) = site else { continue };
        if let Some(value) = (slot.read)(&*entry.value) {
            let cost = key.len() + value.len() + 16;
            if cost <= remaining {
                remaining -= cost;
                values.insert(key, value);
            }
        }
    }
    postcard::to_allocvec(&values).expect("serialize VM state")
}
