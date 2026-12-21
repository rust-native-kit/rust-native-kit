//! A way for an `#[api]` function to tell a screen that something happened:
//! once or as often as it likes, and from any thread.
//!
//! A screen makes a [`Callback`] and hands it to the function. In a finished
//! app the two share one queue. While the screens run in the interpreter the
//! callback crosses as a number, and each value travels to it as bytes.
use crate::calls::Wire;
use rnkit_dispatch::Subscription;
use rnkit_lifecycle::updater;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    any::Any,
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::Waker,
};

enum Way<T> {
    /// To a receiver of this program.
    Here(Mutex<VecDeque<T>>),
    /// To a receiver in the interpreter, from the app that runs it.
    #[cfg(not(rnkit_vm_guest))]
    Across {
        encode: fn(&T) -> Result<Vec<u8>, String>,
        waiting: Mutex<VecDeque<Vec<u8>>>,
    },
}
impl<T> Way<T> {
    fn here(&self) -> Option<&Mutex<VecDeque<T>>> {
        match self {
            Self::Here(waiting) => Some(waiting),
            #[cfg(not(rnkit_vm_guest))]
            Self::Across { .. } => None,
        }
    }
}
struct Inner<T> {
    way: Way<T>,
    /// Wakes the UI thread, which hands the values on.
    wake: Waker,
    closed: AtomicBool,
    #[cfg(not(target_family = "wasm"))]
    feeds: Mutex<Vec<tokio::task::AbortHandle>>,
    /// In the interpreter: the number that the app answers under.
    listener: u64,
}
impl<T> Inner<T> {
    fn close(&self) {
        self.closed.store(true, Ordering::Release);
        #[cfg(not(target_family = "wasm"))]
        {
            let feeds = std::mem::take(&mut *self.feeds.lock().unwrap_or_else(|e| e.into_inner()));
            for feed in feeds {
                feed.abort();
            }
        }
    }
}

#[cfg(not(target_family = "wasm"))]
impl<T: Send + 'static> Callback<T> {
    /// Deliver each event from a native stream, stopping when the owner
    /// disappears. The stream may borrow its own state across polls (!Unpin).
    pub fn forward(
        &self,
        stream: impl futures_core::Stream<Item = T> + Send + 'static,
    ) -> Result<(), crate::ComputeError> {
        self.listen(move |callback| async move {
            let mut stream = std::pin::pin!(stream);
            while let Some(value) = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await {
                if !callback.call(value) {
                    break;
                }
            }
        })
    }

    /// Feed a screen from an async native subscription. Closing its owner or
    /// retiring its guest cancels the subscription even while it awaits data.
    /// A future must yield to allow cancellation. Do not block the executor.
    pub fn listen<F>(
        &self,
        start: impl FnOnce(Self) -> F + Send + 'static,
    ) -> Result<(), crate::ComputeError>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let runtime = crate::native::handle()?;
        let mut feeds = self.0.feeds.lock().unwrap_or_else(|e| e.into_inner());
        if self.is_closed() {
            return Err(crate::ComputeError::Cancelled);
        }
        feeds.retain(|feed| !feed.is_finished());
        let callback = self.clone();
        feeds.push(
            runtime
                .spawn(async move { start(callback).await })
                .abort_handle(),
        );
        Ok(())
    }
}
fn put<V>(waiting: &Mutex<VecDeque<V>>, value: V) {
    waiting
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push_back(value)
}
fn taken<V>(waiting: &Mutex<VecDeque<V>>) -> Option<V> {
    waiting
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .pop_front()
}

/// Hands values to the screen that made it. Clone it and call it from any
/// thread.
pub struct Callback<T>(Arc<Inner<T>>);
impl<T> Clone for Callback<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Callback<T> {
    /// Give a value to the screen. It arrives on the UI thread, in the order
    /// of the calls. False when the screen is gone: stop the work that feeds it.
    pub fn call(&self, value: T) -> bool {
        if self.is_closed() {
            return false;
        }
        match &self.0.way {
            Way::Here(queue) => put(queue, value),
            #[cfg(not(rnkit_vm_guest))]
            Way::Across {
                encode,
                waiting: queue,
            } => match encode(&value) {
                Ok(bytes) => put(queue, bytes),
                Err(problem) => {
                    eprintln!("a callback could not send its value ({problem})");
                    return true;
                }
            },
        }
        self.0.wake.wake_by_ref();
        true
    }
    /// Whether the screen that made the callback is gone.
    pub fn is_closed(&self) -> bool {
        self.0.closed.load(Ordering::Acquire)
    }
}

/// What a screen holds for each of its callbacks. It ends with the screen.
#[derive(Default)]
struct Kept(RefCell<Vec<Box<dyn Any>>>);
struct Keep<T> {
    inner: Arc<Inner<T>>,
    _signal: Subscription,
}
impl<T> Drop for Keep<T> {
    fn drop(&mut self) {
        self.inner.close();
        #[cfg(rnkit_vm_guest)]
        if self.inner.listener != 0 {
            use rnkit_platform::device::{Request, guest, request};
            guest::forget(self.inner.listener);
            // The function in the app hears that nobody listens.
            request(Request::Hush(self.inner.listener), |_| {});
        }
    }
}
type Shared<T> = Rc<RefCell<Option<Arc<Inner<T>>>>>;

/// Make a callback in a screen, a component or a handler. `receive` runs on
/// the UI thread, in the place that made it, for each value. It ends with
/// that place.
///
/// ```ignore
/// let seconds = state(|| 0u32);
/// api::every_second(callback(move |n: u32| seconds.set(n)));
/// ```
#[track_caller]
pub fn callback<T: Wire + Send + 'static>(receive: impl FnMut(T) + 'static) -> Callback<T> {
    let owner = updater();
    let receive = RefCell::new(receive);
    let slot = Shared::<T>::default();
    let (from, place) = (slot.clone(), owner.clone());
    let signal = Subscription::new(move || {
        let Some(inner) = from.borrow().clone() else {
            return;
        };
        let Some(waiting) = inner.way.here() else {
            return;
        };
        while let Some(value) = taken(waiting) {
            if place.enter(|| (receive.borrow_mut())(value)).is_none() {
                inner.close();
                break;
            }
        }
        if let Some(window) = place.window() {
            rnkit_dispatch::invalidate(window)
        }
    });
    #[cfg(rnkit_vm_guest)]
    let listener = {
        use rnkit_platform::device::{Response, guest};
        let to = slot.clone();
        guest::listen(move |response| {
            if let Response::Bytes(bytes) = response
                && let Ok(value) = crate::calls::decode::<T>(&bytes)
                && let Some(inner) = to.borrow().clone()
            {
                Callback(inner).call(value);
            }
        })
    };
    #[cfg(not(rnkit_vm_guest))]
    let listener = 0;
    let inner = Arc::new(Inner {
        way: Way::Here(Mutex::default()),
        wake: signal.waker(),
        closed: AtomicBool::new(false),
        #[cfg(not(target_family = "wasm"))]
        feeds: Mutex::default(),
        listener,
    });
    slot.replace(Some(inner.clone()));
    match owner.resource::<Kept>() {
        Some(kept) => kept.0.borrow_mut().push(Box::new(Keep {
            inner: inner.clone(),
            _signal: signal,
        })),
        // No screen is alive to hear it.
        None => inner.close(),
    }
    Callback(inner)
}

impl<T> Serialize for Callback<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        if self.0.listener == 0 {
            return Err(serde::ser::Error::custom(
                "a callback crosses only from a screen to an #[api] function",
            ));
        }
        to.serialize_u64(self.0.listener)
    }
}
impl<'de, T: Serialize + Send + 'static> Deserialize<'de> for Callback<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let listener = u64::deserialize(from)?;
        #[cfg(not(rnkit_vm_guest))]
        if let Some(callback) = host::across(listener) {
            return Ok(callback);
        }
        let _ = listener;
        Err(serde::de::Error::custom(
            "a callback crosses only from a screen to an #[api] function",
        ))
    }
}

/// The side of the app, for a callback that a screen in the interpreter made.
#[cfg(not(rnkit_vm_guest))]
pub(crate) mod host {
    use super::*;
    use rnkit_platform::device::{Response, host};
    use std::{cell::Cell, collections::HashMap};

    #[derive(Clone, Copy, PartialEq)]
    enum Decoding {
        Outside,
        Plain,
        WithCallback,
    }
    thread_local! {
        static CALLING: Cell<Decoding> = const { Cell::new(Decoding::Outside) };
        /// Each callback of a guest, until the guest stops listening.
        static HELD: RefCell<HashMap<(u64, u64), Box<dyn Any>>> = RefCell::default();
    }

    /// Read the arguments of a call that comes from the interpreter.
    pub(crate) fn calling<R>(read: impl FnOnce() -> R) -> R {
        struct Restore(Decoding);
        impl Drop for Restore {
            fn drop(&mut self) {
                if self.0 == Decoding::Outside || CALLING.get() != Decoding::WithCallback {
                    CALLING.set(self.0);
                }
            }
        }
        let _restore = Restore(CALLING.replace(Decoding::Plain));
        read()
    }

    /// Listener numbers can be identical in two unrelated guests. Even a
    /// callback nested inside a wire value binds the view to this guest.
    pub(crate) fn plain_arguments() -> bool {
        CALLING.get() == Decoding::Plain
    }

    pub(crate) fn retire(guest: u64) {
        let _ = HELD.try_with(|held| {
            held.borrow_mut().retain(|(owner, _), _| *owner != guest);
        });
    }

    /// The guest stopped listening to this number.
    pub(crate) fn hush(guest: u64, listener: u64) {
        let held = HELD.with_borrow_mut(|all| all.remove(&(guest, listener)));
        drop(held);
    }

    pub(super) fn across<T: Serialize + Send + 'static>(listener: u64) -> Option<Callback<T>> {
        if CALLING.get() == Decoding::Outside || listener == 0 {
            return None;
        }
        CALLING.set(Decoding::WithCallback);
        let guest = host::asking();
        // Two calls can carry clones of one listener. They must share a queue
        // and a lifetime. A different wire type cannot take over the number.
        if let Some(existing) = HELD.with_borrow(|all| {
            all.get(&(guest, listener)).map(|kept| {
                kept.downcast_ref::<Keep<T>>()
                    .map(|kept| Callback(kept.inner.clone()))
            })
        }) {
            return existing;
        }
        let send = host::stream(listener);
        let slot = Shared::<T>::default();
        let from = slot.clone();
        let signal = Subscription::new(move || {
            let Some(inner) = from.borrow().clone() else {
                return;
            };
            let Way::Across { waiting, .. } = &inner.way else {
                return;
            };
            while let Some(bytes) = taken(waiting) {
                // A newer guest runs: this one hears nothing any more.
                if !send(Response::Bytes(bytes)) {
                    inner.close();
                }
            }
        });
        let inner = Arc::new(Inner {
            way: Way::Across {
                encode: |value| crate::calls::encode(value),
                waiting: Mutex::default(),
            },
            wake: signal.waker(),
            closed: AtomicBool::new(false),
            #[cfg(not(target_family = "wasm"))]
            feeds: Mutex::default(),
            listener: 0,
        });
        slot.replace(Some(inner.clone()));
        HELD.with_borrow_mut(|all| {
            all.insert(
                (guest, listener),
                Box::new(Keep {
                    inner: inner.clone(),
                    _signal: signal,
                }),
            )
        });
        Some(Callback(inner))
    }
}

#[cfg(all(test, not(rnkit_vm_guest)))]
mod tests {
    use super::*;
    use crate::calls::{decode, encode};
    use rnkit_platform::device::{Response, host as guests};

    fn listener(id: u64) -> Callback<u32> {
        host::calling(|| decode(&encode(&id).unwrap())).unwrap()
    }

    #[test]
    fn a_nested_event_marks_only_its_own_factory_as_guest_bound() {
        crate::calls::serve();
        guests::replaced();
        let arguments = encode(&(vec![7_u64], "switch")).unwrap();
        for _ in 0..2 {
            host::calling(|| {
                assert!(host::plain_arguments());
                host::calling(|| {
                    let _: (Vec<crate::NativeEvent<bool>>, String) = decode(&arguments).unwrap();
                    assert!(!host::plain_arguments());
                });
                assert!(!host::plain_arguments());
            });
            assert!(!host::plain_arguments());
        }
        guests::replaced();
    }

    #[test]
    fn passing_one_callback_twice_shares_the_listener_until_hush() {
        crate::calls::serve();
        guests::replaced();
        let first = listener(7);
        let second = listener(7);
        assert!(first.call(1));
        assert!(second.call(2));
        rnkit_dispatch::drain();
        assert_eq!(
            guests::answers(),
            vec![
                (7, Response::Bytes(encode(&1u32).unwrap())),
                (7, Response::Bytes(encode(&2u32).unwrap())),
            ]
        );
        host::hush(guests::asking(), 7);
        assert!(first.is_closed() && second.is_closed());
    }

    #[test]
    fn preparing_a_replacement_preserves_the_current_listener_until_install() {
        crate::calls::serve();
        guests::replaced();
        let current = listener(1);
        let (next, candidate) = guests::starting(|| listener(1));
        assert!(current.call(10) && candidate.call(20));
        rnkit_dispatch::drain();
        assert_eq!(
            guests::answers(),
            [(1, Response::Bytes(encode(&10u32).unwrap()))]
        );
        guests::replaced_by(next);
        assert!(current.is_closed());
        assert_eq!(
            guests::answers(),
            [(1, Response::Bytes(encode(&20u32).unwrap()))]
        );
        guests::replaced();
        assert!(candidate.is_closed());
    }

    #[test]
    fn a_callback_of_a_guest_sends_its_values_as_bytes_until_the_guest_is_quiet() {
        guests::replaced();
        // The guest wrote the number that it listens to.
        let arguments = encode(&(7u64, "every second")).unwrap();
        // Outside a call from the interpreter nothing can cross.
        assert!(decode::<(Callback<u32>, String)>(&arguments).is_err());
        let (tell, _): (Callback<u32>, String) = host::calling(|| decode(&arguments)).unwrap();

        let worker = tell.clone();
        std::thread::spawn(move || assert!(worker.call(5) && worker.call(6)))
            .join()
            .unwrap();
        let started = std::time::Instant::now();
        let mut heard = Vec::new();
        while heard.len() < 2 {
            assert!(started.elapsed().as_secs() < 5, "the values never left");
            std::thread::sleep(std::time::Duration::from_millis(5));
            rnkit_dispatch::drain();
            heard.extend(guests::answers());
        }
        let values: Vec<u32> = heard
            .iter()
            .map(|(listener, answer)| {
                assert_eq!(*listener, 7);
                let Response::Bytes(bytes) = answer else {
                    panic!("expected bytes")
                };
                decode(bytes).unwrap()
            })
            .collect();
        assert_eq!(values, [5, 6]);

        // The screen that listened is gone.
        host::hush(guests::asking(), 7);
        assert!(tell.is_closed() && !tell.call(8));
    }
}
