//! Retained arranged children and a window-local native back interaction.
use rnkit_platform::Registry;
use std::{ffi::c_void, ptr::NonNull};
type Listener = Box<dyn Fn()>;
thread_local! {static LISTENERS: Registry<Listener>=Registry::default();}
unsafe extern "C" {
    #[cfg(target_os = "ios")]
    fn rnkit_page_transition(deck: *mut c_void, direction: i32);
    #[cfg(target_os = "ios")]
    fn rnkit_page_resign(editor: *mut c_void);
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
    fn rnkit_page_capture(
        deck: *mut c_void,
        old: *mut c_void,
        parts: *const f32,
        back: bool,
    ) -> *mut c_void;
    fn rnkit_page_play(swap: *mut c_void, page: *mut c_void);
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

/// # Safety
/// The editor belongs to this main-thread renderer and is still mounted.
#[cfg(target_os = "ios")]
pub unsafe fn resign(editor: *mut c_void) {
    // SAFETY: The caller retains the native editor through the call.
    unsafe { rnkit_page_resign(editor) }
}

/// The numbers that Swift reads for an app's own transition.
pub fn parts(motion: &rnkit_animation::PageMotion) -> [f32; 15] {
    let (a, b, rule) = (motion.enter, motion.exit, motion.animation);
    [
        a.x,
        a.y,
        a.opacity,
        a.scale,
        b.x,
        b.y,
        b.opacity,
        b.scale,
        f32::from(rule.curve() as u8),
        rule.duration() as f32,
        rule.delay() as f32,
        rule.control_points()[0],
        rule.control_points()[1],
        rule.control_points()[2],
        rule.control_points()[3],
    ]
}

/// A picture of the pages before a change, until the new page arrives.
pub struct Swap(NonNull<c_void>);
impl Swap {
    /// # Safety
    /// The deck and its old page must be live views of the main-thread renderer.
    pub unsafe fn capture(
        deck: *mut c_void,
        old: *mut c_void,
        motion: &rnkit_animation::PageMotion,
        back: bool,
    ) -> Option<Self> {
        // SAFETY: Swift copies the numbers and retains the deck it animates.
        let swap = unsafe { rnkit_page_capture(deck, old, parts(motion).as_ptr(), back) };
        // A detached/empty page has no snapshot. Never construct a Drop
        // guard for a missing owner: Swift consumes a retained instance.
        NonNull::new(swap).map(Self)
    }
    /// # Safety
    /// The page must be a live child of the captured deck.
    pub unsafe fn play(self, page: *mut c_void) {
        let swap = std::mem::ManuallyDrop::new(self);
        // SAFETY: Swift consumes the retained owner exactly once.
        unsafe { rnkit_page_play(swap.0.as_ptr(), page) }
    }
}
impl Drop for Swap {
    fn drop(&mut self) {
        // SAFETY: No page arrived. Swift consumes the owner and drops the picture.
        unsafe { rnkit_page_play(self.0.as_ptr(), std::ptr::null_mut()) }
    }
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
