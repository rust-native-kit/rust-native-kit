//! Two ways to show a screen on Windows. [`open`] creates the WinUI controls
//! in Rust, through the bindings of the Windows App SDK, and is the one that
//! can lend them to an app. `WinUIViews.cs`, next to this crate, applies the
//! same commands to controls that C# creates.
//!
//! On another system only [`Local`] is here, which calls nothing of Windows.

/// Where the C# part of the host is, for a tool that builds its own.
#[doc(hidden)]
pub const SOURCES: &str = env!("CARGO_MANIFEST_DIR");

#[cfg(all(windows, feature = "canvas"))]
mod canvas;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod device;
#[cfg(windows)]
pub use desktop::{CreateWindow, WindowAction, mount_window, mount_window_with_options};
#[cfg(windows)]
mod dialogs;
#[cfg(windows)]
mod environment;
#[cfg(windows)]
mod event;
#[cfg(windows)]
mod field;
#[cfg(windows)]
mod fonts;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod image;
#[cfg(windows)]
pub use image::image_cache;
#[cfg(windows)]
mod list;
mod local;
#[cfg(windows)]
mod motion;
#[cfg(windows)]
mod outside;
#[cfg(windows)]
mod pointer;
#[cfg(windows)]
mod swap;
#[cfg(all(windows, debug_assertions, not(doctest)))]
mod tools;
#[cfg(windows)]
mod views;
#[cfg(windows)]
pub use event::{Handler, on_event};
#[cfg(windows)]
pub use host::{close, open, open_url};
pub use local::Local;
/// The bindings that the view types in this crate come from.
#[cfg(windows)]
pub use rnkit_windows_sdk as sdk;
#[cfg(windows)]
pub use views::{NativeExt, Views, native, native_with_cleanup, watch_pointer};
