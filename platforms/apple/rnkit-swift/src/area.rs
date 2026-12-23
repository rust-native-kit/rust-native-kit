use rnkit_platform::{Edit, Registry};
use std::ffi::c_void;
type Listener = Box<dyn Fn(Edit)>;
type Report = extern "C" fn(u64, *const u8, usize);
thread_local! {static LISTENERS:Registry<Listener>=Registry::default();}
unsafe extern "C" {
    fn rnkit_area_create(
        token: u64,
        hint: *const u8,
        len: usize,
        report: Report,
        owner: *mut *mut c_void,
    ) -> *mut c_void;
    fn rnkit_area_write(owner: *mut c_void, text: *const u8, len: usize);
    fn rnkit_area_ink(owner: *mut c_void, color: u32);
    fn rnkit_area_release(owner: *mut c_void);
    fn rnkit_field_command(view: *mut c_void, command: u8);
    fn rnkit_field_selection(view: *mut c_void, ends: *mut u32) -> bool;
    fn rnkit_field_select(view: *mut c_void, from: u32, to: u32);
    #[cfg(target_os = "ios")]
    fn rnkit_field_handoff(view: *mut c_void);
}
extern "C" fn report(token: u64, ptr: *const u8, len: usize) {
    if let Some(f) = LISTENERS.with(|r| r.get(token)) {
        if ptr.is_null() {
            f(Edit::Composing)
        } else {
            // SAFETY: This private Swift callback passes an initialized UTF-8 buffer
            // of exactly len bytes for the duration of this synchronous call.
            let buffer = unsafe { std::slice::from_raw_parts(ptr, len) };
            f(Edit::Commit(String::from_utf8_lossy(buffer).into_owned()));
        }
    }
}
pub struct Binding {
    owner: *mut c_void,
    token: u64,
}
impl Binding {
    /// # Safety
    /// Main thread only. Take ownership of the returned +1 NSScrollView or UITextView.
    pub unsafe fn create(hint: &str, listener: Listener) -> (*mut c_void, Self) {
        let token = LISTENERS.with(|r| r.insert(listener));
        let mut owner = std::ptr::null_mut();
        // SAFETY: The native constructor copies the placeholder and fills owner.
        let ptr =
            unsafe { rnkit_area_create(token, hint.as_ptr(), hint.len(), report, &mut owner) };
        (ptr, Self { owner, token })
    }
    pub fn write(&self, text: &str) {
        // SAFETY: The owner is live on this thread and Swift copies the buffer.
        unsafe { rnkit_area_write(self.owner, text.as_ptr(), text.len()) }
    }
    pub fn ink(&self, color: u32) {
        // SAFETY: The retained owner is released only in drop.
        unsafe { rnkit_area_ink(self.owner, color) }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        LISTENERS.with(|r| r.remove(self.token));
        // SAFETY: Transfer our one retained owner to Swift for teardown.
        unsafe { rnkit_area_release(self.owner) }
    }
}

/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
pub unsafe fn field_command(view: *mut c_void, action: u8) {
    // SAFETY: Swift uses the borrowed view synchronously or captures it weakly.
    unsafe { rnkit_field_command(view, action) }
}

/// The chosen part in UTF-16, or None when nobody has been in the field. A
/// composition is finished and reported first.
///
/// # Safety
/// The pointer must borrow a live editor on the main thread.
pub unsafe fn selection(view: *mut c_void) -> Option<(u32, u32)> {
    let mut ends = [0; 2];
    // SAFETY: Swift writes the two numbers during this synchronous call.
    let known = unsafe { rnkit_field_selection(view, ends.as_mut_ptr()) };
    known.then_some((ends[0], ends[1]))
}

/// # Safety
/// The pointer must borrow a live editor on the main thread.
pub unsafe fn select(view: *mut c_void, from: u32, to: u32) {
    // SAFETY: Swift uses the borrowed view synchronously.
    unsafe { rnkit_field_select(view, from, to) }
}

/// # Safety
/// Borrow an editor on the main thread while the previous one is still attached.
#[cfg(target_os = "ios")]
pub unsafe fn handoff(view: *mut c_void) {
    // SAFETY: The call only uses the borrowed editor synchronously.
    unsafe { rnkit_field_handoff(view) }
}
