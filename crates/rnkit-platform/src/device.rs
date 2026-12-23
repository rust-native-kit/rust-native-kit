//! Things that an app asks the system for. The host answers on the UI thread,
//! at once or after the person has chosen. A development guest has no system
//! of its own, so it hands the same request to the host that runs it.
use std::cell::{Cell, RefCell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Permission {
    Notifications,
    Location,
    Camera,
    Microphone,
    Photos,
}

/// How the device reaches the network. A connection can still be too weak to
/// use, so treat it as a hint and let the request decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Connection {
    Offline,
    Wifi,
    Cellular,
    Wired,
    /// Online in a way that the platform does not name.
    Other,
}
impl Connection {
    pub const fn online(self) -> bool {
        !matches!(self, Self::Offline)
    }
    #[doc(hidden)]
    pub const fn code(self) -> u16 {
        self as u16
    }
    #[doc(hidden)]
    pub const fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Offline,
            1 => Self::Wifi,
            2 => Self::Cellular,
            3 => Self::Wired,
            _ => Self::Other,
        }
    }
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
    /// Sunday is 0, Saturday is 6. This also works for dates before 1970.
    pub fn weekday(self) -> usize {
        (self.days() + 4).rem_euclid(7) as usize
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
    PickFile {
        /// Endings such as `pdf` and kinds such as `image/*`. None allows
        /// every file.
        types: Vec<String>,
        /// The path of a copy instead of the contents.
        copy: bool,
    },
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
    /// Answer after this many milliseconds. A development guest has no
    /// clock of its own, so its host keeps the time of a `sleep`.
    Wait(u32),
    /// The bar at the top of a phone. Its letters are light, dark or, with
    /// no choice, what the appearance of the window asks for.
    StatusBar {
        light: Option<bool>,
        hidden: bool,
    },
    /// Nobody in the guest listens to this number any more. An `#[api]`
    /// function that still sends to it hears that the listener is gone.
    Hush(u64),
    /// Leave the launch screen on top of the app, or take it away.
    Splash {
        keep: bool,
    },
    /// Whether the person has allowed something, without asking. `Nothing`
    /// means that nobody has asked yet.
    Allowed(Permission),
    /// The page of this app in the settings of the system.
    Settings,
    /// Keep the screen from going dark.
    Awake(bool),
    /// A notification with an identifier, now or after some time.
    Notice {
        id: String,
        title: String,
        body: String,
        link: Option<String>,
        after_ms: u64,
    },
    /// Take back a notification, shown or not.
    CancelNotice(String),
    /// Answers with the index of a [`Connection`] as soon as it is another
    /// one than this.
    Connection(Option<Connection>),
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
        #[cfg_attr(feature = "vm-wire", serde(with = "whole"))]
        bytes: Vec<u8>,
    },
    /// Nothing was stored, chosen or found.
    Nothing,
    /// The person or the system refused.
    Denied,
    /// This platform or device cannot do it.
    Unsupported,
    /// What a function of the app gave back, in its own encoding.
    Bytes(#[cfg_attr(feature = "vm-wire", serde(with = "whole"))] Vec<u8>),
    /// A copy of the picked file, which belongs to the app.
    Copy {
        name: String,
        path: String,
        size: u64,
    },
}

/// Bytes cross to a development guest in one piece. One by one, a file of
/// some megabytes would use up the steps that a guest may take.
#[cfg(feature = "vm-wire")]
mod whole {
    use serde::{Deserializer, Serializer, de};
    pub fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bytes(bytes)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
        struct Whole;
        impl de::Visitor<'_> for Whole {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E: de::Error>(self, bytes: &[u8]) -> Result<Vec<u8>, E> {
                Ok(bytes.to_vec())
            }
            fn visit_byte_buf<E: de::Error>(self, bytes: Vec<u8>) -> Result<Vec<u8>, E> {
                Ok(bytes)
            }
        }
        from.deserialize_byte_buf(Whole)
    }
}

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
    match request {
        // No platform is asked: the kit keeps the time itself.
        Request::Wait(ms) => clock::after(ms, Box::new(move || reply(Response::Done))),
        Request::Hush(listener) => {
            crate::api::hush(host::asking(), listener);
            reply(Response::Done)
        }
        request => match PERFORM.get() {
            Some(perform) => perform(request, Box::new(reply)),
            None => reply(Response::Unsupported),
        },
    }
}

/// Adapters say here how the device is connected, and requests wait here for
/// the next change.
#[doc(hidden)]
pub mod network {
    use super::{Connection, Reply, Response};
    use std::cell::{Cell, RefCell};
    type Waiting = Vec<(Option<Connection>, Reply)>;
    thread_local! {
        static NOW: Cell<Option<Connection>> = const { Cell::new(None) };
        static WAITING: RefCell<Waiting> = const { RefCell::new(Vec::new()) };
    }
    pub fn wait(known: Option<Connection>, reply: Reply) {
        match NOW.get() {
            Some(now) if Some(now) != known => reply(Response::Index(now.code())),
            _ => WAITING.with_borrow_mut(|all| all.push((known, reply))),
        }
    }
    pub fn changed(now: Connection) {
        NOW.set(Some(now));
        let (ready, rest) = WAITING
            .take()
            .into_iter()
            .partition::<Waiting, _>(|(known, _)| *known != Some(now));
        WAITING.set(rest);
        // An answer can ask again at once.
        for (_, reply) in ready {
            reply(Response::Index(now.code()));
        }
    }
}

/// A call on the UI thread after some time, for the `sleep` of a guest.
#[cfg(not(rnkit_vm_guest))]
pub mod clock {
    use std::cell::Cell;
    type Later = fn(u32, Box<dyn FnOnce()>);
    thread_local! {
        static LATER: Cell<Option<Later>> = const { Cell::new(None) };
    }
    /// A platform without threads, the browser, brings its own timer.
    pub fn install(later: Later) {
        LATER.set(Some(later));
    }
    pub(super) fn after(ms: u32, done: Box<dyn FnOnce()>) {
        if let Some(later) = LATER.get() {
            return later(ms, done);
        }
        #[cfg(not(target_arch = "wasm32"))]
        threads::after(ms, done);
        #[cfg(target_arch = "wasm32")]
        done();
    }

    /// A thread sleeps, and the UI thread runs what was waiting for it.
    #[cfg(not(target_arch = "wasm32"))]
    mod threads {
        use rnkit_dispatch::Subscription;
        use std::{
            cell::{Cell, RefCell},
            collections::HashMap,
            sync::{Arc, Mutex},
            time::Duration,
        };
        struct Timers {
            next: Cell<u64>,
            waiting: RefCell<HashMap<u64, Box<dyn FnOnce()>>>,
            due: Arc<Mutex<Vec<u64>>>,
            signal: Subscription,
        }
        thread_local! {
            static TIMERS: Timers = {
                let due = Arc::<Mutex<Vec<u64>>>::default();
                let ended = due.clone();
                Timers {
                    next: Cell::new(0),
                    waiting: RefCell::default(),
                    due,
                    signal: Subscription::new(move || {
                        let ended = std::mem::take(&mut *ended.lock().unwrap());
                        for id in ended {
                            let done = TIMERS.with(|t| t.waiting.borrow_mut().remove(&id));
                            if let Some(done) = done {
                                done()
                            }
                        }
                    }),
                }
            };
        }
        pub(super) fn after(ms: u32, done: Box<dyn FnOnce()>) {
            TIMERS.with(|timers| {
                let id = timers.next.replace(timers.next.get() + 1);
                timers.waiting.borrow_mut().insert(id, done);
                let (due, waker) = (timers.due.clone(), timers.signal.waker());
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(ms.into()));
                    due.lock().unwrap().push(id);
                    waker.wake();
                });
            });
        }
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
    type Listener = std::rc::Rc<dyn Fn(Response)>;
    thread_local! {
        static NEXT: Cell<u64> = const { Cell::new(1) };
        static WAITING: RefCell<HashMap<u64, Reply>> = RefCell::default();
        static LISTENING: RefCell<HashMap<u64, Listener>> = RefCell::default();
        static OUTBOX: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    }
    /// Hear every answer that the host gives under the number, until
    /// [`forget`]. An `#[api]` function sends them as often as it likes.
    pub fn listen(hear: impl Fn(Response) + 'static) -> u64 {
        let token = NEXT.replace(NEXT.get() + 1);
        LISTENING.with_borrow_mut(|all| all.insert(token, std::rc::Rc::new(hear)));
        token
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
        let listener = LISTENING.with_borrow_mut(|all| all.remove(&token));
        drop(listener);
    }
    pub fn take() -> Vec<Call> {
        OUTBOX.take()
    }
    /// Whether a request waits to leave with the next commands.
    pub fn pending() -> bool {
        OUTBOX.with_borrow(|all| !all.is_empty())
    }
    pub fn complete(token: u64, response: Response) {
        let reply = WAITING.with_borrow_mut(|all| all.remove(&token));
        if let Some(reply) = reply {
            return reply(response);
        }
        let listener = LISTENING.with_borrow(|all| all.get(&token).cloned());
        if let Some(hear) = listener {
            hear(response)
        }
    }
}

/// The host's side of a development guest. An answer can arrive while the
/// host is drawing, so it waits for the next turn of the UI thread.
pub mod host {
    use super::*;
    use std::{collections::BTreeMap, task::Waker};

    type Answers = Vec<(u64, Response)>;
    thread_local! {
        static GUEST: Cell<u64> = const { Cell::new(0) };
        static STARTING: Cell<Option<u64>> = const { Cell::new(None) };
        static LAST: Cell<u64> = const { Cell::new(0) };
        // Only the mounted guest and live candidates have mailboxes. A failed
        // candidate may have a higher number than the one still on screen.
        static READY: RefCell<BTreeMap<u64, Answers>> = RefCell::new(BTreeMap::from([(0, vec![])]));
        static WAKE: RefCell<Option<Waker>> = const { RefCell::new(None) };
    }
    pub fn on_answer(waker: Waker) {
        WAKE.replace(Some(waker));
    }

    /// A new guest counts its requests from the start. Forget the old ones.
    pub fn replaced() {
        let (guest, ()) = starting(|| ());
        replaced_by(guest);
    }

    /// Attribute requests made during the first render and the first batch of
    /// native commands to the same guest. Restore the caller even on unwind.
    pub fn with_guest<R>(guest: u64, run: impl FnOnce() -> R) -> R {
        struct Restore(Option<u64>);
        impl Drop for Restore {
            fn drop(&mut self) {
                STARTING.set(self.0);
            }
        }
        let _restore = Restore(STARTING.replace(Some(guest)));
        run()
    }

    /// Pair each start with either [`replaced_by`] or [`discard`].
    pub fn starting<R>(start: impl FnOnce() -> R) -> (u64, R) {
        let guest = LAST.get() + 1;
        LAST.set(guest);
        READY.with_borrow_mut(|all| all.insert(guest, vec![]));
        (guest, with_guest(guest, start))
    }

    /// A failed or superseded candidate, or a guest whose window closed.
    pub fn discard(guest: u64) {
        let removed = READY.try_with(|all| all.borrow_mut().remove(&guest));
        if let Ok(Some(_)) = removed {
            crate::api::retire(guest);
        }
    }

    /// Keep early replies to this guest. Release the previous guest only once
    /// the replacement has successfully installed its controls.
    pub fn replaced_by(guest: u64) {
        GUEST.set(guest);
        let older =
            READY.with_borrow(|all| all.range(..guest).map(|(&id, _)| id).collect::<Vec<_>>());
        for id in older {
            discard(id);
        }
    }
    pub fn perform(call: Call) {
        request(call.request, promise(call.token));
    }
    pub fn promise(token: u64) -> impl FnOnce(Response) + 'static {
        let send = stream(token);
        move |response| {
            send(response);
        }
    }
    /// The guest that asks right now: the one that starts, or else the one
    /// that runs.
    pub fn asking() -> u64 {
        STARTING.get().unwrap_or(GUEST.get())
    }
    /// The way of many answers to the guest that asks now, for a listener
    /// of [`guest::listen`]. It says whether that guest can still hear.
    pub fn stream(token: u64) -> impl Fn(Response) -> bool + 'static {
        let guest = asking();
        move |response| {
            let queued = READY.with_borrow_mut(|all| {
                let Some(answers) = all.get_mut(&guest) else {
                    return false;
                };
                answers.push((token, response));
                true
            });
            if queued && let Some(wake) = WAKE.with_borrow(Clone::clone) {
                wake.wake();
            }
            queued
        }
    }
    /// Leave early replies in the candidate's own queue until installation.
    pub fn answers() -> Vec<(u64, Response)> {
        READY.with_borrow_mut(|all| {
            all.get_mut(&GUEST.get())
                .map(std::mem::take)
                .unwrap_or_default()
        })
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
    fn the_kit_keeps_the_time_of_a_wait_without_a_platform() {
        let (tx, rx) = std::sync::mpsc::channel();
        let started = std::time::Instant::now();
        request(Request::Wait(30), move |answer| tx.send(answer).unwrap());
        // The answer comes on this thread, in a later turn of it.
        assert!(rx.try_recv().is_err());
        while rx.try_recv().is_err() {
            assert!(started.elapsed().as_secs() < 5, "the wait never ended");
            std::thread::sleep(std::time::Duration::from_millis(5));
            rnkit_dispatch::drain();
        }
        assert!(started.elapsed().as_millis() >= 30);
    }
    #[test]
    fn an_answer_reaches_only_the_guest_that_asked() {
        // The running guest asks, and a new one starts before the answer.
        host::replaced();
        let old = host::promise(7);
        let (next, early) = host::starting(|| host::promise(1));
        old(Response::Done);
        assert_eq!(host::answers(), vec![(7, Response::Done)]);
        // The new guest asked while it drew its first screen, and the answer
        // came before it was on the screen. It waits for the guest.
        early(Response::Text("early".into()));
        assert!(host::answers().is_empty());
        let late = host::promise(8);
        host::replaced_by(next);
        late(Response::Done);
        assert_eq!(host::answers(), vec![(1, Response::Text("early".into()))]);
        // A guest that started and never ran leaves nothing for the next one.
        let (_, lost) = host::starting(|| host::promise(1));
        lost(Response::Done);
        host::replaced();
        assert!(host::answers().is_empty());
    }

    #[test]
    fn rejected_candidates_leave_no_queued_or_late_answers() {
        host::replaced();
        let current = host::stream(7);
        let (id, (stream, late)) = host::starting(|| (host::stream(7), host::promise(8)));
        assert!(stream(Response::Done));
        host::discard(id);
        assert!(!stream(Response::Done));
        late(Response::Done);
        assert!(current(Response::Nothing));
        assert_eq!(host::answers(), [(7, Response::Nothing)]);
    }

    #[test]
    fn a_platform_without_an_adapter_answers_at_once() {
        let (tx, rx) = std::sync::mpsc::channel();
        request(Request::Paste, move |answer| tx.send(answer).unwrap());
        assert_eq!(rx.try_recv(), Ok(Response::Unsupported));
    }
}
