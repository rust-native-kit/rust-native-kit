#![cfg(windows)]

use rust_native::windows::{
    self,
    sdk::{
        Microsoft::UI::Xaml::Controls::Panel,
        windows_core::{IInspectable, Interface},
    },
};
use std::ffi::c_void;

// A synchronous callback borrows these values only during creation.
// Keep this layout in sync with WindowSizeRequest in Program.cs.
#[repr(C)]
pub struct WindowSizeRequest {
    width: u16,
    height: u16,
    min_width: u16,
    min_height: u16,
    max_width: u16,
    max_height: u16,
    resizable: u8,
}

type CreateWindow = extern "C" fn(u64, *const u8, usize, *const WindowSizeRequest) -> u64;

/// # Safety
/// Call on the window thread with a live WinRT panel or null. The host
/// roots its callback delegates for the lifetime of this application.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_mount_window_with_options(
    root: *mut c_void,
    ticket: u64,
    create: CreateWindow,
    action: windows::WindowAction,
) -> u64 {
    // SAFETY: the host keeps the panel alive throughout this call.
    let Some(root) = (unsafe { IInspectable::from_raw_borrowed(&root) }) else {
        return 0;
    };
    root.cast::<Panel>()
        .and_then(|panel| {
            windows::mount_window_with_options(
                &panel,
                ticket,
                move |id, title, options| {
                    let (ptr, len) = title.map_or((std::ptr::null(), 0), |s| (s.as_ptr(), s.len()));
                    let (width, height) = options.size.unwrap_or_default();
                    let (min_width, min_height) = options.min_size.unwrap_or_default();
                    let (max_width, max_height) = options.max_size.unwrap_or_default();
                    let size = WindowSizeRequest {
                        width,
                        height,
                        min_width,
                        min_height,
                        max_width,
                        max_height,
                        resizable: u8::from(options.resizable),
                    };
                    Ok(create(id, ptr, len, &size))
                },
                action,
                rust_native::__private::host_entry(option_env!("RNKIT_LIVE_BUILD"), app::app),
            )
        })
        .unwrap_or_else(|error| {
            eprintln!("{error}");
            0
        })
}

/// # Safety
/// The host passes a terminated UTF-8 string on this window's UI thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_open_url(key: u64, url: *const std::ffi::c_char) -> u8 {
    if url.is_null() {
        return 0;
    }
    // SAFETY: The interop marshaler keeps its UTF-8 buffer alive for this call.
    let Ok(url) = unsafe { std::ffi::CStr::from_ptr(url) }.to_str() else {
        return 0;
    };
    u8::from(windows::open_url(key, url).unwrap_or_else(|error| {
        eprintln!("Could not show the requested screen: {error}");
        false
    }))
}

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_close(key: u64) {
    windows::close(key);
}
