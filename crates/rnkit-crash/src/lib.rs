#![doc = include_str!("../README.md")]
use serde::{Deserialize, Serialize};

#[cfg(any(target_os = "ios", target_os = "macos"))]
mod apple;
#[cfg(not(target_family = "wasm"))]
mod files;
#[cfg(not(target_family = "wasm"))]
pub use files::{add, forget, pending, start};
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
mod web;
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
pub use web::{forget, pending, start};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CrashKind {
    /// Rust code panicked. The app may have gone on, as after a failed task.
    Panic,
    /// The system ended the app because of an error outside Rust.
    Native,
    /// The app did not answer for a long time.
    Hang,
    /// A script of the page failed.
    Script,
}

/// One crash. The message can hold what the app put into it, so look at your
/// own panics before you send them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CrashReport {
    pub id: String,
    pub kind: CrashKind,
    pub message: String,
    /// The calls that led there. For a native crash it is what the system
    /// wrote, as JSON on Apple systems and as text on Android.
    pub trace: String,
    /// The app version and build that crashed, where that is known.
    pub version: String,
    /// `ios`, `android`, `macos`, `windows` or `wasm`.
    pub system: String,
    /// Milliseconds since 1970.
    pub time: u64,
}

/// The newest reports that stay on the device.
#[cfg(not(rnkit_vm_guest))]
const KEPT: usize = 20;

#[cfg(not(rnkit_vm_guest))]
fn message(info: &std::panic::PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let text = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("panic");
    match info.location() {
        Some(at) => format!("{text} ({}:{})", at.file(), at.line()),
        None => text.to_owned(),
    }
}
