//! The UI thread owns both the two child views and the gesture callback.
use rnkit_platform::{DrawerInput, Registry};
use std::ffi::c_void;
thread_local! { static ACTIONS:Registry<Box<dyn Fn()>>=Registry::default(); }

unsafe extern "C" {
    fn rnkit_drawer_new(root: *mut c_void, key: u64, action: extern "C" fn(u64)) -> *mut c_void;
    fn rnkit_drawer_mount(raw: *mut c_void, view: *mut c_void);
    #[cfg(target_os = "macos")]
    fn rnkit_sidebar_configure(raw: *mut c_void, width: u16, open: u8);
    #[cfg(target_os = "ios")]
    fn rnkit_drawer_configure(
        raw: *mut c_void,
        width: u16,
        radius: u16,
        edge: u16,
        duration: u32,
        open: u8,
        swipe: u8,
        haptics: u8,
        overlay: u8,
        scrim: u32,
        shadow: u32,
    );
    fn rnkit_drawer_drop(raw: *mut c_void);
}
extern "C" fn toggle(key: u64) {
    if let Some(action) = ACTIONS.with(|all| all.get(key)) {
        action()
    }
}
pub struct Binding {
    raw: *mut c_void,
    key: u64,
}
impl Binding {
    /// # Safety
    /// The root is a live native view on the main thread.
    pub unsafe fn new(root: *mut c_void, action: Box<dyn Fn()>) -> Self {
        let key = ACTIONS.with(|all| all.insert(action));
        // SAFETY: The caller supplies the view and we own the returned +1 object.
        let raw = unsafe { rnkit_drawer_new(root, key, toggle) };
        Self { raw, key }
    }
    /// # Safety
    /// The child must be mounted on this binding's root.
    pub unsafe fn mount(&self, child: *mut c_void) {
        // SAFETY: Both objects belong to the calling renderer.
        unsafe { rnkit_drawer_mount(self.raw, child) }
    }
    pub fn apply(&self, input: DrawerInput) {
        #[cfg(target_os = "macos")]
        if let DrawerInput::Sidebar { open, width } = input {
            // SAFETY: This binding holds the retained AppKit controller.
            unsafe { rnkit_sidebar_configure(self.raw, width.unwrap_or(0), open.into()) }
        }
        #[cfg(target_os = "ios")]
        if let DrawerInput::Surface {
            overlay,
            scrim,
            width,
            radius,
            edge,
            duration,
            open,
            swipe,
            haptics,
            shadow,
        } = input
        {
            // SAFETY: We own the handle for the lifetime of the call.
            unsafe {
                rnkit_drawer_configure(
                    self.raw,
                    width,
                    radius,
                    edge,
                    duration,
                    open.into(),
                    swipe.into(),
                    haptics.into(),
                    overlay.into(),
                    scrim,
                    shadow.unwrap_or(0),
                )
            }
        }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        ACTIONS.with(|all| all.remove(self.key));
        // SAFETY: Exactly balances the retained handle in new.
        unsafe { rnkit_drawer_drop(self.raw) }
    }
}
