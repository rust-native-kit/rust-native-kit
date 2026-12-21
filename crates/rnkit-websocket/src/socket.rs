use super::{SocketError, SocketMessage, SocketState};
use futures_util::{Stream, StreamExt, stream};
use rnkit_network::{NetworkSpan, Operation, Outcome, Protocol};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(not(target_family = "wasm"))]
use native as io;
#[cfg(target_family = "wasm")]
mod web;
#[cfg(target_family = "wasm")]
use web as io;

type Event = Result<Arc<SocketMessage>, SocketError>;

/// Reusable configuration. Each call to start or connect opens a separate
/// connection. Clone the returned handle to *share* one connection.
#[derive(Clone)]
pub struct Socket {
    endpoint: Cow<'static, str>,
    reconnect: bool,
    deadline: Duration,
    max_bytes: usize,
    capacity: usize,
    base_ms: u32,
    cap_ms: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Intent {
    Active,
    Paused,
    Closed,
}
#[derive(Clone, Copy)]
struct Snapshot {
    state: SocketState,
    generation: u64,
    error: Option<SocketError>,
}
struct Write {
    data: SocketMessage,
    generation: u64,
    reply: oneshot::Sender<Result<(), SocketError>>,
}
struct Owner {
    control: watch::Sender<Intent>,
    state: watch::Receiver<Snapshot>,
    writes: mpsc::Sender<Write>,
    // The first subscriber can see a welcome message sent in the handshake turn.
    first: Mutex<Option<broadcast::Receiver<Event>>>,
    events: Mutex<broadcast::WeakSender<Event>>,
}
/// Owned by a screen, model or service. Subscriptions also retain one handle.
#[derive(Clone)]
pub struct SocketConnection(Arc<Owner>);

impl Socket {
    pub const fn new(endpoint: &'static str) -> Self {
        Self {
            endpoint: Cow::Borrowed(endpoint),
            reconnect: false,
            deadline: Duration::from_secs(10),
            max_bytes: 1024 * 1024,
            capacity: 32,
            base_ms: 500,
            cap_ms: 30000,
        }
    }
    pub fn from_url(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: Cow::Owned(endpoint.into()),
            ..Self::new("")
        }
    }
    pub const fn reconnect(mut self, enabled: bool) -> Self {
        self.reconnect = enabled;
        self
    }
    /// Base delay and ceiling, in milliseconds. Both are clamped to at least 10.
    pub fn backoff(mut self, initial_ms: u32, maximum_ms: u32) -> Self {
        self.base_ms = initial_ms.clamp(10, 300000);
        self.cap_ms = maximum_ms.clamp(self.base_ms, 300000);
        self
    }
    pub fn timeout(mut self, seconds: u32) -> Self {
        self.deadline = Duration::from_secs(seconds.max(1).into());
        self
    }
    pub fn max_message_bytes(mut self, bytes: usize) -> Self {
        self.max_bytes = bytes.max(1);
        self
    }
    /// Bound pending writes and the receive buffer, 1 through 256 messages.
    pub fn capacity(mut self, items: usize) -> Self {
        self.capacity = items.clamp(1, 256);
        self
    }
    /// Start a supervisor immediately, including while offline.
    pub fn start(&self) -> Result<SocketConnection, SocketError> {
        let url = url::Url::parse(&self.endpoint).map_err(|_| SocketError::InvalidUrl)?;
        if !matches!(url.scheme(), "ws" | "wss")
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err(SocketError::InvalidUrl);
        }
        let (control, requested) = watch::channel(Intent::Active);
        let (status, state) = watch::channel(Snapshot {
            state: SocketState::Connecting,
            generation: 0,
            error: None,
        });
        let (events, first) = broadcast::channel(self.capacity);
        let (writes, input) = mpsc::channel(self.capacity);
        let owner = SocketConnection(Arc::new(Owner {
            control,
            state,
            writes,
            first: Mutex::new(Some(first)),
            events: Mutex::new(events.downgrade()),
        }));
        let task = Worker {
            options: self.clone(),
            requested,
            status,
            events,
            input,
            generation: 0,
        }
        .run();
        #[cfg(not(target_family = "wasm"))]
        {
            tokio::runtime::Handle::try_current()
                .map_err(|_| SocketError::NoRuntime)?
                .spawn(task);
        }
        #[cfg(target_family = "wasm")]
        wasm_bindgen_futures::spawn_local(task);
        Ok(owner)
    }
    /// Wait for the initial handshake. Fails on the first unsuccessful attempt.
    /// Use start to retain a handle and observe retries while initially offline.
    pub async fn connect(&self) -> Result<SocketConnection, SocketError> {
        let handle = self.start()?;
        let mut state = handle.0.state.clone();
        loop {
            let current = *state.borrow_and_update();
            match current.state {
                SocketState::Open => return Ok(handle),
                SocketState::Connecting => {}
                _ => return Err(current.error.unwrap_or(SocketError::NotConnected)),
            }
            state
                .changed()
                .await
                .map_err(|_| SocketError::NotConnected)?;
        }
    }
}
impl SocketConnection {
    pub fn state(&self) -> SocketState {
        self.0.state.borrow().state
    }
    /// Current state followed by transitions. Fast transitions may coalesce.
    pub fn states(&self) -> impl Stream<Item = SocketState> + 'static + use<> {
        stream::unfold(
            (self.clone(), self.0.state.clone(), true),
            |(owner, mut state, first)| async move {
                if !first && state.changed().await.is_err() {
                    return None;
                }
                let next = state.borrow_and_update().state;
                Some((next, (owner, state, false)))
            },
        )
    }
    /// Live frames. A slow receiver gets an explicit Lagged error and can
    /// resynchronize from the server. No loss is reported as success.
    pub fn frames(
        &self,
    ) -> impl Stream<Item = Result<SocketMessage, SocketError>> + 'static + use<> {
        let rx = self
            .0
            .first
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .or_else(|| {
                self.0
                    .events
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .upgrade()
                    .map(|tx| tx.subscribe())
            });
        stream::unfold((self.clone(), rx), |(owner, rx)| async move {
            let mut rx = rx?;
            let value = match rx.recv().await {
                Ok(result) => result.map(|v| (*v).clone()),
                Err(broadcast::error::RecvError::Closed) => return None,
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    NetworkSpan::new(Protocol::WebSocket, Operation::Receive)
                        .finish(Outcome::Lagged, None);
                    Err(SocketError::Lagged(n))
                }
            };
            Some((value, (owner, Some(rx))))
        })
    }
    /// Decode one JSON value per frame. Malformed data is reported per item.
    pub fn messages<T: DeserializeOwned + 'static>(
        &self,
    ) -> impl Stream<Item = Result<T, SocketError>> + 'static + use<T> {
        self.frames().map(|event| match event? {
            SocketMessage::Text(s) => serde_json::from_str(&s).map_err(|_| SocketError::Decode),
            SocketMessage::Binary(bytes) => {
                serde_json::from_slice(&bytes).map_err(|_| SocketError::Decode)
            }
        })
    }
    /// JSON-encode one message. Success means accepted by the transport. The
    /// server defines delivery receipts. No write is replayed across reconnect.
    pub async fn send(&self, message: impl Serialize) -> Result<(), SocketError> {
        self.send_text(serde_json::to_string(&message).map_err(|_| SocketError::Encode)?)
            .await
    }
    pub async fn send_text(&self, message: impl Into<String>) -> Result<(), SocketError> {
        self.write(SocketMessage::Text(message.into())).await
    }
    pub async fn send_bytes(&self, message: impl Into<Vec<u8>>) -> Result<(), SocketError> {
        self.write(SocketMessage::Binary(message.into())).await
    }
    async fn write(&self, data: SocketMessage) -> Result<(), SocketError> {
        let state = *self.0.state.borrow();
        if state.state != SocketState::Open || *self.0.control.borrow() != Intent::Active {
            return Err(SocketError::NotConnected);
        }
        let (reply, out) = oneshot::channel();
        self.0
            .writes
            .try_send(Write {
                generation: state.generation,
                data,
                reply,
            })
            .map_err(|e| match e {
                mpsc::error::TrySendError::Full(_) => SocketError::QueueFull,
                mpsc::error::TrySendError::Closed(_) => SocketError::NotConnected,
            })?;
        out.await.unwrap_or(Err(SocketError::NotConnected))
    }
    /// Pause the transport in the background and reconnect on resume. Explicit
    /// close is terminal even if a delayed lifecycle event follows.
    pub fn set_active(&self, active: bool) {
        let intent = if active {
            Intent::Active
        } else {
            Intent::Paused
        };
        self.0.control.send_if_modified(|current| {
            if *current == Intent::Closed || *current == intent {
                false
            } else {
                *current = intent;
                true
            }
        });
    }
    pub fn close(&self) {
        self.0.control.send_replace(Intent::Closed);
    }
}

struct Worker {
    options: Socket,
    requested: watch::Receiver<Intent>,
    status: watch::Sender<Snapshot>,
    events: broadcast::Sender<Event>,
    input: mpsc::Receiver<Write>,
    generation: u64,
}
impl Worker {
    fn state(&self, state: SocketState, error: Option<SocketError>) {
        self.status.send_replace(Snapshot {
            state,
            generation: self.generation,
            error,
        });
    }
    fn drain(&mut self) {
        while let Ok(job) = self.input.try_recv() {
            let _ = job.reply.send(Err(SocketError::NotConnected));
        }
    }
    async fn run(mut self) {
        let mut attempt = 0u32;
        let mut failure = None;
        loop {
            self.drain();
            if self.requested.has_changed().is_err() {
                break;
            }
            let intent = *self.requested.borrow_and_update();
            if intent == Intent::Closed {
                break;
            }
            if intent == Intent::Paused {
                self.state(SocketState::Paused, None);
                if self.requested.changed().await.is_err() {
                    break;
                }
                attempt = 0;
                continue;
            }
            self.state(SocketState::Connecting, None);
            let open = NetworkSpan::new(Protocol::WebSocket, Operation::Connect);
            let group = open.group();
            let connect = tokio::select! {
                res=self.requested.changed()=>{if res.is_err(){break}continue},
                result=bounded(self.options.deadline,io::open(&self.options))=>result,
            };
            let error = match connect {
                Ok(mut channel) => {
                    open.finish(Outcome::Ok, None);
                    attempt = 0;
                    failure = None;
                    self.generation += 1;
                    self.state(SocketState::Open, None);
                    let ended = self.exchange(&mut channel, &group).await;
                    let _ = bounded(Duration::from_secs(1), io::close(&mut channel)).await;
                    self.drain();
                    let close = group.event(Operation::Disconnect);
                    match ended {
                        None => {
                            close.finish(Outcome::Ok, None);
                            continue;
                        }
                        Some(err) => {
                            report(close, err);
                            err
                        }
                    }
                }
                Err(e) => {
                    report(open, e);
                    e
                }
            };
            failure = Some(error);
            let _ = self.events.send(Err(error));
            if !self.options.reconnect || !retryable(error) {
                break;
            }
            attempt = attempt.saturating_add(1);
            self.state(SocketState::Waiting { attempt }, failure);
            let wait = (self
                .options
                .base_ms
                .saturating_mul(1 << attempt.saturating_sub(1).min(16)))
            .min(self.options.cap_ms);
            let retry = group.event(Operation::Retry);
            tokio::select! {
                res=self.requested.changed()=>if res.is_err(){break},
                _=sleep(Duration::from_millis(wait.into()))=>retry.finish(Outcome::Ok,None),
            }
        }
        self.state(SocketState::Closed, failure);
        self.drain();
    }
    async fn exchange(
        &mut self,
        channel: &mut io::Channel,
        group: &rnkit_network::NetworkGroup,
    ) -> Option<SocketError> {
        loop {
            tokio::select! {
                _=self.requested.changed()=>return None,
                job=self.input.recv()=>{
                    let job=job?;
                    if job.reply.is_closed(){continue}
                    if job.generation!=self.generation{
                        let _=job.reply.send(Err(SocketError::NotConnected));
                        continue
                    }
                    if job.data.len()>self.options.max_bytes{
                        let _=job.reply.send(Err(SocketError::TooLarge));
                        continue
                    }
                    let mut event=group.event(Operation::Send);
                    event.sent(job.data.len());
                    let result=tokio::select!{
                        _=self.requested.changed()=>return None,
                        result=bounded(self.options.deadline,io::send(channel,job.data))=>result,
                    };
                    let _=job.reply.send(result);
                    match result{Ok(())=>event.finish(Outcome::Ok,None),Err(e)=>{report(event,e);return Some(e)}}
                }
                result=io::receive(channel)=>{
                    match result{
                        Ok(data)=>{
                            if data.len()>self.options.max_bytes{return Some(SocketError::TooLarge)}
                            let mut event=group.event(Operation::Receive);
                            event.received(data.len());event.finish(Outcome::Ok,None);
                            let _=self.events.send(Ok(Arc::new(data)));
                        }
                        Err(e)=>return Some(e)
                    }
                }
            }
        }
    }
}
fn retryable(e: SocketError) -> bool {
    matches!(
        e,
        SocketError::Transport
            | SocketError::Timeout
            | SocketError::Rejected(500..=599)
            | SocketError::Closed(None | Some(1001 | 1006 | 1011..=1014))
    )
}
fn report(span: NetworkSpan, error: SocketError) {
    let (outcome, code) = match error {
        SocketError::Rejected(code) => (Outcome::Rejected, Some(code)),
        SocketError::Timeout => (Outcome::Timeout, None),
        SocketError::TooLarge => (Outcome::TooLarge, None),
        SocketError::Closed(Some(1000)) => (Outcome::Ok, Some(1000)),
        SocketError::Closed(code) => (Outcome::Transport, code),
        _ => (Outcome::Transport, None),
    };
    span.finish(outcome, code);
}
async fn sleep(time: Duration) {
    #[cfg(not(target_family = "wasm"))]
    tokio::time::sleep(time).await;
    #[cfg(target_family = "wasm")]
    gloo_timers::future::TimeoutFuture::new(time.as_millis().min(i32::MAX as u128) as u32).await;
}
async fn bounded<T>(
    duration: Duration,
    work: impl Future<Output = Result<T, SocketError>>,
) -> Result<T, SocketError> {
    tokio::select! {
        r=work=>r,
        _=sleep(duration)=>Err(SocketError::Timeout)
    }
}
