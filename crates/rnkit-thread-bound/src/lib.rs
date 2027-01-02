//! Native objects may be released on a GC or COM thread. Keep the value in
//! the creator's TLS and let other threads carry only an opaque ticket.
use std::{
    any::Any,
    cell::RefCell,
    marker::PhantomData,
    rc::Rc,
    sync::{
        Arc, Mutex, OnceLock, Weak,
        atomic::{AtomicBool, Ordering},
    },
    task::Waker,
};

#[derive(Default)]
struct Releases {
    pending: AtomicBool,
    slots: Mutex<Vec<usize>>,
    wake: OnceLock<Waker>,
}

// A vacant slot can hold its successor in the space used by the live
// reference. Dropping tickets therefore never grows a second index vector.
enum Slot {
    Live(Rc<dyn Any>),
    Vacant(usize),
}

#[derive(Default)]
struct Store {
    queue: Arc<Releases>,
    slots: Vec<Slot>,
    // The end of the free list is always slots.len(). Only append when
    // the list is empty so existing tickets and links never move.
    next_free: usize,
}

impl Store {
    fn insert(&mut self, value: Rc<dyn Any>) -> usize {
        let index = self.next_free;
        if index == self.slots.len() {
            self.slots.push(Slot::Live(value));
            self.next_free += 1;
        } else {
            let Slot::Vacant(next) = self.slots[index] else {
                unreachable!("occupied slot in the free list")
            };
            self.slots[index] = Slot::Live(value);
            self.next_free = next;
        }
        index
    }

    fn take(&mut self, index: usize) -> Option<Rc<dyn Any>> {
        let slot = &mut self.slots[index];
        match std::mem::replace(slot, Slot::Vacant(self.next_free)) {
            Slot::Live(value) => {
                self.next_free = index;
                Some(value)
            }
            vacant => {
                *slot = vacant;
                None
            }
        }
    }
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::default();
}

/// Arrange for an idle owner to call [`collect`] after a remote release.
/// The waker must schedule work on this thread and may be called by a
/// finalizer. Hosts without a dispatcher still collect on their next entry.
/// Only the first installation on this thread succeeds.
pub fn install_release_waker(waker: Waker) -> bool {
    let queue = STORE.with_borrow(|store| store.queue.clone());
    if queue.wake.set(waker).is_err() {
        return false;
    }
    // A finalizer may have queued work before the dispatcher was installed.
    collect();
    true
}

/// Drain finalizers on the owner thread. When idle the only synchronization
/// is one atomic read. User destructors run outside both borrows and locks.
pub fn collect() {
    let _ = STORE.try_with(|store| {
        if !store.borrow().queue.pending.load(Ordering::Acquire) {
            return;
        }
        let indices = {
            let owner = store.borrow();
            let mut slots = owner.queue.slots.lock().unwrap_or_else(|e| e.into_inner());
            owner.queue.pending.store(false, Ordering::Relaxed);
            std::mem::take(&mut *slots)
        };
        for index in indices {
            let value = store.borrow_mut().take(index);
            drop(value);
        }
    });
}

/// One non-cloneable ticket per slot. After owner shutdown no other thread
/// can upgrade the weak queue. The TLS destructor has already taken care of
/// the values, including those that native objects still reference.
pub struct ThreadBound<T: 'static> {
    queue: Weak<Releases>,
    index: usize,
    ty: PhantomData<fn() -> T>,
}

impl<T: 'static> ThreadBound<T> {
    pub fn new(value: T) -> Self {
        collect();
        STORE.with_borrow_mut(|store| {
            let index = store.insert(Rc::new(value));
            Self {
                queue: Arc::downgrade(&store.queue),
                index,
                ty: PhantomData,
            }
        })
    }

    /// The returned guard holds the value through a reentrant native call.
    pub fn try_get(&self) -> Option<Rc<T>> {
        STORE
            .try_with(|store| {
                if self.queue.as_ptr() != Arc::as_ptr(&store.borrow().queue) {
                    return None;
                }
                collect();
                let store = store.borrow();
                let Slot::Live(value) = &store.slots[self.index] else {
                    return None;
                };
                value.clone().downcast().ok()
            })
            .ok()
            .flatten()
    }

    /// # Panics
    /// Called from any thread other than the owner.
    pub fn get(&self) -> Rc<T> {
        self.try_get()
            .expect("a value of the UI thread was reached from another thread")
    }
}

impl<T> Drop for ThreadBound<T> {
    fn drop(&mut self) {
        let here = STORE
            .try_with(|store| {
                if self.queue.as_ptr() != Arc::as_ptr(&store.borrow().queue) {
                    return false;
                }
                let value = store.borrow_mut().take(self.index);
                drop(value);
                true
            })
            .unwrap_or(false);
        if !here && let Some(queue) = self.queue.upgrade() {
            let first = {
                let mut slots = queue.slots.lock().unwrap_or_else(|e| e.into_inner());
                let first = slots.is_empty();
                slots.push(self.index);
                queue.pending.store(true, Ordering::Release);
                first
            };
            // Scheduling can reenter native code. Do it outside the mutex.
            if first && let Some(waker) = queue.wake.get() {
                waker.wake_by_ref();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::atomic::AtomicUsize, thread};
    struct Count(thread::ThreadId, Arc<AtomicUsize>);
    impl Drop for Count {
        fn drop(&mut self) {
            assert_eq!(thread::current().id(), self.0);
            self.1.fetch_add(1, Ordering::SeqCst);
        }
    }
    struct Signal(std::sync::mpsc::Sender<()>);
    impl std::task::Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.0.send(()).unwrap();
        }
    }

    #[test]
    fn holes_keep_their_links_and_live_tickets_keep_their_indices() {
        assert_eq!(size_of::<Slot>(), size_of::<Option<Rc<dyn Any>>>());
        let mut store = Store::default();
        let value = Rc::new(17u32);
        for index in 0..129 {
            assert_eq!(store.insert(value.clone()), index);
        }
        let capacity = store.slots.capacity();
        for _ in 0..100 {
            for index in (0..129).step_by(2) {
                assert!(store.take(index).is_some());
            }
            assert!(store.take(64).is_none());
            for index in (0..129).step_by(2).rev() {
                assert_eq!(store.insert(value.clone()), index);
            }
        }
        assert_eq!(store.slots.capacity(), capacity);
        assert_eq!(store.insert(value.clone()), 129);
        for index in 0..130 {
            let live = store.take(index).unwrap().downcast::<u32>().unwrap();
            assert!(Rc::ptr_eq(&live, &value));
        }
        assert_eq!(Rc::strong_count(&value), 1);
    }

    #[test]
    fn mixed_local_and_remote_drops_reuse_the_same_table() {
        let survivor = ThreadBound::new("still mounted");
        let owner = thread::current().id();
        let drops = Arc::new(AtomicUsize::new(0));
        for batch in 1..=10 {
            let values = (0..100)
                .map(|_| ThreadBound::new(Count(owner, drops.clone())))
                .collect::<Vec<_>>();
            let mut remote = Vec::new();
            for (i, value) in values.into_iter().enumerate() {
                if i % 3 == 0 {
                    remote.push(value);
                }
            }
            thread::spawn(move || drop(remote)).join().unwrap();
            assert_eq!(*survivor.get(), "still mounted");
            assert_eq!(drops.load(Ordering::SeqCst), 100 * batch);
            STORE.with_borrow(|store| assert_eq!(store.slots.len(), 101));
        }
    }

    #[test]
    fn idle_owner_is_woken_once_per_batch_of_remote_releases() {
        let owner = thread::current().id();
        let drops = Arc::new(AtomicUsize::new(0));
        let value = || ThreadBound::new(Count(owner, drops.clone()));
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(install_release_waker(Arc::new(Signal(tx)).into()));
        assert!(!install_release_waker(Waker::noop().clone()));
        drop(value());
        assert!(rx.try_recv().is_err());
        for batch in 0..3 {
            let tickets = (0..32).map(|_| value()).collect::<Vec<_>>();
            thread::spawn(move || drop(tickets)).join().unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
            assert!(rx.try_recv().is_err());
            assert_eq!(drops.load(Ordering::SeqCst), 1 + 32 * batch);
            collect();
            assert_eq!(drops.load(Ordering::SeqCst), 1 + 32 * (batch + 1));
        }
    }

    #[test]
    fn installing_a_dispatcher_collects_already_queued_releases() {
        let drops = Arc::new(AtomicUsize::new(0));
        let value = ThreadBound::new(Count(thread::current().id(), drops.clone()));
        thread::spawn(move || drop(value)).join().unwrap();
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        assert!(install_release_waker(Waker::noop().clone()));
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn late_native_releases_cannot_outlive_the_owner_or_reuse_a_slot() {
        let drops = Arc::new(AtomicUsize::new(0));
        for _ in 0..32 {
            let shared = drops.clone();
            let late = thread::spawn(move || {
                let owner = thread::current().id();
                let a = ThreadBound::new(Count(owner, shared.clone()));
                let b = ThreadBound::new(Count(owner, shared));
                thread::spawn(move || drop(a)).join().unwrap();
                // No further kit entry before exiting this thread.
                b
            })
            .join()
            .unwrap();
            let _other = ThreadBound::new(7);
            assert!(late.try_get().is_none());
            drop(late);
        }
        assert_eq!(drops.load(Ordering::SeqCst), 64);
    }
    #[test]
    fn reentrant_drop_and_a_live_guard_are_safe() {
        let drops = Arc::new(AtomicUsize::new(0));
        let value = ThreadBound::new(ThreadBound::new(Count(
            thread::current().id(),
            drops.clone(),
        )));
        let guard = value.get();
        thread::spawn(move || drop(value)).join().unwrap();
        collect();
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(guard);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
}
