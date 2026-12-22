#![doc = include_str!("../README.md")]
use serde::{Deserialize, Serialize};
#[cfg(any(not(target_arch = "wasm32"), rnkit_vm_guest))]
use std::time::Instant;
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
#[cfg(all(target_arch = "wasm32", not(rnkit_vm_guest)))]
use web_time::Instant;

pub const CAPACITY: usize = 256;
pub const ENABLED: bool = cfg!(debug_assertions) && !cfg!(rnkit_vm_guest);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Http,
    WebSocket,
    Grpc,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Connect,
    Disconnect,
    Send,
    Receive,
    Call,
    Retry,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ok,
    Rejected,
    Timeout,
    Transport,
    Cancelled,
    Invalid,
    TooLarge,
    Lagged,
}

/// One finished attempt or stream event. The status is an HTTP status, gRPC
/// code, or WebSocket close code, according to the protocol. Sizes refer to
/// payloads observed by the client, without TLS or HTTP framing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct NetworkEvent {
    pub sequence: u64,
    pub id: u64,
    pub protocol: Protocol,
    pub operation: Operation,
    pub label: Option<String>,
    pub outcome: Outcome,
    pub status: Option<u16>,
    pub elapsed_ms: u64,
    pub sent: u64,
    pub received: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct NetworkPage {
    pub enabled: bool,
    pub events: Vec<NetworkEvent>,
    pub dropped: u64,
    pub next: Option<u64>,
    pub cursor: u64,
}

struct Recorder {
    sequence: u64,
    rows: VecDeque<NetworkEvent>,
    dropped: u64,
}
impl Recorder {
    fn push(&mut self, mut event: NetworkEvent) {
        self.sequence += 1;
        event.sequence = self.sequence;
        if self.rows.len() == CAPACITY {
            self.rows.pop_front();
            self.dropped += 1;
        }
        self.rows.push_back(event);
    }
    fn page(&self, after: u64, limit: usize) -> NetworkPage {
        let events: Vec<_> = self
            .rows
            .iter()
            .filter(|e| e.sequence > after)
            .take(limit.clamp(1, CAPACITY))
            .cloned()
            .collect();
        let next = events
            .last()
            .filter(|e| e.sequence < self.sequence)
            .map(|e| e.sequence);
        NetworkPage {
            enabled: ENABLED,
            events,
            next,
            cursor: self.sequence,
            dropped: self.dropped,
        }
    }
}
static LOG: Mutex<Recorder> = Mutex::new(Recorder {
    sequence: 0,
    rows: VecDeque::new(),
    dropped: 0,
});
static NEXT: AtomicU64 = AtomicU64::new(1);

/// Read records after a sequence number. Follow `next` until absent, then
/// use the returned `cursor` as the starting point for the next poll.
pub fn network_events(after: u64, limit: usize) -> NetworkPage {
    LOG.lock()
        .unwrap_or_else(|e| e.into_inner())
        .page(after, limit)
}
/// Erase retained records without reusing old cursor numbers.
pub fn clear_network_events() {
    let mut log = LOG.lock().unwrap_or_else(|e| e.into_inner());
    log.rows.clear();
    log.dropped = 0;
}

/// A cheap counter for request bodies consumed by an asynchronous transport.
#[derive(Clone, Default)]
pub struct SentBytes(Option<Arc<AtomicU64>>);
impl SentBytes {
    pub fn add(&self, n: usize) {
        if let Some(counter) = &self.0 {
            counter.fetch_add(n as u64, Ordering::Relaxed);
        }
    }
}

/// A debug operation. Dropping an unfinished span records cancellation.
pub struct NetworkSpan {
    started: Option<Instant>,
    id: u64,
    protocol: Protocol,
    operation: Operation,
    label: Option<Arc<str>>,
    sent: u64,
    counter: SentBytes,
    received: u64,
}
impl NetworkSpan {
    pub fn new(protocol: Protocol, operation: Operation) -> Self {
        Self {
            started: ENABLED.then(Instant::now),
            id: if ENABLED {
                NEXT.fetch_add(1, Ordering::Relaxed)
            } else {
                0
            },
            protocol,
            operation,
            label: None,
            sent: 0,
            counter: SentBytes::default(),
            received: 0,
        }
    }
    /// Only a constant identifier, e.g. `ListBooks`. Invalid names are omitted.
    pub fn label(self, name: &'static str) -> Self {
        self.method_name(name)
    }
    /// Used by generated clients, only with a schema's method identifier.
    #[doc(hidden)]
    pub fn method_name(mut self, name: &str) -> Self {
        if ENABLED
            && (1..=48).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        {
            self.label = Some(Arc::from(name));
        }
        self
    }
    pub fn sent(&mut self, bytes: usize) {
        self.sent = self.sent.saturating_add(bytes as u64);
    }
    pub fn received(&mut self, bytes: usize) {
        self.received = self.received.saturating_add(bytes as u64);
    }
    pub fn sent_counter(&mut self) -> SentBytes {
        if ENABLED {
            self.counter.0.get_or_insert_with(Default::default);
        }
        self.counter.clone()
    }
    /// Correlate individual messages with a long-running call or connection.
    pub fn child(&self, operation: Operation) -> Self {
        let mut next = Self::new(self.protocol, operation);
        next.id = self.id;
        next.label = self.label.clone();
        next
    }
    /// A handle to log related messages without keeping the parent span open.
    pub fn group(&self) -> NetworkGroup {
        NetworkGroup {
            id: self.id,
            protocol: self.protocol,
            label: self.label.clone(),
        }
    }
    pub fn finish(mut self, outcome: Outcome, status: Option<u16>) {
        self.record(outcome, status);
    }
    fn record(&mut self, outcome: Outcome, status: Option<u16>) {
        let Some(start) = self.started.take() else {
            return;
        };
        let event = NetworkEvent {
            sequence: 0,
            id: self.id,
            protocol: self.protocol,
            operation: self.operation,
            label: self.label.as_deref().map(str::to_owned),
            outcome,
            status,
            elapsed_ms: start.elapsed().as_millis().min(u64::MAX as u128) as u64,
            sent: self.sent.saturating_add(
                self.counter
                    .0
                    .as_ref()
                    .map_or(0, |v| v.load(Ordering::Relaxed)),
            ),
            received: self.received,
        };
        LOG.lock().unwrap_or_else(|e| e.into_inner()).push(event);
    }
}
#[derive(Clone)]
pub struct NetworkGroup {
    id: u64,
    protocol: Protocol,
    label: Option<Arc<str>>,
}
impl NetworkGroup {
    pub fn event(&self, operation: Operation) -> NetworkSpan {
        let mut event = NetworkSpan::new(self.protocol, operation);
        event.id = self.id;
        event.label = self.label.clone();
        event
    }
}
impl Drop for NetworkSpan {
    fn drop(&mut self) {
        self.record(Outcome::Cancelled, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_pages_keep_cursors_and_never_include_urls() {
        clear_network_events();
        let mut call = NetworkSpan::new(Protocol::Grpc, Operation::Call).label("GetBook");
        let mut incoming = call.child(Operation::Receive);
        incoming.received(43);
        incoming.finish(Outcome::Ok, None);
        call.sent_counter().add(5);
        call.finish(Outcome::Ok, Some(0));
        drop(NetworkSpan::new(Protocol::Http, Operation::Get).label("https://bad.test/token"));
        let page = network_events(0, 2);
        if !ENABLED {
            assert!(page.events.is_empty());
            return;
        }
        assert_eq!(page.events[0].id, page.events[1].id);
        assert_eq!(page.events[0].received, 43);
        assert_eq!(page.events[1].sent, 5);
        let last = network_events(page.next.unwrap(), 2);
        assert_eq!(last.events.len(), 1);
        assert_eq!(last.events[0].outcome, Outcome::Cancelled);
        assert!(!serde_json::to_string(&last).unwrap().contains("token"));
        for _ in 0..CAPACITY {
            drop(NetworkSpan::new(Protocol::Http, Operation::Get));
        }
        let all = network_events(0, usize::MAX);
        assert_eq!(all.events.len(), CAPACITY);
        assert_eq!(all.dropped, 3);
        clear_network_events();
        assert!(network_events(all.cursor, 1).events.is_empty());
        drop(NetworkSpan::new(Protocol::WebSocket, Operation::Connect));
        assert_eq!(network_events(all.cursor, 1).events.len(), 1);
    }
}
