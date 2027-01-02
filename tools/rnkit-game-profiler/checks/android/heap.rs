//! Application-only allocation accounting. This is never linked into the SDK.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

#[global_allocator]
static HEAP: Meter = Meter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
struct Meter;

pub fn sample() -> (usize, usize, usize) {
    (BYTES.load(Relaxed), COUNT.load(Relaxed), PEAK.load(Relaxed))
}

fn add(bytes: usize) {
    let previous = BYTES.fetch_add(bytes, Relaxed);
    PEAK.fetch_max(previous.wrapping_add(bytes), Relaxed);
}

// SAFETY: pointer, size and layout are passed unchanged to System. Only
// successful allocations are counted. No recursive allocation or unwinding.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            add(layout.size());
            COUNT.fetch_add(1, Relaxed);
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            add(layout.size());
            COUNT.fetch_add(1, Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        BYTES.fetch_sub(layout.size(), Relaxed);
        COUNT.fetch_sub(1, Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let new = unsafe { System.realloc(ptr, layout, size) };
        if !new.is_null() {
            if size > layout.size() {
                add(size - layout.size());
            } else {
                BYTES.fetch_sub(layout.size() - size, Relaxed);
            }
        }
        new
    }
}
