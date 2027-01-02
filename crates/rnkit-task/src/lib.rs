//! Local futures follow their screen. Only independent values cross to workers.
//! On every wake the UI thread polls a future in its original scope.
mod callback;
mod native_event;
pub use native_event::NativeEvent;
pub mod calls;
mod queue;
mod resource;
pub use queue::{TaskQueue, task_queue};
#[cfg(not(target_family = "wasm"))]
mod service;
pub use callback::{Callback, callback};
pub use resource::{AsyncAction, AsyncState, Resource, async_action, resource};
use rnkit_dispatch::Subscription;
use rnkit_lifecycle::{Updater, updater};
#[cfg(not(target_family = "wasm"))]
pub use service::Service;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    future::Future,
    pin::Pin,
    rc::{Rc, Weak},
    task::{Context, Poll},
};
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod native;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use native::{compute, install_runtime, sleep, worker_cancelled};
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
mod browser;
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
pub use browser::{compute, process, sleep, worker_cancelled};
#[cfg(all(target_arch = "wasm32", target_os = "unknown", rnkit_vm_guest))]
mod guest;
#[cfg(all(target_arch = "wasm32", target_os = "unknown", rnkit_vm_guest))]
pub use guest::{compute, sleep, worker_cancelled};

/// Pure work with an explicit name for a browser worker export.
pub struct Worker<I, O> {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
    name: &'static str,
    run: fn(I) -> O,
}
impl<I, O> Copy for Worker<I, O> {}
impl<I, O> Clone for Worker<I, O> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<I, O> Worker<I, O> {
    #[doc(hidden)]
    pub const fn named(_name: &'static str, run: fn(I) -> O) -> Self {
        Self {
            #[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
            name: _name,
            run,
        }
    }
    /// Call directly, e.g. from unit tests of the pure function.
    pub fn call(&self, input: I) -> O {
        (self.run)(input)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComputeError {
    /// Both the active work and the bounded waiting list are full.
    Busy,
    Cancelled,
    Unavailable(String),
    Data(String),
    Worker(String),
}
impl fmt::Display for ComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("compute queue is full"),
            Self::Cancelled => f.write_str("compute cancelled"),
            Self::Unavailable(s) => write!(f, "compute unavailable: {s}"),
            Self::Data(s) => write!(f, "worker data: {s}"),
            Self::Worker(s) => write!(f, "worker failed: {s}"),
        }
    }
}
impl std::error::Error for ComputeError {}
impl From<ComputeError> for String {
    fn from(error: ComputeError) -> Self {
        error.to_string()
    }
}

#[diagnostic::on_unimplemented(
    message = "a task ends with `()` or a `Result<(), E>`, and this one gives `{Self}`",
    label = "this task gives `{Self}`",
    note = "put `;` after the last value. A task that repeats for as long as its screen is there needs a `loop` that could end, such as `while running.get() {{ … }}`"
)]
pub trait TaskOutput {
    fn into_result(self) -> Result<(), String>;
}
impl TaskOutput for () {
    fn into_result(self) -> Result<(), String> {
        Ok(())
    }
}
impl<E: fmt::Display> TaskOutput for Result<(), E> {
    fn into_result(self) -> Result<(), String> {
        self.map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskStatus {
    #[default]
    Pending,
    Completed,
    Cancelled,
    Failed,
}

type Report = Box<dyn FnOnce(&str)>;
type LocalFuture = Pin<Box<dyn Future<Output = Result<(), String>>>>;
#[derive(Default)]
struct Status {
    value: Cell<TaskStatus>,
    error: RefCell<Option<String>>,
    report: RefCell<Option<Report>>,
}

/// A handle does not own the future. A fire-and-forget task lives until it
/// completes, is cancelled or its screen or component is removed.
#[derive(Clone)]
pub struct Task {
    job: Weak<Job>,
    status: Rc<Status>,
}
impl Task {
    pub fn is_finished(&self) -> bool {
        self.status() != TaskStatus::Pending
    }
    pub fn status(&self) -> TaskStatus {
        self.status.value.get()
    }
    pub fn error(&self) -> Option<String> {
        self.status.error.borrow().clone()
    }
    pub fn cancel(&self) -> bool {
        let Some(job) = self.job.upgrade() else {
            return false;
        };
        if self.is_finished() {
            return false;
        }
        self.status.value.set(TaskStatus::Cancelled);
        job.detach();
        true
    }
    /// Receive an error on this thread while the owner is alive.
    pub fn on_error(self, report: impl FnOnce(&str) + 'static) -> Self {
        if !self.is_finished() {
            self.status.report.replace(Some(Box::new(report)));
        } else if let Some(message) = self.error() {
            report(&message);
        }
        self
    }
}

#[derive(Default)]
struct Jobs {
    next: Cell<u64>,
    live: RefCell<HashMap<u64, Rc<Job>>>,
}
struct Job {
    id: u64,
    owner: Updater,
    jobs: Weak<Jobs>,
    state: Rc<Status>,
    poller: Subscription,
    future: RefCell<Option<LocalFuture>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        if self.state.value.get() == TaskStatus::Pending {
            self.state.value.set(TaskStatus::Cancelled);
        }
        self.state.report.take();
    }
}
impl Job {
    fn detach(&self) {
        if let Some(jobs) = self.jobs.upgrade() {
            let removed = jobs.live.borrow_mut().remove(&self.id);
            drop(removed);
        }
    }

    fn poll(&self) {
        if self.state.value.get() != TaskStatus::Pending {
            return;
        }
        let Some(mut future) = self.future.take() else {
            return;
        };
        let waker = self.poller.waker();
        let mut ctx = Context::from_waker(&waker);
        self.owner.enter(|| {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
                let _entered = match native::enter() {
                    Ok(entered) => entered,
                    Err(e) => return Poll::Ready(Err(e.to_string())),
                };
                future.as_mut().poll(&mut ctx)
            }))
            .unwrap_or_else(|panic| Poll::Ready(Err(panic_message(panic))));
            if self.state.value.get() != TaskStatus::Pending || !self.owner.is_alive() {
                return;
            }
            match result {
                Poll::Pending => {
                    self.future.replace(Some(future));
                }
                Poll::Ready(result) => {
                    self.detach();
                    match result {
                        Ok(()) => self.state.value.set(TaskStatus::Completed),
                        Err(error) => {
                            self.state.value.set(TaskStatus::Failed);
                            self.state.error.replace(Some(error.clone()));
                            if let Some(report) = self.state.report.take() {
                                report(&error)
                            } else {
                                eprintln!("rnkit task failed: {error}")
                            }
                        }
                    }
                }
            }
        });
        if let Some(window) = self.owner.window() {
            rnkit_dispatch::invalidate(window)
        }
    }
}
fn panic_message(panic: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = panic.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = panic.downcast_ref::<&str>() {
        s.to_string()
    } else {
        "task panicked".into()
    }
}

/// Schedule a local future. Synchronous sections run on the UI thread.
/// Use `compute` for expensive work. The first poll follows the current event.
#[track_caller]
pub fn task<F: Future<Output: TaskOutput> + 'static>(future: F) -> Task {
    spawn(updater(), future)
}
fn spawn<F: Future<Output: TaskOutput> + 'static>(owner: Updater, future: F) -> Task {
    let status = Rc::<Status>::default();
    let Some(jobs) = owner.resource::<Jobs>() else {
        status.value.set(TaskStatus::Cancelled);
        return Task {
            job: Weak::new(),
            status,
        };
    };
    let id = jobs.next.get().checked_add(1).expect("task id overflow");
    jobs.next.set(id);
    let job = Rc::new_cyclic(|this: &Weak<Job>| {
        let weak = this.clone();
        Job {
            id,
            owner,
            jobs: Rc::downgrade(&jobs),
            state: status.clone(),
            poller: Subscription::new(move || {
                if let Some(job) = weak.upgrade() {
                    job.poll()
                }
            }),
            future: RefCell::new(Some(Box::pin(async move { future.await.into_result() }))),
        }
    });
    let task = Task {
        job: Rc::downgrade(&job),
        status,
    };
    let waker = job.poller.waker();
    jobs.live.borrow_mut().insert(id, job);
    waker.wake();
    task
}

/// For a single replaceable request, such as a search or preview.
#[derive(Clone)]
pub struct Latest {
    owner: Updater,
    current: Rc<RefCell<Option<Task>>>,
}
#[track_caller]
pub fn latest() -> Latest {
    Latest {
        owner: updater(),
        current: Rc::default(),
    }
}
impl Latest {
    pub fn cancel(&self) -> bool {
        self.current.take().is_some_and(|job| job.cancel())
    }
    pub fn run<F: Future<Output: TaskOutput> + 'static>(&self, future: F) -> Task {
        self.cancel();
        let next = spawn(self.owner.clone(), future);
        self.current.replace(Some(next.clone()));
        next
    }
}
