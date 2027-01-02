//! A client that comes back by itself when the connection breaks.
use crate::{
    Credential, DeviceKey, Hello, Inbox, OnlineError, OnlineResult, PACKET_BYTES, Trust, Welcome,
    close,
};
use quinn::{Connection, ConnectionError, Endpoint};
use rnkit_game_net::{
    ClientInput, Codec, InputBatch, InputFrame, Motion, NetError, PlayerId, Protocol, Snapshot,
    StreamId,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::VecDeque,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::mpsc::{self, SyncSender, TryRecvError},
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tokio::sync::oneshot;

#[derive(Clone)]
enum SignIn {
    Ticket(Vec<u8>),
    Device(DeviceKey),
}
enum News {
    Joined(Connection, PlayerId, StreamId),
    Packet(Vec<u8>),
    Lost,
    Failed(OnlineError),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Connecting,
    Online,
    /// The connection broke. The client is trying to return to its place.
    Reconnecting,
    Closed,
}

/// The counterpart of `LocalClient` for the Internet. Call [`Self::poll`] and
/// send inputs in every fixed tick. After a break the client returns with a
/// new [`Self::stream`]. Start the prediction again when it changes.
pub struct OnlineClient<S, I: ClientInput = Motion> {
    news: Inbox<News>,
    stop: Option<oneshot::Sender<()>>,
    network: Option<JoinHandle<()>>,
    codec: Codec,
    status: Status,
    link: Option<(Connection, PlayerId, StreamId)>,
    sent: u64,
    acknowledged: u64,
    tick: Option<u64>,
    pending: Option<Snapshot<S>>,
    catching_up: bool,
    unconfirmed: VecDeque<InputFrame<I>>,
    rejected: u64,
    snapshots: u64,
    buffer: Vec<u8>,
}
/// Packets taken in one poll.
const READS: usize = 32;
/// How long to try to come back.
const RETURN: Duration = Duration::from_secs(30);

impl<S, I: ClientInput> OnlineClient<S, I> {
    /// Sign in with a ticket of the game's login service. `server` is a name
    /// or address with a port, such as `play.example.com:7777`.
    pub fn with_ticket(
        server: &str,
        trust: Trust,
        protocol: Protocol,
        ticket: Vec<u8>,
    ) -> OnlineResult<Self> {
        Self::start(server, trust, protocol, SignIn::Ticket(ticket))
    }
    /// Sign in as this device.
    pub fn with_device(
        server: &str,
        trust: Trust,
        protocol: Protocol,
        key: &DeviceKey,
    ) -> OnlineResult<Self> {
        Self::start(server, trust, protocol, SignIn::Device(key.clone()))
    }
    fn start(server: &str, trust: Trust, protocol: Protocol, who: SignIn) -> OnlineResult<Self> {
        let address = |_| OnlineError::Address(server.to_owned());
        let (host, port) = server.rsplit_once(':').ok_or(()).map_err(address)?;
        let port: u16 = port.parse().map_err(|_| ()).map_err(address)?;
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned();
        let config = trust.client()?;
        // A pinned certificate belongs to a key, not to a name.
        let name = match trust {
            Trust::Public => host.clone(),
            Trust::Pinned(_) => "rnkit-game".into(),
        };
        let codec = Codec::new(protocol).with_budget(PACKET_BYTES)?;
        let (send, news) = mpsc::sync_channel(256);
        let (stop, stopped) = oneshot::channel();
        let route = Route {
            host,
            port,
            name,
            config,
            protocol,
            who,
        };
        let network = std::thread::Builder::new()
            .name("game connection".into())
            .spawn(move || {
                match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime.block_on(route.run(send, stopped)),
                    Err(e) => drop(send.try_send(News::Failed(e.into()))),
                }
            })?;
        Ok(Self {
            news: Inbox::new(news),
            stop: Some(stop),
            network: Some(network),
            codec,
            status: Status::Connecting,
            link: None,
            sent: 0,
            acknowledged: 0,
            tick: None,
            pending: None,
            catching_up: false,
            unconfirmed: VecDeque::new(),
            rejected: 0,
            snapshots: 0,
            buffer: vec![0; PACKET_BYTES],
        })
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn connected(&self) -> bool {
        self.status == Status::Online
    }
    /// The place on the server. It stays the same after a break.
    pub fn player(&self) -> Option<PlayerId> {
        self.link.as_ref().map(|l| l.1)
    }
    pub fn stream(&self) -> Option<StreamId> {
        self.link.as_ref().map(|l| l.2)
    }
    /// Newest accepted server tick.
    pub fn server_tick(&self) -> Option<u64> {
        self.tick
    }
    pub fn acknowledged(&self) -> u64 {
        self.acknowledged
    }
    pub fn sent_sequence(&self) -> u64 {
        self.sent
    }
    pub fn catching_up(&self) -> bool {
        self.catching_up
    }
    pub fn snapshots(&self) -> u64 {
        self.snapshots
    }
    pub fn rejected(&self) -> u64 {
        self.rejected
    }
    /// Time for a packet to the server and back.
    pub fn round_trip(&self) -> Option<Duration> {
        self.link.as_ref().map(|l| l.0.rtt())
    }
    /// Leave the game. The server gives the place away at once.
    pub fn disconnect(&mut self) {
        if let Some((connection, ..)) = self.link.take() {
            connection.close(close::LEFT.into(), b"");
        }
        self.status = Status::Closed;
        self.pending = None;
        self.unconfirmed.clear();
        drop(self.stop.take());
    }
    fn fail<T>(&mut self, error: OnlineError) -> OnlineResult<T> {
        self.link = None;
        self.disconnect();
        Err(error)
    }
}
impl<S: DeserializeOwned, I: ClientInput> OnlineClient<S, I> {
    /// The newest view since the last call. An error is final: the client is
    /// closed and has to be started again.
    pub fn poll(&mut self) -> OnlineResult<Option<Snapshot<S>>> {
        if self.status == Status::Closed {
            return Err(NetError::Disconnected.into());
        }
        let mut reads = 0;
        while reads < READS {
            match self.news.try_recv() {
                Ok(News::Joined(connection, player, stream)) => {
                    self.link = Some((connection, player, stream));
                    self.status = Status::Online;
                    self.sent = 0;
                    self.acknowledged = 0;
                    self.tick = None;
                    self.pending = None;
                    self.unconfirmed.clear();
                }
                Ok(News::Packet(bytes)) => {
                    reads += 1;
                    self.accept(&bytes);
                }
                Ok(News::Lost) => {
                    self.link = None;
                    self.pending = None;
                    self.status = Status::Reconnecting;
                }
                Ok(News::Failed(error)) => return self.fail(error),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    return self.fail(NetError::Disconnected.into());
                }
            }
        }
        self.catching_up = reads == READS;
        Ok(if self.catching_up {
            None
        } else {
            self.pending.take()
        })
    }
    fn accept(&mut self, bytes: &[u8]) {
        let view = self.codec.decode::<Snapshot<S>>(bytes).ok().filter(|v| {
            Some(v.stream) == self.stream()
                && self.tick.is_none_or(|last| v.tick > last)
                && (self.acknowledged..=self.sent).contains(&v.acknowledged)
        });
        let Some(view) = view else {
            self.rejected += 1;
            return;
        };
        self.tick = Some(view.tick);
        self.acknowledged = view.acknowledged;
        while self
            .unconfirmed
            .front()
            .is_some_and(|f| f.sequence <= view.acknowledged)
        {
            self.unconfirmed.pop_front();
        }
        self.snapshots += 1;
        self.pending = Some(view);
    }
}
impl<S, I: ClientInput + Serialize> OnlineClient<S, I> {
    pub fn send(&mut self, input: I) -> OnlineResult<u64> {
        let stream = self.stream().ok_or(NetError::Disconnected)?;
        let sequence = self.sent.checked_add(1).ok_or(NetError::Sequence)?;
        self.send_frame(InputFrame {
            stream,
            sequence,
            input,
        })?;
        Ok(sequence)
    }
    /// Forward an input from `Prediction` without renumbering it.
    pub fn send_frame(&mut self, frame: InputFrame<I>) -> OnlineResult<()> {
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
    /// Repeat the unconfirmed inputs without a new one.
    pub fn resend(&mut self) -> OnlineResult<()> {
        let Some((connection, ..)) = &self.link else {
            return Err(NetError::Disconnected.into());
        };
        let Some(mut batch) = InputBatch::new(self.unconfirmed.iter()) else {
            return Ok(());
        };
        loop {
            match self.codec.encode(&batch, &mut self.buffer) {
                Ok(bytes) => {
                    // A break is reported by the next poll. Until then the
                    // inputs wait and are sent again.
                    let _ = connection.send_datagram(bytes::Bytes::copy_from_slice(bytes));
                    return Ok(());
                }
                Err(NetError::Size) if batch.len() > 1 => batch.truncate(batch.len() / 2),
                Err(e) => return Err(e.into()),
            }
        }
    }
}
impl<S: DeserializeOwned, I: ClientInput + Serialize> OnlineClient<S, I> {
    pub fn update(&mut self, input: I) -> OnlineResult<Option<Snapshot<S>>> {
        let latest = self.poll()?;
        if self.connected() {
            self.send(input)?;
        }
        Ok(latest)
    }
}
impl<S, I: ClientInput> Drop for OnlineClient<S, I> {
    fn drop(&mut self) {
        self.disconnect();
        // At most half a second, so that the server hears the goodbye.
        if let Some(network) = self.network.take() {
            let _ = network.join();
        }
    }
}

struct Route {
    host: String,
    port: u16,
    name: String,
    config: quinn::ClientConfig,
    protocol: Protocol,
    who: SignIn,
}
/// Why one attempt or one connection ended.
enum End {
    /// Worth another try.
    Broken(OnlineError),
    Final(OnlineError),
}
impl From<ConnectionError> for End {
    fn from(error: ConnectionError) -> Self {
        let text = OnlineError::Connection(error.to_string());
        match error {
            ConnectionError::ApplicationClosed(reason) => {
                Self::Final(if reason.error_code == close::REPLACED.into() {
                    OnlineError::Replaced
                } else {
                    text
                })
            }
            // Wrong certificate or protocol. It would fail again.
            ConnectionError::TransportError(_)
            | ConnectionError::ConnectionClosed(_)
            | ConnectionError::VersionMismatch => Self::Final(text),
            _ => Self::Broken(text),
        }
    }
}
impl Route {
    async fn run(self, news: SyncSender<News>, stopped: oneshot::Receiver<()>) {
        let mut endpoints = Vec::new();
        tokio::select! {
            biased;
            _ = stopped => {}
            () = self.keep(&news, &mut endpoints) => {}
        }
        for endpoint in &endpoints {
            endpoint.close(close::LEFT.into(), b"");
            let _ = tokio::time::timeout(Duration::from_millis(500), endpoint.wait_idle()).await;
        }
    }
    async fn keep(&self, news: &SyncSender<News>, endpoints: &mut Vec<Endpoint>) {
        let mut lost: Option<Instant> = None;
        let mut pause = Duration::from_millis(200);
        loop {
            let end = match self.connect(endpoints).await {
                Ok((connection, player, stream)) => {
                    if news
                        .send(News::Joined(connection.clone(), player, stream))
                        .is_err()
                    {
                        return;
                    }
                    lost = None;
                    pause = Duration::from_millis(200);
                    let reason = loop {
                        match connection.read_datagram().await {
                            // Newer packets replace the ones a slow game loop
                            // has not taken.
                            Ok(bytes) => drop(news.try_send(News::Packet(bytes.to_vec()))),
                            Err(e) => break e,
                        }
                    };
                    let end = End::from(reason);
                    if matches!(end, End::Broken(_)) {
                        let _ = news.send(News::Lost);
                        lost = Some(Instant::now());
                    }
                    end
                }
                Err(end) => end,
            };
            match (end, lost) {
                (End::Broken(_), Some(since)) if since.elapsed() < RETURN => {
                    tokio::time::sleep(pause).await;
                    pause = (pause * 2).min(Duration::from_secs(3));
                }
                (End::Broken(e) | End::Final(e), _) => {
                    let _ = news.send(News::Failed(e));
                    return;
                }
            }
        }
    }
    async fn connect(
        &self,
        endpoints: &mut Vec<Endpoint>,
    ) -> Result<(Connection, PlayerId, StreamId), End> {
        let unknown = || End::Broken(OnlineError::Address(format!("{}:{}", self.host, self.port)));
        let found = tokio::net::lookup_host((self.host.as_str(), self.port)).await;
        let mut error = unknown();
        // Try every address of the name, such as IPv6 and then IPv4.
        for address in found.map_err(|_| unknown())?.take(4) {
            match self.try_address(address, endpoints).await {
                Err(End::Broken(e)) => error = End::Broken(e),
                result => return result,
            }
        }
        Err(error)
    }
    async fn try_address(
        &self,
        address: SocketAddr,
        endpoints: &mut Vec<Endpoint>,
    ) -> Result<(Connection, PlayerId, StreamId), End> {
        let broken = |e: std::io::Error| End::Broken(e.into());
        // One socket per address family, also for later attempts.
        let same = |e: &&Endpoint| {
            e.local_addr()
                .is_ok_and(|local| local.is_ipv4() == address.is_ipv4())
        };
        let endpoint = if let Some(endpoint) = endpoints.iter().find(same) {
            endpoint.clone()
        } else {
            let any: SocketAddr = if address.is_ipv4() {
                (Ipv4Addr::UNSPECIFIED, 0).into()
            } else {
                (Ipv6Addr::UNSPECIFIED, 0).into()
            };
            let endpoint = Endpoint::client(any).map_err(broken)?;
            endpoints.push(endpoint.clone());
            endpoint
        };
        let connection = endpoint
            .connect_with(self.config.clone(), address, &self.name)
            .map_err(|e| End::Final(OnlineError::Connection(e.to_string())))?
            .await?;
        let greeting = self.greet(&connection);
        let Ok(result) = tokio::time::timeout(crate::GREETING_TIME, greeting).await else {
            return Err(End::Broken(OnlineError::Connection("no answer".into())));
        };
        let welcome = result.map_err(|e| match connection.close_reason() {
            Some(reason) => End::from(reason),
            None => End::Broken(e),
        })?;
        let refused = |e| Err(End::Final(e));
        match welcome {
            Welcome::Joined { player, stream } => {
                Ok((connection, PlayerId(player), StreamId(stream)))
            }
            Welcome::Denied => refused(OnlineError::Denied),
            Welcome::Full => refused(OnlineError::Full),
            Welcome::Schema(server) => refused(OnlineError::Schema {
                server,
                client: self.protocol.schema,
            }),
            Welcome::Rate(server) => refused(OnlineError::Rate {
                server,
                client: self.protocol.rate.hz(),
            }),
        }
    }
    async fn greet(&self, connection: &Connection) -> OnlineResult<Welcome> {
        let lost = |e: &dyn std::fmt::Display| OnlineError::Connection(e.to_string());
        let credential = match &self.who {
            SignIn::Ticket(ticket) => Credential::Ticket(ticket.clone()),
            SignIn::Device(key) => key.credential(
                &crate::host::binding(connection)
                    .await
                    .ok_or_else(|| lost(&"no key for this connection"))?,
            ),
        };
        let hello = crate::encode(&Hello {
            schema: self.protocol.schema,
            hz: self.protocol.rate.hz(),
            credential,
        })?;
        let (mut send, mut receive) = connection.open_bi().await.map_err(|e| lost(&e))?;
        send.write_all(&hello).await.map_err(|e| lost(&e))?;
        send.finish().map_err(|e| lost(&e))?;
        let bytes = receive.read_to_end(256).await.map_err(|e| lost(&e))?;
        crate::decode(&bytes)
    }
}
