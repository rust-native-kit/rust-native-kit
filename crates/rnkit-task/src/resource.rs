//! Scoped asynchronous results. Future construction and polling happen on
//! the UI executor. Neither requires Send. Only compute inputs cross threads.
use super::{Task, spawn};
use rnkit_lifecycle::{Updater, effect, updater};
use rnkit_reactive::{State, memo, transient_state, untracked};
use std::{
    cell::{Cell, RefCell},
    future::Future,
    rc::Rc,
};

/// The last outcome of a resource or user action. `Failed` preserves the
/// loader's own error type. `Interrupted` is reserved for task failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsyncState<T, E> {
    Idle,
    Pending,
    Ready(T),
    Failed(E),
    Interrupted(String),
}

struct Runner<I> {
    owner: Updater,
    ticket: Rc<Cell<u64>>,
    task: RefCell<Option<Task>>,
    start: Box<dyn Fn(I, u64) -> Task>,
}

impl<I> Runner<I> {
    fn replace(&self) -> u64 {
        let n = self
            .ticket
            .get()
            .checked_add(1)
            .expect("request sequence exhausted");
        self.ticket.set(n);
        // A future can run user Drop code. Invalidate first and never hold
        // the slot borrow over cancellation or over a user's destructor.
        let previous = self.task.take();
        if let Some(task) = previous {
            task.cancel();
        }
        n
    }
}

/// An explicit operation. `run` ignores duplicate input while pending.
/// `restart` cancels and supersedes the previous operation. Cancellation
/// cannot undo a write that already reached a remote service.
pub struct AsyncAction<I, T, E> {
    runner: State<Rc<Runner<I>>>,
    result: State<AsyncState<T, E>>,
}
impl<I, T, E> Copy for AsyncAction<I, T, E> {}
impl<I, T, E> Clone for AsyncAction<I, T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<I: 'static, T: 'static, E: 'static> AsyncAction<I, T, E> {
    fn live(self) -> Option<Rc<Runner<I>>> {
        untracked(|| self.runner.try_with(Rc::clone)).filter(|runner| runner.owner.is_alive())
    }
    fn begin(self, input: I, replace: bool) -> bool {
        let Some(runner) = self.live() else {
            return false;
        };
        let busy = untracked(|| self.is_pending());
        if !replace && busy {
            return false;
        }
        let n = runner.replace();
        if runner.ticket.get() != n || !runner.owner.is_alive() {
            return false;
        }
        if !busy {
            self.result.set(AsyncState::Pending);
        }
        if runner.ticket.get() != n || !runner.owner.is_alive() {
            return false;
        }
        let next = (runner.start)(input, n);
        if runner.ticket.get() != n || !runner.owner.is_alive() {
            next.cancel();
            return false;
        }
        runner.task.replace(Some(next));
        true
    }

    /// False if the owner has gone away or another run is pending.
    pub fn run(self, input: I) -> bool {
        self.begin(input, false)
    }

    /// Replace pending work. Only the last result may update the state.
    pub fn restart(self, input: I) -> bool {
        self.begin(input, true)
    }

    /// Stop pending work and return to Idle. A finished result is left alone.
    pub fn cancel(self) -> bool {
        let Some(runner) = self.live() else {
            return false;
        };
        if !untracked(|| self.is_pending()) {
            return false;
        }
        self.clear_result(runner)
    }

    /// Return to Idle after a completed result or a pending request. A late
    /// completion cannot overwrite a new run. Returns false after unmount.
    pub fn reset(self) -> bool {
        self.live().is_some_and(|runner| self.clear_result(runner))
    }

    fn clear_result(self, runner: Rc<Runner<I>>) -> bool {
        let n = runner.replace();
        if runner.ticket.get() == n && runner.owner.is_alive() {
            self.result.set(AsyncState::Idle);
        }
        true
    }

    pub fn is_pending(self) -> bool {
        self.with(|state| matches!(state, AsyncState::Pending))
    }
    pub fn is_alive(self) -> bool {
        self.result.is_alive()
    }
    pub fn with<R>(self, read: impl FnOnce(&AsyncState<T, E>) -> R) -> R {
        self.result.with(read)
    }
    pub fn get(self) -> AsyncState<T, E>
    where
        T: Clone,
        E: Clone,
    {
        self.result.get()
    }
}

#[track_caller]
fn action<I, T, E, F>(
    initial: AsyncState<T, E>,
    load: impl Fn(I) -> F + 'static,
) -> AsyncAction<I, T, E>
where
    I: 'static,
    T: 'static,
    E: 'static,
    F: Future<Output = Result<T, E>> + 'static,
{
    let owner = updater();
    let result = transient_state(|| initial);
    let ticket = Rc::new(Cell::new(0_u64));
    let runner = transient_state(|| {
        let seq = ticket.clone();
        let scope = owner.clone();
        let load = Rc::new(load);
        let start = Box::new(move |input, n| {
            let loader = load.clone();
            let seq = seq.clone();
            let guard = seq.clone();
            spawn(scope.clone(), async move {
                let out = loader(input).await;
                if seq.get() == n {
                    let next = match out {
                        Ok(data) => AsyncState::Ready(data),
                        Err(error) => AsyncState::Failed(error),
                    };
                    let _ = result.try_set(next);
                }
            })
            .on_error(move |error| {
                if guard.get() == n {
                    let _ = result.try_set(AsyncState::Interrupted(error.to_owned()));
                }
            })
        });
        Rc::new(Runner {
            owner,
            ticket,
            start,
            task: RefCell::default(),
        })
    });
    AsyncAction { runner, result }
}

/// Create a reusable action that starts on an event, such as saving a form.
/// Multiple operations that must all finish independently can use `task`.
#[track_caller]
pub fn async_action<I, T, E, F>(load: impl Fn(I) -> F + 'static) -> AsyncAction<I, T, E>
where
    I: 'static,
    T: 'static,
    E: 'static,
    F: Future<Output = Result<T, E>> + 'static,
{
    action(AsyncState::Idle, load)
}

/// A read tied to a reactive key. Only the current key can publish a result.
pub struct Resource<K, T, E> {
    action: AsyncAction<K, T, E>,
    version: State<u64>,
}
impl<K, T, E> Copy for Resource<K, T, E> {}
impl<K, T, E> Clone for Resource<K, T, E> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: 'static, T: 'static, E: 'static> Resource<K, T, E> {
    /// Request the current key again. Requests in one event are coalesced.
    pub fn reload(self) {
        if self.is_alive() {
            self.version.update(|v| *v = v.wrapping_add(1));
        }
    }
    pub fn cancel(self) -> bool {
        self.action.cancel()
    }
    pub fn is_pending(self) -> bool {
        self.action.is_pending()
    }
    pub fn is_alive(self) -> bool {
        self.action.is_alive()
    }
    pub fn with<R>(self, read: impl FnOnce(&AsyncState<T, E>) -> R) -> R {
        self.action.with(read)
    }
    pub fn get(self) -> AsyncState<T, E>
    where
        T: Clone,
        E: Clone,
    {
        self.action.get()
    }
}

/// Observe a key and start the loader once after mounting and again when
/// that key changes. Equal keys share the last result. Use `reload` for
/// an explicit retry. Only reads in the key function trigger a new request.
#[track_caller]
pub fn resource<K, T, E, F>(
    key: impl Fn() -> K + 'static,
    load: impl Fn(K) -> F + 'static,
) -> Resource<K, T, E>
where
    K: PartialEq + Clone + 'static,
    T: 'static,
    E: 'static,
    F: Future<Output = Result<T, E>> + 'static,
{
    let selected = memo(key);
    let action = action(AsyncState::Pending, load);
    let version = transient_state(|| 0u64);
    effect(move || {
        version.get();
        action.restart(selected.get());
    });
    Resource { action, version }
}
