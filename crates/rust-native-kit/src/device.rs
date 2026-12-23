//! What the system offers besides the screen. Call these from a button or
//! another event. An answer for a screen that has closed is dropped.
#[cfg(not(target_family = "wasm"))]
pub use crate::storage::{AndroidWrappedKey, SecretStore, StorageError, data_dir};
pub use rnkit_platform::device::{Connection, Date, Permission};
use rnkit_platform::device::{Request, Response, request};

/// The system that owns the window, including when a screen runs in the VM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Platform {
    Ios,
    Android,
    MacOs,
    Windows,
    Web,
    Other,
}
impl Platform {
    pub const fn mobile(self) -> bool {
        matches!(self, Self::Ios | Self::Android)
    }
    pub const fn desktop(self) -> bool {
        matches!(self, Self::MacOs | Self::Windows)
    }
}

// These calls use the built-in host bridge. A guest is always wasm32 and
// normally optimized, even when the actual app is a mobile debug build.
#[rnkit_macros::builtin]
fn host_info() -> (u8, bool) {
    let os = match std::env::consts::OS {
        "ios" => 1,
        "android" => 2,
        "macos" => 3,
        "windows" => 4,
        _ if cfg!(target_arch = "wasm32") => 5,
        _ => 0,
    };
    (os, cfg!(debug_assertions))
}

pub fn platform() -> Platform {
    match host_info().0 {
        1 => Platform::Ios,
        2 => Platform::Android,
        3 => Platform::MacOs,
        4 => Platform::Windows,
        5 => Platform::Web,
        _ => Platform::Other,
    }
}

/// Whether the installed native app was built with debug assertions.
pub fn development() -> bool {
    host_info().1
}

#[rnkit_macros::builtin]
fn local_date() -> (i32, u8, u8) {
    #[cfg(not(target_family = "wasm"))]
    {
        use chrono::{Datelike, Local};
        let now = Local::now();
        (now.year(), now.month() as u8, now.day() as u8)
    }
    #[cfg(target_family = "wasm")]
    {
        let now = js_sys::Date::new_0();
        (
            now.get_full_year() as i32,
            (now.get_month() + 1) as u8,
            now.get_date() as u8,
        )
    }
}

/// The current day in the device's local time zone. Read again on resume.
pub fn today() -> Date {
    let (year, month, day) = local_date();
    Date::new(year, month, day)
}

/// Keep the answer inside the screen that asked, and draw its changes.
fn ask(question: Request, answer: impl FnOnce(Response) + 'static) {
    let owner = rnkit_lifecycle::try_updater();
    request(question, move |response| match owner {
        Some(owner) => drop(owner.run(|| answer(response))),
        None => answer(response),
    });
}
fn tell(question: Request) {
    request(question, |_| {});
}

pub mod clipboard {
    use super::*;
    pub fn copy(text: impl Into<String>) {
        tell(Request::Copy(text.into()));
    }
    /// None when the clipboard holds no text or the person refused.
    pub fn paste(read: impl FnOnce(Option<String>) + 'static) {
        ask(Request::Paste, move |r| read(text(r)));
    }
}

/// Small text values that stay after the app has closed.
pub mod storage {
    use super::*;
    pub fn save(key: impl Into<String>, value: impl Into<String>) {
        let (key, value, secure) = (key.into(), value.into(), false);
        tell(Request::Save { key, value, secure });
    }
    pub fn load(key: impl Into<String>, read: impl FnOnce(Option<String>) + 'static) {
        let (key, secure) = (key.into(), false);
        ask(Request::Load { key, secure }, move |r| read(text(r)));
    }
    pub fn remove(key: impl Into<String>) {
        let (key, secure) = (key.into(), false);
        tell(Request::Remove { key, secure });
    }
}

/// The keychain of the system, for tokens and passwords. `saved` is false
/// where the platform has none, such as on the web.
pub mod secrets {
    use super::*;
    pub fn save(
        key: impl Into<String>,
        value: impl Into<String>,
        saved: impl FnOnce(bool) + 'static,
    ) {
        let (key, value, secure) = (key.into(), value.into(), true);
        ask(Request::Save { key, value, secure }, move |r| {
            saved(r == Response::Done)
        });
    }
    pub fn load(key: impl Into<String>, read: impl FnOnce(Option<String>) + 'static) {
        let (key, secure) = (key.into(), true);
        ask(Request::Load { key, secure }, move |r| read(text(r)));
    }
    pub fn remove(key: impl Into<String>) {
        let (key, secure) = (key.into(), true);
        tell(Request::Remove { key, secure });
    }
}

fn text(response: Response) -> Option<String> {
    match response {
        Response::Text(text) => Some(text),
        _ => None,
    }
}

/// Open a web page, mail address or another app.
pub fn open_link(url: impl Into<String>) {
    tell(Request::Open(url.into()));
}
/// Show the system's share panel.
pub fn share(text: impl Into<String>) {
    tell(Request::Share(text.into()));
}
/// A short message that disappears by itself.
pub fn toast(message: impl Into<String>) {
    tell(Request::Toast(message.into()));
}

/// Let the person pick one item from a native menu.
pub fn choose<T: Into<String>>(
    title: impl Into<String>,
    items: impl IntoIterator<Item = T>,
    selected: Option<usize>,
    picked: impl FnOnce(usize) + 'static,
) {
    let request = Request::Choose {
        title: title.into(),
        items: items.into_iter().map(Into::into).collect(),
        selected: selected.and_then(|n| u16::try_from(n).ok()),
    };
    ask(request, move |r| {
        if let Response::Index(index) = r {
            picked(index.into());
        }
    });
}
pub fn pick_date(start: Date, picked: impl FnOnce(Date) + 'static) {
    ask(Request::PickDate(start), move |r| {
        if let Response::Date(date) = r {
            picked(date);
        }
    });
}
/// Hour and minute on a 24-hour clock.
pub fn pick_time(hour: u8, minute: u8, picked: impl FnOnce(u8, u8) + 'static) {
    let start = (u16::from(hour) * 60 + u16::from(minute)).min(1439);
    ask(Request::PickTime(start), move |r| {
        if let Response::Minutes(n) = r {
            picked((n / 60) as u8, (n % 60) as u8);
        }
    });
}

/// What became of a request that the person or the system can refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer<T> {
    Ok(T),
    /// Closed without a choice.
    Nothing,
    Denied,
    /// This platform or device cannot do it.
    Unsupported,
}
fn answer<T>(response: Response, read: impl FnOnce(Response) -> Option<T>) -> Answer<T> {
    match response {
        Response::Denied => Answer::Denied,
        Response::Unsupported => Answer::Unsupported,
        other => read(other).map_or(Answer::Nothing, Answer::Ok),
    }
}
fn done(response: Response) -> Answer<()> {
    answer(response, |r| (r == Response::Done).then_some(()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub bytes: Vec<u8>,
}
fn file(response: Response) -> Answer<File> {
    answer(response, |r| match r {
        Response::File { name, bytes } => Some(File { name, bytes }),
        _ => None,
    })
}
/// Read one file that the person picks. It can be of any size: the screen goes
/// on while the file is read. [`files`] can ask for some kinds of file only and
/// give the path of a copy instead of the bytes.
pub fn pick_file(read: impl FnOnce(Answer<File>) + 'static) {
    files().read(read)
}

/// A copy of a picked file in the folder for temporary files.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FileCopy {
    /// What the person calls it.
    pub name: String,
    /// It belongs to the app. Move it to keep it: the system can empty the
    /// folder, and the kit removes a copy after a day.
    pub path: std::path::PathBuf,
    pub size: u64,
}

/// What the person can pick. Finish it with [`read`](Self::read) or
/// [`copy`](Self::copy).
#[must_use]
#[derive(Debug, Clone, Default)]
pub struct FilePicker {
    types: Vec<String>,
}

/// Let the person pick a file.
///
/// ```no_run
/// use rust_native::device::{self, Answer};
///
/// device::files().types(["pdf", "docx", "image/*"]).copy(|answer| {
///     if let Answer::Ok(file) = answer {
///         println!("{} is at {}", file.name, file.path.display());
///     }
/// });
/// ```
pub fn files() -> FilePicker {
    FilePicker::default()
}
impl FilePicker {
    /// Show only these: endings such as `pdf`, or kinds such as `image/*`. A
    /// system that does not know one of them shows every file, so look at the
    /// name before you use what comes.
    pub fn types<T: Into<String>>(mut self, types: impl IntoIterator<Item = T>) -> Self {
        let plain = |name: String| name.trim_start_matches('.').to_owned();
        self.types = types.into_iter().map(|name| plain(name.into())).collect();
        self
    }
    /// The whole file in memory.
    pub fn read(self, read: impl FnOnce(Answer<File>) + 'static) {
        let request = Request::PickFile {
            types: self.types,
            copy: false,
        };
        ask(request, move |r| read(file(r)));
    }
    /// The path of a copy. Hand it to an [`api`](macro@crate::api) function to
    /// work with a large file: neither memory nor hot reload has to carry it.
    /// A browser has no such path and answers [`Answer::Unsupported`].
    pub fn copy(self, read: impl FnOnce(Answer<FileCopy>) + 'static) {
        let request = Request::PickFile {
            types: self.types,
            copy: true,
        };
        ask(request, move |r| {
            read(answer(r, |r| match r {
                Response::Copy { name, path, size } => Some(FileCopy {
                    name,
                    path: path.into(),
                    size,
                }),
                _ => None,
            }))
        });
    }
}
/// Take a picture with the system's camera screen. The answer is a JPEG.
pub fn take_photo(read: impl FnOnce(Answer<File>) + 'static) {
    ask(Request::TakePhoto, move |r| read(file(r)));
}
/// Show a notification now. Asks for the permission the first time.
pub fn notify(
    title: impl Into<String>,
    body: impl Into<String>,
    shown: impl FnOnce(Answer<()>) + 'static,
) {
    let (title, body) = (title.into(), body.into());
    ask(Request::Notify { title, body }, move |r| shown(done(r)));
}
pub fn allow(permission: Permission, read: impl FnOnce(Answer<()>) + 'static) {
    ask(Request::Allow(permission), move |r| read(done(r)));
}
/// What the person has said about a permission so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PermissionStatus {
    Allowed,
    /// The next `allow` shows the question of the system.
    NotAsked,
    /// The system no longer asks. Only its settings can change the answer.
    Denied,
    /// This platform has no such permission, or the app does not name it.
    Unsupported,
}
/// Read a permission without asking the person.
pub fn permission(permission: Permission, read: impl FnOnce(PermissionStatus) + 'static) {
    ask(Request::Allowed(permission), move |r| {
        read(match r {
            Response::Done => PermissionStatus::Allowed,
            Response::Nothing => PermissionStatus::NotAsked,
            Response::Denied => PermissionStatus::Denied,
            _ => PermissionStatus::Unsupported,
        })
    });
}
/// Open the page of this app in the settings of the system.
pub fn open_settings() {
    tell(Request::Settings);
}

/// Keep the screen on, as during a video or a recipe. Let it go again when
/// the screen that needs it closes.
pub fn keep_awake(on: bool) {
    tell(Request::Awake(on));
}

/// Follow how the device reaches the network. The value is `None` until the
/// platform has answered, and where it cannot tell.
pub fn connection() -> crate::State<Option<Connection>> {
    let now = crate::transient_state(|| None);
    follow(now, None);
    now
}
fn follow(now: crate::State<Option<Connection>>, known: Option<Connection>) {
    ask(Request::Connection(known), move |r| {
        if let Response::Index(code) = r {
            let next = Connection::from_code(code);
            now.set(Some(next));
            // The platform holds the next answer until something changes.
            follow(now, Some(next));
        }
    });
}

/// A notification of this device, now or later. A tap opens the app, and a
/// link reaches `on_open_url` like one from another app.
#[must_use]
#[derive(Clone, Debug)]
pub struct Notice {
    id: String,
    title: String,
    body: String,
    link: Option<String>,
    after: std::time::Duration,
}
impl Notice {
    /// A second notification with the same identifier replaces the first.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: String::new(),
            link: None,
            after: std::time::Duration::ZERO,
        }
    }
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }
    pub fn link(mut self, url: impl Into<String>) -> Self {
        self.link = Some(url.into());
        self
    }
    /// Show it after this time, also when the app is closed. The system may
    /// wait a few minutes longer to save power.
    pub fn after(mut self, time: std::time::Duration) -> Self {
        self.after = time;
        self
    }
    /// Asks for the permission the first time.
    pub fn send(self, sent: impl FnOnce(Answer<()>) + 'static) {
        let Self {
            id,
            title,
            body,
            link,
            after,
        } = self;
        let after_ms = after.as_millis().try_into().unwrap_or(u64::MAX);
        let request = Request::Notice {
            id,
            title,
            body,
            link,
            after_ms,
        };
        ask(request, move |r| sent(done(r)));
    }
}
/// Take back a notification that waits or is still shown.
pub fn cancel_notice(id: impl Into<String>) {
    tell(Request::CancelNotice(id.into()));
}

/// Latitude and longitude in degrees.
pub fn locate(read: impl FnOnce(Answer<(f64, f64)>) + 'static) {
    ask(Request::Locate, move |r| {
        read(answer(r, |r| match r {
            Response::Point {
                latitude,
                longitude,
            } => Some((latitude, longitude)),
            _ => None,
        }))
    });
}
/// Check a fingerprint, face or the device's own lock.
pub fn authenticate(reason: impl Into<String>, read: impl FnOnce(Answer<()>) + 'static) {
    ask(Request::Authenticate(reason.into()), move |r| read(done(r)));
}
