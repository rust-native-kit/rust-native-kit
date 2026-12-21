//! Thread-local, generational state storage and property-level dependencies.
//! A State is a non-owning key. The scope owns the value and each Tracker
//! owns the subscriptions for one computed property.
#[cfg(rnkit_vm_guest)]
#[doc(hidden)]
pub mod vm_state;

/// Only explicitly opted-in development state may cross a process restart.
/// Automatic and navigation slots start with a Rust type, never this tag.
#[doc(hidden)]
pub mod restart {
    pub fn slot(kind: &str, version: u32, key: &str) -> String {
        // A Rust type name cannot contain NUL. The user's key is unrestricted.
        format!("@dev:{version}:{kind}\0{key}")
    }
    pub fn parts(slot: &str) -> Option<(&str, u32, &str)> {
        let (version, rest) = slot.strip_prefix("@dev:")?.split_once(':')?;
        let (kind, key) = rest.split_once('\0')?;
        Some((kind, version.parse().ok()?, key))
    }
}

mod memo;
pub use memo::{Memo, memo};

#[doc(hidden)]
#[deprecated(since = "0.1.5", note = "use Memo<T> instead")]
pub type Derived<T> = Memo<T>;

#[doc(hidden)]
#[deprecated(since = "0.1.5", note = "use memo() or .map() instead")]
#[track_caller]
pub fn derived<T: PartialEq + 'static>(compute: impl Fn() -> T + 'static) -> Memo<T> {
    memo(compute)
}

mod models;
pub use models::{CallbackModels, Model, ModelScope, model, model_by, scoped_model_by};

use rnkit_core::{BindingId, with_context};
use slotmap::{DefaultKey as Key, SlotMap};
use smallvec::SmallVec;
use std::{
    any::Any,
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
};

#[cfg(all(feature = "live", debug_assertions))]
fn state_number(key: Key) -> u64 {
    slotmap::Key::data(&key).as_ffi()
}

mod dependencies;
mod subscribers;
use dependencies::Dependencies;
use subscribers::Subscribers;

#[derive(Default)]
struct Resources {
    model: bool,
    states: Keys,
    releases: Vec<Box<dyn FnOnce()>>,
}
type Keys = SmallVec<[Key; 4]>;
type Notify = Rc<dyn Fn(BindingId)>;

#[derive(Default)]
struct Recording {
    reads: Dependencies,
    nested: bool,
    effect: bool,
    repeat: bool,
    suppressed: bool,
}

/// Read a snapshot without adding a dependency to the current calculation
/// or effect. Nested calculations still collect their own dependencies.
/// This never lifts the write restriction on a property calculation.
pub fn untracked<R>(read: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            READS.with_borrow_mut(|slot| {
                if let Some(current) = slot {
                    current.suppressed = self.0;
                }
            });
        }
    }
    let _restore = READS.with_borrow_mut(|slot| {
        slot.as_mut()
            .map(|current| Restore(std::mem::replace(&mut current.suppressed, true)))
    });
    read()
}

fn track(key: Key, nested: bool) {
    READS.with_borrow_mut(|reads| {
        if let Some(recording) = reads
            && !recording.suppressed
        {
            recording.nested |= nested;
            recording.reads.track(key);
        }
    });
}

struct Entry {
    #[cfg(rnkit_vm_guest)]
    site: Option<vm_state::Slot>,
    value: Box<dyn Any>,
    subscribers: RefCell<Subscribers>,
}

thread_local! {
    static STORE: RefCell<SlotMap<Key,Rc<Entry>>> = RefCell::new(SlotMap::new());
    static OWNER: RefCell<Option<Rc<RefCell<Resources>>>> = const { RefCell::new(None) };
    static BORROWED: Cell<bool> = const {Cell::new(false)};
    static READS: RefCell<Option<Recording>> = const { RefCell::new(None) };
}

fn lookup(key: Key) -> Option<Rc<Entry>> {
    STORE.with_borrow(|store| store.get(key).cloned())
}

/// Values allocated during a single screen or component build.
#[derive(Default)]
pub struct StateScope(Rc<RefCell<Resources>>);
impl StateScope {
    pub fn build<R>(&self, run: impl FnOnce() -> R) -> R {
        with_context(&OWNER, self.0.clone(), run)
    }
    pub fn state_count(&self) -> usize {
        self.0.borrow().states.len()
    }
}

impl Drop for StateScope {
    fn drop(&mut self) {
        let keys = std::mem::take(&mut *self.0.borrow_mut());
        for key in keys.states.into_iter().rev() {
            // A value can run user Drop code which reads a different signal.
            let removed = STORE.with_borrow_mut(|store| store.remove(key));
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::released(state_number(key));
            drop(removed);
        }
        for release in keys.releases.into_iter().rev() {
            release();
        }
    }
}

/// Copying a handle never clones T. The handle cannot leave the UI thread.
/// Use `try_with` or `try_set` for work that might outlive its owner.
pub struct State<T> {
    key: Key,
    _type: PhantomData<fn(T) -> T>,
    _local: PhantomData<Rc<()>>,
}

impl<T> Copy for State<T> {}
impl<T> Clone for State<T> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Allocate state in the current screen or component, initializing it once.
#[track_caller]
pub fn state<T: 'static>(init: impl FnOnce() -> T) -> State<T> {
    #[cfg(rnkit_vm_guest)]
    let site = vm_state::automatic::<T>(std::any::type_name_of_val(&init));
    allocate(
        init,
        #[cfg(rnkit_vm_guest)]
        site,
    )
}

/// Allocate a state value that always starts fresh on a VM reload.
/// Useful for pending work and private input that should stay out of
/// development snapshots. It has the same lifetime as ordinary state.
#[track_caller]
pub fn transient_state<T: 'static>(init: impl FnOnce() -> T) -> State<T> {
    allocate(
        init,
        #[cfg(rnkit_vm_guest)]
        None,
    )
}

#[track_caller]
fn allocate<T: 'static>(
    init: impl FnOnce() -> T,
    #[cfg(rnkit_vm_guest)] site: Option<vm_state::Slot>,
) -> State<T> {
    let owner = OWNER
        .with_borrow(Clone::clone)
        .expect("state() requires a screen or component builder");
    #[cfg(rnkit_vm_guest)]
    let init = || {
        site.as_ref()
            .and_then(vm_state::Slot::restore)
            .unwrap_or_else(init)
    };
    let value = Box::new(RefCell::new(init()));
    let entry = Rc::new(Entry {
        #[cfg(rnkit_vm_guest)]
        site,
        value,
        subscribers: RefCell::default(),
    });
    let key = STORE.with_borrow_mut(|store| store.insert(entry));
    owner.borrow_mut().states.push(key);
    #[cfg(all(feature = "live", debug_assertions))]
    rnkit_inspect::state(state_number(key), std::panic::Location::caller());
    State {
        key,
        _type: PhantomData,
        _local: PhantomData,
    }
}

impl Entry {
    fn cell<T: 'static>(&self) -> &RefCell<T> {
        self.value.downcast_ref().expect("state type mismatch")
    }
    fn invalidate(&self, _key: Key) {
        #[cfg(all(feature = "live", debug_assertions))]
        let _write = rnkit_inspect::writing(state_number(_key));
        self.subscribers.borrow().notify();
    }
}

impl<T: 'static> State<T> {
    /// Cache a projection of this state, borrowing the input even when it
    /// cannot be cloned. Equal results do not wake downstream observers.
    /// Create the projection once in a screen, component or model builder.
    #[track_caller]
    pub fn map<U: PartialEq + 'static>(self, project: impl Fn(&T) -> U + 'static) -> Memo<U> {
        memo(move || self.with(&project))
    }

    /// True when two handles refer to the same allocation and generation.
    pub fn same(self, other: Self) -> bool {
        self.key == other.key
    }
    pub fn is_alive(self) -> bool {
        STORE.with_borrow(|store| store.contains_key(self.key))
    }
    pub fn try_with<R>(self, read: impl FnOnce(&T) -> R) -> Option<R> {
        let entry = lookup(self.key)?;
        track(self.key, false);
        let result = while_borrowed(|| read(&entry.cell::<T>().borrow()));
        Some(result)
    }
    /// Inspect a value without cloning it. The borrow ends before returning.
    #[track_caller]
    pub fn with<R>(self, read: impl FnOnce(&T) -> R) -> R {
        self.try_with(read).expect("state owner was disposed")
    }
    #[track_caller]
    pub fn get(self) -> T
    where
        T: Clone,
    {
        self.with(Clone::clone)
    }

    /// Returns the unused value when the scope has already been removed.
    pub fn try_set(self, value: T) -> Result<(), T> {
        let Some(entry) = lookup(self.key) else {
            return Err(value);
        };
        assert_writable(self.key);
        let old = entry.cell::<T>().replace(value);
        entry.invalidate(self.key);
        drop(old);
        Ok(())
    }
    #[track_caller]
    pub fn set(self, value: T) {
        assert!(self.try_set(value).is_ok(), "state owner was disposed");
    }
    /// Replace the value and notify subscribers only if it differs.
    /// Comparing the old value does not subscribe the calling effect.
    #[track_caller]
    pub fn set_if_changed(self, value: T) -> bool
    where
        T: PartialEq,
    {
        let entry = lookup(self.key).expect("state owner was disposed");
        let cell = entry.cell::<T>();
        if while_borrowed(|| *cell.borrow() == value) {
            return false;
        }
        assert_writable(self.key);
        let old = cell.replace(value);
        entry.invalidate(self.key);
        drop(old);
        true
    }

    /// Edit in place. The scheduler coalesces writes at the event boundary.
    #[track_caller]
    pub fn update(self, edit: impl FnOnce(&mut T)) {
        assert_writable(self.key);
        let entry = lookup(self.key).expect("state owner was disposed");
        while_borrowed(|| edit(&mut entry.cell::<T>().borrow_mut()));
        entry.invalidate(self.key);
    }
}

fn while_borrowed<R>(run: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            BORROWED.set(self.0);
        }
    }
    let _restore = Restore(BORROWED.replace(true));
    run()
}

#[track_caller]
fn assert_writable(key: Key) {
    assert!(
        !BORROWED.get(),
        "finish borrowing state before writing another value"
    );
    READS.with_borrow_mut(|slot| {
        if let Some(recording) = slot {
            assert!(
                recording.effect,
                "a property calculation must not write state"
            );
            // On a first run there is no subscription yet to catch this write.
            recording.repeat |= recording.reads.contains(&key);
        }
    });
}

pub trait Step: Sized + std::ops::AddAssign + std::ops::SubAssign {
    const ONE: Self;
}

impl<T: Step + 'static> State<T> {
    pub fn inc(self) {
        self.update(|n| *n += T::ONE);
    }
    pub fn dec(self) {
        self.update(|n| *n -= T::ONE);
    }
}

macro_rules! integer_steps {
    ($($ty:ty),*)=>{$(
        impl Step for $ty {const ONE: Self = 1;}
    )*};
}

integer_steps!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// Tracks reads for one binding. Only the changed edges are reconnected.
pub struct Tracker {
    id: BindingId,
    notify: Notify,
    dependencies: Dependencies,
}
impl Tracker {
    pub fn new(id: BindingId, notify: Notify) -> Self {
        Self {
            id,
            notify,
            dependencies: Dependencies::default(),
        }
    }
    pub fn dependency_count(&self) -> usize {
        self.dependencies.keys.len()
    }
    /// Unsubscribe before cleaning up an external resource. A cleanup may
    /// itself change a signal from the old branch.
    #[doc(hidden)]
    pub fn clear(&mut self) {
        for &key in &self.dependencies.keys {
            self.unsubscribe(key);
        }
        self.dependencies = Dependencies::default();
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::dependencies(self.id, std::iter::empty());
    }
    #[doc(hidden)]
    pub fn effect(&mut self, run: impl FnOnce()) {
        self.record(true, run);
    }
    pub fn evaluate<R>(&mut self, read: impl FnOnce() -> R) -> R {
        self.record(false, read)
    }
    fn record<R>(&mut self, effect: bool, read: impl FnOnce() -> R) -> R {
        #[cfg(all(feature = "live", debug_assertions))]
        let started = rnkit_inspect::evaluate();
        let recording = Recording {
            effect,
            ..Default::default()
        };
        let (result, recording) = with_context(&READS, recording, || {
            let value = read();
            (value, READS.take().expect("missing tracking context"))
        });
        let keys = recording.reads;
        // The dependency set may change even when the displayed value is equal.
        if self.dependencies.keys != keys.keys {
            for &key in &self.dependencies.keys {
                if !keys.contains(&key) {
                    self.unsubscribe(key);
                }
            }
            for &key in &keys.keys {
                if !self.dependencies.contains(&key)
                    && let Some(entry) = lookup(key)
                {
                    entry
                        .subscribers
                        .borrow_mut()
                        .push((self.id, self.notify.clone()));
                }
            }
            self.dependencies = keys;
            #[cfg(all(feature = "live", debug_assertions))]
            rnkit_inspect::dependencies(
                self.id,
                self.dependencies.keys.iter().copied().map(state_number),
            );
        }
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::calculated(self.id, started);
        if recording.repeat {
            (self.notify)(self.id);
        }
        result
    }
    fn unsubscribe(&self, key: Key) {
        if let Some(entry) = lookup(key) {
            entry.subscribers.borrow_mut().remove(self.id);
        }
    }
}
impl Drop for Tracker {
    fn drop(&mut self) {
        for &key in &self.dependencies.keys {
            self.unsubscribe(key);
        }
    }
}

#[cfg(test)]
mod tests;
