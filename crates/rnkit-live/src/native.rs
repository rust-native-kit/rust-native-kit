//! Development transport. Decode and publish on a background thread.
//! A single bounded message crosses to the UI for each immutable edit.
#[cfg(all(target_os = "ios", debug_assertions))]
#[path = "paired.rs"]
mod paired;
use super::Client;
use rnkit_animation::AnimationClock;
use rnkit_live_protocol::{
    Patch, Receipt,
    module::{LIMIT, ModuleEdit},
    restore::{Capture, RESTORE_LIMIT, Snapshot},
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

#[cfg(target_os = "android")]
thread_local! {static CACHE:std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
#[cfg(target_os = "android")]
pub fn set_cache(path: String) {
    CACHE.set(Some(PathBuf::from(path)));
}

#[cfg(target_os = "android")]
fn file() -> Option<PathBuf> {
    CACHE
        .with_borrow(Clone::clone)
        .map(|p| p.join("rnkit-live.json"))
}
#[cfg(not(target_os = "android"))]
fn file() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("RNKIT_LIVE_FILE")?);
    #[cfg(target_os = "ios")]
    if path == Path::new("rnkit-live.json") {
        return Some(
            PathBuf::from(std::env::var_os("HOME")?)
                .join("Library/Caches")
                .join(path),
        );
    }
    Some(path)
}

fn limited(file: &Path, max: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(file)
        .ok()?
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= max).then_some(bytes)
}

/// The host consumes a small handoff once, before constructing its first screen.
pub(super) fn take(stamp: &str) -> Option<Snapshot> {
    let path = file()?.with_file_name(Capture::file(stamp)?);
    let bytes = limited(&path, RESTORE_LIMIT)?;
    let _ = fs::remove_file(path);
    Snapshot::decode(&bytes, stamp)
}

enum Outgoing {
    Text(String, String),
    #[cfg(all(debug_assertions, not(doctest)))]
    Probe(Box<rnkit_inspect_protocol::Answer>),
}
impl Outgoing {
    fn encode(self) -> (String, String) {
        match self {
            Self::Text(name, body) => (name, body),
            #[cfg(all(debug_assertions, not(doctest)))]
            Self::Probe(answer) => (
                rnkit_inspect_protocol::Probe::FILE.to_owned(),
                answer.encode(),
            ),
        }
    }
}

enum Incoming {
    #[cfg(all(debug_assertions, not(doctest)))]
    Probe(Box<rnkit_inspect_protocol::Probe>),
    Module(ModuleEdit),
    Retry(rnkit_live_protocol::module::Retry),
    Patch(Patch),
    Capture(Capture),
}
impl Incoming {
    #[cfg(all(target_os = "ios", debug_assertions))]
    fn is_edit(&self) -> bool {
        matches!(self, Self::Module(_) | Self::Retry(_) | Self::Patch(_))
    }
    fn decode(bytes: &[u8]) -> Option<Self> {
        if let Some(request) = rnkit_live_protocol::module::Retry::decode(bytes) {
            return Some(Self::Retry(request));
        }
        if let Some(edit) = ModuleEdit::decode(bytes) {
            return Some(Self::Module(edit));
        }
        if let Some(patch) = Patch::decode(bytes) {
            return Some(Self::Patch(patch));
        }
        #[cfg(all(debug_assertions, not(doctest)))]
        if let Some(request) = rnkit_inspect_protocol::Probe::decode(bytes) {
            return Some(Self::Probe(Box::new(request)));
        }
        Capture::decode(bytes).map(Self::Capture)
    }
    fn handle(self, owner: &Client) -> Option<Outgoing> {
        match self {
            #[cfg(all(debug_assertions, not(doctest)))]
            Self::Probe(request) => {
                let build = owner.build.borrow();
                Some(Outgoing::Probe(Box::new(rnkit_inspect::handle(
                    *request,
                    build.as_deref()?,
                ))))
            }
            Self::Module(edit) => Some(Outgoing::Text(
                Receipt::FILE.into(),
                owner.module(edit).encode(),
            )),
            Self::Retry(request) => Some(Outgoing::Text(
                Receipt::FILE.into(),
                owner.retry(request).encode(),
            )),
            Self::Patch(patch) => {
                let mut status = Receipt {
                    build: patch.build.clone(),
                    sequence: patch.sequence,
                    mounted: 0,
                    stopped: false,
                    deferred: false,
                    api: String::new(),
                    accepted: false,
                };
                status.accepted = owner.accept(patch);
                if status.accepted {
                    status.mounted = owner.registry.borrow().updated;
                }
                Some(Outgoing::Text(Receipt::FILE.into(), status.encode()))
            }
            Self::Capture(request) => Some(Outgoing::Text(
                Capture::file(&request.next)?,
                owner.capture(&request)?,
            )),
        }
    }
}

/// All generated names are fixed or validated in Capture::file. A partial
/// response must never be visible to a restarting host.
fn respond(path: &Path, body: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("next");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let result = file.write_all(body.as_bytes());
    drop(file);
    let result = result.and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

type Delivery = (Incoming, mpsc::Sender<Outgoing>);
/// A save waits for half of this on average. Reading the time of one file
/// takes microseconds, and only development builds do it.
const POLL: Duration = Duration::from_millis(8);

pub(super) struct Channel {
    worker: thread::Thread,
    stopped: Arc<AtomicBool>,
    patches: mpsc::Receiver<Delivery>,
    _subscription: rnkit_dispatch::Subscription,
}
impl Drop for Channel {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.worker.unpark();
    }
}

impl Channel {
    pub(super) fn start(owner: &Rc<Client>, _clock: AnimationClock) -> Option<Self> {
        let path = file()?;
        if !rnkit_dispatch::is_installed() {
            return None;
        }
        let client = Rc::downgrade(owner);
        let subscription = rnkit_dispatch::Subscription::new(move || {
            let Some(owner) = client.upgrade() else {
                return;
            };
            let next = owner
                .transport
                .borrow()
                .as_ref()
                .and_then(|ch| ch.patches.try_recv().ok());
            if let Some((message, reply)) = next
                && let Some(response) = message.handle(&owner)
                && let Some(ch) = owner.transport.borrow().as_ref()
            {
                let _ = reply.send(response);
                ch.worker.unpark();
            }
        });
        let ready = subscription.waker();
        let (tx, patches) = mpsc::sync_channel(1);
        let (replies, out) = mpsc::channel::<Outgoing>();
        let stopped = Arc::new(AtomicBool::new(false));
        let stop = stopped.clone();
        #[cfg(all(target_os = "ios", debug_assertions))]
        paired::start(tx.clone(), ready.clone(), stop.clone());
        let worker = thread::Builder::new()
            .name("rnkit-live".into())
            .spawn(move || {
                let mut previous = None;
                while !stop.load(Ordering::Acquire) {
                    for response in out.try_iter() {
                        let (name, body) = response.encode();
                        if let Err(err) = respond(&path.with_file_name(name), &body) {
                            eprintln!("Cannot publish rnkit dev response: {err}");
                        }
                    }
                    if let Ok(meta) = fs::metadata(&path)
                        && meta.is_file()
                        && meta.len() <= LIMIT as u64
                        && let Ok(time) = meta.modified()
                        && previous != Some((time, meta.len()))
                        && let Some(bytes) = limited(&path, LIMIT)
                        && let Some(message) = Incoming::decode(&bytes)
                    {
                        if tx.send((message, replies.clone())).is_err() {
                            return;
                        }
                        ready.wake_by_ref();
                        previous = Some((time, meta.len()));
                    }
                    thread::park_timeout(POLL);
                }
            })
            .ok()?;
        Some(Self {
            worker: worker.thread().clone(),
            stopped,
            patches,
            _subscription: subscription,
        })
    }
}
