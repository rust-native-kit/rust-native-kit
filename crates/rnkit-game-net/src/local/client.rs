use super::*;
use crate::{ClientInput, InputBatch, InputFrame, Motion, PacketKind, Receipt, Request, Snapshot};
use serde::de::DeserializeOwned;
use std::{
    collections::VecDeque,
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};

const RETRY: Duration = Duration::from_millis(250);
const TIMEOUT: Duration = Duration::from_secs(5);
const READS: usize = 32;

/// Loopback client for a per-player state S and input I (Motion by default).
/// Call update every fixed tick, including when no controls are held. It
/// joins asynchronously, sends the current input and returns only fresh views.
/// Every packet repeats the newest unconfirmed inputs, so a lost or overtaken
/// packet is made up for by the next one that arrives.
pub struct LocalClient<S, I: ClientInput = Motion> {
    endpoint: Endpoint,
    target: SocketAddr,
    codec: Codec,
    attempt: u64,
    last_reply: Instant,
    last_hello: Instant,
    joined: Option<(PlayerId, StreamId)>,
    closed: bool,
    sent: u64,
    acknowledged: u64,
    tick: Option<u64>,
    pending: Option<Snapshot<S>>,
    catching_up: bool,
    /// Oldest first, at most one full batch.
    unconfirmed: VecDeque<InputFrame<I>>,
}

impl<S, I: ClientInput> LocalClient<S, I> {
    pub fn connect(port: u16, protocol: Protocol) -> LocalResult<Self> {
        if port == 0 {
            return Err(NetError::Config.into());
        }
        // Distinguish delayed replies from a previous connection in this
        // process, even if the OS reuses its source port.
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let low = NEXT.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        let attempt = (u64::from(std::process::id()) << 32) | u64::from(low);
        let now = Instant::now();
        let mut client = Self {
            endpoint: Endpoint::bind(0)?,
            target: SocketAddr::from((LOCAL, port)),
            codec: Codec::new(protocol),
            attempt,
            last_reply: now,
            last_hello: now,
            joined: None,
            closed: false,
            sent: 0,
            acknowledged: 0,
            tick: None,
            pending: None,
            catching_up: false,
            unconfirmed: VecDeque::new(),
        };
        client.hello(now)?;
        Ok(client)
    }
    fn hello(&mut self, now: Instant) -> LocalResult<()> {
        let protocol = self.codec.protocol();
        let message = Request {
            id: self.attempt,
            body: Command::Join {
                schema: protocol.schema,
                hz: protocol.rate.hz(),
            },
        };
        self.endpoint.send(self.target, CONTROL, &message)?;
        self.last_hello = now;
        Ok(())
    }
    /// A new local player with a fresh stream. Reset prediction and history.
    /// Local loopback addresses do not identify reusable accounts.
    pub fn reconnect(&mut self) -> LocalResult<()> {
        // Hold the old socket until the new port is allocated. Leave first
        // so a full room can admit the replacement.
        self.disconnect()?;
        *self = Self::connect(self.target.port(), self.codec.protocol())?;
        Ok(())
    }
    /// Best effort. Server-side idle expiry also handles process termination.
    pub fn disconnect(&mut self) -> LocalResult<()> {
        if !self.closed {
            self.closed = true;
            self.joined = None;
            self.pending = None;
            self.catching_up = false;
            let message = Request {
                id: self.attempt,
                body: Command::Leave,
            };
            self.endpoint.send(self.target, CONTROL, &message)?;
        }
        Ok(())
    }
    pub fn connected(&self) -> bool {
        self.joined.is_some()
    }
    pub fn player(&self) -> Option<PlayerId> {
        self.joined.map(|p| p.0)
    }
    pub fn stream(&self) -> Option<StreamId> {
        self.joined.map(|p| p.1)
    }
    /// True if the last poll used its whole packet budget. Continue polling
    /// at the regular fixed rate. A buffered view is superseded by newer
    /// snapshots and is never published while draining an older batch.
    pub fn catching_up(&self) -> bool {
        self.catching_up
    }
    /// Newest accepted server tick, including a buffered snapshot.
    pub fn server_tick(&self) -> Option<u64> {
        self.tick
    }
    pub fn acknowledged(&self) -> u64 {
        self.acknowledged
    }
    pub fn sent_sequence(&self) -> u64 {
        self.sent
    }
    pub fn traffic(&self) -> Traffic {
        self.endpoint.stats
    }
    fn on_reply(&mut self, reply: Receipt<Reply>) -> LocalResult<()> {
        if reply.id != self.attempt {
            self.endpoint.stats.rejected += 1;
            return Ok(());
        }
        let protocol = self.codec.protocol();
        let error = match reply.result {
            Reply::Joined { player, stream } => {
                if player.0 == 0
                    || stream.0 == 0
                    || self.joined.is_some_and(|pair| pair != (player, stream))
                {
                    self.endpoint.stats.rejected += 1;
                } else {
                    self.joined = Some((player, stream));
                    self.last_reply = Instant::now();
                }
                return Ok(());
            }
            Reply::Full => LocalError::Full,
            Reply::Closed => NetError::Disconnected.into(),
            Reply::Schema(server) => LocalError::Schema {
                server,
                client: protocol.schema,
            },
            Reply::Rate(server) => LocalError::Rate {
                server,
                client: protocol.rate.hz(),
            },
        };
        self.closed = true;
        self.joined = None;
        self.catching_up = false;
        self.pending = None;
        Err(error)
    }
}

impl<S: DeserializeOwned, I: ClientInput> LocalClient<S, I> {
    /// Drain at most 32 packets, accepting only newer snapshots for the
    /// current stream. On a full batch, defer publication until a poll
    /// reaches the end of the receive queue. At most one view is retained.
    /// No input is sent by poll itself.
    pub fn poll(&mut self) -> LocalResult<Option<Snapshot<S>>> {
        self.poll_batch(READS)
    }
    fn poll_batch(&mut self, budget: usize) -> LocalResult<Option<Snapshot<S>>> {
        if self.closed {
            return Err(NetError::Disconnected.into());
        }
        let mut reads = 0;
        for _ in 0..budget {
            let Some((addr, bytes)) = self.endpoint.read()? else {
                break;
            };
            reads += 1;
            if addr != self.target {
                self.endpoint.stats.rejected += 1;
                continue;
            }
            if Codec::has_kind(bytes, PacketKind::Receipt) {
                if let Ok(reply) = CONTROL.decode(bytes) {
                    self.on_reply(reply)?;
                } else {
                    self.endpoint.stats.rejected += 1;
                }
                continue;
            }
            let Ok(view) = self.codec.decode::<Snapshot<Body<S>>>(bytes) else {
                self.endpoint.stats.rejected += 1;
                continue;
            };
            if view.state.attempt != self.attempt
                || Some(view.stream) != self.stream()
                || self.tick.is_some_and(|last| view.tick <= last)
                || !(self.acknowledged..=self.sent).contains(&view.acknowledged)
            {
                self.endpoint.stats.rejected += 1;
                continue;
            }
            self.tick = Some(view.tick);
            self.acknowledged = view.acknowledged;
            while self
                .unconfirmed
                .front()
                .is_some_and(|f| f.sequence <= view.acknowledged)
            {
                self.unconfirmed.pop_front();
            }
            self.last_reply = Instant::now();
            self.endpoint.stats.snapshots += 1;
            self.pending = Some(Snapshot {
                stream: view.stream,
                tick: view.tick,
                acknowledged: view.acknowledged,
                state: view.state.value,
            });
        }
        self.catching_up = reads == budget;
        if self.catching_up {
            self.endpoint.stats.budget_hits += 1;
        }
        let now = Instant::now();
        if now.duration_since(self.last_reply) >= TIMEOUT {
            let _ = self.disconnect();
            return Err(LocalError::Timeout(self.target.port()));
        }
        if !self.connected() && now.duration_since(self.last_hello) >= RETRY {
            self.hello(now)?;
        }
        Ok(if self.catching_up {
            None
        } else {
            self.pending.take()
        })
    }
}

impl<S, I: ClientInput + Serialize> LocalClient<S, I> {
    /// Returns the allocated sequence. Use acknowledged() to observe the
    /// server's progress and traffic() for local backpressure.
    pub fn send(&mut self, input: I) -> LocalResult<u64> {
        let stream = self.stream().ok_or(NetError::Disconnected)?;
        let sequence = self.sent.checked_add(1).ok_or(NetError::Sequence)?;
        self.send_frame(InputFrame {
            stream,
            sequence,
            input,
        })?;
        Ok(sequence)
    }
    /// Forward an input from Prediction without renumbering it.
    pub fn send_frame(&mut self, frame: InputFrame<I>) -> LocalResult<()> {
        if self.stream() != Some(frame.stream) {
            return Err(NetError::Disconnected.into());
        }
        if frame.sequence <= self.sent {
            return Err(NetError::Stale.into());
        }
        if !frame.input.valid() {
            return Err(NetError::Input.into());
        }
        let sequence = frame.sequence;
        self.unconfirmed.push_back(frame);
        if let Err(error) = self.resend() {
            self.unconfirmed.pop_back();
            return Err(error);
        }
        self.sent = sequence;
        if self.unconfirmed.len() > InputBatch::<I>::MAX {
            self.unconfirmed.pop_front();
        }
        Ok(())
    }
    /// Repeat the unconfirmed inputs without a new one. Call it instead of
    /// send_frame in a tick where [`Prediction::predict`] reports `Full`, so
    /// that a long interruption ends as soon as one packet gets through.
    ///
    /// [`Prediction::predict`]: crate::Prediction::predict
    pub fn resend(&mut self) -> LocalResult<()> {
        if !self.connected() {
            return Err(NetError::Disconnected.into());
        }
        let Some(value) = InputBatch::new(self.unconfirmed.iter()) else {
            return Ok(());
        };
        let mut message = Body {
            attempt: self.attempt,
            value,
        };
        loop {
            match self.endpoint.send(self.target, self.codec, &message) {
                // Large inputs repeat less often instead of failing.
                Err(LocalError::Packet(NetError::Size)) if message.value.len() > 1 => {
                    let half = message.value.len() / 2;
                    message.value.truncate(half);
                }
                result => return result.map(drop),
            }
        }
    }
}
impl<S: DeserializeOwned, I: ClientInput + Serialize> LocalClient<S, I> {
    pub fn update(&mut self, input: I) -> LocalResult<Option<Snapshot<S>>> {
        let latest = self.poll()?;
        if self.connected() {
            self.send(input)?;
        }
        Ok(latest)
    }
}
impl<S, I: ClientInput> Drop for LocalClient<S, I> {
    fn drop(&mut self) {
        let _ = self.disconnect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn staged() -> (Endpoint, LocalClient<u32>) {
        let link = Endpoint::bind(0).unwrap();
        let protocol = Protocol {
            schema: 8,
            rate: TickRate::HZ_60,
        };
        let mut client =
            LocalClient::connect(link.socket.local_addr().unwrap().port(), protocol).unwrap();
        client.joined = Some((PlayerId(1), StreamId(1)));
        (link, client)
    }
    fn enqueue(endpoint: &mut Endpoint, client: &LocalClient<u32>, tick: u64) {
        let sent = endpoint
            .send(
                client.endpoint.socket.local_addr().unwrap(),
                client.codec,
                &Snapshot {
                    stream: StreamId(1),
                    tick,
                    acknowledged: 0,
                    state: Body {
                        attempt: client.attempt,
                        value: tick as u32,
                    },
                },
            )
            .unwrap();
        assert!(sent);
    }
    fn one(client: &mut LocalClient<u32>) {
        let start = Instant::now();
        while client.endpoint.socket.peek_from(&mut [0; MTU + 1]).is_err() {
            assert!(start.elapsed() < Duration::from_secs(1));
            std::thread::yield_now();
        }
        assert!(client.poll_batch(1).unwrap().is_none());
        assert!(client.catching_up());
    }
    #[test]
    fn draining_after_a_pause_never_replays_intermediate_views() {
        let (mut server, mut c) = staged();
        for tick in [4, 8, 7, 15] {
            enqueue(&mut server, &c, tick);
            one(&mut c);
        }
        assert_eq!(c.traffic().budget_hits, 4);
        assert_eq!(c.traffic().rejected, 1);
        assert_eq!(c.traffic().snapshots, 3);
        assert_eq!(c.server_tick(), Some(15));
        let last = c.poll().unwrap().unwrap();
        assert_eq!((last.tick, last.state), (15, 15));
        assert!(!c.catching_up());
        assert!(c.poll().unwrap().is_none());
    }
    #[test]
    fn leaving_or_rejoining_retires_the_pending_view() {
        let (mut server, mut c) = staged();
        enqueue(&mut server, &c, 5);
        one(&mut c);
        c.disconnect().unwrap();
        assert!(!c.catching_up() && c.pending.is_none());
        c.reconnect().unwrap();
        assert_eq!(c.server_tick(), None);
        assert!(c.poll().unwrap().is_none());
    }
}
