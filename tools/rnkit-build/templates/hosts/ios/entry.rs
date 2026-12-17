#![cfg(target_os = "ios")]

use rnkit_platform::Registry;
use rust_native::{Host, ios::UIKit};
use std::ffi::c_void;

thread_local! { static WINDOWS: Registry<Host<UIKit>> = Registry::default(); }

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_open() -> u64 {
    let host = Host::new(UIKit::new);
    host.mount(rust_native::__private::host_entry(
        option_env!("RNKIT_LIVE_BUILD"),
        app::app,
    )());
    WINDOWS.with(|windows| windows.insert(host))
}

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_view(key: u64) -> *const c_void {
    WINDOWS
        .with(|windows| windows.get(key))
        .map_or(std::ptr::null(), |host| {
            host.with_runtime(|ui| std::ptr::from_ref(ui.renderer().root()).cast())
        })
}

/// # Safety
/// The scene provides a terminated UTF-8 string valid until this call returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_open_url(key: u64, url: *const std::ffi::c_char) -> u8 {
    if url.is_null() {
        return 0;
    }
    // SAFETY: Swift calls this within the URL string's withCString closure.
    let Ok(url) = unsafe { std::ffi::CStr::from_ptr(url) }.to_str() else {
        return 0;
    };
    u8::from(
        WINDOWS
            .with(|windows| windows.get(key))
            .is_some_and(|host| host.open_url(url)),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_close(key: u64) {
    if let Some(host) = WINDOWS.with(|windows| windows.remove(key)) {
        host.close();
    }
}
