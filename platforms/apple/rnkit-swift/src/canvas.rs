//! Swift rebuilds changed CGPaths synchronously and retains no Rust addresses.
use super::pointer::{Point, detach, events, register};
use rnkit_canvas::{Cache, Element, Scene, Surface};
use rnkit_platform::PointerBatch;
use std::ffi::c_void;
type Listener = Box<dyn Fn(PointerBatch)>;
unsafe extern "C" {
    fn rnkit_canvas_create(
        w: u16,
        h: u16,
        alt: *const u8,
        len: usize,
        token: u64,
        send: extern "C" fn(u64, *const Point, usize),
    ) -> *mut c_void;
    fn rnkit_canvas_paint(view: *mut c_void, keep: usize, ops: *const Element, len: usize);
}

pub struct Binding {
    view: *mut c_void,
    key: u64,
    cache: Cache,
}
impl Binding {
    /// # Safety
    /// Call on the UI thread. Keep the returned +1 view alive until the binding drops.
    pub unsafe fn create(surface: &Surface, listener: Listener) -> (*mut c_void, Self) {
        let key = if surface.interactive {
            register(listener)
        } else {
            0
        };
        // SAFETY: Swift copies the label. All future callbacks use a registry handle.
        let view = unsafe {
            rnkit_canvas_create(
                surface.width,
                surface.height,
                surface.alt.as_ptr(),
                surface.alt.len(),
                key,
                events,
            )
        };
        (
            view,
            Self {
                view,
                key,
                cache: Cache::default(),
            },
        )
    }
    pub fn set(&mut self, scene: &Scene) {
        let (keep, ops) = self.cache.replace(scene);
        // SAFETY: The view outlives this binding. Swift consumes the fixed-layout
        // RNKitElement slice synchronously and copies all geometry into CGPath.
        unsafe { rnkit_canvas_paint(self.view, keep, ops.as_ptr(), ops.len()) };
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        if self.key != 0 {
            detach(self.key);
        }
    }
}
