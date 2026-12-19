//! Things that an app asks the system for. The host answers on the UI thread,
//! at once or after the person has chosen. A development guest has no system
//! of its own, so it hands the same request to the host that runs it.
use std::cell::{Cell, RefCell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Permission {
    Notifications,
    Location,
    Camera,
}

/// A day of the Gregorian calendar, without a time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}
impl Date {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
    /// Days since 1970-01-01. Adapters exchange dates in this form.
    #[doc(hidden)]
    pub fn days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let of_era = year.rem_euclid(400);
        let month = (i64::from(self.month) + 9) % 12;
        let of_year = (153 * month + 2) / 5 + i64::from(self.day) - 1;
        era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
    }
    #[doc(hidden)]
    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let of_era = z.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let month = (5 * of_year + 2) / 153;
        Self {
            year: (year + era * 400 + i64::from(month >= 10)) as i32,
            month: (if month < 10 { month + 3 } else { month - 9 }) as u8,
            day: (of_year - (153 * month + 2) / 5 + 1) as u8,
        }
    }
}
impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Request {
    Copy(String),
    Paste,
    Open(String),
    Share(String),
    Save {
        key: String,
        value: String,
        secure: bool,
    },
    Load {
        key: String,
        secure: bool,
    },
    Remove {
        key: String,
        secure: bool,
    },
    /// One item of a native menu.
    Choose {
        title: String,
        items: Vec<String>,
        selected: Option<u16>,
    },
    PickDate(Date),
    /// Minutes since midnight.
    PickTime(u16),
    Toast(String),
    Notify {
        title: String,
        body: String,
    },
    PickFile,
    TakePhoto,
    Allow(Permission),
    Locate,
    Authenticate(String),
    /// Show the whole window light or dark, whatever the system shows.
    Appearance {
        dark: bool,
    },
    /// A short tick for a changed selection, or a light tap.
    Haptic {
        selection: bool,
    },
    /// The bar at the top of a phone. Its letters are light, dark or, with
    /// no choice, what the appearance of the window asks for.
    StatusBar {
        light: Option<bool>,
        hidden: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum Response {
    Done,
    Text(String),
    Index(u16),
    Date(Date),
    Minutes(u16),
    Point {
        latitude: f64,
        longitude: f64,
    },
    File {
        name: String,
        bytes: Vec<u8>,
    },
    /// Nothing was stored, chosen or found.
    Nothing,
    /// The person or the system refused.
    Denied,
    /// This platform or device cannot do it.
    Unsupported,
}

/// The largest file that an answer carries.
pub const FILE_LIMIT: usize = 3 * 1024 * 1024;
pub type Reply = Box<dyn FnOnce(Response)>;
type Perform = fn(Request, Reply);

thread_local! {
    static PERFORM: Cell<Option<Perform>> = const { Cell::new(None) };
}

/// Each adapter registers itself when it creates its first window.
pub fn install(perform: Perform) {
    PERFORM.set(Some(perform));
}

pub fn request(request: Request, reply: impl FnOnce(Response) + 'static) {
    #[cfg(rnkit_vm_guest)]
    guest::send(request, Box::new(reply));
    #[cfg(not(rnkit_vm_guest))]
    match PERFORM.get() {
        Some(perform) => perform(request, Box::new(reply)),
        None => reply(Response::Unsupported),
    }
}

/// A request on its way from a development guest to its host.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Call {
    pub token: u64,
    pub request: Request,
}

#[cfg(rnkit_vm_guest)]
pub mod guest {
    use super::*;
    use std::collections::HashMap;
    thread_local! {
        static NEXT: Cell<u64> = const { Cell::new(1) };
        static WAITING: RefCell<HashMap<u64, Reply>> = RefCell::default();
        static OUTBOX: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    }
    pub(super) fn send(request: Request, reply: Reply) {
        let token = NEXT.replace(NEXT.get() + 1);
        WAITING.with_borrow_mut(|all| all.insert(token, reply));
        OUTBOX.with_borrow_mut(|all| all.push(Call { token, request }));
    }
    /// Wait for an answer that the host gives by itself, without a request
    /// that travels to it: something else carries the number, such as the
    /// source of an image that tells when its picture arrived.
    pub fn expect(reply: Reply) -> u64 {
        let token = NEXT.replace(NEXT.get() + 1);
        WAITING.with_borrow_mut(|all| all.insert(token, reply));
        token
    }
    /// Nobody waits for this answer any more.
    pub fn forget(token: u64) {
        let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
        drop(reply);
    }
    pub fn take() -> Vec<Call> {
        OUTBOX.take()
    }
    pub fn complete(token: u64, response: Response) {
        let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
        if let Some(reply) = reply {
            reply(response)
        }
    }
}

/// The host's side of a development guest. An answer can arrive while the
/// host is drawing, so it waits for the next turn of the UI thread.
pub mod host {
    use super::*;
    use std::task::Waker;
    thread_local! {
        static GUEST: Cell<u64> = const { Cell::new(0) };
        static READY: RefCell<Vec<(u64, Response)>> = const { RefCell::new(Vec::new()) };
        static WAKE: RefCell<Option<Waker>> = const { RefCell::new(None) };
    }
    pub fn on_answer(waker: Waker) {
        WAKE.replace(Some(waker));
    }
    /// A new guest counts its requests from the start. Forget the old ones.
    pub fn replaced() {
        GUEST.set(GUEST.get() + 1);
        READY.take();
    }
    pub fn perform(call: Call) {
        request(call.request, promise(call.token));
    }
    /// The way of one answer to the guest that runs now. A guest that came
    /// later counts from the start again and does not get it.
    pub fn promise(token: u64) -> impl FnOnce(Response) + 'static {
        let guest = GUEST.get();
        move |response| {
            if guest == GUEST.get() {
                READY.with_borrow_mut(|all| all.push((token, response)));
                WAKE.with_borrow(|wake| {
                    if let Some(wake) = wake {
                        wake.wake_by_ref();
                    }
                });
            }
        }
    }
    pub fn answers() -> Vec<(u64, Response)> {
        READY.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_round_trip_through_days() {
        assert_eq!(Date::new(1970, 1, 1).days(), 0);
        assert_eq!(Date::new(2026, 12, 17).days(), 20_804);
        for days in [-800_000, -1, 59, 60, 20_804, 11_016, 47_541] {
            assert_eq!(Date::from_days(days).days(), days);
        }
        assert_eq!(Date::from_days(11_016), Date::new(2000, 2, 29));
    }
    #[test]
    fn a_platform_without_an_adapter_answers_at_once() {
        let (tx, rx) = std::sync::mpsc::channel();
        request(Request::Paste, move |answer| tx.send(answer).unwrap());
        assert_eq!(rx.try_recv(), Ok(Response::Unsupported));
    }
}
