//! Main-thread subscription to the native window, independent of its visible screen.
use rnkit_layout::{
    Appearance, ColorScheme, Locale, SafeArea, WindowMetrics, WindowReport, WindowSize,
};
use rnkit_platform::Registry;
use std::ffi::c_void;

type Report = extern "C" fn(u64, f32, f32, f32, f32, f32, f32, f32, f32, u8);
thread_local! {static WATCHERS:Registry<WindowReport>=Registry::default();}
unsafe extern "C" {
    fn rnkit_window_watch(root: *mut c_void, token: u64, report: Report) -> *mut c_void;
    fn rnkit_window_unwatch(raw: *mut c_void);
    fn rnkit_locale(out: *mut u8, capacity: usize) -> usize;
}
/// The first of the languages that the person chose, in their order.
fn locale() -> Locale {
    let mut name = [0u8; 64];
    // SAFETY: Swift writes at most the given count of bytes and returns it.
    let len = unsafe { rnkit_locale(name.as_mut_ptr(), name.len()) }.min(name.len());
    Locale::new(std::str::from_utf8(&name[..len]).unwrap_or_default())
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
            active: flags & 16 != 0,
            locale: locale(),
        });
    }
}
pub struct Watch {
    token: u64,
    raw: *mut c_void,
}
impl Watch {
    /// Only notify a drawing surface when the logical size or display scale
    /// changes. A new view can have zero bounds before its first layout.
    ///
    /// # Safety
    /// The same live main-thread view requirement as [Self::new].
    pub unsafe fn size(root: *mut c_void, changed: impl Fn(WindowSize, f32) + 'static) -> Self {
        let last = std::cell::Cell::new(None);
        let send = std::rc::Rc::new(move |metrics: WindowMetrics| {
            let size = (metrics.size, metrics.scale);
            if last.replace(Some(size)) != Some(size) {
                changed(size.0, size.1);
            }
        });
        // SAFETY: The caller provides the platform view on the UI thread.
        unsafe { Self::new(root, send) }
    }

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
