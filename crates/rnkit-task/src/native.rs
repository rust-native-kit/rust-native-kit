use super::{ComputeError, Worker, panic_message};
use std::{
    cell::RefCell,
    sync::{
        Arc, LazyLock, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    runtime::{Builder, EnterGuard, Handle, Runtime, RuntimeFlavor},
    sync::Semaphore,
};
enum Service {
    Owned(Runtime),
    Borrowed(Handle),
}
static SERVICE: OnceLock<Result<Service, String>> = OnceLock::new();

/// Supply an already running Tokio multithreaded runtime with time and I/O
/// enabled before the first task. The host remains responsible for shutdown.
pub fn install_runtime(handle: Handle) -> Result<(), ComputeError> {
    if handle.runtime_flavor() != RuntimeFlavor::MultiThread {
        return Err(ComputeError::Unavailable(
            "expected a multi-thread Tokio runtime".into(),
        ));
    }
    SERVICE
        .set(Ok(Service::Borrowed(handle)))
        .map_err(|_| ComputeError::Unavailable("runtime already selected".into()))
}
fn cpu_count() -> usize {
    std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}
pub(crate) fn handle() -> Result<&'static Handle, ComputeError> {
    match SERVICE.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(cpu_count().clamp(1, 2))
            .thread_name("rnkit-async")
            .enable_all()
            .build()
            .map(Service::Owned)
            .map_err(|e| e.to_string())
    }) {
        Ok(Service::Owned(rt)) => Ok(rt.handle()),
        Ok(Service::Borrowed(handle)) => Ok(handle),
        Err(error) => Err(ComputeError::Unavailable(error.clone())),
    }
}
pub(crate) fn enter() -> Result<EnterGuard<'static>, ComputeError> {
    Ok(handle()?.enter())
}

pub async fn sleep(duration: Duration) {
    let timer = {
        let _runtime = enter().expect("Tokio timer unavailable");
        tokio::time::sleep(duration)
    };
    timer.await
}

pub trait Work<I, O>: Send + 'static {
    fn run(self, input: I) -> O;
}
impl<I: 'static, O: 'static> Work<I, O> for Worker<I, O> {
    fn run(self, input: I) -> O {
        self.call(input)
    }
}
impl<I, O, F: FnOnce(I) -> O + Send + 'static> Work<I, O> for F {
    fn run(self, input: I) -> O {
        self(input)
    }
}

struct Pool {
    slots: Arc<Semaphore>,
    admission: Arc<Semaphore>,
}
impl Pool {
    fn new(capacity: usize, waiting: usize) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(capacity)),
            admission: Arc::new(Semaphore::new(capacity + waiting)),
        }
    }
    async fn run<I: Send + 'static, O: Send + 'static>(
        &self,
        work: impl Work<I, O>,
        input: I,
    ) -> Result<O, ComputeError> {
        let admitted = self
            .admission
            .clone()
            .try_acquire_owned()
            .map_err(|_| ComputeError::Busy)?;
        let permit = self
            .slots
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ComputeError::Cancelled)?;
        let stop = Arc::new(AtomicBool::new(false));
        let request = stop.clone();
        let job = handle()?.spawn_blocking(move || {
            // A dropped waiter cannot release the CPU slot of running work.
            let _limits = (admitted, permit);
            let _token = Token(CANCEL.replace(Some(request)));
            work.run(input)
        });
        let _cancel = Cancel {
            handle: job.abort_handle(),
            stop,
        };
        job.await.map_err(|e| match e.try_into_panic() {
            Ok(message) => ComputeError::Worker(panic_message(message)),
            Err(_) => ComputeError::Cancelled,
        })
    }
}
struct Cancel {
    handle: tokio::task::AbortHandle,
    stop: Arc<AtomicBool>,
}
impl Drop for Cancel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.handle.abort();
    }
}
thread_local! {static CANCEL:RefCell<Option<Arc<AtomicBool>>>=const{RefCell::new(None)};}
struct Token(Option<Arc<AtomicBool>>);
impl Drop for Token {
    fn drop(&mut self) {
        CANCEL.set(self.0.take());
    }
}

/// Poll between chunks of lengthy synchronous work to stop early on cancellation.
pub fn worker_cancelled() -> bool {
    CANCEL.with_borrow(|t| t.as_ref().is_some_and(|f| f.load(Ordering::Acquire)))
}
static POOL: LazyLock<Pool> =
    LazyLock::new(|| Pool::new(cpu_count().saturating_sub(1).clamp(1, 4), 64));

/// Run a calculation with a process-wide concurrency limit and bounded backlog.
/// Waiting is cancellable. Already running work keeps its permit until it exits.
pub async fn compute<I: Send + 'static, O: Send + 'static>(
    work: impl Work<I, O>,
    input: I,
) -> Result<O, ComputeError> {
    POOL.run(work, input).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::mpsc,
        task::{Context, Poll, Waker},
    };
    const TIMEOUT: Duration = Duration::from_secs(4);

    #[test]
    fn cancelling_a_running_calculation_does_not_release_its_permit() {
        let pool = Pool::new(1, 1);
        let mut cx = Context::from_waker(Waker::noop());
        let (started, active) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (cancelled, observed) = mpsc::channel();
        let mut first = Box::pin(pool.run(
            move |()| {
                started.send(()).unwrap();
                wait.recv_timeout(TIMEOUT).unwrap();
                cancelled.send(worker_cancelled()).unwrap();
            },
            (),
        ));
        assert!(first.as_mut().poll(&mut cx).is_pending());
        active.recv_timeout(TIMEOUT).unwrap();
        drop(first);

        let (second, other) = mpsc::channel();
        let mut next = Box::pin(pool.run(
            move |v| {
                second.send(()).unwrap();
                v
            },
            5,
        ));
        assert!(next.as_mut().poll(&mut cx).is_pending());
        assert_eq!(pool.slots.available_permits(), 0);
        assert_eq!(pool.admission.available_permits(), 0);
        let mut overflow = Box::pin(pool.run(|()| (), ()));
        assert_eq!(
            overflow.as_mut().poll(&mut cx),
            Poll::Ready(Err(ComputeError::Busy))
        );
        // A normal Tokio file operation does not contend for a compute permit.
        let rt = handle().unwrap();
        let bytes = rt.block_on(async {
            tokio::time::timeout(
                TIMEOUT,
                tokio::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")),
            )
            .await
            .unwrap()
            .unwrap()
        });
        assert!(!bytes.is_empty());
        assert!(other.try_recv().is_err());
        release.send(()).unwrap();
        assert!(observed.recv_timeout(TIMEOUT).unwrap());
        assert_eq!(rt.block_on(next), Ok(5));
        other.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(pool.slots.available_permits(), 1);
        assert_eq!(pool.admission.available_permits(), 2);
    }

    #[test]
    fn a_waiter_can_leave_before_submission_and_panics_release_capacity() {
        let pool = Pool::new(1, 0);
        let mut cx = Context::from_waker(Waker::noop());
        let busy = pool.slots.try_acquire().unwrap();
        let (tx, rx) = mpsc::channel();
        let mut f = Box::pin(pool.run(move |()| tx.send(()).unwrap(), ()));
        assert!(f.as_mut().poll(&mut cx).is_pending());
        drop(f);
        drop(busy);
        let rt = handle().unwrap();
        let error = rt
            .block_on(pool.run(|()| -> usize { panic!("library failure") }, ()))
            .unwrap_err();
        assert_eq!(error, ComputeError::Worker("library failure".into()));
        assert_eq!(rt.block_on(pool.run(|n: i32| n + 1, 5)), Ok(6));
        assert_eq!(rx.try_recv(), Err(mpsc::TryRecvError::Disconnected));
    }
}
