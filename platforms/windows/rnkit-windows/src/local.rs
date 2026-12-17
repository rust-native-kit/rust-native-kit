//! Windows asks for event handlers that any thread may call, and calls the
//! handlers of a window on the thread of that window. The state of a screen
//! stays on its thread. [`Local`] lets a handler hold it all the same.
//!
//! Nothing here calls Windows, so the tests of this file run on any system.
/// A ticket to a value owned by the UI thread. `get()` returns an Rc guard.
/// Cross-thread release is drained on the next owner access or on thread exit.
pub use rnkit_thread_bound::ThreadBound as Local;

#[cfg(test)]
mod tests {
    use super::Local;
    use std::{
        cell::Cell,
        rc::Rc,
        sync::{
            Arc,
            atomic::{AtomicU32, Ordering::SeqCst},
        },
        thread,
    };

    /// Counts its drops, and like the state of a screen is not `Send`.
    struct Counted(Arc<AtomicU32>, Rc<Cell<u32>>);
    impl Drop for Counted {
        fn drop(&mut self) {
            self.0.fetch_add(1, SeqCst);
        }
    }

    fn counted() -> (Arc<AtomicU32>, Local<Counted>) {
        let drops = Arc::new(AtomicU32::new(0));
        let value = Counted(drops.clone(), Rc::new(Cell::new(7)));
        (drops, Local::new(value))
    }

    #[test]
    fn its_thread_reads_the_value_and_drops_it() {
        let (drops, local) = counted();
        assert_eq!(local.get().1.get(), 7);
        local.get().1.set(8);
        assert_eq!(local.get().1.get(), 8);
        drop(local);
        assert_eq!(drops.load(SeqCst), 1);
    }

    #[test]
    fn another_thread_cannot_read_the_value() {
        let (drops, local) = counted();
        let local = Arc::new(local);
        let other = local.clone();
        let read = thread::spawn(move || other.get().1.get()).join();
        assert!(read.is_err(), "the value was read on another thread");
        // The thread that panicked let go of its reference without dropping the value.
        assert_eq!(drops.load(SeqCst), 0);
        assert_eq!(local.get().1.get(), 7);
        drop(local);
        assert_eq!(drops.load(SeqCst), 1);
    }

    #[test]
    fn another_thread_defers_release_to_the_ui_thread() {
        let (drops, local) = counted();
        thread::spawn(move || drop(local)).join().unwrap();
        assert_eq!(drops.load(SeqCst), 0);
        rnkit_thread_bound::collect();
        assert_eq!(drops.load(SeqCst), 1);
    }

    #[test]
    fn a_handler_that_holds_one_is_send_and_sync() {
        fn handler(_: impl Fn() + Send + Sync + 'static) {}
        let state = Local::new(Rc::new(Cell::new(0)));
        handler(move || state.get().set(state.get().get() + 1));
    }
}
