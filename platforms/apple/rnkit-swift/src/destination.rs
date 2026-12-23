use rnkit_platform::Registry;
use std::ffi::c_void;
type Listener = Box<dyn Fn()>;
type Report = extern "C" fn(u64);
thread_local! {static LISTENERS: Registry<Listener>=Registry::default();}
/// # Safety
/// Pass a live root NSView or UIView once, on its UI thread.
pub unsafe fn observe_outside_taps(root: *mut c_void) {
    // SAFETY: The root retains the recognizer. Swift only borrows the pointer.
    unsafe { rnkit_observe_outside_taps(root) };
}
unsafe extern "C" {
    fn rnkit_observe_outside_taps(root: *mut c_void);
    fn rnkit_destination_create(
        flags: u16,
        token: u64,
        report: Report,
        out: *mut *mut c_void,
    ) -> *mut c_void;
    #[cfg(target_os = "ios")]
    fn rnkit_destination_sheet(
        owner: *mut c_void,
        height: i32,
        limit: i32,
        color: i64,
        radius: i32,
        grabber: i32,
        tint: i64,
        width: i32,
    );
    fn rnkit_destination_title(owner: *mut c_void, ptr: *const u8, len: usize);
    fn rnkit_destination_mount(owner: *mut c_void, child: *mut c_void);
    fn rnkit_destination_show(owner: *mut c_void, root: *mut c_void);
    fn rnkit_destination_release(owner: *mut c_void);
}
extern "C" fn cancelled(token: u64) {
    if let Some(report) = LISTENERS.with(|r| r.get(token)) {
        report();
    }
}
pub struct Binding {
    owner: *mut c_void,
    token: u64,
}
impl Binding {
    /// # Safety
    /// Main thread only. The caller owns the returned +1 platform view.
    pub unsafe fn create(flags: u16, listener: Listener) -> (*mut c_void, Self) {
        let token = LISTENERS.with(|r| r.insert(listener));
        let mut owner = std::ptr::null_mut();
        // SAFETY: The private constructor fills the owner and retains it until release.
        let view = unsafe { rnkit_destination_create(flags, token, cancelled, &mut owner) };
        (view, Self { owner, token })
    }
    #[cfg(target_os = "ios")]
    pub fn sheet(
        &self,
        height: i32,
        limit: i32,
        color: Option<u32>,
        radius: Option<u16>,
        (grabber, tint): (Option<bool>, Option<u32>),
        width: Option<u16>,
    ) {
        // SAFETY: The binding owns a live UIKit destination on the main thread.
        unsafe {
            rnkit_destination_sheet(
                self.owner,
                height,
                limit,
                color.map_or(-1, i64::from),
                radius.map_or(-1, i32::from),
                grabber.map_or(-1, i32::from),
                tint.map_or(-1, i64::from),
                width.map_or(-1, i32::from),
            )
        }
    }
    pub fn title(&self, title: &str) {
        // SAFETY: Swift copies the borrowed UTF-8 bytes before returning.
        unsafe { rnkit_destination_title(self.owner, title.as_ptr(), title.len()) }
    }
    /// # Safety
    /// The argument must be a live, main-thread native view of this platform.
    pub unsafe fn mount(&self, child: *mut c_void) {
        // SAFETY: The caller lends the child and the host retains its content.
        unsafe { rnkit_destination_mount(self.owner, child) }
    }
    /// # Safety
    /// The root belongs to this window and is alive on the main thread.
    pub unsafe fn show(&self, root: *mut c_void) {
        // SAFETY: The platform resolves the presenter from the borrowed root.
        unsafe { rnkit_destination_show(self.owner, root) }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        LISTENERS.with(|r| r.remove(self.token));
        // SAFETY: This binding owns exactly one Swift destination.
        unsafe { rnkit_destination_release(self.owner) }
    }
}
