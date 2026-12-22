//! Keep the launch screen until the first screen has something to show.
//!
//! ```no_run
//! use rust_native::{prelude::*, splash};
//!
//! #[screen]
//! fn home() -> impl View {
//!     let ready = state(|| false);
//!     splash::keep();
//!     on_appear(move || {
//!         device::storage::load("session", move |_| {
//!             ready.set(true);
//!             splash::hide();
//!         });
//!     });
//!     text(move || if ready.get() { "Hello" } else { "" })
//! }
//! ```
//!
//! Cargo.toml describes the screen under `[package.metadata.rnkit.splash]`.
use rnkit_platform::device::{Request, request};

/// Call while the first screen is built. Later the launch screen is gone and
/// the call does nothing, as on a desktop and in a browser. Every path has to
/// reach [`hide`], or the app stays behind its launch screen.
pub fn keep() {
    request(Request::Splash { keep: true }, |_| {});
}
/// Show the app.
pub fn hide() {
    request(Request::Splash { keep: false }, |_| {});
}
