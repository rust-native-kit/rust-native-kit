//! A development guest runs inside the app that is already open. It has one
//! thread and no clock: the host keeps the time, and work that would go to
//! another thread runs at once.
use crate::{ComputeError, Worker};
use rnkit_platform::device::{Request, request};
use std::{
    cell::RefCell,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};

#[derive(Default)]
struct Bell {
    rung: bool,
    waker: Option<Waker>,
}
struct Wait(Rc<RefCell<Bell>>);
impl Future for Wait {
    type Output = ();
    fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<()> {
        let mut bell = self.0.borrow_mut();
        if bell.rung {
            Poll::Ready(())
        } else {
            bell.waker = Some(ctx.waker().clone());
            Poll::Pending
        }
    }
}

pub async fn sleep(duration: Duration) {
    let mut ms = duration.as_millis();
    if !duration.subsec_nanos().is_multiple_of(1_000_000) {
        ms += 1
    }
    let bell = Rc::new(RefCell::new(Bell::default()));
    let ring = bell.clone();
    request(
        Request::Wait(u32::try_from(ms).unwrap_or(u32::MAX)),
        move |_| {
            let waker = {
                let mut bell = ring.borrow_mut();
                bell.rung = true;
                bell.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake()
            }
        },
    );
    Wait(bell).await
}

/// Nothing cancels work that has run already.
pub fn worker_cancelled() -> bool {
    false
}

pub trait Work<I, O>: 'static {
    fn run(self, input: I) -> O;
}
impl<I: 'static, O: 'static> Work<I, O> for Worker<I, O> {
    fn run(self, input: I) -> O {
        self.call(input)
    }
}
impl<I, O, F: FnOnce(I) -> O + 'static> Work<I, O> for F {
    fn run(self, input: I) -> O {
        self(input)
    }
}

/// Runs at once on the one thread of the guest. The finished app gives the
/// same work to another thread.
pub async fn compute<I: 'static, O: 'static>(
    work: impl Work<I, O>,
    input: I,
) -> Result<O, ComputeError> {
    Ok(work.run(input))
}
