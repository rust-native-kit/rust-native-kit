//! The UI thread only owns handles to decoded platform objects. Network
//! responses and decoder buffers never have to cross the Rust ABI.
use super::Request;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
fn now() -> u64 {
    js_sys::Date::now() as u64
}
#[cfg(any(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    rnkit_vm_guest
))]
fn now() -> u64 {
    use std::time::Instant;
    static ORIGIN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

type Deliver<T> = Box<dyn FnOnce(Option<&T>)>;
struct Target<T> {
    live: Rc<Cell<bool>>,
    deliver: Deliver<T>,
    /// Who waits to hear that this picture arrived. Zero is nobody.
    watch: u64,
}
struct Flight<T> {
    key: Rc<Request>,
    targets: HashMap<u64, Target<T>>,
}
struct Entry<T> {
    value: Rc<T>,
    bytes: usize,
    expires: u64,
    used: u64,
}
struct State<T> {
    next: u64,
    // URL lookups coalesce requests. Job lookups complete or cancel them
    // without scanning other URLs. Both indexes share the same allocation.
    requests: HashMap<Rc<Request>, u64>,
    pending: HashMap<u64, Flight<T>>,
    cached: HashMap<Rc<Request>, Entry<T>>,
    cleared_through: u64,
    bytes: usize,
    budget: usize,
}
/// Decoded thumbnails retained on a single UI thread. Byte counts exclude
/// views, in-flight decodes and the platform's separate HTTP cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageCacheStats {
    pub bytes: usize,
    pub budget: usize,
    pub entries: usize,
    pub pending: usize,
}

trait CacheControl {
    fn stats(&self) -> ImageCacheStats;
    fn resize(&self, limit: Option<usize>);
}

/// A handle to the current UI thread's decoded image cache. Cloning this
/// handle shares the policy and contents without copying images.
#[derive(Clone)]
pub struct ImageCache(Rc<dyn CacheControl>);

impl ImageCache {
    /// Read resident thumbnail counts without enumerating URLs.
    pub fn stats(&self) -> ImageCacheStats {
        self.0.stats()
    }
    /// Evict least recently used images immediately if necessary. Zero
    /// disables reuse until a positive budget is restored.
    pub fn set_budget(&self, bytes: usize) {
        self.0.resize(Some(bytes))
    }
    /// Release all cached thumbnails, preserving the current policy,
    /// active image views and pending requests. Earlier requests can
    /// still update their views but cannot repopulate the cache.
    pub fn clear(&self) {
        self.0.resize(None)
    }
}

impl<T> CacheControl for RefCell<State<T>> {
    fn stats(&self) -> ImageCacheStats {
        let s = self.borrow();
        ImageCacheStats {
            bytes: s.bytes,
            budget: s.budget,
            entries: s.cached.len(),
            pending: s.pending.len(),
        }
    }
    fn resize(&self, limit: Option<usize>) {
        let mut state = self.borrow_mut();
        if let Some(bytes) = limit {
            state.budget = bytes;
            if bytes >= state.bytes {
                return;
            }
            if bytes > 0 {
                let mut evicted = Vec::new();
                while state.bytes > bytes {
                    evicted.push(state.evict_one());
                }
                // A native finalizer can reenter the UI.
                drop(state);
                drop(evicted);
                return;
            }
        }
        state.cleared_through = state.next;
        let evicted = std::mem::take(&mut state.cached);
        state.bytes = 0;
        drop(state);
        drop(evicted);
    }
}

impl<T> State<T> {
    fn evict_one(&mut self) -> Entry<T> {
        let victim = self
            .cached
            .iter()
            .min_by_key(|(_, e)| e.used)
            .expect("cache cannot be empty when over its limit")
            .0
            .clone();
        let entry = self.cached.remove(&victim).unwrap();
        self.bytes -= entry.bytes;
        entry
    }
}

/// One pool per native UI thread. Equal requests share both fetch and decode.
pub struct Pool<T>(Rc<RefCell<State<T>>>);
impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self::new(32 * 1024 * 1024)
    }
}
pub struct Lease {
    live: Rc<Cell<bool>>,
    release: Option<Box<dyn FnOnce()>>,
    watch: u64,
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.live.set(false);
        // A view that shows another picture now hears nothing of this one.
        crate::status::forget(self.watch);
        if let Some(release) = self.release.take() {
            release()
        }
    }
}
impl<T> Pool<T> {
    pub fn new(budget: usize) -> Self {
        Self(Rc::new(RefCell::new(State {
            next: 0,
            requests: HashMap::new(),
            pending: HashMap::new(),
            cleared_through: 0,
            cached: HashMap::new(),
            bytes: 0,
            budget,
        })))
    }
}
impl<T: 'static> Pool<T> {
    pub fn cache(&self) -> ImageCache {
        ImageCache(self.0.clone())
    }
    /// Reuse pixels during a resize while the exact thumbnail decodes. Only
    /// immutable bundled files can be sampled across requests. Never share
    /// a crop across different assets, fit modes or aspect ratios.
    pub fn resize_preview(&self, key: &Request) -> Option<Rc<T>> {
        if !key.url.starts_with("rnkit-images/") {
            return None;
        }
        let state = self.0.borrow();
        if state.cached.contains_key(key) {
            return None;
        }
        state
            .cached
            .iter()
            .filter(|(k, _)| k.fit == key.fit && k.url == key.url)
            .filter_map(|(k, entry)| {
                let a = u64::from(k.width) * u64::from(key.height);
                let b = u64::from(k.height) * u64::from(key.width);
                // Allow the small rounding error of logical to physical pixels.
                (a.abs_diff(b) <= a.max(b) / 50).then_some((k.width.abs_diff(key.width), entry))
            })
            .min_by_key(|(difference, _)| *difference)
            .map(|(_, entry)| entry.value.clone())
    }

    /// Retain the returned lease until the image changes or its view unmounts.
    /// No pool borrow is held during a callback, even on a synchronous hit.
    #[must_use]
    pub fn load(
        &self,
        key: Request,
        start: impl FnOnce(u64, &Request),
        cancel: impl FnOnce(u64) + 'static,
        deliver: impl FnOnce(Option<&T>) + 'static,
    ) -> Lease {
        let mut state = self.0.borrow_mut();
        state.next = state.next.checked_add(1).expect("image id overflow");
        let id = state.next;
        let live = Rc::new(Cell::new(true));
        let watch = key.watch;
        let mut expired = None;
        if let Some(entry) = state.cached.get_mut(&key) {
            if entry.expires > now() {
                entry.used = id;
                let value = entry.value.clone();
                drop(state);
                deliver(Some(&value));
                crate::status::settle(watch, true);
                return Lease {
                    live,
                    release: None,
                    watch,
                };
            }
            let old = state.cached.remove(&key).unwrap();
            state.bytes -= old.bytes;
            expired = Some(old);
        }
        let mut first = None;
        let job = if let Some(&existing) = state.requests.get(&key) {
            existing
        } else {
            let key = Rc::new(key);
            state.requests.insert(key.clone(), id);
            state.pending.insert(
                id,
                Flight {
                    key: key.clone(),
                    targets: HashMap::new(),
                },
            );
            first = Some(key);
            id
        };
        let flight = state.pending.get_mut(&job).expect("active request");
        flight.targets.insert(
            id,
            Target {
                live: live.clone(),
                deliver: Box::new(deliver),
                watch,
            },
        );
        drop(state);
        drop(expired);
        if let Some(key) = first {
            start(job, &key)
        }
        let weak = Rc::downgrade(&self.0);
        Lease {
            live,
            watch,
            release: Some(Box::new(move || {
                let Some(inner) = weak.upgrade() else { return };
                let mut s = inner.borrow_mut();
                let Some(flight) = s.pending.get_mut(&job) else {
                    return;
                };
                let old = flight.targets.remove(&id);
                let last = flight.targets.is_empty();
                if last {
                    let flight = s.pending.remove(&job).unwrap();
                    s.requests.remove(&flight.key);
                }
                drop(s);
                drop(old);
                if last {
                    cancel(job)
                }
            })),
        }
    }
    /// A canceled job may finish after a second load of the same URL.
    /// Only its original, still attached subscribers can receive the result.
    pub fn finish(&self, job: u64, decoded: Option<T>, bytes: usize, fresh_ms: u64) {
        let mut s = self.0.borrow_mut();
        let Some(flight) = s.pending.remove(&job) else {
            return;
        };
        s.requests.remove(&flight.key);
        let mut evicted = Vec::new();
        let value = decoded.map(Rc::new);
        // Bundled resources are immutable for a running app. They still
        // obey the same eviction budget, cancellation and pressure signals.
        let fresh_ms = if flight.key.url.starts_with("rnkit-images/") {
            u64::MAX
        } else {
            fresh_ms
        };
        if let Some(asset) = &value
            && job > s.cleared_through
            && bytes > 0
            && bytes <= s.budget
            && fresh_ms > 0
        {
            while s.bytes > s.budget - bytes || s.cached.len() >= 256 {
                evicted.push(s.evict_one());
            }
            let used = s.next;
            s.bytes += bytes;
            s.cached.insert(
                flight.key,
                Entry {
                    value: asset.clone(),
                    bytes,
                    expires: now().saturating_add(fresh_ms),
                    used,
                },
            );
        }
        drop(s);
        drop(evicted);
        for target in flight.targets.into_values() {
            if target.live.get() {
                (target.deliver)(value.as_deref());
                crate::status::settle(target.watch, value.is_some());
            }
        }
    }
    pub fn clear(&self) {
        self.0.resize(None);
    }
}

/// Use only explicit HTTP freshness. Disk revalidation stays with the HTTP
/// client. A decoded copy can never extend a response's advertised lifetime.
pub fn freshness(cache_control: &str, age_seconds: u64) -> u64 {
    let mut seconds = 0;
    for part in cache_control.split(',') {
        let (name, value) = part.trim().split_once('=').unwrap_or((part.trim(), ""));
        match name.trim().to_ascii_lowercase().as_str() {
            "no-store" | "no-cache" | "private" => return 0,
            "max-age" => seconds = value.trim().trim_matches('"').parse::<u64>().unwrap_or(0),
            _ => {}
        }
    }
    seconds.saturating_sub(age_seconds).min(300) * 1000
}
