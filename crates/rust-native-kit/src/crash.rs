//! What went wrong in an app that people already use.
//!
//! ```ignore
//! use rust_native::{crash, prelude::*};
//!
//! #[screen]
//! fn home() -> impl View {
//!     on_appear(|| {
//!         crash::start();
//!         task(async {
//!             for report in crash::pending() {
//!                 if send_report(report.clone()).await.is_ok() {
//!                     crash::forget(report.id);
//!                 }
//!             }
//!         });
//!     });
//!     text("Hello")
//! }
//! ```
//!
//! Nothing leaves the device by itself: `send_report` is a function of the
//! app. The system tells about a native crash some moments after the start.
pub use rnkit_crash::{CrashKind, CrashReport};

/// Keep a report of every panic and native crash from now on. False where
/// the app has no folder to keep them in.
#[rnkit_macros::builtin]
pub fn start() -> bool {
    let version = match crate::app::build() {
        Some(build) => format!("{} ({build})", crate::app::version()),
        None => crate::app::version(),
    };
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        rnkit_crash::start(&version);
        true
    }
    #[cfg(not(target_family = "wasm"))]
    {
        // Desktop apps share one folder for data, so the name has to differ.
        let name = crate::app::id().unwrap_or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|exe| Some(exe.file_stem()?.to_str()?.to_owned()))
                .unwrap_or_else(|| "rnkit-app".into())
        });
        let Ok(folder) = crate::storage::data_dir(&name).map(|dir| dir.join("crashes")) else {
            return false;
        };
        let started = rnkit_crash::start(&folder, &version).is_ok();
        #[cfg(target_os = "android")]
        if started {
            exits(&folder);
        }
        started
    }
    #[cfg(all(target_family = "wasm", not(target_os = "unknown")))]
    {
        let _ = version;
        false
    }
}

/// Android remembers why the app ended. Each end is reported once.
#[cfg(target_os = "android")]
fn exits(folder: &std::path::Path) {
    let mark = folder.join("last");
    let last = std::fs::read_to_string(&mark)
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok());
    let mut newest = last.unwrap_or(0);
    for exit in rnkit_android::storage::exits() {
        newest = newest.max(exit.time);
        // What happened before the first start with reports is not news.
        if last.is_none_or(|last| exit.time <= last) {
            continue;
        }
        let kind = if exit.hang {
            CrashKind::Hang
        } else {
            CrashKind::Native
        };
        rnkit_crash::add(kind, exit.message, exit.trace, String::new(), exit.time);
    }
    let _ = std::fs::write(mark, newest.to_string());
}

/// The reports that are still on the device, oldest first.
#[rnkit_macros::builtin]
pub fn pending() -> Vec<CrashReport> {
    #[cfg(any(
        not(target_family = "wasm"),
        all(target_arch = "wasm32", target_os = "unknown")
    ))]
    return rnkit_crash::pending();
    #[cfg(all(target_family = "wasm", not(target_os = "unknown")))]
    Vec::new()
}

/// Remove a report after it was sent.
#[rnkit_macros::builtin]
pub fn forget(id: String) {
    #[cfg(any(
        not(target_family = "wasm"),
        all(target_arch = "wasm32", target_os = "unknown")
    ))]
    rnkit_crash::forget(&id);
    #[cfg(all(target_family = "wasm", not(target_os = "unknown")))]
    let _ = id;
}
