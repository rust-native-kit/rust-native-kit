//! Retained arranged children and a window-local native back interaction.
use rnkit_platform::Registry;
use std::ffi::c_void;
type Listener = Box<dyn Fn()>;
thread_local! {static LISTENERS: Registry<Listener>=Registry::default();}
unsafe extern "C" {
    #[cfg(target_os = "ios")]
    fn rnkit_page_transition(deck: *mut c_void, direction: i32);
    #[cfg(target_os = "ios")]
    fn rnkit_page_settle(root: *mut c_void);
    fn rnkit_page_set(
        host: *mut c_void,
        stack: *mut c_void,
        page: *mut c_void,
        previous: *mut c_void,
        visible: bool,
        ptr: *const u8,
        len: usize,
        token: u64,
        report: extern "C" fn(u64),
    ) -> *mut c_void;
    fn rnkit_page_release(owner: *mut c_void);
}
/// # Safety
/// The deck must be a live UIView retained by the main-thread renderer.
#[cfg(target_os = "ios")]
pub unsafe fn transition(deck: *mut c_void, direction: i32) {
    // SAFETY: Swift uses the borrowed view synchronously.
    unsafe { rnkit_page_transition(deck, direction) }
}

/// # Safety
/// The root must be a live UIView retained by the main-thread renderer.
#[cfg(target_os = "ios")]
pub unsafe fn settle(root: *mut c_void) {
    // SAFETY: Swift uses the borrowed view synchronously.
    unsafe { rnkit_page_settle(root) }
}

extern "C" fn back(token: u64) {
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
    /// All four arguments must refer to this main thread's retained views.
    /// The stack and page are native stack views. A null previous view disables back.
    pub unsafe fn set(
        host: *mut c_void,
        stack: *mut c_void,
        page: *mut c_void,
        previous: *mut c_void,
        visible: bool,
        title: &str,
        listener: impl Fn() + 'static,
    ) -> Option<Self> {
        let token = if visible && !previous.is_null() {
            LISTENERS.with(|r| r.insert(Box::new(listener)))
        } else {
            0
        };
        // SAFETY: Swift copies the title and retains the views it needs for a gesture.
        let owner = unsafe {
            rnkit_page_set(
                host,
                stack,
                page,
                previous,
                visible,
                title.as_ptr(),
                title.len(),
                token,
                back,
            )
        };
        if owner.is_null() {
            if token != 0 {
                LISTENERS.with(|r| r.remove(token));
            }
            return None;
        }
        Some(Self { owner, token })
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        LISTENERS.with(|r| r.remove(self.token));
        // SAFETY: This owner is produced by passRetained exactly once.
        unsafe { rnkit_page_release(self.owner) }
    }
}
