//! Shared identity and lifetime for native input.
use rnkit_platform::{PointerBatch, PointerEvent, PointerKind, PointerPhase, Registry};
use std::ffi::c_void;
type Listener = Box<dyn Fn(PointerBatch)>;
thread_local! {static EVENTS: Registry<Listener> = Registry::default();}

#[repr(C)]
pub(super) struct Point {
    id: u64,
    ms: f64,
    x: f32,
    y: f32,
    pressure: f32,
    tilt_x: f32,
    tilt_y: f32,
    buttons: u32,
    phase: u8,
    kind: u8,
}
const _: () = {
    assert!(std::mem::size_of::<Point>() == 48);
    assert!(std::mem::offset_of!(Point, phase) == 40);
};

impl Point {
    fn event(&self) -> PointerEvent {
        let kind = match self.kind {
            1 => PointerKind::Touch,
            2 => PointerKind::Pen,
            3 => PointerKind::Mouse,
            4 => PointerKind::Eraser,
            _ => PointerKind::Unknown,
        };
        let phase = match self.phase {
            0 => PointerPhase::Down,
            1 => PointerPhase::Move,
            2 => PointerPhase::Up,
            4 => PointerPhase::Hover,
            _ => PointerPhase::Cancel,
        };
        PointerEvent::new(self.id, kind, phase, self.x, self.y, self.ms)
            .with_buttons(self.buttons)
            .with_pressure(self.pressure)
            .with_tilt(self.tilt_x, self.tilt_y)
    }
}
pub(super) extern "C" fn events(key: u64, points: *const Point, n: usize) {
    if n == 0 || points.is_null() {
        return;
    }
    if let Some(listener) = EVENTS.with(|all| all.get(key)) {
        // SAFETY: The matching Swift API lends a contiguous buffer of n
        // RNKitPoint records for exactly the duration of this synchronous call.
        let samples = unsafe { std::slice::from_raw_parts(points, n) };
        let batch = if n == 1 {
            PointerBatch::One(samples[0].event())
        } else {
            PointerBatch::Many(samples.iter().map(Point::event).collect())
        };
        listener(batch);
    }
}
pub(super) fn register(listener: Listener) -> u64 {
    EVENTS.with(|all| all.insert(listener))
}
pub(super) fn detach(key: u64) {
    EVENTS.with(|all| all.remove(key));
}

unsafe extern "C" {
    fn rnkit_input_attach(
        view: *mut c_void,
        key: u64,
        capture: u8,
        report: extern "C" fn(u64, *const Point, usize),
    ) -> *mut c_void;
    fn rnkit_input_detach(raw: *mut c_void);
    fn rnkit_input_deadline(key: u64, ms: u32, tick: extern "C" fn(u64));
}
pub struct Binding {
    raw: *mut c_void,
    key: u64,
}
impl Binding {
    /// # Safety
    /// The input object is a live UIKit or AppKit view on its UI thread.
    pub unsafe fn attach(view: *mut c_void, capture: bool, listener: Listener) -> Self {
        let key = register(listener);
        // SAFETY: Caller supplies the UI-thread view. Swift retains only an
        // opaque registration id for events and returns an owned recognizer.
        let raw = unsafe { rnkit_input_attach(view, key, capture.into(), events) };
        Self { raw, key }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        detach(self.key);
        // SAFETY: This value uniquely owns the +1 recognizer on the UI thread.
        unsafe { rnkit_input_detach(self.raw) }
    }
}
thread_local! {static TIMERS: Registry<Box<dyn Fn()>>=Registry::default();}
pub struct Timer(u64, std::marker::PhantomData<std::rc::Rc<()>>);
extern "C" fn tick(key: u64) {
    if let Some(f) = TIMERS.with(|t| t.remove(key)) {
        f()
    }
}
impl Timer {
    pub fn schedule(ms: u32, listener: impl Fn() + 'static) -> Self {
        let key = TIMERS.with(|t| t.insert(Box::new(listener)));
        // SAFETY: The native queue receives just an integer and static function.
        unsafe { rnkit_input_deadline(key, ms, tick) }
        Self(key, std::marker::PhantomData)
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        TIMERS.with(|t| t.remove(self.0));
    }
}
