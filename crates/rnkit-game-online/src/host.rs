//! The game loop owns the rules and the places. A thread of its own answers
//! the network, so a slow or hostile client never holds up a tick.
use crate::{
    Account, Certificate, GREETING_BYTES, GREETING_TIME, Gate, Hello, Inbox, OnlineError,
    OnlineResult, PACKET_BYTES, Welcome, close,
    limits::{Crowd, Flow, Meter, neighborhood},
};
use quinn::{Connection, Endpoint};
use rnkit_game_core::Game;
use rnkit_game_net::{
    ClientInput, GameServer, InputBatch, Motion, NetError, Peer, PlayerId, Protocol, ServerFrame,
    Snapshot,
};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr},
    sync::{
        Arc,
        mpsc::{self, SyncSender, TryRecvError, TrySendError},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tokio::sync::{Semaphore, oneshot};

#[derive(Clone, Copy, Debug)]
pub struct OnlineConfig {
    /// Where to listen, such as `[::]:7777` for every network.
    pub address: SocketAddr,
    /// Keep the place of a player whose connection broke for this long.
    pub hold: Duration,
    /// Let go of a player who sends no input for this long.
    pub idle: Duration,
    /// How many may be signing in from one home or office at the same time.
    /// More are refused, so that nobody can keep others from signing in.
    pub greetings: usize,
    /// How many may play from one home or office. Players on a mobile network
    /// can share an address, so there is no limit unless you set one. Set it
    /// with [`Gate::devices`], where anybody can make up any number of players.
    pub places: Option<usize>,
}
impl OnlineConfig {
    pub fn new(address: SocketAddr) -> Self {
        Self {
            address,
            hold: Duration::from_secs(20),
            idle: Duration::from_secs(60),
            greetings: 12,
            places: None,
        }
    }
}

/// Changes of who is in the game, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountEvent {
    /// A place was given. Load what was saved for the account now, before the
    /// next tick.
    Joined { account: Account, player: PlayerId },
    /// The same account is back at its place.
    Returned { account: Account, player: PlayerId },
    /// The place is given up at the start of the next tick. The state of the
    /// player is still there: save it now.
    Leaving { account: Account, player: PlayerId },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OnlineTraffic {
    pub inputs: u64,
    /// Malformed, stale or invalid packets from players.
    pub rejected: u64,
    pub snapshots: u64,
    pub bytes_out: u64,
    /// Snapshots a connection could not take at that moment.
    pub dropped: u64,
    pub joined: u64,
    pub returned: u64,
    pub left: u64,
    pub refused: u64,
}

struct Link {
    connection: Connection,
    inputs: Inbox<Vec<u8>>,
}
struct Arrival {
    account: Account,
    link: Link,
    answer: oneshot::Sender<Welcome>,
}
struct Seat {
    account: Account,
    from: IpAddr,
    peer: Peer,
    link: Option<Link>,
    /// Send one full view as soon as possible.
    initial: bool,
    /// Joined in this very call. The game has not had a chance to load what
    /// was saved, so there is nothing true to show yet.
    fresh: bool,
    last_input: u64,
    lost: Option<u64>,
    leaving: bool,
}

/// Inputs of one player waiting for the game loop.
const QUEUE: usize = 64;
/// People signing in at the same time.
const GREETINGS: usize = 64;

pub struct OnlineServer<G: Game, I: ClientInput = Motion> {
    game: GameServer<G, I>,
    seats: BTreeMap<PlayerId, Seat>,
    next: u64,
    arrivals: Inbox<Arrival>,
    events: Vec<AccountEvent>,
    traffic: OnlineTraffic,
    hold: u64,
    idle: u64,
    places: Option<usize>,
    address: SocketAddr,
    buffer: Vec<u8>,
    stop: Option<oneshot::Sender<()>>,
    network: Option<JoinHandle<()>>,
}
impl<G: Game, I: ClientInput> OnlineServer<G, I> {
    /// Leave `idle_ticks` of the server config at 0. Otherwise the rules would
    /// drop a player before [`AccountEvent::Leaving`] can save them.
    pub fn bind(
        game: GameServer<G, I>,
        config: OnlineConfig,
        certificate: Certificate,
        gate: Gate,
    ) -> OnlineResult<Self> {
        let inner = game.config();
        if game.inputs().player_count() != 0
            || inner.packet_bytes > PACKET_BYTES
            || inner.idle_ticks != 0
        {
            return Err(OnlineError::Config { max: PACKET_BYTES });
        }
        let protocol = game.codec().protocol();
        let ticks = |time: Duration| (time.as_secs_f64() * f64::from(protocol.rate.hz())) as u64;
        let (send, arrivals) = mpsc::sync_channel(GREETINGS);
        let (stop, stopped) = oneshot::channel();
        let server = certificate.server()?;
        let (ready, started) = mpsc::sync_channel(1);
        let network = std::thread::Builder::new()
            .name("game network".into())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    // Custom ticket checks may block.
                    .max_blocking_threads(8)
                    .build()
                {
                    Ok(runtime) => runtime,
                    Err(e) => return drop(ready.send(Err(e))),
                };
                runtime.block_on(async move {
                    let endpoint = match Endpoint::server(server, config.address) {
                        Ok(endpoint) => endpoint,
                        Err(e) => return drop(ready.send(Err(e))),
                    };
                    let _ = ready.send(endpoint.local_addr());
                    serve(endpoint, protocol, gate, config.greetings, send, stopped).await;
                });
            })?;
        let address = started
            .recv()
            .map_err(|_| std::io::Error::other("the network thread ended"))??;
        Ok(Self {
            game,
            seats: BTreeMap::new(),
            next: 0,
            arrivals: Inbox::new(arrivals),
            events: Vec::new(),
            traffic: OnlineTraffic::default(),
            hold: ticks(config.hold),
            idle: ticks(config.idle).max(1),
            places: config.places,
            address,
            buffer: vec![0; PACKET_BYTES],
            stop: Some(stop),
            network: Some(network),
        })
    }
    /// The address in use, with the real port if 0 was asked for.
    pub fn address(&self) -> SocketAddr {
        self.address
    }
    pub fn protocol(&self) -> Protocol {
        self.game.codec().protocol()
    }
    pub fn server(&self) -> &GameServer<G, I> {
        &self.game
    }
    /// For giving a player their saved state, between ticks.
    pub fn game_mut(&mut self) -> &mut G {
        self.game.game_mut()
    }
    pub fn traffic(&self) -> OnlineTraffic {
        self.traffic
    }
    pub fn account(&self, player: PlayerId) -> Option<&Account> {
        Some(&self.seats.get(&player)?.account)
    }
    /// Everybody with a place, also while their connection is broken.
    pub fn players(&self) -> impl Iterator<Item = (PlayerId, &Account, bool)> {
        self.seats
            .iter()
            .map(|(id, seat)| (*id, &seat.account, seat.link.is_some()))
    }
    /// Who came and went since the last call. Call it after every step.
    pub fn take_events(&mut self) -> Vec<AccountEvent> {
        std::mem::take(&mut self.events)
    }
    /// Send somebody away, for example after a ban.
    pub fn remove(&mut self, player: PlayerId) {
        self.leave(player, close::EXPIRED);
    }
    /// Announce [`AccountEvent::Leaving`] for everybody, for a clean end.
    pub fn close(&mut self) -> Vec<AccountEvent> {
        for player in self.seats.keys().copied().collect::<Vec<_>>() {
            self.leave(player, close::STOPPED);
        }
        self.take_events()
    }

    fn leave(&mut self, player: PlayerId, code: u32) {
        let Some(seat) = self.seats.get_mut(&player).filter(|s| !s.leaving) else {
            return;
        };
        seat.leaving = true;
        if let Some(link) = seat.link.take() {
            link.connection.close(code.into(), b"");
        }
        self.traffic.left += 1;
        self.events.push(AccountEvent::Leaving {
            account: seat.account.clone(),
            player,
        });
    }
    /// Places that are taken from where this one comes. One whose connection
    /// is broken counts as well, or breaking it would make room.
    fn neighbors(&self, link: &Link) -> usize {
        let from = neighborhood(link.connection.remote_address().ip());
        self.seats.values().filter(|s| s.from == from).count()
    }
    /// Places announced as leaving are free from here on.
    fn clear(&mut self) -> OnlineResult<()> {
        let gone: Vec<_> = self
            .seats
            .iter()
            .filter(|(_, s)| s.leaving)
            .map(|(id, s)| (*id, s.peer))
            .collect();
        for (id, peer) in gone {
            self.game.disconnect(peer)?;
            self.seats.remove(&id);
        }
        Ok(())
    }
    fn welcome(&mut self) -> OnlineResult<()> {
        for _ in 0..GREETINGS {
            let Ok(arrival) = self.arrivals.try_recv() else {
                break;
            };
            let Arrival {
                account,
                link,
                answer,
            } = arrival;
            if link.connection.close_reason().is_some() {
                continue;
            }
            let now = self.game.ticks();
            let known = self
                .seats
                .iter()
                .find(|(_, seat)| seat.account == account)
                .map(|(id, _)| *id);
            let player = if let Some(player) = known {
                let seat = self.seats.get_mut(&player).expect("just found");
                seat.from = neighborhood(link.connection.remote_address().ip());
                if let Some(old) = seat.link.replace(link) {
                    old.connection.close(close::REPLACED.into(), b"");
                }
                // A new stream, so that late packets of the old one are void.
                seat.peer = self.game.reconnect(seat.peer)?;
                seat.lost = None;
                seat.last_input = now;
                seat.initial = true;
                self.traffic.returned += 1;
                self.events.push(AccountEvent::Returned { account, player });
                player
            } else if self.seats.len() >= self.game.config().limits.max_players()
                || self
                    .places
                    .is_some_and(|most| self.neighbors(&link) >= most)
            {
                self.traffic.refused += 1;
                let _ = answer.send(Welcome::Full);
                continue;
            } else {
                self.next = self.next.checked_add(1).ok_or(NetError::Sequence)?;
                let player = PlayerId(self.next);
                let seat = Seat {
                    account: account.clone(),
                    from: neighborhood(link.connection.remote_address().ip()),
                    peer: self.game.connect(player)?,
                    link: Some(link),
                    initial: true,
                    fresh: true,
                    last_input: now,
                    lost: None,
                    leaving: false,
                };
                self.seats.insert(player, seat);
                self.traffic.joined += 1;
                self.events.push(AccountEvent::Joined { account, player });
                player
            };
            let _ = answer.send(Welcome::Joined {
                player: player.0,
                stream: self.seats[&player].peer.stream().0,
            });
        }
        Ok(())
    }
}
impl<G: Game, I: ClientInput + DeserializeOwned> OnlineServer<G, I> {
    /// Advance exactly one fixed tick. The callback runs only for due views.
    pub fn step<S: Serialize>(
        &mut self,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> OnlineResult<ServerFrame> {
        self.receive()?;
        let frame = self.game.step();
        self.publish(frame, view)
    }
    /// Run the ticks that are due after this much real time.
    pub fn advance<S: Serialize>(
        &mut self,
        elapsed: Duration,
        view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> OnlineResult<ServerFrame> {
        self.receive()?;
        let frame = self.game.advance(elapsed);
        self.publish(frame, view)
    }
    fn receive(&mut self) -> OnlineResult<()> {
        self.clear()?;
        for seat in self.seats.values_mut() {
            seat.fresh = false;
        }
        self.welcome()?;
        let now = self.game.ticks();
        let mut leaving = Vec::new();
        for (&player, seat) in &mut self.seats {
            let Some(link) = &mut seat.link else {
                if seat.lost.is_some_and(|at| now - at >= self.hold) {
                    leaving.push((player, close::EXPIRED));
                }
                continue;
            };
            let mut open = true;
            for _ in 0..QUEUE {
                match link.inputs.try_recv() {
                    Ok(bytes) => {
                        let batch = self.game.codec().decode::<InputBatch<I>>(&bytes);
                        if batch.is_ok_and(|b| self.game.submit_batch(seat.peer, &b).is_ok()) {
                            self.traffic.inputs += 1;
                            seat.last_input = now;
                        } else {
                            self.traffic.rejected += 1;
                        }
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        open = false;
                        break;
                    }
                }
            }
            match link.connection.close_reason() {
                // The player left on purpose.
                Some(quinn::ConnectionError::ApplicationClosed(reason))
                    if reason.error_code == close::LEFT.into() =>
                {
                    leaving.push((player, close::LEFT));
                }
                Some(_) => {
                    seat.link = None;
                    seat.lost = Some(now);
                }
                None if !open || now - seat.last_input >= self.idle => {
                    leaving.push((player, close::EXPIRED));
                }
                None => {}
            }
        }
        for (player, code) in leaving {
            self.leave(player, code);
        }
        Ok(())
    }
    fn publish<S: Serialize>(
        &mut self,
        frame: ServerFrame,
        mut view: impl FnMut(&GameServer<G, I>, Peer) -> S,
    ) -> OnlineResult<ServerFrame> {
        let codec = self.game.codec();
        let mut oversized = None;
        for (player, seat) in &mut self.seats {
            let Some(link) = &seat.link else { continue };
            if seat.leaving || seat.fresh || !(frame.publish || seat.initial) {
                continue;
            }
            let state = view(&self.game, seat.peer);
            let snapshot: Snapshot<S> = self.game.snapshot(seat.peer, state)?;
            let bytes = match codec.encode(&snapshot, &mut self.buffer) {
                Ok(bytes) => bytes,
                Err(NetError::Size) => {
                    // One large view must not silence the other players.
                    oversized.get_or_insert(OnlineError::SnapshotSize {
                        player: player.0,
                        budget: codec.max_bytes(),
                    });
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            let size = bytes.len() as u64;
            if link
                .connection
                .send_datagram(bytes::Bytes::copy_from_slice(bytes))
                .is_ok()
            {
                self.traffic.snapshots += 1;
                self.traffic.bytes_out += size;
                seat.initial = false;
            } else {
                self.traffic.dropped += 1;
            }
        }
        oversized.map_or(Ok(frame), Err)
    }
}
impl<G: Game, I: ClientInput> Drop for OnlineServer<G, I> {
    fn drop(&mut self) {
        for seat in self.seats.values_mut() {
            if let Some(link) = seat.link.take() {
                link.connection.close(close::STOPPED.into(), b"");
            }
        }
        // Sign-ins that nobody answers any more end with their channel.
        drop(self.stop.take());
        while self.arrivals.try_recv().is_ok() {}
        if let Some(network) = self.network.take() {
            let _ = network.join();
        }
    }
}

async fn serve(
    endpoint: Endpoint,
    protocol: Protocol,
    gate: Gate,
    most: usize,
    arrivals: SyncSender<Arrival>,
    mut stopped: oneshot::Receiver<()>,
) {
    let places = Arc::new(Semaphore::new(GREETINGS));
    let crowd = Crowd::default();
    loop {
        let incoming = tokio::select! {
            biased;
            _ = &mut stopped => break,
            incoming = endpoint.accept() => match incoming {
                Some(incoming) => incoming,
                None => break,
            },
        };
        // Make sure the sender really has its address, before spending any
        // memory or a certificate on it.
        if !incoming.remote_address_validated() {
            let _ = incoming.retry();
            continue;
        }
        let Some(neighbor) = crowd.enter(incoming.remote_address().ip(), most) else {
            incoming.refuse();
            continue;
        };
        let Ok(place) = places.clone().try_acquire_owned() else {
            incoming.refuse();
            continue;
        };
        let (gate, arrivals) = (gate.clone(), arrivals.clone());
        tokio::spawn(async move {
            let greeting = async {
                let connection = incoming.await.ok()?;
                greet(&connection, protocol, gate, arrivals).await
            };
            let entered = tokio::time::timeout(GREETING_TIME, greeting).await;
            drop((place, neighbor));
            if let Ok(Some((connection, inputs))) = entered {
                let meter = Meter::new(protocol.rate.hz(), Instant::now());
                forward(connection, inputs, meter).await;
            }
        });
    }
    endpoint.close(close::STOPPED.into(), b"");
    let _ = tokio::time::timeout(Duration::from_millis(500), endpoint.wait_idle()).await;
}

pub(crate) async fn binding(connection: &Connection) -> Option<[u8; 32]> {
    let mut binding = [0; 32];
    connection
        .export_keying_material(&mut binding, b"EXPORTER-rnkit-game-sign-in", b"")
        .ok()?;
    Some(binding)
}

async fn greet(
    connection: &Connection,
    protocol: Protocol,
    gate: Gate,
    arrivals: SyncSender<Arrival>,
) -> Option<(Connection, SyncSender<Vec<u8>>)> {
    let (mut send, mut receive) = connection.accept_bi().await.ok()?;
    let bytes = receive.read_to_end(GREETING_BYTES).await.ok()?;
    let hello: Hello = crate::decode(&bytes).ok()?;
    let binding = binding(connection).await?;
    let (queue, inputs) = mpsc::sync_channel(QUEUE);
    let welcome = if hello.schema != protocol.schema {
        Welcome::Schema(protocol.schema)
    } else if hello.hz != protocol.rate.hz() {
        Welcome::Rate(protocol.rate.hz())
    } else {
        let check = move || gate.admit(&hello.credential, &binding);
        match tokio::task::spawn_blocking(check).await.ok()? {
            None => Welcome::Denied,
            Some(account) => {
                let (answer, asked) = oneshot::channel();
                let link = Link {
                    connection: connection.clone(),
                    inputs: Inbox::new(inputs),
                };
                let arrival = Arrival {
                    account,
                    link,
                    answer,
                };
                if arrivals.try_send(arrival).is_err() {
                    Welcome::Full
                } else {
                    asked.await.ok()?
                }
            }
        }
    };
    let bytes = crate::encode(&welcome).ok()?;
    send.write_all(&bytes).await.ok()?;
    send.finish().ok()?;
    if let Welcome::Joined { .. } = welcome {
        return Some((connection.clone(), queue));
    }
    // Let the answer arrive before the connection ends.
    let _ = send.stopped().await;
    connection.close(close::REFUSED.into(), b"");
    None
}

async fn forward(connection: Connection, inputs: SyncSender<Vec<u8>>, mut meter: Meter) {
    while let Ok(bytes) = connection.read_datagram().await {
        match meter.packet(Instant::now()) {
            Flow::Take => {}
            Flow::Drop => continue,
            Flow::Flood => {
                connection.close(close::EXPIRED.into(), b"");
                break;
            }
        }
        if bytes.len() > PACKET_BYTES {
            continue;
        }
        match inputs.try_send(bytes.to_vec()) {
            // Every packet repeats what was lost, so dropping one is fine.
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => break,
        }
    }
    // Keep the channel until the connection has really ended. The game loop
    // tells a lost connection from a replaced one by its reason.
    connection.closed().await;
}
