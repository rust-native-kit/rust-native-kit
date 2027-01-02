//! Real encrypted connections on this machine, driven like a game does.
use rnkit_game_core::{Game, Input, TickRate, TickTime};
use rnkit_game_net::{GameServer, Limits, Motion, PlayerId, PlayerStep, Protocol, ServerConfig};
use rnkit_game_online::*;
use rnkit_game_save::SaveData;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, UdpSocket},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Walk {
    x: f32,
}
impl SaveData for Walk {
    const GAME: &'static str = "walk";
}
#[derive(Default)]
struct Rules {
    players: BTreeMap<PlayerId, Walk>,
}
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        TickRate::HZ_60
    }
    fn tick(&mut self, _: Input) {}
}
impl Rules {
    fn apply(&mut self, steps: &[PlayerStep<Motion>], time: TickTime) {
        self.players
            .retain(|id, _| steps.iter().any(|s| s.peer.player() == *id));
        for step in steps {
            let walk = self.players.entry(step.peer.player()).or_default();
            for input in step.inputs() {
                walk.x += input.direction[0] * time.delta();
            }
        }
    }
}
type Server = OnlineServer<Rules>;
type Client = OnlineClient<Walk>;

const PROTOCOL: Protocol = Protocol {
    schema: 7,
    rate: TickRate::HZ_60,
};
fn rules(seats: usize) -> GameServer<Rules> {
    let config = ServerConfig {
        schema: PROTOCOL.schema,
        packet_bytes: PACKET_BYTES,
        limits: Limits::new(seats, 32, 128).unwrap(),
        ..Default::default()
    };
    GameServer::with_inputs(Rules::default(), config, Rules::apply)
        .unwrap()
        .catch_up()
}
struct Room {
    server: Server,
    print: Fingerprint,
    dir: tempfile::TempDir,
    events: Vec<AccountEvent>,
}
fn room(seats: usize, gate: Gate, hold: Duration) -> Room {
    let dir = tempfile::tempdir().unwrap();
    let certificate = Certificate::load_or_create(dir.path().join("server")).unwrap();
    let print = certificate.fingerprint();
    let config = OnlineConfig {
        hold,
        ..OnlineConfig::new((Ipv4Addr::LOCALHOST, 0).into())
    };
    Room {
        server: OnlineServer::bind(rules(seats), config, certificate, gate).unwrap(),
        print,
        dir,
        events: Vec::new(),
    }
}
impl Room {
    fn address(&self) -> String {
        self.server.address().to_string()
    }
    fn trust(&self) -> Trust {
        Trust::Pinned(self.print)
    }
    fn device(&self, name: &str) -> DeviceKey {
        DeviceKey::load_or_create(self.dir.path().join(name)).unwrap()
    }
    fn join(&self, name: &str) -> Client {
        Client::with_device(&self.address(), self.trust(), PROTOCOL, &self.device(name)).unwrap()
    }
    fn step(&mut self) {
        let view = |server: &GameServer<Rules>, peer: rnkit_game_net::Peer| {
            let players = &server.game().players;
            players.get(&peer.player()).copied().unwrap_or_default()
        };
        self.server.step(view).unwrap();
        self.events.extend(self.server.take_events());
    }
    /// Run in real time until something holds.
    fn until(&mut self, what: &str, mut done: impl FnMut(&mut Self) -> bool) {
        let start = Instant::now();
        while !done(self) {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "waiting for {what}"
            );
            self.step();
            std::thread::sleep(Duration::from_millis(4));
        }
    }
    fn until_online(&mut self, client: &mut Client) {
        self.until("a connection", |_| {
            client.poll().unwrap();
            client.connected()
        });
    }
}
/// A game scene must be able to hold its client.
const _: () = {
    const fn shared<T: Send + Sync>() {}
    shared::<Client>();
};
fn right() -> Motion {
    Motion {
        direction: [1., 0.],
        ..Default::default()
    }
}
fn failure(room: &mut Room, client: &mut Client) -> OnlineError {
    let mut error = None;
    room.until("a refusal", |_| {
        error = client.poll().err();
        error.is_some()
    });
    assert_eq!(client.status(), Status::Closed);
    error.unwrap()
}

#[test]
fn two_accounts_play_and_every_input_counts() {
    let mut room = room(2, Gate::devices(), Duration::from_secs(20));
    let mut clients = [room.join("a"), room.join("b")];
    for client in &mut clients {
        room.until_online(client);
    }
    assert_ne!(clients[0].player(), clients[1].player());
    for _ in 0..120 {
        for client in &mut clients {
            client.update(right()).unwrap();
        }
        room.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut last = [Walk::default(); 2];
    room.until("all inputs", |_| {
        for (client, last) in clients.iter_mut().zip(&mut last) {
            if let Some(view) = client.poll().unwrap() {
                *last = view.state;
            }
            client.resend().unwrap();
        }
        clients.iter().all(|c| c.acknowledged() == 120)
    });
    for walk in last {
        assert!((walk.x - 2.).abs() < 0.001, "{walk:?}");
    }
    assert!(clients[0].round_trip().unwrap() < Duration::from_millis(200));
    // A third account finds no place. A goodbye frees one at once.
    let mut third = room.join("c");
    assert!(matches!(failure(&mut room, &mut third), OnlineError::Full));
    clients[0].disconnect();
    room.until("a free place", |r| r.server.players().count() == 1);
    let mut third = room.join("c");
    room.until_online(&mut third);
}

#[test]
fn a_ticket_is_needed_and_the_wrong_server_or_version_is_refused() {
    let secret = TicketKey::random_secret().unwrap();
    let key = TicketKey::new("walk", &secret).unwrap();
    let mina = Account::new("mina").unwrap();
    let ticket = key.issue(&mina, Duration::from_secs(600)).unwrap();
    let mut room = room(4, Gate::tickets(key), Duration::from_secs(20));
    let (address, trust) = (room.address(), room.trust());

    let mut good = Client::with_ticket(&address, trust.clone(), PROTOCOL, ticket.clone()).unwrap();
    room.until_online(&mut good);
    assert_eq!(room.server.account(good.player().unwrap()), Some(&mina));

    let mut forged = ticket.clone();
    *forged.last_mut().unwrap() ^= 1;
    let mut bad = Client::with_ticket(&address, trust.clone(), PROTOCOL, forged).unwrap();
    assert!(matches!(failure(&mut room, &mut bad), OnlineError::Denied));
    // Devices were not allowed here.
    let mut device = room.join("a");
    assert!(matches!(
        failure(&mut room, &mut device),
        OnlineError::Denied
    ));

    for (protocol, schema) in [
        (
            Protocol {
                schema: 8,
                ..PROTOCOL
            },
            true,
        ),
        (
            Protocol {
                rate: TickRate::HZ_120,
                ..PROTOCOL
            },
            false,
        ),
    ] {
        let mut old =
            Client::with_ticket(&address, trust.clone(), protocol, ticket.clone()).unwrap();
        let error = failure(&mut room, &mut old);
        assert_eq!(
            matches!(error, OnlineError::Schema { server: 7, .. }),
            schema
        );
        assert_eq!(
            matches!(error, OnlineError::Rate { server: 60, .. }),
            !schema
        );
    }
    // Another server with a certificate of its own, and a public authority
    // that does not know this one. The ticket is never sent to either.
    for trust in [Trust::Pinned(Fingerprint([1; 32])), Trust::Public] {
        let mut fooled = Client::with_ticket(&address, trust, PROTOCOL, ticket.clone()).unwrap();
        let error = failure(&mut room, &mut fooled);
        assert!(matches!(error, OnlineError::Connection(_)), "{error}");
    }
    assert_eq!(room.server.players().count(), 1);
}

#[test]
fn the_same_account_gets_its_place_and_its_progress_back() {
    let mut room = room(2, Gate::devices(), Duration::from_millis(500));
    let store = AccountStore::<Walk>::open(room.dir.path().join("saves")).unwrap();
    let mut client = room.join("a");
    room.until_online(&mut client);
    let player = client.player().unwrap();
    for _ in 0..60 {
        client.update(right()).unwrap();
        room.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    room.until("inputs", |_| {
        client.poll().unwrap();
        client.resend().unwrap();
        client.acknowledged() == 60
    });
    // A second device of the same account takes over, at the same place.
    let mut second = room.join("a");
    room.until_online(&mut second);
    assert_eq!(second.player(), Some(player));
    let error = failure(&mut room, &mut client);
    assert!(matches!(error, OnlineError::Replaced), "{error}");
    let mut seen = None;
    room.until("the old position", |_| {
        if let Some(view) = second.poll().unwrap() {
            seen = Some(view.state.x);
        }
        seen.is_some()
    });
    assert!((seen.unwrap() - 1.).abs() < 0.001);

    // Leaving announces it while the state is still there to be saved.
    second.disconnect();
    room.until("the farewell", |r| {
        matches!(r.events.last(), Some(AccountEvent::Leaving { .. }))
    });
    let Some(AccountEvent::Leaving {
        account,
        player: left,
    }) = room.events.last().cloned()
    else {
        unreachable!()
    };
    assert_eq!(left, player);
    let state = room.server.server().game().players[&left];
    store.save(&account, state);
    room.step();
    assert!(room.server.server().game().players.is_empty());

    // Days later, a new place with the saved progress.
    let mut again = room.join("a");
    room.until("a new place", |r| {
        again.poll().unwrap();
        matches!(r.events.last(), Some(AccountEvent::Joined { .. }))
    });
    let Some(AccountEvent::Joined { account, player }) = room.events.last().cloned() else {
        unreachable!()
    };
    let saved = store.load(&account).unwrap().unwrap();
    room.server.game_mut().players.insert(player, saved);
    let mut seen = None;
    room.until("the first view", |_| {
        seen = again.poll().unwrap().map(|view| view.state.x);
        seen.is_some()
    });
    // The very first view already holds what was loaded.
    assert!((seen.unwrap() - 1.).abs() < 0.001, "{seen:?}");
}

#[test]
fn a_broken_connection_returns_by_itself_to_its_place() {
    // Every packet passes through here, so the way can be cut.
    let mut room = room(2, Gate::devices(), Duration::from_secs(20));
    let relay = Relay::new(room.server.address());
    let mut client =
        Client::with_device(&relay.address, room.trust(), PROTOCOL, &room.device("a")).unwrap();
    room.until_online(&mut client);
    let (player, stream) = (client.player(), client.stream());
    relay.cut(true);
    room.until("the loss", |_| {
        client.poll().unwrap();
        client.status() == Status::Reconnecting
    });
    assert_eq!(room.server.players().count(), 1, "the place is held");
    relay.cut(false);
    room.until_online(&mut client);
    assert_eq!(client.player(), player);
    assert_ne!(client.stream(), stream);
    client.update(right()).unwrap();
    room.until("a new input", |_| {
        client.poll().unwrap();
        client.resend().unwrap();
        client.acknowledged() == 1
    });
    assert_eq!(room.server.traffic().returned, 1);
}

#[test]
fn noise_from_strangers_changes_nothing() {
    let mut room = room(2, Gate::devices(), Duration::from_secs(20));
    let stranger = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let mut seed = 5u32;
    for size in 0..1400 {
        let bytes: Vec<u8> = (0..size)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 16) as u8
            })
            .collect();
        let _ = stranger.send_to(&bytes, room.server.address());
        if size % 50 == 0 {
            room.step();
        }
    }
    let mut client = room.join("a");
    room.until_online(&mut client);
    assert_eq!(room.server.traffic().joined, 1);
}

#[test]
fn a_place_is_given_up_when_nobody_returns() {
    let mut room = room(1, Gate::devices(), Duration::from_millis(300));
    let relay = Relay::new(room.server.address());
    let key = room.device("a");
    let mut client = Client::with_device(&relay.address, room.trust(), PROTOCOL, &key).unwrap();
    room.until_online(&mut client);
    relay.cut(true);
    room.until("the farewell", |r| {
        matches!(r.events.last(), Some(AccountEvent::Leaving { .. }))
    });
    let mut other = room.join("b");
    room.until_online(&mut other);
}

struct Relay {
    address: String,
    cut: std::sync::Arc<std::sync::atomic::AtomicBool>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Relay {
    fn new(server: std::net::SocketAddr) -> Self {
        use std::sync::{Arc, atomic::AtomicBool, atomic::Ordering};
        let front = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let back = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        for socket in [&front, &back] {
            socket.set_nonblocking(true).unwrap();
        }
        let address = front.local_addr().unwrap().to_string();
        let (cut, stop) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        let flags = (cut.clone(), stop.clone());
        std::thread::spawn(move || {
            let mut buffer = [0; 2048];
            let mut client = None;
            while !flags.1.load(Ordering::Relaxed) {
                let mut quiet = true;
                while let Ok((n, from)) = front.recv_from(&mut buffer) {
                    client = Some(from);
                    quiet = false;
                    if !flags.0.load(Ordering::Relaxed) {
                        let _ = back.send_to(&buffer[..n], server);
                    }
                }
                while let Ok((n, _)) = back.recv_from(&mut buffer) {
                    quiet = false;
                    if let Some(to) = client.filter(|_| !flags.0.load(Ordering::Relaxed)) {
                        let _ = front.send_to(&buffer[..n], to);
                    }
                }
                if quiet {
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
        });
        Self { address, cut, stop }
    }
    fn cut(&self, cut: bool) {
        self.cut.store(cut, std::sync::atomic::Ordering::Relaxed);
    }
}
impl Drop for Relay {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}
