//! Main-thread lifetime of one custom button. Swift owns no Rust pointers.
use rnkit_platform::{PressChange, Registry};
use std::ffi::c_void;
type Listener = Box<dyn Fn(Option<PressChange>)>;
thread_local! { static LISTENERS: Registry<Listener> = Registry::default(); }
unsafe extern "C" {
    fn rnkit_press_padding(view: *mut c_void, start: u16, top: u16, end: u16, bottom: u16);
    fn rnkit_press_paint(view: *mut c_void, background: u32, foreground: u32, radius: u16);
    fn rnkit_press_create(
        token: u64,
        observe: bool,
        styled: bool,
        report: extern "C" fn(u64, u8),
    ) -> *mut c_void;
    #[cfg(target_os = "ios")]
    fn rnkit_press_rebind(view: *mut c_void, token: u64);
    #[cfg(target_os = "ios")]
    fn rnkit_press_watch(view: *mut c_void);
    fn rnkit_press_attach(view: *mut c_void, child: *mut c_void, width: bool, height: bool);
    fn rnkit_press_label(view: *mut c_void, bytes: *const u8, len: usize);
}
extern "C" fn report(token: u64, code: u8) {
    if let Some(callback) = LISTENERS.with(|r| r.get(token)) {
        if code == 0 {
            callback(None)
        } else if let Some(change) = PressChange::from_wire(code) {
            callback(Some(change))
        }
    }
}
/// Remember a control of UIKit as the place for the next menu when it is pressed.
/// # Safety
/// Supply a live UIControl on the main thread.
#[cfg(target_os = "ios")]
pub unsafe fn watch(control: *mut c_void) {
    // SAFETY: The caller owns the control. UIKit does not retain the shared target.
    unsafe { rnkit_press_watch(control) }
}
pub struct Binding {
    view: *mut c_void,
    styled: bool,
    token: u64,
    #[cfg(target_os = "ios")]
    observe: bool,
}
impl Binding {
    /// # Safety
    /// Create on the main thread. Retain the returned button until the binding drops.
    pub unsafe fn create(observe: bool, styled: bool, listener: Listener) -> (*mut c_void, Self) {
        let token = LISTENERS.with(|r| r.insert(listener));
        // SAFETY: Swift creates a +1 native control on this UI thread.
        let view = unsafe { rnkit_press_create(token, observe, styled, report) };
        (
            view,
            Self {
                view,
                styled,
                token,
                #[cfg(target_os = "ios")]
                observe,
            },
        )
    }
    pub fn styled(&self) -> bool {
        self.styled
    }
    pub fn paint(&self, background: u32, foreground: u32, radius: u16) {
        // SAFETY: The renderer retains this native action for the life of the binding.
        unsafe { rnkit_press_paint(self.view, background, foreground, radius) }
    }
    pub fn padding(&self, start: u16, top: u16, end: u16, bottom: u16) {
        // SAFETY: The renderer retains this native action for the life of the binding.
        unsafe { rnkit_press_padding(self.view, start, top, end, bottom) }
    }
    /// A cached cell must retain no callback into its previous row.
    pub fn disconnect(&mut self) {
        if self.token != 0 {
            LISTENERS.with(|r| r.remove(self.token));
            self.token = 0;
        }
    }
    #[cfg(target_os = "ios")]
    pub fn rebind(&mut self, observe: bool, listener: Listener) -> bool {
        if self.observe != observe || self.token != 0 {
            return false;
        }
        self.token = LISTENERS.with(|r| r.insert(listener));
        // SAFETY: The cell holds the button on the main thread for this binding's lifetime.
        unsafe {
            rnkit_press_rebind(self.view, self.token);
        }
        true
    }
    /// # Safety
    /// Supply a live native view of the same toolkit on the UI thread.
    pub unsafe fn attach(&self, child: *mut c_void, fill_width: bool, fill_height: bool) {
        // SAFETY: Both views are live and the button retains its child.
        unsafe { rnkit_press_attach(self.view, child, fill_width, fill_height) }
    }
    pub fn label(&self, value: &str) {
        // SAFETY: The button outlives us and Swift copies the string synchronously.
        unsafe { rnkit_press_label(self.view, value.as_ptr(), value.len()) }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        self.disconnect();
    }
}
