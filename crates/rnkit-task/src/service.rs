//! Process-lifetime, lazily opened native services.
use crate::{ComputeError, native::handle};
use std::sync::OnceLock;
use tokio::sync::Mutex;

/// Open a native database or SDK on the first call. All windows and
/// replacement screens share the same service. Failed opens can be retried.
/// Keep account-specific state inside the service and reset it at sign-out.
pub struct Service<T, E> {
    value: OnceLock<T>,
    opening: Mutex<()>,
    open: fn() -> Result<T, E>,
    on_error: fn(ComputeError) -> E,
}
impl<T: Send + Sync + 'static, E: Send + 'static> Service<T, E> {
    pub const fn new(open: fn() -> Result<T, E>) -> Self
    where
        E: From<ComputeError>,
    {
        Self::with_error(open, E::from)
    }

    /// Use this when the result is shared with a library that has no RNKit dependency.
    pub const fn with_error(open: fn() -> Result<T, E>, on_error: fn(ComputeError) -> E) -> Self {
        Self {
            value: OnceLock::new(),
            opening: Mutex::const_new(()),
            open,
            on_error,
        }
    }

    /// Initialization may block on disk or an OS key store. It always
    /// finishes on a blocking worker, even if its first caller disappears.
    pub async fn get(&'static self) -> Result<&'static T, E> {
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        // Contending windows wait asynchronously. Only the initializer
        // needs a blocking worker. It keeps the guard even if the caller exits.
        let opening = self.opening.lock().await;
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        handle()
            .map_err(self.on_error)?
            .spawn_blocking(move || {
                let _guard = opening;
                let value = (self.open)()?;
                Ok(self.value.get_or_init(|| value))
            })
            .await
            .map_err(join_error)
            .map_err(self.on_error)?
    }

    /// Run the entire operation on the async runtime, including synchronous
    /// work before the first await. Dropping the waiter aborts the operation
    /// at the next yield point. Already committed writes cannot be undone.
    pub async fn run<R, F>(
        &'static self,
        run: impl FnOnce(&'static T) -> F + Send + 'static,
    ) -> Result<R, E>
    where
        F: Future<Output = Result<R, E>> + Send + 'static,
        R: Send + 'static,
    {
        let service = self.get().await?;
        let job = handle()
            .map_err(self.on_error)?
            .spawn(async move { run(service).await });
        struct Cancel(tokio::task::AbortHandle);
        impl Drop for Cancel {
            fn drop(&mut self) {
                self.0.abort();
            }
        }
        let _cancel = Cancel(job.abort_handle());
        job.await.map_err(join_error).map_err(self.on_error)?
    }
}
fn join_error(error: tokio::task::JoinError) -> ComputeError {
    if error.is_cancelled() {
        ComputeError::Cancelled
    } else {
        ComputeError::Worker("native service panicked".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn dropping_a_waiter_cancels_its_operation_and_keeps_the_service() {
        use std::time::Duration;
        use tokio::sync::oneshot;
        static SERVICE: Service<u32, ComputeError> = Service::new(|| Ok(7));
        handle().unwrap().block_on(async {
            let (ready, started) = oneshot::channel();
            let (guard, stopped) = oneshot::channel::<()>();
            let task = tokio::spawn(SERVICE.run(move |value| async move {
                let _guard = guard;
                ready.send(*value).unwrap();
                std::future::pending::<Result<(), ComputeError>>().await
            }));
            let timeout = Duration::from_secs(5);
            assert_eq!(
                tokio::time::timeout(timeout, started)
                    .await
                    .unwrap()
                    .unwrap(),
                7
            );
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            assert!(
                tokio::time::timeout(timeout, stopped)
                    .await
                    .unwrap()
                    .is_err()
            );
            assert_eq!(*SERVICE.get().await.unwrap(), 7);
        });
    }

    #[test]
    fn opens_once_off_ui_retries_failures_and_preserves_identity() {
        static OPENED: AtomicUsize = AtomicUsize::new(0);
        static SERVICE: Service<AtomicUsize, ComputeError> = Service::new(|| {
            if OPENED.fetch_add(1, Ordering::SeqCst) == 0 {
                return Err(ComputeError::Busy);
            }
            Ok(AtomicUsize::new(0))
        });
        let main = std::thread::current().id();
        handle().unwrap().block_on(async {
            assert_eq!(SERVICE.get().await.unwrap_err(), ComputeError::Busy);
            let mut pending = vec![];
            for _ in 0..32 {
                pending.push(tokio::spawn(SERVICE.run(move |counter| async move {
                    assert_ne!(std::thread::current().id(), main);
                    counter.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })));
            }
            for job in pending {
                job.await.unwrap().unwrap();
            }
            assert_eq!(SERVICE.get().await.unwrap().load(Ordering::SeqCst), 32);
            assert_eq!(OPENED.load(Ordering::SeqCst), 2);
        });
    }
}
