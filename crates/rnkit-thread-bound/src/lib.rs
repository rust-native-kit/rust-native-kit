//! Native objects may be released on a GC or COM thread. Keep the value in
//! the creator's TLS and let other threads carry only an opaque ticket.
use std::{
    any::Any,
    cell::RefCell,
    marker::PhantomData,
    rc::Rc,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Default)]
struct Releases {
    pending: AtomicBool,
    slots: Mutex<Vec<usize>>,
}

#[derive(Default)]
struct Store {
    queue: Arc<Releases>,
    values: Vec<Option<Rc<dyn Any>>>,
    free: Vec<usize>,
}

impl Store {
    fn take(&mut self, index: usize) -> Option<Rc<dyn Any>> {
        let value = self.values[index].take()?;
        self.free.push(index);
        Some(value)
    }
}

thread_local! {
    static STORE: RefCell<Store> = RefCell::default();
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
            let index = store.free.pop().unwrap_or_else(|| {
                store.values.push(None);
                store.values.len() - 1
            });
            store.values[index] = Some(Rc::new(value));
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
                let value = store.borrow().values[self.index].clone()?;
                value.downcast().ok()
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
            let mut slots = queue.slots.lock().unwrap_or_else(|e| e.into_inner());
            slots.push(self.index);
            queue.pending.store(true, Ordering::Release);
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
