//! One bounded background job per loader. The owner publishes new requests
//! after cancellation has been acknowledged, even when a decode finishes late.
use std::{
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

pub(super) struct Worker<T> {
    stop: Arc<AtomicBool>,
    result: Arc<Mutex<Option<io::Result<T>>>>,
    thread: Option<JoinHandle<()>>,
}
impl<T: Send + 'static> Worker<T> {
    pub fn start(
        name: &'static str,
        work: impl FnOnce(&AtomicBool) -> io::Result<T> + Send + 'static,
        wake: impl FnOnce() + Send + 'static,
    ) -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let result = Arc::new(Mutex::new(None));
        let notify = result.clone();
        let cancel = stop.clone();
        let thread = thread::Builder::new().name(name.into()).spawn(move || {
            let decoded = catch_unwind(AssertUnwindSafe(|| work(&cancel))).unwrap_or_else(|_| {
                Err(io::Error::other(format!(
                    "{name} decoder stopped unexpectedly"
                )))
            });
            // The editor may be asleep. The result must already be visible
            // when it receives the request for another frame.
            *notify.lock().unwrap_or_else(|e| e.into_inner()) = Some(decoded);
            wake();
        })?;
        Ok(Self {
            stop,
            result,
            thread: Some(thread),
        })
    }
    pub fn take(&self) -> Option<io::Result<T>> {
        self.result.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
    pub fn cancelled(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
}
impl<T> Worker<T> {
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Release);
    }
}
impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
