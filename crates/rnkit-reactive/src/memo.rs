//! Lazy, shared selectors. Writes only enqueue dirty nodes. A read between
//! writes pulls its own upstream values up to date. At the commit boundary
//! we evaluate observed selectors before running properties or effects.
use super::{Entry, Key, ModelScope, OWNER, STORE, Tracker, lookup, track, while_borrowed};
use rnkit_core::{BindingId, Ids, ScopeId, with_context};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::VecDeque,
    marker::PhantomData,
    rc::{Rc, Weak},
};

thread_local! {
    pub(super) static BUILD: RefCell<Option<(Rc<Ids>, ScopeId)>> = const {RefCell::new(None)};
}

impl ModelScope {
    #[doc(hidden)]
    pub fn build_at<R>(&self, ids: &Rc<Ids>, scope: ScopeId, run: impl FnOnce() -> R) -> R {
        #[cfg(all(feature = "live", debug_assertions))]
        self.set_root(ids, scope);
        with_context(&BUILD, (ids.clone(), scope), || self.build(run))
    }
}

/// One lazily allocated queue for the window and its embedded rows. It holds
/// only generational keys. A queued job cannot keep its former owner alive.
#[derive(Default)]
pub(super) struct Pending {
    jobs: RefCell<VecDeque<Key>>,
    stamp: Cell<u64>,
    count: Cell<usize>,
    edges: Cell<usize>,
    runs: Cell<usize>,
}
impl Pending {
    pub(super) fn settle(&self) -> usize {
        loop {
            let Some(key) = self.jobs.borrow_mut().pop_front() else {
                break;
            };
            let Some(entry) = lookup(key) else { continue };
            let memo = selector(&entry).expect("memo slot");
            memo.dequeued();
            if !entry.subscribers.borrow().is_empty() {
                memo.ensure(&entry);
            }
        }
        self.runs.take()
    }
    pub(super) fn counts(&self) -> (usize, usize, usize) {
        (self.count.get(), self.edges.get(), self.jobs.borrow().len())
    }
}

trait Selector: Any {
    fn ensure(&self, entry: &Entry);
    fn dequeued(&self);
}

fn selector(entry: &Entry) -> Option<&dyn Selector> {
    entry
        .value
        .downcast_ref::<Rc<dyn Selector>>()
        .map(Rc::as_ref)
}

struct MemoNode<T> {
    key: Key,
    queue: Rc<Pending>,
    compute: Box<dyn Fn() -> T>,
    tracker: RefCell<Tracker>,
    value: RefCell<Option<T>>,
    dirty: Cell<bool>,
    pending: Cell<bool>,
    nested: Cell<bool>,
    active: Cell<bool>,
    checked: Cell<u64>,
}

impl<T> MemoNode<T> {
    fn invalidate(&self, _id: BindingId) {
        if !self.dirty.replace(true) {
            self.queue.stamp.set(self.queue.stamp.get().wrapping_add(1));
        }
        let queued = !self.pending.replace(true);
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::schedule(_id, queued);
        if queued {
            self.queue.jobs.borrow_mut().push_back(self.key);
        }
    }
}

impl<T: PartialEq + 'static> Selector for MemoNode<T> {
    fn dequeued(&self) {
        self.pending.set(false);
    }

    fn ensure(&self, entry: &Entry) {
        // Raw inputs invalidate this selector directly. A change in another
        // part of the window must never require rescanning a large collection.
        if !self.dirty.get()
            && (!self.nested.get()
                || self.checked.get() == self.queue.stamp.get()
                || self.queue.jobs.borrow().is_empty())
        {
            return;
        }
        assert!(!self.active.replace(true), "cycle in memo() calculations");
        struct Guard<'a>(&'a Cell<bool>);
        impl Drop for Guard<'_> {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        let _guard = Guard(&self.active);
        // A clean node may still be downstream of a dirty selector that has
        // not reached the front of the queue. Check that path first, once
        // per invalidation wave. A dirty branch chooses its new inputs itself.
        if !self.dirty.get() {
            for key in &self.tracker.borrow().dependencies.keys {
                if let Some(source) = lookup(*key)
                    && let Some(parent) = selector(&source)
                {
                    parent.ensure(&source);
                    if self.dirty.get() {
                        break;
                    }
                }
            }
            if !self.dirty.get() {
                self.checked.set(self.queue.stamp.get());
                return;
            }
        }
        let mut tracker = self.tracker.borrow_mut();
        let previous = tracker.dependency_count();
        let new = tracker.evaluate(|| {
            let next = (self.compute)();
            self.nested.set(
                super::READS.with_borrow(|slot| slot.as_ref().is_some_and(|record| record.nested)),
            );
            next
        });
        self.queue.runs.set(self.queue.runs.get() + 1);
        self.queue
            .edges
            .set(self.queue.edges.get() - previous + tracker.dependency_count());
        let changed = while_borrowed(|| self.value.borrow().as_ref() != Some(&new));
        let old = changed
            .then(|| self.value.borrow_mut().replace(new))
            .flatten();
        self.dirty.set(false);
        self.checked.set(self.queue.stamp.get());
        if changed && old.is_some() {
            entry.invalidate(self.key);
        }
        drop(tracker);
        drop(old);
    }
}

impl<T> Drop for MemoNode<T> {
    fn drop(&mut self) {
        #[cfg(all(feature = "live", debug_assertions))]
        rnkit_inspect::unbound(self.tracker.get_mut().id);
        self.queue.count.set(self.queue.count.get() - 1);
        self.queue
            .edges
            .set(self.queue.edges.get() - self.tracker.get_mut().dependency_count());
    }
}

/// A read-only, scope-owned computation. Copying this handle never copies
/// the result. Use `with` when a large result should stay borrowed locally.
pub struct Memo<T> {
    key: Key,
    _type: PhantomData<fn(T) -> T>,
    _local: PhantomData<Rc<()>>,
}
impl<T> Copy for Memo<T> {}
impl<T> Clone for Memo<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Memo<T> {
    /// Project this cached value into another memo without cloning the input.
    /// Create the projection once in a screen, component or model builder.
    #[track_caller]
    pub fn map<U: PartialEq + 'static>(self, project: impl Fn(&T) -> U + 'static) -> Memo<U> {
        memo(move || self.with(&project))
    }

    pub fn is_alive(self) -> bool {
        STORE.with_borrow(|store| store.contains_key(self.key))
    }
    pub fn try_with<R>(self, read: impl FnOnce(&T) -> R) -> Option<R> {
        let entry = lookup(self.key)?;
        let memo = selector(&entry).expect("memo slot");
        memo.ensure(&entry);
        track(self.key, true);
        let typed = (memo as &dyn Any)
            .downcast_ref::<MemoNode<T>>()
            .expect("memo type mismatch");
        Some(while_borrowed(|| {
            read(typed.value.borrow().as_ref().expect("memo cache"))
        }))
    }
    #[track_caller]
    pub fn with<R>(self, read: impl FnOnce(&T) -> R) -> R {
        self.try_with(read).expect("memo owner was disposed")
    }
    #[track_caller]
    pub fn get(self) -> T
    where
        T: Clone,
    {
        self.with(Clone::clone)
    }
}

/// Cache a pure calculation. Dependencies are inferred from the reads of
/// each run. Equal results reconnect dependencies without waking observers.
/// Computations begin on first use, and are shared across event handlers,
/// other computations and native properties for the life of their owner.
#[track_caller]
pub fn memo<T: PartialEq + 'static>(compute: impl Fn() -> T + 'static) -> Memo<T> {
    let owner = OWNER
        .with_borrow(Clone::clone)
        .expect("memo() requires a screen, component or model builder");
    let (id, _scope) = BUILD.with_borrow(|slot| {
        let (ids, scope) = slot.as_ref().expect("memo() requires a mounted scope");
        (ids.binding(), *scope)
    });
    let queue = super::models::computations();
    queue.count.set(queue.count.get() + 1);
    let key = STORE.with_borrow_mut(|store| {
        store.insert_with_key(|key| {
            let memo: Rc<dyn Selector> = Rc::new_cyclic(|weak: &Weak<MemoNode<T>>| {
                let watch = weak.clone();
                let tracker = Tracker::new(
                    id,
                    Rc::new(move |id| {
                        if let Some(memo) = watch.upgrade() {
                            memo.invalidate(id);
                        }
                    }),
                );
                MemoNode {
                    key,
                    queue,
                    compute: Box::new(compute),
                    tracker: RefCell::new(tracker),
                    value: RefCell::default(),
                    dirty: Cell::new(true),
                    pending: Cell::new(false),
                    nested: Cell::new(false),
                    active: Cell::new(false),
                    checked: Cell::new(0),
                }
            });
            Rc::new(Entry {
                #[cfg(rnkit_vm_guest)]
                site: None,
                value: Box::new(memo),
                subscribers: RefCell::default(),
            })
        })
    });
    owner.borrow_mut().states.push(key);
    #[cfg(all(feature = "live", debug_assertions))]
    {
        rnkit_inspect::state(super::state_number(key), std::panic::Location::caller());
        rnkit_inspect::reaction(
            id,
            _scope,
            // Keep the inspector property stable for existing DevTools.
            "derived",
            Some(super::state_number(key)),
            std::panic::Location::caller(),
        );
    }
    Memo {
        key,
        _type: PhantomData,
        _local: PhantomData,
    }
}
