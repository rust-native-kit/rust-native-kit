//! Keep at most two idle threads for reopening a single game or a split view.
//! Android's emulator kept a 4 MiB native allocation per new render thread.
//! Worlds and assets are dropped between jobs. A worker can keep its graphics
//! device warm briefly to avoid repeating Vulkan adapter discovery on reopen.
pub(super) mod close;
use std::{
    cell::RefCell,
    sync::mpsc::{self, RecvTimeoutError, Sender},
    time::Duration,
};

#[cfg(target_os = "android")]
type Device = bevy::render::settings::RenderResources;
#[cfg(not(target_os = "android"))]
type Device = ();

type Task<T = Device> = Box<dyn FnOnce(&mut Option<T>) + Send>;
const MAX_IDLE: usize = 2;
const KEEP_WARM: Duration = Duration::from_secs(5);

fn run<T>(initial: Task<T>, rx: mpsc::Receiver<Task<T>>, keep: Duration) {
    let mut device = None;
    initial(&mut device);
    loop {
        let next = if device.is_some() {
            match rx.recv_timeout(keep) {
                Ok(task) => task,
                Err(RecvTimeoutError::Timeout) => {
                    device = None;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else if let Ok(task) = rx.recv() {
            task
        } else {
            return;
        };
        next(&mut device);
    }
}

thread_local! {
    static IDLE: RefCell<Vec<Sender<Task>>> = const { RefCell::new(Vec::new()) };
}

/// Returned explicitly from native cleanup, after posting the close event.
/// A worker can accept a new job while its previous app finishes shutting
/// down. The new app starts on that same thread after the old app drops.
pub(super) struct Worker(Sender<Task>);

impl Worker {
    pub(super) fn start(task: impl FnOnce(&mut Option<Device>) + Send + 'static) -> Self {
        let mut task: Task = Box::new(task);
        while let Some(worker) = IDLE.with_borrow_mut(Vec::pop) {
            match worker.send(task) {
                Ok(()) => return Self(worker),
                Err(err) => task = err.0,
            }
        }
        let (tx, rx) = mpsc::channel::<Task>();
        std::thread::Builder::new()
            .name("rnkit-game".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || run(task, rx, KEEP_WARM))
            .expect("create game thread");
        Self(tx)
    }

    pub(super) fn release(self) {
        IDLE.with_borrow_mut(|workers| {
            if workers.len() < MAX_IDLE {
                workers.push(self.0);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn two_concurrent_sessions_keep_separate_threads_and_can_reopen() {
        let (tx, rx) = mpsc::channel();
        let acquire = || {
            let ready = tx.clone();
            let worker = Worker::start(move |_| ready.send(thread::current().id()).unwrap());
            let id = rx.recv_timeout(Duration::from_secs(3)).unwrap();
            (worker, id)
        };
        let (a, first) = acquire();
        let (b, second) = acquire();
        assert_ne!(first, second);
        a.release();
        b.release();
        let (c, reopened) = acquire();
        let (d, both) = acquire();
        assert_eq!((reopened, both), (second, first));
        c.release();
        d.release();
    }

    #[test]
    fn shutdown_completes_before_next_session_starts() {
        let (tx, rx) = mpsc::channel();
        let (release, closing) = mpsc::channel();
        let ready = tx.clone();
        let first = Worker::start(move |_| {
            closing.recv_timeout(Duration::from_secs(3)).unwrap();
            ready.send(1).unwrap();
        });
        first.release();
        let second = Worker::start(move |_| tx.send(2).unwrap());
        release.send(()).unwrap();
        for i in [1, 2] {
            assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), i);
        }
        second.release();
    }

    #[test]
    fn rapid_reopen_reuses_device_then_idle_releases_it() {
        let (tx, rx) = mpsc::channel::<Task<Sender<()>>>();
        let (probe, released) = mpsc::channel::<()>();
        tx.send(Box::new(|cached| assert!(cached.is_some())))
            .unwrap();
        let worker = thread::spawn(move || {
            run(
                Box::new(move |cache| *cache = Some(probe)),
                rx,
                Duration::from_millis(25),
            );
        });
        assert_eq!(
            released.recv_timeout(Duration::from_secs(3)),
            Err(RecvTimeoutError::Disconnected)
        );
        tx.send(Box::new(|cached| assert!(cached.is_none())))
            .unwrap();
        drop(tx);
        worker.join().unwrap();
    }
}
