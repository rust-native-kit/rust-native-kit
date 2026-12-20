//! Entry point for a standalone macOS application.
pub use rnkit_macos::{
    AppKit, Application, NativeExt, native, native_with_cleanup, on_action, perform_click, run,
    run_with_window, sdk, send_button_action, watch_pointer, watch_size,
};
