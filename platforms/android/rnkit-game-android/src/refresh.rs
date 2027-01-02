//! Optional Android 11+ display-rate vote. The SDK continues to load on
//! API 26 through 29, where the entry point is absent.
use libloading::Library;
use ndk::native_window::NativeWindow;
use std::{ffi::c_void, sync::OnceLock};

type SetRate = unsafe extern "C" fn(*mut c_void, f32, i8) -> i32;
struct Api {
    _library: Library,
    set: SetRate,
}
fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        // SAFETY: libandroid is the process's system NDK library. It is
        // retained for the entire lifetime of the resolved function.
        let library = unsafe { Library::new("libandroid.so") }.ok()?;
        // SAFETY: The NDK declares ANativeWindow_setFrameRate with an
        // ANativeWindow*, float, int8_t and an int32_t return value.
        let set = unsafe {
            *library
                .get::<SetRate>(b"ANativeWindow_setFrameRate\0")
                .ok()?
        };
        Some(Api {
            _library: library,
            set,
        })
    })
    .as_ref()
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub enum RefreshSupport {
    #[default]
    Unknown,
    Unsupported,
    Submitted,
    Rejected(i32),
}
/// One per surface. Never retains the underlying Android window.
#[derive(Default, Debug)]
pub struct DisplayRequest {
    last: Option<(usize, u32)>,
    pub support: RefreshSupport,
}
impl DisplayRequest {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn apply(&mut self, window: &NativeWindow, rate: Option<u32>) -> RefreshSupport {
        let raw = window.ptr().as_ptr();
        let fps = rate.unwrap_or_default();
        let key = (raw as usize, fps);
        if self.last == Some(key) {
            return self.support;
        }
        self.last = Some(key);
        self.support = if let Some(api) = api() {
            // SAFETY: The borrowed NativeWindow owns a live NDK reference.
            // DEFAULT (0) permits variable-rate game content. A rate of
            // zero clears a previous request. The driver owns presentation.
            match unsafe { (api.set)(raw.cast(), fps as f32, 0) } {
                0 => RefreshSupport::Submitted,
                code => RefreshSupport::Rejected(code),
            }
        } else {
            RefreshSupport::Unsupported
        };
        self.support
    }
}
