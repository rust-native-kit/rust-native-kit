//! The places of views and a picture of their window, for development tools.
use rnkit_platform::screen::{Deliver, Picture};
use std::ffi::c_void;

unsafe extern "C" {
    fn rnkit_screen_size(view: *const c_void, out: *mut f32);
    fn rnkit_screen_frame(view: *const c_void, out: *mut f32) -> bool;
    fn rnkit_screen_picture(
        view: *const c_void,
        context: *mut c_void,
        deliver: extern "C" fn(*mut c_void, *const u8, usize),
    );
}

/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
pub unsafe fn size(view: *const c_void) -> [f32; 2] {
    let mut out = [0.; 2];
    // SAFETY: The caller lends the view, and Swift writes two values.
    unsafe { rnkit_screen_size(view, out.as_mut_ptr()) };
    out
}
/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
pub unsafe fn frame(view: *const c_void) -> Option<[f32; 4]> {
    let mut out = [0.; 4];
    // SAFETY: The caller lends the view, and Swift writes four values.
    unsafe { rnkit_screen_frame(view, out.as_mut_ptr()) }.then_some(out)
}
extern "C" fn deliver(context: *mut c_void, bytes: *const u8, len: usize) {
    // SAFETY: Swift passes the context of `picture` back exactly once.
    let done = unsafe { Box::from_raw(context.cast::<Deliver>()) };
    done((!bytes.is_null() && len > 0).then(|| Picture {
        format: "jpeg",
        // SAFETY: Swift lends the encoded picture for this call.
        bytes: unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec(),
    }));
}
/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
pub unsafe fn picture(view: *const c_void, done: Deliver) {
    let context = Box::into_raw(Box::new(done)).cast();
    // SAFETY: The callback takes the context back before this call returns.
    unsafe { rnkit_screen_picture(view, context, deliver) };
}
