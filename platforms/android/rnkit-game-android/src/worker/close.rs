//! One stop message per native mount. A late close joins the existing
//! teardown even if its first stop message has already been dequeued.
use std::sync::Mutex;

enum State<T> {
    Open,
    Closing(Vec<T>),
    Finished,
}

pub(crate) struct Close<T>(Mutex<State<T>>);

impl<T> Default for Close<T> {
    fn default() -> Self {
        Self(Mutex::new(State::Open))
    }
}

impl<T> Close<T> {
    pub(crate) fn is_open(&self) -> bool {
        matches!(
            *self.0.lock().unwrap_or_else(|e| e.into_inner()),
            State::Open
        )
    }

    /// Returns only callbacks that can run immediately. Neither sending
    /// the stop signal nor notifying the owner holds the state lock.
    pub(crate) fn request(&self, waiter: Option<T>, send: impl FnOnce() -> bool) -> Vec<T> {
        {
            let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
            match &mut *state {
                State::Open => *state = State::Closing(waiter.into_iter().collect()),
                State::Closing(pending) => {
                    pending.extend(waiter);
                    return Vec::new();
                }
                State::Finished => return waiter.into_iter().collect(),
            }
        }
        if send() { Vec::new() } else { self.finish() }
    }

    pub(crate) fn finish(&self) -> Vec<T> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match std::mem::replace(&mut *state, State::Finished) {
            State::Closing(pending) => pending,
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{Arc, Barrier},
        thread,
    };

    #[test]
    fn repeated_and_implicit_close_share_one_shutdown() {
        let close = Close::default();
        assert!(close.is_open());
        assert!(close.request(Some(1), || true).is_empty());
        assert!(!close.is_open());
        for n in 2..=512 {
            assert!(
                close
                    .request(Some(n), || panic!("repeated stop"))
                    .is_empty()
            );
        }
        assert!(
            close
                .request(None, || panic!("unmount repeated stop"))
                .is_empty()
        );
        assert_eq!(close.finish(), (1..=512).collect::<Vec<_>>());
        assert!(close.finish().is_empty());
        assert_eq!(close.request(Some(513), || panic!("late stop")), [513]);
        assert!(!close.is_open());
    }

    #[test]
    fn a_worker_that_exited_before_stop_cannot_strand_a_waiter() {
        let close = Close::default();
        assert_eq!(close.request(Some(5), || false), [5]);
        assert_eq!(close.request(Some(6), || panic!()), [6]);
        assert!(close.finish().is_empty());
    }

    #[test]
    fn racing_completion_delivers_every_waiter_exactly_once() {
        let close = Arc::new(Close::default());
        let gate = Arc::new(Barrier::new(2));
        assert!(close.request(None, || true).is_empty());
        let worker = {
            let close = close.clone();
            let gate = gate.clone();
            thread::spawn(move || {
                gate.wait();
                close.finish()
            })
        };
        gate.wait();
        let mut delivered = Vec::new();
        for n in 0..2048 {
            delivered.extend(close.request(Some(n), || panic!("stop sent twice")));
        }
        delivered.extend(worker.join().unwrap());
        delivered.sort_unstable();
        assert_eq!(delivered, (0..2048).collect::<Vec<_>>());
        assert!(close.finish().is_empty());
    }
}
