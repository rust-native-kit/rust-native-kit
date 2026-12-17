//! Worker leases are UI-local. A queued request holds the original Rust
//! value and serializes it only when a worker becomes available.
use super::{ComputeError, Worker};
use js_sys::{Array, Uint8Array};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
    time::Duration,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

struct Reply<T> {
    result: RefCell<Option<T>>,
    waker: RefCell<Option<Waker>>,
}
impl<T> Reply<T> {
    fn new() -> Rc<Self> {
        Rc::new(Self {
            result: RefCell::new(None),
            waker: RefCell::new(None),
        })
    }
    fn send(&self, value: T) {
        self.result.replace(Some(value));
        if let Some(w) = self.waker.take() {
            w.wake()
        }
    }
    async fn get(&self) -> T {
        poll_fn(|ctx| {
            if let Some(value) = self.result.take() {
                return Poll::Ready(value);
            }
            self.waker.replace(Some(ctx.waker().clone()));
            Poll::Pending
        })
        .await
    }
}
struct Timeout(web_sys::Window, i32);
impl Drop for Timeout {
    fn drop(&mut self) {
        self.0.clear_timeout_with_handle(self.1)
    }
}
pub async fn sleep(duration: Duration) {
    let window = web_sys::window().expect("browser timer needs a window");
    let mut left = duration.as_millis();
    if !duration.subsec_nanos().is_multiple_of(1_000_000) {
        left += 1
    }
    loop {
        let signal = Reply::new();
        let fire = signal.clone();
        let callback = Closure::<dyn FnMut()>::new(move || fire.send(()));
        let part = left.min(i32::MAX as u128);
        let id = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                part as i32,
            )
            .expect("browser rejected timer");
        let _timeout = Timeout(window.clone(), id);
        signal.get().await;
        left -= part;
        if left == 0 {
            break;
        }
    }
}
// The browser terminates the dedicated worker when a running request is cancelled.
pub fn worker_cancelled() -> bool {
    false
}

struct Pool {
    limit: usize,
    active: usize,
    idle: Vec<web_sys::Worker>,
    queue: VecDeque<(u64, Waker)>,
    next: u64,
}
impl Pool {
    fn new() -> Self {
        let cores = web_sys::window().map_or(1, |w| w.navigator().hardware_concurrency() as usize);
        Self {
            limit: cores.saturating_sub(1).clamp(1, 2),
            active: 0,
            idle: Vec::new(),
            queue: VecDeque::new(),
            next: 0,
        }
    }
    fn next(&self) -> Option<Waker> {
        (self.active < self.limit)
            .then(|| self.queue.front().map(|(_, w)| w.clone()))
            .flatten()
    }
}
thread_local! {static POOL:RefCell<Pool>=RefCell::new(Pool::new());}
struct Acquire(Cell<Option<u64>>);
impl Drop for Acquire {
    fn drop(&mut self) {
        if let Some(id) = self.0.get() {
            let next = POOL.with_borrow_mut(|p| {
                p.queue.retain(|(n, _)| *n != id);
                p.next()
            });
            if let Some(w) = next {
                w.wake()
            }
        }
    }
}
struct Lease {
    worker: Option<web_sys::Worker>,
    reuse: bool,
}
impl Lease {
    async fn acquire() -> Result<Self, ComputeError> {
        let waiting = Acquire(Cell::new(None));
        poll_fn(|cx| {
            let (result, next) = POOL.with_borrow_mut(|p| {
                if p.active < p.limit && p.queue.front().map(|(n, _)| *n) == waiting.0.get() {
                    if waiting.0.take().is_some() {
                        p.queue.pop_front();
                    }
                    p.active += 1;
                    let lease = Self {
                        worker: p.idle.pop(),
                        reuse: false,
                    };
                    return (Poll::Ready(Ok(lease)), p.next());
                }
                if let Some(id) = waiting.0.get() {
                    if let Some((_, w)) = p.queue.iter_mut().find(|(n, _)| *n == id) {
                        w.clone_from(cx.waker());
                    }
                } else {
                    if p.queue.len() >= 64 {
                        return (Poll::Ready(Err(ComputeError::Busy)), None);
                    }
                    p.next += 1;
                    waiting.0.set(Some(p.next));
                    p.queue.push_back((p.next, cx.waker().clone()));
                }
                (Poll::Pending, None)
            });
            if let Some(w) = next {
                w.wake()
            }
            result
        })
        .await
    }
    async fn send(&mut self, name: &str, input: &[u8]) -> Result<Vec<u8>, ComputeError> {
        let fresh = self.worker.is_none();
        if fresh {
            let url = js_sys::Reflect::get(&js_sys::global(), &"__rnkitWorkerURL".into())
                .ok()
                .and_then(|s| s.as_string())
                .unwrap_or_else(|| "./rnkit-worker.js".into());
            self.worker = Some(web_sys::Worker::new(&url).map_err(unavailable)?);
        }
        let worker = self.worker.as_ref().unwrap();
        let reply = Reply::new();
        let done = reply.clone();
        let message =
            Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
                done.send(Ok(e.data()))
            });
        let fail = reply.clone();
        let error = Closure::<dyn FnMut()>::new(move || {
            fail.send(Err(ComputeError::Unavailable(
                "could not load or contact rnkit-worker.js".into(),
            )))
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        worker.set_onmessageerror(Some(error.as_ref().unchecked_ref()));
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        let bytes = Uint8Array::from(input);
        let data = Array::new();
        let module = if fresh {
            wasm_bindgen::module()
        } else {
            JsValue::NULL
        };
        data.push(&module);
        data.push(&name.into());
        data.push(&bytes);
        let transfer = Array::of1(&bytes.buffer());
        worker
            .post_message_with_transfer(&data, &transfer)
            .map_err(unavailable)?;
        let reply = reply.get().await?;
        let fields = reply.dyn_into::<Array>().map_err(unavailable)?;
        if fields.get(0).as_bool() != Some(true) {
            return Err(ComputeError::Worker(
                fields
                    .get(1)
                    .as_string()
                    .unwrap_or_else(|| "invalid worker reply".into()),
            ));
        }
        let bytes = fields
            .get(1)
            .dyn_into::<Uint8Array>()
            .map_err(unavailable)?;
        self.reuse = true;
        Ok(bytes.to_vec())
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(worker) = &self.worker {
            worker.set_onmessage(None);
            worker.set_onmessageerror(None);
            worker.set_onerror(None);
            if !self.reuse {
                worker.terminate()
            }
        }
        let next = POOL.with_borrow_mut(|p| {
            p.active -= 1;
            if self.reuse
                && let Some(worker) = self.worker.take()
            {
                p.idle.push(worker)
            }
            p.next()
        });
        if let Some(w) = next {
            w.wake()
        }
    }
}

fn unavailable(e: JsValue) -> ComputeError {
    ComputeError::Unavailable(format!("{e:?}"))
}
fn encode<T: Serialize + 'static>(value: T) -> Result<Vec<u8>, ComputeError> {
    if TypeId::of::<T>() == TypeId::of::<Vec<u8>>() {
        let any: Box<dyn Any> = Box::new(value);
        return Ok(*any.downcast::<Vec<u8>>().unwrap());
    }
    postcard::to_allocvec(&value).map_err(|e| ComputeError::Data(e.to_string()))
}
fn decode<T: DeserializeOwned + 'static>(data: Vec<u8>) -> Result<T, ComputeError> {
    if TypeId::of::<T>() == TypeId::of::<Vec<u8>>() {
        let any: Box<dyn Any> = Box::new(data);
        return Ok(*any.downcast::<T>().unwrap());
    }
    postcard::from_bytes(&data).map_err(|e| ComputeError::Data(e.to_string()))
}

/// Called by the Wasm export generated by `#[worker]`, in the worker realm.
#[doc(hidden)]
pub fn process<I: DeserializeOwned + 'static, O: Serialize + 'static>(
    worker: Worker<I, O>,
    bytes: Vec<u8>,
) -> Result<Vec<u8>, JsValue> {
    if web_sys::window().is_some() {
        return Err("worker invoked on the UI thread".into());
    }
    decode(bytes)
        .and_then(|input| encode(worker.call(input)))
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

pub async fn compute<I: Serialize + 'static, O: DeserializeOwned + 'static>(
    work: Worker<I, O>,
    input: I,
) -> Result<O, ComputeError> {
    let mut lease = Lease::acquire().await?;
    let input = encode(input)?;
    let output = lease.send(work.name, &input).await?;
    decode(output)
}
