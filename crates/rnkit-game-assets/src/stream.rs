//! Non-blocking requests and bounded installation. The I/O thread owns the
//! file and never accesses ECS or GPU handles. Drop and join on teardown.
use crate::{AssetData, AssetId, Bundle, bundle::Index};
use std::{
    collections::BTreeMap,
    fmt,
    io::{self, Read, Seek},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread::{self, JoinHandle},
};

#[derive(Debug, Clone, Copy)]
pub struct StreamBudget {
    pub requests: usize,
    pub bytes: usize,
}
impl Default for StreamBudget {
    fn default() -> Self {
        Self {
            requests: 16,
            bytes: 64 * 1024 * 1024,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    Missing,
    Closed,
    Busy,
    TooLarge { required: usize },
    Cancelled,
}
impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("asset missing from bundle"),
            Self::Closed => f.write_str("asset stream closed"),
            Self::Busy => f.write_str("streaming capacity in use"),
            Self::Cancelled => f.write_str("old request is still being cancelled"),
            Self::TooLarge { required } => {
                write!(f, "asset requires {required} bytes of streaming capacity")
            }
        }
    }
}
impl std::error::Error for RequestError {}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub id: AssetId,
    pub sequence: u64,
}
struct Job {
    ticket: Request,
    cancelled: Arc<AtomicBool>,
}
struct Reservation {
    job: Job,
    bytes: usize,
}
pub struct Ready {
    pub request: Request,
    pub result: io::Result<AssetData>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Transfer {
    pub count: usize,
    pub bytes: usize,
    /// The next ready payload will not fit. The consumer can allocate a
    /// loading frame for a single large texture instead of stalling forever.
    pub needs: Option<usize>,
}
pub struct AssetStream {
    budget: StreamBudget,
    used: usize,
    next: u64,
    index: Arc<Index>,
    pending: BTreeMap<AssetId, Reservation>,
    tx: Option<SyncSender<Job>>,
    rx: Mutex<Receiver<Ready>>,
    head: Option<Ready>,
    worker: Option<JoinHandle<()>>,
}
impl AssetStream {
    pub fn start<R: Read + Seek + Send + 'static>(
        mut bundle: Bundle<R>,
        budget: StreamBudget,
    ) -> io::Result<Self> {
        if !(1..=4096).contains(&budget.requests) || budget.bytes == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid asset stream budget",
            ));
        }
        let index = bundle.index().clone();
        let (tx, jobs) = mpsc::sync_channel::<Job>(budget.requests);
        let (sent, rx) = mpsc::sync_channel(budget.requests);
        let worker = thread::Builder::new()
            .name("rnkit-assets".into())
            .spawn(move || {
                for job in jobs {
                    let result = if job.cancelled.load(Ordering::Acquire) {
                        Err(io::Error::new(
                            io::ErrorKind::Interrupted,
                            "asset request cancelled",
                        ))
                    } else {
                        bundle.load(job.ticket.id.as_str())
                    };
                    if sent
                        .send(Ready {
                            request: job.ticket,
                            result,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            budget,
            used: 0,
            next: 0,
            index,
            pending: BTreeMap::new(),
            tx: Some(tx),
            rx: Mutex::new(rx),
            head: None,
            worker: Some(worker),
        })
    }
    #[cfg(feature = "images")]
    pub(crate) fn shared_index(&self) -> Arc<Index> {
        self.index.clone()
    }
    pub fn index(&self) -> &Index {
        &self.index
    }
    pub fn reserved_bytes(&self) -> usize {
        self.used
    }
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
    pub fn request(&mut self, id: &str) -> Result<Request, RequestError> {
        if let Some(job) = self.pending.get(id) {
            if job.job.cancelled.load(Ordering::Acquire) {
                return Err(RequestError::Cancelled);
            }
            return Ok(job.job.ticket.clone());
        }
        let record = self.index.get(id).ok_or(RequestError::Missing)?;
        let bytes = record.peak_bytes();
        if bytes > self.budget.bytes {
            return Err(RequestError::TooLarge { required: bytes });
        }
        if self.pending.len() >= self.budget.requests || self.budget.bytes - self.used < bytes {
            return Err(RequestError::Busy);
        }
        self.next = self.next.checked_add(1).ok_or(RequestError::Closed)?;
        let ticket = Request {
            id: record.id.clone(),
            sequence: self.next,
        };
        let cancelled = Arc::new(AtomicBool::new(false));
        let job = Job {
            ticket: ticket.clone(),
            cancelled: cancelled.clone(),
        };
        self.tx
            .as_ref()
            .ok_or(RequestError::Closed)?
            .try_send(job)
            .map_err(|e| match e {
                mpsc::TrySendError::Full(_) => RequestError::Busy,
                mpsc::TrySendError::Disconnected(_) => RequestError::Closed,
            })?;
        self.pending.insert(
            ticket.id.clone(),
            Reservation {
                bytes,
                job: Job {
                    ticket: ticket.clone(),
                    cancelled,
                },
            },
        );
        self.used += bytes;
        Ok(ticket)
    }
    /// The reservation stays charged until the worker's reply is consumed.
    /// This prevents rapid cancel and retry from bypassing the memory limit.
    pub fn cancel(&self, ticket: &Request) -> bool {
        let Some(p) = self.pending.get(&ticket.id) else {
            return false;
        };
        if p.job.ticket != *ticket {
            return false;
        }
        !p.job.cancelled.swap(true, Ordering::AcqRel)
    }

    /// Dispatch completed loads in order. Call only at a safe installation
    /// point. An error is delivered to the owner, who can keep the old handle.
    pub fn drain(
        &mut self,
        budget: StreamBudget,
        mut receive: impl FnMut(Ready),
    ) -> io::Result<Transfer> {
        let mut frame = Transfer::default();
        for _ in 0..budget.requests {
            let ready = match self.head.take() {
                Some(v) => v,
                None => match self
                    .rx
                    .get_mut()
                    .unwrap_or_else(|p| p.into_inner())
                    .try_recv()
                {
                    Ok(v) => v,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        return Err(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "asset worker closed",
                        ));
                    }
                },
            };
            let id = &ready.request.id;
            let Some(pending) = self.pending.get(id) else {
                continue;
            };
            let cancelled = pending.job.cancelled.load(Ordering::Acquire);
            let bytes = ready.result.as_ref().map_or(0, |a| a.bytes.len());
            if !cancelled && bytes > budget.bytes - frame.bytes {
                frame.needs = Some(bytes);
                self.head = Some(ready);
                break;
            }
            self.used -= pending.bytes;
            self.pending.remove(id);
            if !cancelled {
                frame.count += 1;
                frame.bytes += bytes;
                receive(ready);
            }
        }
        Ok(frame)
    }
}
impl Drop for AssetStream {
    fn drop(&mut self) {
        for p in self.pending.values() {
            p.job.cancelled.store(true, Ordering::Release);
        }
        self.tx.take();
        // At most budget.requests jobs, counting pending replies and the head.
        // The reply channel can hold all of them, so joining cannot deadlock
        // behind a blocked sender when the consumer has stopped polling.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
