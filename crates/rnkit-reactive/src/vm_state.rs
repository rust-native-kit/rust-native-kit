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

    // A missing slot runs the initializer. A saved None must instead clear
    // a selection, even when the initializer would have selected a value.
    fn optional<T: Display + FromStr + 'static>(key: String) -> Self {
        Self {
            key,
            read: |value| {
                let value = value
                    .downcast_ref::<RefCell<Option<T>>>()?
                    .try_borrow()
                    .ok()?;
                Some(match &*value {
                    None => "0".into(),
                    Some(inner) => format!("1{inner}"),
                })
            },
            parse: |text| {
                let value = match text {
                    "0" => None,
                    _ => Some(text.strip_prefix('1')?.parse::<T>().ok()?),
                };
                Some(Box::new(value))
            },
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
    let caller = std::panic::Location::caller();
    let key = || format!("{}:auto:{initializer}@{caller}", type_name::<T>());
    macro_rules! scalar {
        ($($ty:ty),+) => {$(
            if TypeId::of::<T>() == TypeId::of::<$ty>() {
                return Some(Slot::new::<$ty>(key()));
            }
            if TypeId::of::<T>() == TypeId::of::<Option<$ty>>() {
                return Some(Slot::optional::<$ty>(key()));
            }
        )+};
    }
    scalar!(
        bool, char, String, u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32,
        f64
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{StateScope, state};

    fn restored<T: Clone + 'static>(saved: T, initial: T) -> T {
        let mount = || state(|| initial.clone());
        let scope = StateScope::default();
        scope.build(mount).set(saved);
        let bytes = snapshot();
        drop(scope);
        begin(&bytes);
        let value = StateScope::default().build(|| mount().get());
        finish();
        value
    }

    #[test]
    fn transient_flags_and_input_never_enter_the_handoff() {
        let mount = || {
            (
                state(|| 0_i32),
                crate::transient_state(|| false),
                crate::transient_state(String::new),
            )
        };
        let scope = StateScope::default();
        let (count, pending, secret) = scope.build(mount);
        count.set(42);
        pending.set(true);
        secret.set("invitation".to_owned());
        let bytes = snapshot();
        let values: Values = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values.values().next().unwrap(), "42");
        drop(scope);
        begin(&bytes);
        StateScope::default().build(|| {
            let (count, pending, secret) = mount();
            assert_eq!(count.get(), 42);
            assert!(!pending.get());
            assert!(secret.get().is_empty());
        });
        finish();
    }

    #[test]
    fn optional_state_keeps_cleared_and_empty_values_distinct() {
        for value in ["", "0", "1", "답장 🦀\0\n"] {
            let selected = Some(value.to_owned());
            assert_eq!(restored(selected.clone(), None), selected);
        }
        assert_eq!(restored(None, Some(String::from("default"))), None);
        assert_eq!(restored(Some(false), None), Some(false));
        assert_eq!(restored(Some(i64::MIN), None), Some(i64::MIN));
        assert_eq!(restored(u128::MAX, 0), u128::MAX);
    }

    #[test]
    fn ambiguous_optional_state_does_not_move_between_rows() {
        let mount = || state(|| None::<u64>);
        let scope = StateScope::default();
        scope.build(mount).set(Some(1));
        scope.build(mount).set(Some(2));
        let bytes = snapshot();
        drop(scope);
        begin(&bytes);
        assert_eq!(StateScope::default().build(|| mount().get()), None);
        finish();
    }
}
