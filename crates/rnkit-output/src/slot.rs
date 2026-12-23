//! An answer that comes later, maybe from another thread. An asker that goes
//! away without one leaves nothing to wait for.
use std::{
    future::poll_fn,
    sync::{Arc, Mutex, MutexGuard},
    task::{Poll, Waker},
};

struct Inside<T> {
    answer: Option<Option<T>>,
    waker: Option<Waker>,
}
type Shared<T> = Arc<Mutex<Inside<T>>>;
fn lock<T>(shared: &Shared<T>) -> MutexGuard<'_, Inside<T>> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) struct Tell<T>(Shared<T>);
impl<T> Tell<T> {
    /// Only the first answer counts.
    pub fn tell(&self, answer: T) {
        self.put(Some(answer));
    }
    fn put(&self, answer: Option<T>) {
        let waker = {
            let mut inside = lock(&self.0);
            inside.answer.get_or_insert(answer);
            inside.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}
impl<T> Drop for Tell<T> {
    fn drop(&mut self) {
        self.put(None);
    }
}

pub(crate) fn slot<T>() -> (Tell<T>, impl Future<Output = Option<T>>) {
    let shared = Arc::new(Mutex::new(Inside {
        answer: None,
        waker: None,
    }));
    let there = shared.clone();
    let hear = poll_fn(move |context| {
        let mut inside = lock(&there);
        match inside.answer.take() {
            Some(answer) => Poll::Ready(answer),
            None => {
                inside.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    });
    (Tell(shared), hear)
}
