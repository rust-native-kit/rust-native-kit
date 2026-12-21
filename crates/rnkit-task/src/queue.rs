//! Ordered work owned by the screen that created the queue.
use crate::{LocalFuture, TaskOutput, spawn};
use rnkit_lifecycle::{Updater, updater};
use rnkit_reactive::{State, transient_state, untracked};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

struct Pending {
    owner: Updater,
    jobs: RefCell<VecDeque<LocalFuture>>,
    active: RefCell<Option<crate::Task>>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(active) = self.active.get_mut().take() {
            active.cancel();
        }
    }
}

/// A copyable handle. Create it at the root to finish saves after a sheet
/// closes. Dropping the root cancels running and waiting work together.
#[derive(Clone, Copy)]
pub struct TaskQueue {
    pending: State<Rc<Pending>>,
    busy: State<bool>,
    revision: State<u64>,
    error: State<Option<String>>,
}

/// Create one FIFO in the current screen or component.
#[track_caller]
pub fn task_queue() -> TaskQueue {
    TaskQueue {
        pending: transient_state(|| {
            Rc::new(Pending {
                owner: updater(),
                jobs: RefCell::default(),
                active: RefCell::default(),
            })
        }),
        busy: transient_state(|| false),
        revision: transient_state(|| 0),
        error: transient_state(|| None),
    }
}
impl Default for TaskQueue {
    fn default() -> Self {
        task_queue()
    }
}

impl TaskQueue {
    fn live(self) -> Option<Rc<Pending>> {
        untracked(|| self.pending.try_with(Rc::clone)).filter(|p| p.owner.is_alive())
    }
    /// Queue a future once, returning false when the owner has already gone.
    pub fn push(self, future: impl Future<Output: TaskOutput> + 'static) -> bool {
        let Some(pending) = self.live() else {
            return false;
        };
        pending
            .jobs
            .borrow_mut()
            .push_back(Box::pin(async move { future.await.into_result() }));
        self.revision.update(|v| *v = v.wrapping_add(1));
        if !untracked(|| self.is_pending()) {
            self.busy.set(true);
            self.next();
        }
        true
    }
    /// Discard work that has not started yet. A running write is allowed to finish.
    pub fn clear(self) {
        if let Some(pending) = self.live() {
            let jobs = pending.jobs.take();
            self.revision.update(|v| *v = v.wrapping_add(1));
            drop(jobs);
        }
    }
    pub fn is_pending(self) -> bool {
        self.busy.try_with(|busy| *busy).unwrap_or(false)
    }
    /// Capture before a read. If this changes while waiting, a newer
    /// operation has been scheduled and the read may be stale.
    pub fn revision(self) -> u64 {
        self.revision.get()
    }
    /// The last unhandled task failure. Later jobs are still processed.
    pub fn error(self) -> Option<String> {
        self.error.get()
    }
    fn next(self) {
        let Some(pending) = self.live() else { return };
        let job = pending.jobs.borrow_mut().pop_front();
        let Some(job) = job else {
            self.busy.set(false);
            return;
        };
        let active = spawn(pending.owner.clone(), async move {
            job.await?;
            self.next();
            Ok::<(), String>(())
        })
        .on_error(move |error| {
            if self.live().is_some() {
                self.error.set(Some(error.to_owned()));
                self.next();
            }
        });
        pending.active.replace(Some(active));
    }
}
