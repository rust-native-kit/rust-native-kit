//! Encode a request for Swift and find its reply again by number.
use rnkit_platform::{
    device::{Date, Permission, Reply, Request, Response},
    files::{Source, collect, elsewhere},
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    ffi::c_int,
};

type Report = extern "C" fn(u64, u8, *const u8, usize, f64, f64);
unsafe extern "C" {
    fn rnkit_device_call(
        op: c_int,
        a: *const u8,
        a_len: usize,
        b: *const u8,
        b_len: usize,
        number: i64,
        token: u64,
        report: Report,
    );
    fn rnkit_device_ready();
}
/// Listen for the notification that opened the app. Call on the main thread
/// when a window opens.
pub fn ready() {
    // SAFETY: The function takes nothing and only needs the main thread.
    unsafe { rnkit_device_ready() }
}
thread_local! {
    static WAITING: RefCell<HashMap<u64, Reply>> = RefCell::default();
    /// Picked files whose path is asked for, not what is in them.
    static COPIES: RefCell<HashSet<u64>> = RefCell::default();
    static NEXT: Cell<u64> = const { Cell::new(1) };
}

extern "C" fn report(token: u64, code: u8, bytes: *const u8, len: usize, x: f64, y: f64) {
    let bytes = if bytes.is_null() || len == 0 {
        &[]
    } else {
        // SAFETY: Swift lends this buffer for the duration of the call.
        unsafe { std::slice::from_raw_parts(bytes, len) }
    };
    let copy = COPIES.with_borrow_mut(|all| all.remove(&token));
    let response = match code {
        // The contents of a picked file take their time.
        10 => {
            let (name, path) = bytes.split_at((x as usize).min(len));
            let name = String::from_utf8_lossy(name).into_owned();
            let path = String::from_utf8_lossy(path).into_owned().into();
            // The picker of a phone hands over a copy of its own.
            let from = if cfg!(target_os = "ios") {
                Source::Copy(path)
            } else {
                Source::Path(path)
            };
            let folder = copy.then(|| std::env::temp_dir().join("rnkit-files"));
            if let Some(reply) = WAITING.with_borrow_mut(|all| all.remove(&token)) {
                elsewhere(move || collect(name, from, folder.as_deref()), reply);
            }
            return;
        }
        0 => Response::Done,
        1 => Response::Text(String::from_utf8_lossy(bytes).into_owned()),
        3 => Response::Index(x as u16),
        4 => Response::Date(Date::from_days(x as i64)),
        5 => Response::Minutes(x as u16),
        6 => Response::Point {
            latitude: x,
            longitude: y,
        },
        7 => {
            let (name, data) = bytes.split_at((x as usize).min(len));
            Response::File {
                name: String::from_utf8_lossy(name).into_owned(),
                bytes: data.to_vec(),
            }
        }
        8 => Response::Denied,
        9 => Response::Unsupported,
        _ => Response::Nothing,
    };
    let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
    if let Some(reply) = reply {
        reply(response);
    }
}

/// The code for these is only in an app that asks for the permission.
fn missing(request: &Request) {
    let (present, name) = match request {
        Request::TakePhoto | Request::Allow(Permission::Camera) => {
            (cfg!(feature = "camera"), "camera")
        }
        Request::Locate | Request::Allow(Permission::Location) => {
            (cfg!(feature = "location"), "location")
        }
        Request::Authenticate(_) => (cfg!(feature = "biometrics"), "biometrics"),
        Request::Allow(Permission::Microphone) | Request::Allowed(Permission::Microphone) => {
            (cfg!(feature = "microphone"), "microphone")
        }
        Request::Allow(Permission::Photos) | Request::Allowed(Permission::Photos) => {
            (cfg!(feature = "photos"), "photos")
        }
        _ => return,
    };
    if !present {
        eprintln!(
            "rnkit: add {name} = \"why the app needs it\" to [package.metadata.rnkit.permissions] in Cargo.toml"
        );
    }
}

const fn code(permission: Permission) -> i64 {
    match permission {
        Permission::Notifications => 0,
        Permission::Location => 1,
        Permission::Camera => 2,
        Permission::Microphone => 3,
        Permission::Photos => 4,
        _ => -1,
    }
}

/// Call on the main thread.
pub fn perform(request: Request, reply: Reply) {
    let none = String::new;
    let mut picks = false;
    missing(&request);
    let (op, a, b, number) = match request {
        // The kit keeps the time itself and never asks a platform to wait.
        Request::Wait(_) | Request::Hush(_) => return reply(Response::Unsupported),
        Request::Copy(text) => (0, text, none(), 0),
        Request::Paste => (1, none(), none(), 0),
        Request::Open(url) => (2, url, none(), 0),
        Request::Share(text) => (3, text, none(), 0),
        Request::Save { key, value, secure } => (if secure { 7 } else { 4 }, key, value, 0),
        Request::Load { key, secure } => (if secure { 8 } else { 5 }, key, none(), 0),
        Request::Remove { key, secure } => (if secure { 9 } else { 6 }, key, none(), 0),
        Request::Choose {
            title,
            items,
            selected,
        } => (
            10,
            title,
            items.join("\u{1f}"),
            selected.map_or(-1, i64::from),
        ),
        Request::PickDate(date) => (11, none(), none(), date.days()),
        Request::PickTime(minutes) => (12, none(), none(), minutes.into()),
        Request::Toast(text) => (13, text, none(), 0),
        Request::Notify { title, body } => (14, title, body, 0),
        Request::PickFile { types, copy } => {
            picks = copy;
            (15, types.join("\u{1f}"), none(), 0)
        }
        Request::TakePhoto => (16, none(), none(), 0),
        Request::Allow(permission) => (17, none(), none(), code(permission)),
        Request::Locate => (18, none(), none(), 0),
        Request::Authenticate(reason) => (19, reason, none(), 0),
        Request::Appearance { dark } => (21, none(), none(), dark.into()),
        Request::Haptic { selection } => (20, none(), none(), selection.into()),
        // 0 follows the window, 1 is light letters and 2 dark. 4 hides the bar.
        Request::StatusBar { light, hidden } => (
            22,
            none(),
            none(),
            match light {
                None => 0,
                Some(true) => 1,
                Some(false) => 2,
            } + 4 * i64::from(hidden),
        ),
        Request::Splash { keep } => (23, none(), none(), keep.into()),
        Request::Allowed(permission) => (24, none(), none(), code(permission)),
        Request::Settings => (25, none(), none(), 0),
        Request::Awake(on) => (26, none(), none(), on.into()),
        Request::Notice {
            id,
            title,
            body,
            link,
            after_ms,
        } => (
            27,
            id,
            [title, body, link.unwrap_or_default()].join("\u{1f}"),
            i64::try_from(after_ms).unwrap_or(i64::MAX),
        ),
        Request::CancelNotice(id) => (28, id, none(), 0),
        Request::Connection(known) => (
            29,
            none(),
            none(),
            known.map_or(-1, |now| now.code().into()),
        ),
    };
    let token = NEXT.replace(NEXT.get() + 1);
    WAITING.with_borrow_mut(|all| all.insert(token, reply));
    if picks {
        COPIES.with_borrow_mut(|all| all.insert(token));
    }
    // SAFETY: Called on the main thread. Swift copies both strings before it returns.
    unsafe {
        rnkit_device_call(
            op,
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            number,
            token,
            report,
        )
    }
}
