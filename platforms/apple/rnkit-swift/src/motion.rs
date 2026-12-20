//! The adapter owns one record per opted-in control, including reused rows.
use rnkit_animation::{Motion, MotionProbe, MotionReader};
use std::rc::Rc;
use std::{ffi::c_void, ptr::NonNull};
unsafe extern "C" {
    fn rnkit_motion_attach(view: *mut c_void) -> *mut c_void;
    fn rnkit_motion_apply(
        surface: *mut c_void,
        property: u8,
        value: f32,
        curve: u8,
        duration: u32,
        delay: u32,
        velocity: f32,
        points: *const f32,
    );
    #[cfg(target_os = "ios")]
    fn rnkit_motion_place(surface: *mut c_void, x: f32, y: f32);
    fn rnkit_motion_sample(surface: *mut c_void, property: u8) -> f32;
    fn rnkit_motion_detach(surface: *mut c_void);
}

struct Attachment(NonNull<c_void>);
pub struct Surface {
    attachment: Rc<Attachment>,
    readers: Vec<MotionReader>,
}
impl Surface {
    /// Borrow the AppKit container while this attachment remains alive.
    #[cfg(target_os = "macos")]
    pub fn container(&self) -> *mut c_void {
        self.attachment.0.as_ptr()
    }
    /// # Safety
    /// The pointer is a live UIView or NSView on the main thread. All calls,
    /// including drop, are made on that thread.
    pub unsafe fn attach(view: *mut c_void) -> Self {
        // SAFETY: The caller guarantees the correct native type and main thread.
        let raw = NonNull::new(unsafe { rnkit_motion_attach(view) }).expect("motion attachment");
        Self {
            attachment: Rc::new(Attachment(raw)),
            readers: Vec::new(),
        }
    }
    #[cfg(target_os = "macos")]
    pub fn ignore_hits(&self) {
        unsafe extern "C" {
            fn rnkit_motion_passive(raw: *mut c_void);
        }
        // SAFETY: this surface owns the Swift container until drop.
        unsafe { rnkit_motion_passive(self.attachment.0.as_ptr()) };
    }
    pub fn bind(&mut self, probe: MotionProbe) {
        let record = Rc::downgrade(&self.attachment);
        self.readers.push(probe.attach(move || {
            let record = record.upgrade()?;
            // SAFETY: Upgrading the main-thread record keeps Swift alive through this call.
            Some(unsafe { rnkit_motion_sample(record.0.as_ptr(), probe.property as u8) })
        }));
    }
    pub fn apply(&self, m: Motion) {
        let a = m.animation;
        // SAFETY: The Swift record is retained until drop. No references escape the call.
        unsafe {
            rnkit_motion_apply(
                self.attachment.0.as_ptr(),
                m.property as u8,
                m.target,
                a.curve() as u8,
                a.duration(),
                a.delay(),
                a.initial_velocity(),
                a.control_points().as_ptr(),
            )
        }
    }
    #[cfg(target_os = "ios")]
    pub fn place(&self, x: f32, y: f32) {
        // SAFETY: The retained record belongs to this control.
        unsafe { rnkit_motion_place(self.attachment.0.as_ptr(), x, y) }
    }
}
impl Drop for Attachment {
    fn drop(&mut self) {
        // SAFETY: Balance the single retained Swift record from attach.
        unsafe { rnkit_motion_detach(self.0.as_ptr()) }
    }
}
