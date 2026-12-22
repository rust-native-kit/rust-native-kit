//! One file for each report. A crash leaves no time for more.
use crate::{CrashKind, CrashReport, KEPT, message};
use std::{
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

static STORE: OnceLock<(PathBuf, String)> = OnceLock::new();
static NEXT: AtomicU32 = AtomicU32::new(0);

/// Keep reports in this folder from now on. A second call does nothing.
pub fn start(folder: &Path, version: &str) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    if STORE.set((folder.to_owned(), version.to_owned())).is_err() {
        return Ok(());
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        add(
            CrashKind::Panic,
            message(info),
            trace(),
            version_now(),
            now(),
        );
        before(info);
    }));
    #[cfg(any(target_os = "ios", target_os = "macos"))]
    crate::apple::follow();
    Ok(())
}

fn version_now() -> String {
    STORE.get().map(|store| store.1.clone()).unwrap_or_default()
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64)
}

/// Write a report that another source delivered.
pub fn add(kind: CrashKind, message: String, trace: String, version: String, time: u64) {
    let Some((folder, _)) = STORE.get() else {
        return;
    };
    let id = format!("{time:016}-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let report = CrashReport {
        id: id.clone(),
        kind,
        message,
        trace,
        version,
        system: std::env::consts::OS.into(),
        time,
    };
    // Nothing can be done about a full disk while the app goes down.
    if let Ok(body) = serde_json::to_vec(&report) {
        let _ = fs::write(folder.join(format!("{id}.json")), body);
    }
}

fn files() -> Vec<PathBuf> {
    let Some((folder, _)) = STORE.get() else {
        return Vec::new();
    };
    let mut files: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();
    files
}

/// The reports that nobody has forgotten yet, oldest first.
pub fn pending() -> Vec<CrashReport> {
    let mut files = files();
    let old = files.len().saturating_sub(KEPT);
    for file in files.drain(..old) {
        let _ = fs::remove_file(file);
    }
    files
        .into_iter()
        .filter_map(|file| {
            let report = serde_json::from_slice(&fs::read(&file).ok()?);
            if report.is_err() {
                // The app ended in the middle of writing it.
                let _ = fs::remove_file(&file);
            }
            report.ok()
        })
        .collect()
}

/// Remove a report after it was sent.
pub fn forget(id: &str) {
    for file in files() {
        if file.file_stem().is_some_and(|name| name == id) {
            let _ = fs::remove_file(file);
        }
    }
}

/// The calls of this thread. A released app has no names in it, so each line
/// also has the address inside its file, which the symbols of the build turn
/// into a name and line later.
fn trace() -> String {
    let mut text = String::new();
    backtrace::trace(|frame| {
        let at = frame.ip() as usize;
        let (file, base) = module(frame);
        let _ = write!(text, "{file} +{:#x}", at.wrapping_sub(base));
        backtrace::resolve_frame(frame, |symbol| {
            if let Some(name) = symbol.name() {
                let _ = write!(text, " {name}");
            }
            if let (Some(file), Some(line)) = (symbol.filename(), symbol.lineno()) {
                let _ = write!(text, " ({}:{line})", file.display());
            }
        });
        text.push('\n');
        // A report stays small even after an endless recursion.
        text.len() < 32 * 1024
    });
    text
}

#[cfg(unix)]
fn module(frame: &backtrace::Frame) -> (String, usize) {
    // SAFETY: dladdr only reads the address and fills in the zeroed record.
    // The name it returns belongs to the loaded image, which stays loaded.
    unsafe {
        let mut info: libc::Dl_info = std::mem::zeroed();
        if libc::dladdr(frame.ip(), &mut info) == 0 || info.dli_fname.is_null() {
            return ("?".into(), 0);
        }
        let path = std::ffi::CStr::from_ptr(info.dli_fname).to_string_lossy();
        let name = path.rsplit('/').next().unwrap_or("?").to_owned();
        (name, info.dli_fbase as usize)
    }
}
#[cfg(not(unix))]
fn module(frame: &backtrace::Frame) -> (String, usize) {
    let base = frame.module_base_address().map_or(0, |base| base as usize);
    ("app".into(), base)
}
