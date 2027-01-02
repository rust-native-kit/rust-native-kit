//! Waiting for a store, a server or a file without stopping the game.
use bevy::tasks::{ConditionalSend, futures::check_ready};
use std::future::Future;

/// An answer that comes later. Keep it in the game and look at it in every
/// update.
///
/// ```no_run
/// # use rnkit_game::Later;
/// # async fn best() -> i64 { 3 }
/// # let mut asked: Option<Later<i64>> = None;
/// // When the player opens the page:
/// asked = Some(Later::new(best()));
/// // In every update:
/// if let Some(score) = asked.as_mut().and_then(Later::take) {
///     println!("{score}");
/// }
/// ```
///
/// Dropping it stops the work. With the feature `net` the work may use sockets
/// and timers of Tokio, as HTTP and gRPC clients do.
#[must_use = "dropping it stops the work"]
pub struct Later<T>(Option<Work<T>>);

/// With `net` the thread of the connections does the work, as it has the
/// sockets and timers that the work may ask for.
#[cfg(all(feature = "net", not(target_family = "wasm")))]
type Work<T> = crate::net::Aside<T>;
#[cfg(not(all(feature = "net", not(target_family = "wasm"))))]
type Work<T> = bevy::tasks::Task<T>;

impl<T: Send + 'static> Later<T> {
    pub fn new(work: impl Future<Output = T> + ConditionalSend + 'static) -> Self {
        #[cfg(all(feature = "net", not(target_family = "wasm")))]
        let work = crate::net::Aside::new(work);
        #[cfg(not(all(feature = "net", not(target_family = "wasm"))))]
        let work = bevy::tasks::IoTaskPool::get_or_init(Default::default).spawn(work);
        Self(Some(work))
    }
    /// The answer, one time. Never waits.
    pub fn take(&mut self) -> Option<T> {
        let answer = check_ready(self.0.as_mut()?)?;
        self.0 = None;
        Some(answer)
    }
    pub fn is_waiting(&self) -> bool {
        self.0.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn an_answer_comes_once() {
        let mut later = Later::new(async { 7 });
        let start = Instant::now();
        let answer = loop {
            if let Some(answer) = later.take() {
                break answer;
            }
            assert!(start.elapsed() < Duration::from_secs(5), "no answer");
            std::thread::yield_now();
        };
        assert_eq!(answer, 7);
        assert!(!later.is_waiting() && later.take().is_none());
    }
    #[test]
    fn nothing_comes_from_work_that_waits() {
        let mut later = Later::new(std::future::pending::<()>());
        assert!(later.take().is_none() && later.is_waiting());
    }
}
