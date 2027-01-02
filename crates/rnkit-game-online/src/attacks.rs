//! Real connections that do what no game client does.
use crate::*;
use quinn::{Connection, Endpoint};
use rnkit_game_core::{Game, Input, TickRate, TickTime};
use rnkit_game_net::{GameServer, Limits, Motion, PlayerStep, ServerConfig};
use std::{net::Ipv4Addr, time::Instant};

struct Rules;
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        TickRate::HZ_60
    }
    fn tick(&mut self, _: Input) {}
}
struct Room {
    server: OnlineServer<Rules>,
    trust: Trust,
    dir: tempfile::TempDir,
}
fn room(change: impl FnOnce(&mut OnlineConfig)) -> Room {
    let dir = tempfile::tempdir().unwrap();
    let certificate = Certificate::load_or_create(dir.path().join("server")).unwrap();
    let trust = Trust::Pinned(certificate.fingerprint());
    let config = ServerConfig {
        schema: 7,
        packet_bytes: PACKET_BYTES,
        limits: Limits::new(32, 32, 128).unwrap(),
        ..Default::default()
    };
    let apply = |_: &mut Rules, _: &[PlayerStep<Motion>], _: TickTime| {};
    let game = GameServer::with_inputs(Rules, config, apply).unwrap();
    let mut online = OnlineConfig::new((Ipv4Addr::LOCALHOST, 0).into());
    change(&mut online);
    Room {
        server: OnlineServer::bind(game, online, certificate, Gate::devices()).unwrap(),
        trust,
        dir,
    }
}
fn endpoint() -> Endpoint {
    Endpoint::client((Ipv4Addr::LOCALHOST, 0).into()).unwrap()
}
impl Room {
    async fn connect(&self, endpoint: &Endpoint) -> Result<Connection, quinn::ConnectionError> {
        let config = self.trust.client().unwrap();
        let connecting = endpoint.connect_with(config, self.server.address(), "rnkit-game");
        connecting.unwrap().await
    }
    /// Sign in with a new device, as an honest client does.
    async fn join(&mut self, endpoint: &Endpoint, name: &str) -> (Connection, Welcome) {
        let connection = self.connect(endpoint).await.unwrap();
        let binding = host::binding(&connection).await.unwrap();
        let key = DeviceKey::load_or_create(self.dir.path().join(name)).unwrap();
        let hello = Hello {
            schema: 7,
            hz: 60,
            credential: key.credential(&binding),
        };
        let (mut send, mut receive) = connection.open_bi().await.unwrap();
        send.write_all(&encode(&hello).unwrap()).await.unwrap();
        send.finish().unwrap();
        let answer = tokio::spawn(async move { receive.read_to_end(1024).await });
        let start = Instant::now();
        while !answer.is_finished() && start.elapsed() < Duration::from_secs(5) {
            self.server.step(|_, _| 0_u8).unwrap();
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        let bytes = answer.await.unwrap().unwrap();
        (connection, decode(&bytes).unwrap())
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn silent_strangers_do_not_take_every_sign_in() {
    let room = room(|_| {});
    let endpoint = endpoint();
    let mut silent = Vec::new();
    for _ in 0..40 {
        // Say nothing after the handshake.
        silent.extend(room.connect(&endpoint).await.ok());
    }
    assert_eq!(
        silent.len(),
        OnlineConfig::new(room.server.address()).greetings
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_house_cannot_fill_the_game() {
    let mut room = room(|config| config.places = Some(3));
    let endpoint = endpoint();
    let mut inside = Vec::new();
    for i in 0..5 {
        let (connection, welcome) = room.join(&endpoint, &format!("{i}")).await;
        let joined = matches!(welcome, Welcome::Joined { .. });
        assert_eq!(joined, i < 3, "{i} {welcome:?}");
        inside.push(connection);
    }
    // Somebody who already plays gets back in all the same.
    let (_back, welcome) = room.join(&endpoint, "1").await;
    assert!(matches!(welcome, Welcome::Joined { .. }), "{welcome:?}");
    assert_eq!(room.server.players().count(), 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flood_ends_and_others_play_on() {
    let mut room = room(|_| {});
    let endpoint = endpoint();
    let (honest, _) = room.join(&endpoint, "honest").await;
    let (loud, _) = room.join(&endpoint, "loud").await;
    let start = Instant::now();
    while loud.close_reason().is_none() && start.elapsed() < Duration::from_secs(8) {
        for _ in 0..200 {
            let _ = loud.send_datagram(bytes::Bytes::from_static(&[7; 200]));
        }
        room.server.step(|_, _| 0_u8).unwrap();
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(loud.close_reason().is_some(), "the flood goes on");
    assert!(honest.close_reason().is_none());
}
