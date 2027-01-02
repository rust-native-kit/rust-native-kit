//! One background cursor. Producers replace the pending request instead of
//! growing a queue. No storage access or notification holds the mailbox lock.
use super::{TileArchive, TileMap2D, TileRect, TileWindow, archive::check_limit};
use std::{
    io::{self, Read, Seek},
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
};

#[derive(Default)]
struct Slot {
    request: Option<(u64, TileRect)>,
    ready: Option<io::Result<TileWindow>>,
    stop: bool,
}
#[derive(Default)]
struct Shared {
    version: AtomicU64,
    state: Mutex<Slot>,
    signal: Condvar,
}
impl Shared {
    fn lock(&self) -> MutexGuard<'_, Slot> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn replace(&self, request: Option<TileRect>, stop: bool) {
        let old = {
            let mut slot = self.lock();
            let version = self.version.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
            slot.request = request.map(|area| (version, area));
            slot.stop = stop;
            slot.ready.take()
        };
        self.signal.notify_one();
        drop(old);
    }
    fn next(&self) -> Option<(u64, TileRect)> {
        let mut slot = self.lock();
        while slot.request.is_none() && !slot.stop {
            slot = self.signal.wait(slot).unwrap_or_else(|e| e.into_inner());
        }
        slot.request.take()
    }
}

/// Background reads for a single tile layer. Loading a new region keeps the
/// caller's previous window intact. Drop cancels pending work and joins the
/// loader at the next I/O boundary. Use bounded readers and nonblocking wakers.
pub struct TileStream {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
    layout: TileMap2D,
    target: Option<TileRect>,
    pending: bool,
    limit: usize,
}

impl TileStream {
    pub const DEFAULT_LIMIT: usize = 256;
    /// Start with space for 256 nonempty chunks per window.
    pub fn new(archive: TileArchive<impl Read + Seek + Send + 'static>) -> io::Result<Self> {
        Self::with_limit(archive, Self::DEFAULT_LIMIT)
    }
    pub fn with_limit(
        archive: TileArchive<impl Read + Seek + Send + 'static>,
        limit: usize,
    ) -> io::Result<Self> {
        Self::with_wake(archive, limit, || {})
    }
    /// For on-demand views, request a frame when a window or error is ready.
    /// The callback runs on the loader thread and must not wait for the view.
    pub fn with_wake(
        mut archive: TileArchive<impl Read + Seek + Send + 'static>,
        limit: usize,
        wake: impl Fn() + Send + 'static,
    ) -> io::Result<Self> {
        check_limit(limit)?;
        archive.clear_cache();
        let layout = archive.layout().clone();
        let shared = Arc::<Shared>::default();
        let control = shared.clone();
        let worker = thread::Builder::new()
            .name("rnkit-tiles".into())
            .spawn(move || {
                while let Some((version, area)) = control.next() {
                    let stale = || control.version.load(Ordering::Acquire) != version;
                    let result = catch_unwind(AssertUnwindSafe(|| {
                        archive.load_until(area, limit, stale)
                    }))
                    .unwrap_or_else(|_| {
                        Err(io::Error::other(
                            "Tile reader panicked. Check the source and reload the archive.",
                        ))
                    });
                    let Some(reply) = result.transpose() else {
                        continue;
                    };
                    {
                        let mut slot = control.lock();
                        if stale() {
                            continue;
                        }
                        slot.ready = Some(reply);
                    }
                    wake();
                }
            })?;
        Ok(Self {
            layout,
            shared,
            worker: Some(worker),
            target: None,
            pending: false,
            limit,
        })
    }

    pub fn layout(&self) -> &TileMap2D {
        &self.layout
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn target(&self) -> Option<TileRect> {
        self.target
    }
    /// True until the current request has been consumed, including errors.
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// Request whole chunks covering this local cell region. Equivalent
    /// requests are free. Returns true only when a new read was scheduled.
    pub fn request(&mut self, area: TileRect) -> bool {
        let target = area.chunk_aligned();
        if self.target == Some(target) {
            return false;
        }
        self.target = Some(target);
        self.retry()
    }

    /// Request the same target again, e.g. after a recoverable I/O error.
    pub fn retry(&mut self) -> bool {
        if self.target.is_none() {
            return false;
        }
        self.pending = true;
        self.shared.replace(self.target, false);
        true
    }
    /// Discard both late completions and any unconsumed result.
    pub fn cancel(&mut self) {
        self.target = None;
        self.pending = false;
        self.shared.replace(None, false);
    }

    /// Consume a complete window or its error exactly once, without blocking
    /// on file access. None means the current request has no new result yet.
    pub fn poll(&mut self) -> io::Result<Option<TileWindow>> {
        if !self.pending {
            return Ok(None);
        }
        let ready = self.shared.lock().ready.take();
        if let Some(result) = ready {
            self.pending = false;
            return result.map(Some);
        }
        if self.worker.as_ref().is_none_or(JoinHandle::is_finished) {
            self.pending = false;
            return Err(io::Error::other("Tile loader stopped. Reopen the archive."));
        }
        Ok(None)
    }
}

impl Drop for TileStream {
    fn drop(&mut self) {
        self.shared.replace(None, true);
        if let Some(worker) = self.worker.take()
            && worker.thread().id() != thread::current().id()
        {
            let _ = worker.join();
        }
    }
}
