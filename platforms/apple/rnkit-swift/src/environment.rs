//! Main-thread subscription to the native window, independent of its visible screen.
use rnkit_layout::{Appearance, ColorScheme, SafeArea, WindowMetrics, WindowReport, WindowSize};
use rnkit_platform::Registry;
use std::ffi::c_void;

type Report = extern "C" fn(u64, f32, f32, f32, f32, f32, f32, f32, f32, u8);
thread_local! {static WATCHERS:Registry<WindowReport>=Registry::default();}
unsafe extern "C" {
    fn rnkit_window_watch(root: *mut c_void, token: u64, report: Report) -> *mut c_void;
    fn rnkit_window_unwatch(raw: *mut c_void);
}
extern "C" fn report(
    token: u64,
    width: f32,
    height: f32,
    top: f32,
    left: f32,
    bottom: f32,
    right: f32,
    scale: f32,
    text_scale: f32,
    flags: u8,
) {
    if let Some(send) = WATCHERS.with(|r| r.get(token)) {
        send(WindowMetrics {
            size: WindowSize { width, height },
            safe_area: SafeArea {
                top,
                left,
                bottom,
                right,
            },
            scale,
            text_scale,
            appearance: Appearance {
                scheme: if flags & 1 != 0 {
                    ColorScheme::Dark
                } else {
                    ColorScheme::Light
                },
                high_contrast: flags & 2 != 0,
            },
            right_to_left: flags & 4 != 0,
            reduce_motion: flags & 8 != 0,
        });
    }
}
pub struct Watch {
    token: u64,
    raw: *mut c_void,
}
impl Watch {
    /// # Safety
    /// The root is a live NSView or UIView of this host on its main thread.
    pub unsafe fn new(root: *mut c_void, signal: WindowReport) -> Self {
        let token = WATCHERS.with(|r| r.insert(signal));
        // SAFETY: Swift borrows the view and returns a retained observation.
        let raw = unsafe { rnkit_window_watch(root, token, report) };
        Self { token, raw }
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        WATCHERS.with(|r| r.remove(self.token));
        // SAFETY: Consumes the only retained observation and removes its listeners.
        unsafe {
            rnkit_window_unwatch(self.raw);
        }
    }
}
