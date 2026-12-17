//! An app process on Android has no terminal. Send what it prints to the
//! system log, where `rnkit dev` and Logcat can read it.
use std::{
    ffi::{CStr, CString, c_char, c_int},
    io::{self, BufRead, BufReader},
    os::fd::AsRawFd,
    sync::Once,
};

/// The tag of every line in the system log.
pub const TAG: &CStr = c"rnkit";
const INFO: c_int = 4;
/// Logd cuts an entry of about 4 KiB, including its header and tag.
const LINE: usize = 3800;

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}
unsafe extern "C" {
    fn dup2(from: c_int, to: c_int) -> c_int;
}

fn write(line: &[u8]) {
    let text = String::from_utf8_lossy(line).replace('\0', " ");
    let mut rest = text.trim_end_matches(['\r', '\n']);
    while !rest.is_empty() {
        let end = (0..=LINE.min(rest.len()))
            .rev()
            .find(|at| rest.is_char_boundary(*at))
            .unwrap_or(rest.len());
        let (part, next) = rest.split_at(end);
        if let Ok(part) = CString::new(part) {
            // SAFETY: Both are NUL-terminated strings that outlive the call.
            unsafe { __android_log_write(INFO, TAG.as_ptr(), part.as_ptr()) };
        }
        rest = next;
    }
}

/// Redirect standard output and error once for this process.
pub fn redirect() {
    static START: Once = Once::new();
    START.call_once(|| {
        let start = || -> io::Result<()> {
            let (reader, writer) = io::pipe()?;
            for stream in [1, 2] {
                // SAFETY: The pipe is open. Replacing the two standard streams
                // does not invalidate any descriptor owned by Rust.
                if unsafe { dup2(writer.as_raw_fd(), stream) } < 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            std::thread::Builder::new()
                .name("rnkit-output".into())
                .spawn(move || {
                    let mut reader = BufReader::new(reader);
                    let mut line = Vec::new();
                    while reader.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
                        // The graphics driver of an emulator also prints here.
                        if !line.starts_with(b"s_gl") {
                            write(&line);
                        }
                        line.clear();
                    }
                })?;
            Ok(())
        };
        if let Err(error) = start() {
            write(format!("cannot read the app's output: {error}").as_bytes());
        }
    });
}
