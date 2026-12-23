//! The adapter owns the +1 view. Late notifications cannot reach a new mount.
use rnkit_platform::Registry;
use std::ffi::c_void;

type Report = extern "C" fn(u64, f64, f64);
type Listener = Box<dyn Fn(u32, u32)>;
thread_local! { static LISTENERS: Registry<Listener> = Registry::default(); }

unsafe extern "C" {
    fn rnkit_scroll_create(
        horizontal: bool,
        indicators: bool,
        bounce: bool,
        lock: bool,
        token: u64,
        report: Option<Report>,
    ) -> *mut c_void;
    fn rnkit_scroll_attach(
        view: *mut c_void,
        child: *mut c_void,
        fill_width: bool,
        fill_height: bool,
    );
    fn rnkit_scroll_to(view: *mut c_void, target: i64);
    fn rnkit_scroll_refreshing(view: *mut c_void, on: bool);
    fn rnkit_scroll_around(view: *mut c_void, ask: u8);
}

/// What a view asks of the scroll view around it. Send `Rest` only after
/// `Still`: it lets every finger scroll again.
///
/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
pub unsafe fn around(view: *mut c_void, ask: rnkit_layout::Around) {
    // SAFETY: Swift uses the borrowed view synchronously or captures it weakly.
    unsafe { rnkit_scroll_around(view, ask as u8) }
}

extern "C" fn report(token: u64, offset: f64, max: f64) {
    if let Some(callback) = LISTENERS.with(|r| r.get(token)) {
        callback(offset.round() as u32, max.round() as u32);
    }
}

pub struct Binding {
    view: *mut c_void,
    token: u64,
}
impl Binding {
    /// # Safety
    /// Use on the main thread and retain the returned +1 view until this binding drops.
    pub unsafe fn create(
        horizontal: bool,
        indicators: bool,
        bounce: bool,
        lock: bool,
        callback: Option<Listener>,
    ) -> (*mut c_void, Self) {
        let token = callback.map_or(0, |f| LISTENERS.with(|r| r.insert(f)));
        // SAFETY: The caller owns the native view and runs on the UI thread.
        let view = unsafe {
            rnkit_scroll_create(
                horizontal,
                indicators,
                bounce,
                lock,
                token,
                (token != 0).then_some(report),
            )
        };
        (view, Self { view, token })
    }
    /// # Safety
    /// Supply a live native view from the same toolkit on its UI thread.
    pub unsafe fn attach(&self, child: *mut c_void) {
        // SAFETY: Same attachment requirements, no minimum viewport.
        unsafe { self.attach_sized(child, false, false) }
    }
    /// # Safety
    /// Supply a live native view from the same toolkit on its UI thread.
    pub unsafe fn attach_sized(&self, child: *mut c_void, fill_width: bool, fill_height: bool) {
        // SAFETY: Both objects are live and the parent retains the child.
        unsafe { rnkit_scroll_attach(self.view, child, fill_width, fill_height) }
    }
    pub fn jump(&self, target: i64) {
        // SAFETY: Creation requires the view to outlive the binding.
        unsafe { rnkit_scroll_to(self.view, target) }
    }
    /// Let the person pull the content down, and show work or end it. Only
    /// iOS has such a control. A pull arrives as a position without end.
    pub fn refreshing(&self, on: bool) {
        // SAFETY: Creation requires the view to outlive the binding.
        unsafe { rnkit_scroll_refreshing(self.view, on) }
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        if self.token != 0 {
            LISTENERS.with(|r| r.remove(self.token));
        }
    }
}
