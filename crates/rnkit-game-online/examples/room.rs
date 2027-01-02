//! A small room to try a real network with.
//!
//! On the server:  cargo run --example room -- serve 0.0.0.0:7777 room-data
//! On the client:  cargo run --example room -- join <server>:7777 <fingerprint> player-data
//!
//! The server saves how far each account has walked and gives it back later.
use rnkit_game_core::{Game, Input, TickRate, TickTime};
use rnkit_game_net::{
    GameServer, Limits, Motion, Peer, PlayerId, PlayerStep, Prediction, Protocol, ServerConfig,
};
use rnkit_game_online::*;
use rnkit_game_save::SaveData;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};

type Outcome = Result<(), Box<dyn std::error::Error>>;
const PROTOCOL: Protocol = Protocol {
    schema: 1,
    rate: TickRate::HZ_60,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Walk {
    x: f32,
}
impl Walk {
    fn apply(&mut self, input: &Motion, dt: f32) {
        self.x += input.direction[0] * dt;
    }
}
impl SaveData for Walk {
    const GAME: &'static str = "rnkit-room";
}
#[derive(Default)]
struct Rules {
    players: BTreeMap<PlayerId, Walk>,
}
impl Game for Rules {
    fn tick_rate(&self) -> TickRate {
        PROTOCOL.rate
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
                walk.apply(input, time.delta());
            }
        }
    }
}

fn serve(address: &str, folder: &Path, seconds: Option<u64>) -> Outcome {
    let certificate = Certificate::load_or_create(folder)?;
    println!("FINGERPRINT {}", certificate.fingerprint());
    let store = AccountStore::<Walk>::open(folder.join("accounts"))?;
    let settings = ServerConfig {
        schema: PROTOCOL.schema,
        packet_bytes: PACKET_BYTES,
        limits: Limits::new(16, 32, 128)?,
        ..Default::default()
    };
    let game = GameServer::with_inputs(Rules::default(), settings, Rules::apply)?.catch_up();
    let config = OnlineConfig::new(address.parse()?);
    let mut server = OnlineServer::bind(game, config, certificate, Gate::devices())?;
    println!("LISTENING {}", server.address());
    let view = |game: &GameServer<Rules>, peer: Peer| {
        let players = &game.game().players;
        players.get(&peer.player()).copied().unwrap_or_default()
    };
    let start = Instant::now();
    let mut last = start;
    while seconds.is_none_or(|s| start.elapsed() < Duration::from_secs(s)) {
        let now = Instant::now();
        server.advance(now - last, view)?;
        last = now;
        for event in server.take_events() {
            println!("EVENT {event:?}");
            settle(&mut server, &store, event)?;
        }
        std::thread::sleep(
            server
                .server()
                .until_next_tick()
                .unwrap_or(Duration::from_millis(5)),
        );
    }
    for event in server.close() {
        settle(&mut server, &store, event)?;
    }
    store.flush();
    println!("TRAFFIC {:?}", server.traffic());
    Ok(())
}
/// Load on arrival, save on leaving.
fn settle(
    server: &mut OnlineServer<Rules>,
    store: &AccountStore<Walk>,
    event: AccountEvent,
) -> Outcome {
    match event {
        AccountEvent::Joined { account, player } => {
            let saved = store.load(&account)?.unwrap_or_default();
            println!("LOADED {:.3}", saved.x);
            server.game_mut().players.insert(player, saved);
        }
        AccountEvent::Returned { .. } => {}
        AccountEvent::Leaving { account, player } => {
            if let Some(walk) = server.server().game().players.get(&player) {
                println!("SAVED {:.3}", walk.x);
                store.save(&account, *walk);
            }
        }
    }
    Ok(())
}

/// Walk right for a while, with prediction, and compare with the server.
fn join(address: &str, print: &str, folder: &Path, seconds: u64) -> Outcome {
    std::fs::create_dir_all(folder)?;
    let key = DeviceKey::load_or_create(folder.join("device.key"))?;
    let trust = Trust::Pinned(print.parse()?);
    let mut client = OnlineClient::<Walk>::with_device(address, trust, PROTOCOL, &key)?;
    let mut prediction: Option<Prediction<Motion, Walk>> = None;
    let mut stream = None;
    let (mut ticks, mut corrections, mut first) = (0u64, 0u64, None);
    let start = Instant::now();
    let mut next = start;
    let input = Motion {
        direction: [1., 0.],
        ..Default::default()
    };
    let mut trips = Vec::new();
    while start.elapsed() < Duration::from_secs(seconds) {
        let view = client.poll()?;
        if client.stream() != stream {
            stream = client.stream();
            prediction = None;
        }
        if let Some(view) = view {
            first.get_or_insert(view.state.x);
            if let Some(p) = &mut prediction {
                let before = p.state().x;
                p.reconcile(view)?;
                corrections += u64::from((p.state().x - before).abs() > 0.001);
            } else {
                prediction = Some(Prediction::<Motion, Walk>::new(
                    view,
                    PROTOCOL.rate,
                    128,
                    Walk::apply,
                )?);
            }
        }
        if let Some(p) = prediction.as_mut().filter(|_| client.connected()) {
            match p.predict(input) {
                Ok(frame) => {
                    client.send_frame(frame)?;
                    ticks += 1;
                }
                Err(_) => client.resend()?,
            }
            trips.extend(client.round_trip());
        }
        next += Duration::from_secs_f64(1. / 60.);
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    trips.sort_unstable();
    println!(
        "RESULT start {:.3} end {:.3}, {ticks} inputs, {} confirmed, {corrections} corrections, {} snapshots, rtt {:?}",
        first.unwrap_or_default(),
        prediction.map_or(0., |p| p.state().x),
        client.acknowledged(),
        client.snapshots(),
        trips.get(trips.len() / 2),
    );
    Ok(())
}

fn main() -> Outcome {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let seconds = |i: usize| args.get(i).map(|s| s.parse()).transpose();
    match args.first().map(String::as_str) {
        Some("serve") if args.len() >= 3 => serve(&args[1], Path::new(&args[2]), seconds(3)?),
        Some("join") if args.len() >= 4 => join(
            &args[1],
            &args[2],
            Path::new(&args[3]),
            seconds(4)?.unwrap_or(10),
        ),
        _ => {
            Err("Use  serve <address> <folder> [seconds]  or  join <server> <fingerprint> <folder> [seconds]".into())
        }
    }
}
