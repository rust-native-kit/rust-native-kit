//! Coalesced cross-thread wakeups. A worker only holds a Wake and never
//! touches a UI callback, state or the owning window.
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    rc::{Rc, Weak},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    task::{Wake, Waker},
};
const BATCH: usize = 32;
type Post = dyn Fn() -> bool + Send + Sync;

#[derive(Default)]
struct Pending {
    scheduled: bool,
    discarded: usize,
    ready: VecDeque<Arc<Signal>>,
}
#[derive(Default)]
struct Inbox {
    pending: Mutex<Pending>,
    post: OnceLock<Arc<Post>>,
}
impl Inbox {
    fn post(&self) {
        if let Some(post) = self.post.get()
            && !post()
        {
            // A shutting-down host can reject a notification. Allow a later
            // wake to retry and release the signals that nobody can deliver.
            let mut p = self.pending.lock().unwrap();
            p.scheduled = false;
            for signal in p.ready.drain(..) {
                signal.queued.store(false, Ordering::Release)
            }
            p.discarded = 0;
        }
    }
    fn discard(&self, signal: &Arc<Signal>) {
        let mut p = self.pending.lock().unwrap();
        if p.ready.back().is_some_and(|s| Arc::ptr_eq(signal, s)) {
            // Replacement requests typically cancel the very last item.
            p.ready.pop_back();
        } else {
            p.discarded += 1;
            if p.discarded >= BATCH && p.discarded >= p.ready.len() / 2 {
                p.ready.retain(|s| s.active.load(Ordering::Acquire));
                p.discarded = 0;
            }
        }
    }
    fn push(&self, signal: &Arc<Signal>) {
        let schedule = {
            let mut p = self.pending.lock().unwrap();
            if !signal.active.load(Ordering::Acquire) {
                return;
            }
            p.ready.push_back(signal.clone());
            !std::mem::replace(&mut p.scheduled, true)
        };
        if schedule {
            self.post()
        }
    }
}
#[derive(Default)]
struct Local {
    inbox: Arc<Inbox>,
    next: Cell<u64>,
    handlers: RefCell<HashMap<u64, Weak<dyn Fn()>>>,
    flushing: Cell<bool>,
    windows: RefCell<Vec<Weak<dyn Fn()>>>,
}
thread_local! {static UI:Local=Local::default();}
/// Install a thread-safe notification which asynchronously calls `drain`
/// on this same UI thread. Multiple windows share the first installation.
pub fn install(post: impl Fn() -> bool + Send + Sync + 'static) -> bool {
    UI.with(|ui| {
        if ui.inbox.post.set(Arc::new(post)).is_err() {
            return false;
        }
        if !ui.inbox.pending.lock().unwrap().ready.is_empty() {
            ui.inbox.post()
        }
        true
    })
}
pub fn is_installed() -> bool {
    UI.with(|ui| ui.inbox.post.get().is_some())
}

#[cfg(target_vendor = "apple")]
pub fn install_main() {
    if !is_installed() {
        install(|| {
            dispatch2::DispatchQueue::main().exec_async(drain);
            true
        });
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown", feature = "browser"))]
pub fn install_browser() {
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    thread_local! {
        static PORT: (web_sys::MessagePort,web_sys::MessagePort,Closure<dyn FnMut()>)={
            let channel=web_sys::MessageChannel::new().expect("MessageChannel unavailable");
            let handler=Closure::<dyn FnMut()>::new(drain);
            let receive=channel.port1();
            receive.set_onmessage(Some(handler.as_ref().unchecked_ref()));
            (channel.port2(),receive,handler)
        };
    }
    if !is_installed() {
        install(|| PORT.with(|(send, _, _)| send.post_message(&JsValue::NULL).is_ok()));
    }
}
struct Signal {
    id: u64,
    queued: AtomicBool,
    active: AtomicBool,
    inbox: std::sync::Weak<Inbox>,
}
impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        if self.active.load(Ordering::Acquire)
            && !self.queued.swap(true, Ordering::AcqRel)
            && let Some(inbox) = self.inbox.upgrade()
        {
            inbox.push(self);
        }
    }
}

/// Dropping a subscription on its owner invalidates queued and future signals.
pub struct Subscription {
    signal: Arc<Signal>,
    _callback: Rc<dyn Fn()>,
}
impl Subscription {
    pub fn new(callback: impl Fn() + 'static) -> Self {
        UI.with(|ui| {
            let callback: Rc<dyn Fn()> = Rc::new(callback);
            let id = ui.next.get().checked_add(1).expect("UI signal overflow");
            ui.next.set(id);
            ui.handlers
                .borrow_mut()
                .insert(id, Rc::downgrade(&callback));
            let signal = Arc::new(Signal {
                id,
                queued: AtomicBool::new(false),
                active: AtomicBool::new(true),
                inbox: Arc::downgrade(&ui.inbox),
            });
            Self {
                signal,
                _callback: callback,
            }
        })
    }
    pub fn waker(&self) -> Waker {
        Waker::from(self.signal.clone())
    }
}
impl Drop for Subscription {
    fn drop(&mut self) {
        self.signal.active.store(false, Ordering::Release);
        let _ = UI.try_with(|ui| {
            ui.handlers.borrow_mut().remove(&self.signal.id);
            if self.signal.queued.load(Ordering::Acquire) {
                ui.inbox.discard(&self.signal);
            }
        });
    }
}

/// Render at most once for each affected window at the end of this batch.
pub fn invalidate(window: Weak<dyn Fn()>) {
    UI.with(|ui| {
        if !ui.flushing.get() {
            if let Some(w) = window.upgrade() {
                w()
            }
            return;
        }
        let mut list = ui.windows.borrow_mut();
        if !list.iter().any(|w| w.ptr_eq(&window)) {
            list.push(window)
        }
    });
}

struct Finish<'a>(&'a Local);
impl Drop for Finish<'_> {
    fn drop(&mut self) {
        let ui = self.0;
        ui.flushing.set(false);
        let remaining = {
            let mut p = ui.inbox.pending.lock().unwrap();
            p.scheduled = !p.ready.is_empty() || !ui.windows.borrow().is_empty();
            p.scheduled
        };
        if remaining {
            ui.inbox.post()
        }
    }
}

/// Whether a signal waits for [`drain`]. A host that has no way to be called
/// later, such as a development guest, asks before it gives the turn back.
pub fn ready() -> bool {
    UI.with(|ui| !ui.inbox.pending.lock().unwrap().ready.is_empty())
}

/// One native event handles at most 32 initially ready signals. A future
/// waking itself always yields to the operating system before polling again.
pub fn drain() {
    UI.with(|ui| {
        if ui.flushing.replace(true) {
            return;
        }
        let _finish = Finish(ui);
        let mut batch: [Option<Arc<Signal>>; BATCH] = {
            let mut p = ui.inbox.pending.lock().unwrap();
            p.scheduled = true;
            std::array::from_fn(|_| p.ready.pop_front())
        };
        #[cfg(not(target_arch = "wasm32"))]
        let started = std::time::Instant::now();
        #[cfg(all(target_arch = "wasm32", target_os = "unknown", feature = "browser"))]
        let started = js_sys::Date::now();
        for slot in &mut batch {
            let Some(item) = slot.take() else { break };
            item.queued.swap(false, Ordering::AcqRel);
            let callback = ui.handlers.borrow().get(&item.id).and_then(Weak::upgrade);
            if let Some(f) = callback {
                f()
            }
            #[cfg(not(target_arch = "wasm32"))]
            if started.elapsed() >= std::time::Duration::from_millis(2) {
                break;
            }
            #[cfg(all(target_arch = "wasm32", target_os = "unknown", feature = "browser"))]
            if js_sys::Date::now() - started >= 2. {
                break;
            }
        }
        if batch.iter().any(Option::is_some) {
            let mut p = ui.inbox.pending.lock().unwrap();
            for item in batch.into_iter().rev().flatten() {
                if item.active.load(Ordering::Acquire) {
                    p.ready.push_front(item)
                }
            }
        }
        let mut windows = ui.windows.take();
        for w in windows.drain(..) {
            if let Some(w) = w.upgrade() {
                w()
            }
        }
        if ui.windows.borrow().is_empty() {
            ui.windows.replace(windows);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    #[test]
    fn coalesces_workers_and_invalidates_removed_subscriptions() {
        let posts = Arc::new(AtomicUsize::new(0));
        let p = posts.clone();
        assert!(install(move || {
            p.fetch_add(1, Ordering::Relaxed);
            true
        }));
        let count = Rc::new(Cell::new(0));
        let c = count.clone();
        let current = std::thread::current().id();
        let sub = Subscription::new(move || {
            assert_eq!(current, std::thread::current().id());
            c.set(c.get() + 1);
        });
        let waker = sub.waker();
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..500 {
                        waker.wake_by_ref()
                    }
                });
            }
        });
        assert_eq!(posts.load(Ordering::Relaxed), 1);
        drain();
        assert_eq!(count.get(), 1);
        waker.wake_by_ref();
        drop(sub);
        let _next = Subscription::new(|| panic!());
        drain();
        waker.wake();
        assert_eq!(count.get(), 1);
        assert_eq!(posts.load(Ordering::Relaxed), 2);
    }
    #[test]
    fn self_wake_yields_and_groups_renders() {
        let rendered = Rc::new(Cell::new(0));
        let calls = Rc::new(Cell::new(0));
        let r = rendered.clone();
        let render: Rc<dyn Fn()> = Rc::new(move || r.set(r.get() + 1));
        let next = Rc::new(OnceLock::<Waker>::new());
        let one = next.clone();
        let c = calls.clone();
        let window = Rc::downgrade(&render);
        let sub = Subscription::new(move || {
            c.set(c.get() + 1);
            invalidate(window.clone());
            invalidate(window.clone());
            one.get().unwrap().wake_by_ref();
            drain();
        });
        next.set(sub.waker()).unwrap();
        sub.waker().wake();
        for n in 1..=4 {
            drain();
            assert_eq!((calls.get(), rendered.get()), (n, n));
        }
    }

    #[test]
    fn cancelled_previews_do_not_delay_the_last_selection() {
        let calls = Rc::new(Cell::new(0));
        for _ in 0..10_000 {
            let old = Subscription::new(|| panic!("cancelled preview ran"));
            old.waker().wake();
        }
        let c = calls.clone();
        let current = Subscription::new(move || c.set(c.get() + 1));
        current.waker().wake();
        drain();
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn cancellation_from_a_callback_cannot_remove_the_next_wake() {
        let other = Rc::new(RefCell::new(None));
        let drop_it = other.clone();
        let first = Subscription::new(move || {
            drop_it.take();
        });
        let cancelled = Subscription::new(|| panic!("cancelled signal ran"));
        let count = Rc::new(Cell::new(0));
        let c = count.clone();
        let last = Subscription::new(move || c.set(c.get() + 1));
        first.waker().wake();
        cancelled.waker().wake();
        other.replace(Some(cancelled));
        last.waker().wake();
        drain();
        assert_eq!(count.get(), 1);
    }
}
