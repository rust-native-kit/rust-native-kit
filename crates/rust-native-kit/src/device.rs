//! What the system offers besides the screen. Call these from a button or
//! another event. An answer for a screen that has closed is dropped.
pub use rnkit_platform::device::{Date, Permission};
use rnkit_platform::device::{Request, Response, request};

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
/// Read one file of at most 3 MB that the person picks.
pub fn pick_file(read: impl FnOnce(Answer<File>) + 'static) {
    ask(Request::PickFile, move |r| read(file(r)));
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
