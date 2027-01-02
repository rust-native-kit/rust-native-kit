//! The allocator of the system that counts what it is asked for.
//!
//! `#[global_allocator] static HEAP: Counting = Counting;`
use std::{
    alloc::{GlobalAlloc, Layout, System},
    backtrace::Backtrace,
    cell::Cell,
    collections::HashMap,
    sync::{
        Mutex,
        atomic::{AtomicI64, AtomicU64, Ordering::Relaxed},
    },
};

static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
static HELD: AtomicI64 = AtomicI64::new(0);
/// Requests of at least so many bytes are noted with their callers.
static FROM: AtomicU64 = AtomicU64::new(u64::MAX);
static NOTES: Mutex<Option<HashMap<String, (u64, u64)>>> = Mutex::new(None);
/// Noted requests that are still held, by address.
/// Names are only looked up for what is left at the end, which is the slow part.
static ALIVE: Mutex<Option<HashMap<usize, (u64, Backtrace)>>> = Mutex::new(None);
static FOLLOWED: AtomicU64 = AtomicU64::new(0);
thread_local!(static BUSY: Cell<bool> = const { Cell::new(false) });

pub struct Counting;
// SAFETY: every request goes to the allocator of the system unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size() as u64, Relaxed);
        HELD.fetch_add(layout.size() as i64, Relaxed);
        // SAFETY: the caller's promises hold for the same request.
        let at = unsafe { System.alloc(layout) };
        if layout.size() as u64 >= FROM.load(Relaxed) {
            note(layout.size(), at as usize);
        }
        at
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size() as i64, Relaxed);
        if FOLLOWED.load(Relaxed) != 0 {
            forget(at as usize);
        }
        // SAFETY: the caller's promises hold for the same request.
        unsafe { System.dealloc(at, layout) }
    }
}

/// Counted by the whole process since it began.
#[derive(Clone, Copy, Debug)]
pub struct Heap {
    pub calls: u64,
    pub bytes: u64,
    /// Bytes that are held right now.
    pub held: i64,
}
impl Heap {
    pub fn now() -> Self {
        Self {
            calls: CALLS.load(Relaxed),
            bytes: BYTES.load(Relaxed),
            held: HELD.load(Relaxed),
        }
    }
}

/// Remember who asks, which makes everything slow. Takes the frames of a
/// backtrace whose names contain one of the words that were given.
fn note(size: usize, at: usize) {
    if BUSY.try_with(|busy| busy.replace(true)).unwrap_or(true) {
        return;
    }
    let trace = Backtrace::force_capture();
    if let Some(notes) = NOTES.lock().unwrap().as_mut() {
        let entry = notes.entry(names(&trace)).or_default();
        entry.0 += 1;
        entry.1 += size as u64;
    }
    if let Some(alive) = ALIVE.lock().unwrap().as_mut() {
        alive.insert(at, (size as u64, trace));
    }
    BUSY.with(|busy| busy.set(false));
}
fn names(trace: &Backtrace) -> String {
    let trace = trace.to_string();
    let names = trace.lines().filter_map(|line| {
        let name = line.trim().split_once(": ")?.1;
        let own = ["rnkit", "bevy_", "wgpu", "naga"]
            .iter()
            .any(|word| name.trim_start_matches('<').starts_with(word));
        let dull = [
            "rnkit_heap_count",
            "bevy_ecs::",
            "bevy_tasks::",
            "bevy_app::",
        ]
        .iter()
        .any(|word| name.trim_start_matches('<').starts_with(word));
        (own && !dull).then(|| name.chars().take(110).collect::<String>())
    });
    names.take(3).collect::<Vec<_>>().join("  <-  ")
}
/// Callers of all requests of at least `from` bytes during `work`, with their
/// number and bytes, the most bytes first.
pub fn callers(from: u64, work: impl FnOnce()) -> Vec<(u64, u64, String)> {
    *NOTES.lock().unwrap() = Some(HashMap::new());
    FROM.store(from, Relaxed);
    work();
    FROM.store(u64::MAX, Relaxed);
    BUSY.with(|busy| busy.set(true));
    let notes = NOTES.lock().unwrap().take().unwrap_or_default();
    let mut all: Vec<_> = notes.into_iter().map(|(w, (n, b))| (n, b, w)).collect();
    all.sort_by_key(|one| std::cmp::Reverse(one.1));
    BUSY.with(|busy| busy.set(false));
    all
}

fn forget(at: usize) {
    if BUSY.try_with(|busy| busy.replace(true)).unwrap_or(true) {
        return;
    }
    if let Some(alive) = ALIVE.lock().unwrap().as_mut() {
        alive.remove(&at);
    }
    BUSY.with(|busy| busy.set(false));
}
/// Who asked during `work` for memory that is still held after `later`, with
/// the number and bytes, the most bytes first. This is where a leak shows.
pub fn survivors(work: impl FnOnce(), later: impl FnOnce()) -> Vec<(u64, u64, String)> {
    *ALIVE.lock().unwrap() = Some(HashMap::new());
    FOLLOWED.store(1, Relaxed);
    FROM.store(1, Relaxed);
    work();
    FROM.store(u64::MAX, Relaxed);
    later();
    FOLLOWED.store(0, Relaxed);
    BUSY.with(|busy| busy.set(true));
    let alive = ALIVE.lock().unwrap().take().unwrap_or_default();
    let mut sums = HashMap::<String, (u64, u64)>::new();
    for (bytes, trace) in alive.into_values() {
        let sum = sums.entry(names(&trace)).or_default();
        (sum.0, sum.1) = (sum.0 + 1, sum.1 + bytes);
    }
    let mut all: Vec<_> = sums.into_iter().map(|(w, (n, b))| (n, b, w)).collect();
    all.sort_by_key(|one| std::cmp::Reverse(one.1));
    BUSY.with(|busy| busy.set(false));
    all
}
