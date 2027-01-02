//! One in-flight write and one replaceable pending document per editor.
//! Disk IO does not run under the queue lock. Closing joins the worker.
use anyhow::{Result, anyhow};
use rnkit_game::{save::FileGuard, scene::SceneDocument};
use std::{
    path::Path,
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
};

#[derive(Default)]
struct Mailbox {
    next: Option<SceneDocument>,
    active: bool,
    stopping: bool,
    failure: Option<String>,
}
type Queue = Arc<(Mutex<Mailbox>, Condvar)>;

pub struct Recovery {
    queue: Queue,
    handle: Option<JoinHandle<()>>,
}
impl Recovery {
    pub fn open(path: &Path) -> Result<Self> {
        let path = path.to_owned();
        // Only one editor writes a shared draft. Another editor remains
        // usable and will report the recovery conflict to its owner.
        let lease = FileGuard::try_acquire(path.with_extension("editing"))?;
        let queue = Queue::default();
        let worker = queue.clone();
        let handle = thread::Builder::new()
            .name("rnkit-scene-draft".into())
            .spawn(move || {
                let _lease = lease;
                loop {
                    let next = {
                        let pending = worker.0.lock().unwrap_or_else(|e| e.into_inner());
                        let mut pending = worker
                            .1
                            .wait_while(pending, |p| p.next.is_none() && !p.stopping)
                            .unwrap_or_else(|e| e.into_inner());
                        let Some(next) = pending.next.take() else {
                            break;
                        };
                        pending.active = true;
                        next
                    };
                    let result = std::panic::catch_unwind(|| next.save(&path))
                        .map_err(|_| String::from("Draft writer panicked"))
                        .and_then(|r| r.map_err(|e| e.to_string()));
                    let mut state = worker.0.lock().unwrap_or_else(|e| e.into_inner());
                    state.active = false;
                    state.failure = result.err();
                    worker.1.notify_all();
                }
            })?;
        Ok(Self {
            queue,
            handle: Some(handle),
        })
    }
    pub fn submit(&self, doc: &SceneDocument) {
        let next = doc.clone();
        let previous = self
            .queue
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .next
            .replace(next);
        self.queue.1.notify_all();
        drop(previous);
    }
    pub fn flush(&self) -> Result<()> {
        let state = self.queue.0.lock().unwrap_or_else(|e| e.into_inner());
        let state = self
            .queue
            .1
            .wait_while(state, |s| s.active || s.next.is_some())
            .unwrap_or_else(|e| e.into_inner());
        if let Some(message) = &state.failure {
            return Err(anyhow!(message.clone()));
        }
        Ok(())
    }
}
impl Drop for Recovery {
    fn drop(&mut self) {
        self.queue
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .stopping = true;
        self.queue.1.notify_all();
        if let Some(handle) = self.handle.take()
            && handle.join().is_err()
        {
            eprintln!("Scene recovery worker failed");
            return;
        }
        if let Err(e) = self.flush() {
            eprintln!("Scene recovery write failed ({e})");
        }
    }
}
